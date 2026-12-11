use std::{fmt, marker::PhantomData};

use orch_core::{
    loop_signal::{
        ConfirmedComponent, LoopError, LoopSignal, LoopSnapshot, ReturnStreak, Unavailable,
        ARC_CAP, PROBE_VERTEX_CAP, SPARSE_CAP, VERTEX_CAP,
    },
    types::StateHash,
};
use serde::{
    de::{Error, SeqAccess, Visitor},
    ser::Error as _,
    Deserialize, Deserializer, Serialize, Serializer,
};

use super::MAX_LOOP_CHECKPOINT_BYTES;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoopSignalCheckpoint(WireSnapshot);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct WireSnapshot {
    vertices: Bounded<StateHash, VERTEX_CAP>,
    arcs: Bounded<(u32, u32), ARC_CAP>,
    prefix: u64,
    sparse: Bounded<u64, SPARSE_CAP>,
    unavailable: Option<Unavailable>,
    confirmed: ConfirmedComponent<Bounded<u32, PROBE_VERTEX_CAP>>,
    provisional: ReturnStreak<Bounded<u32, PROBE_VERTEX_CAP>>,
    epoch_spent: bool,
}

impl From<&LoopSignal> for LoopSignalCheckpoint {
    fn from(signal: &LoopSignal) -> Self {
        Self::from_snapshot(signal.snapshot())
    }
}

impl LoopSignalCheckpoint {
    fn from_snapshot(value: LoopSnapshot) -> Self {
        Self(WireSnapshot {
            vertices: Bounded(value.vertices),
            arcs: Bounded(value.arcs),
            prefix: value.prefix,
            sparse: Bounded(value.sparse),
            unavailable: value.unavailable,
            confirmed: ConfirmedComponent {
                members: Bounded(value.confirmed.members),
                penalty_count: value.confirmed.penalty_count,
            },
            provisional: ReturnStreak {
                members: Bounded(value.provisional.members),
                batches: value.provisional.batches,
                slots: value.provisional.slots,
            },
            epoch_spent: value.epoch_spent,
        })
    }

    pub fn restore(self) -> Result<LoopSignal, LoopError> {
        let wire = self.0;
        LoopSignal::restore(LoopSnapshot {
            vertices: wire.vertices.0,
            arcs: wire.arcs.0,
            prefix: wire.prefix,
            sparse: wire.sparse.0,
            unavailable: wire.unavailable,
            confirmed: ConfirmedComponent {
                members: wire.confirmed.members.0,
                penalty_count: wire.confirmed.penalty_count,
            },
            provisional: ReturnStreak {
                members: wire.provisional.members.0,
                batches: wire.provisional.batches,
                slots: wire.provisional.slots,
            },
            epoch_spent: wire.epoch_spent,
        })
    }
}

// Length-delimit the section so the decoder can enforce the limit on actual
// incoming bytes, including encodings whose varints are nonminimal.
impl Serialize for LoopSignalCheckpoint {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let bytes = postcard::to_allocvec(&self.0).map_err(S::Error::custom)?;
        if bytes.len() > MAX_LOOP_CHECKPOINT_BYTES {
            return Err(S::Error::custom("loop checkpoint exceeds 2 MiB"));
        }
        serializer.serialize_bytes(&bytes)
    }
}

impl<'de> Deserialize<'de> for LoopSignalCheckpoint {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct LoopVisitor;

        impl<'de> Visitor<'de> for LoopVisitor {
            type Value = LoopSignalCheckpoint;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a loop checkpoint section of at most 2 MiB")
            }

            fn visit_bytes<E: Error>(self, bytes: &[u8]) -> Result<Self::Value, E> {
                if bytes.len() > MAX_LOOP_CHECKPOINT_BYTES {
                    return Err(E::invalid_length(bytes.len(), &self));
                }
                let (snapshot, remaining) = postcard::take_from_bytes(bytes).map_err(E::custom)?;
                if !remaining.is_empty() {
                    return Err(E::custom("trailing loop checkpoint bytes"));
                }
                Ok(LoopSignalCheckpoint(snapshot))
            }
        }

        deserializer.deserialize_bytes(LoopVisitor)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
struct Bounded<T, const CAP: usize>(Vec<T>);

impl<'de, T: Deserialize<'de>, const CAP: usize> Deserialize<'de> for Bounded<T, CAP> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct BoundedVisitor<T, const CAP: usize>(PhantomData<T>);

        impl<'de, T: Deserialize<'de>, const CAP: usize> Visitor<'de> for BoundedVisitor<T, CAP> {
            type Value = Bounded<T, CAP>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(formatter, "a sequence of at most {CAP} entries")
            }

            fn visit_seq<A: SeqAccess<'de>>(
                self,
                mut sequence: A,
            ) -> Result<Self::Value, A::Error> {
                let len = sequence.size_hint().unwrap_or(0);
                if len > CAP {
                    return Err(A::Error::invalid_length(len, &self));
                }
                let mut values = Vec::with_capacity(len);
                while let Some(value) = sequence.next_element()? {
                    if values.len() == CAP {
                        return Err(A::Error::invalid_length(CAP + 1, &self));
                    }
                    values.push(value);
                }
                Ok(Bounded(values))
            }
        }

        deserializer.deserialize_seq(BoundedVisitor(PhantomData))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn maximum_snapshot() -> LoopSnapshot {
        let vertex = |n: u32| {
            let mut hash = [0; 32];
            hash[..4].copy_from_slice(&n.to_be_bytes());
            StateHash::new(hash)
        };
        let count = VERTEX_CAP as u32;
        let vertices = (0..count).map(vertex).collect();
        let members = |offset: u32| {
            let cap = PROBE_VERTEX_CAP as u32;
            (offset..offset + cap).collect::<Vec<_>>()
        };
        let confirmed = members(count / 2);
        let provisional = members(count / 2 + PROBE_VERTEX_CAP as u32);
        let cycle_arcs = |members: &[u32]| {
            members
                .iter()
                .copied()
                .zip(members.iter().copied().cycle().skip(1))
                .collect::<Vec<_>>()
        };
        let mut arcs = cycle_arcs(&confirmed);
        arcs.extend(cycle_arcs(&provisional));
        arcs.extend(
            ((count - 8)..count)
                .flat_map(|from| (count / 2..count).map(move |to| (from, to)))
                .take(ARC_CAP - arcs.len()),
        );
        assert_eq!(arcs.len(), ARC_CAP);
        LoopSnapshot {
            vertices,
            arcs,
            prefix: 0,
            sparse: ((u64::MAX - SPARSE_CAP as u64 - 1)..(u64::MAX - 1)).collect(),
            unavailable: None,
            confirmed: ConfirmedComponent {
                members: confirmed,
                penalty_count: 6,
            },
            provisional: ReturnStreak {
                members: provisional,
                batches: 2,
                slots: 16,
            },
            epoch_spent: false,
        }
    }

    #[test]
    fn structural_limits_fit_loop_checkpoint_budget() {
        let snapshot = maximum_snapshot();
        let wire = LoopSignalCheckpoint::from_snapshot(snapshot.clone());
        let bytes = postcard::to_allocvec(&wire).unwrap();
        let (section, trailer): (&[u8], _) = postcard::take_from_bytes(&bytes).unwrap();
        assert!(trailer.is_empty());
        assert!(
            section.len() <= MAX_LOOP_CHECKPOINT_BYTES,
            "{}",
            section.len()
        );
        let decoded: LoopSignalCheckpoint = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(decoded.restore().unwrap().snapshot(), snapshot);
    }

    #[test]
    fn checkpoint_decoder_rejects_invalid_graph_trailing_bytes_and_oversize() {
        use crate::{decode_checkpoint, encode_checkpoint, CheckpointError, MAX_CHECKPOINT_BYTES};
        let mut checkpoint = crate::tests::sample_checkpoint();
        let decode = |bytes: &[u8]| decode_checkpoint(bytes, "exp-a", &[0x11; 32]);
        let mut bytes = encode_checkpoint(&checkpoint).unwrap();
        bytes.push(0);
        assert!(
            matches!(decode(&bytes), Err(CheckpointError::Decode(message)) if message == "trailing checkpoint bytes")
        );
        bytes.resize(MAX_CHECKPOINT_BYTES + 1, 0);
        assert!(
            matches!(decode(&bytes), Err(CheckpointError::Decode(message)) if message == "checkpoint exceeds 16 MiB")
        );

        let mut snapshot = checkpoint.loop_signal.clone().restore().unwrap().snapshot();
        snapshot.arcs = vec![(0, 2)];
        checkpoint.loop_signal = LoopSignalCheckpoint::from_snapshot(snapshot);
        let bytes = encode_checkpoint(&checkpoint).unwrap();
        assert!(
            matches!(decode(&bytes), Err(CheckpointError::Decode(message)) if message == "invalid loop vertex index")
        );
        assert!(matches!(
            decode_checkpoint(&bytes, "other", &[0x11; 32]),
            Err(CheckpointError::Mismatch(_))
        ));
    }

    #[test]
    fn oversized_loop_sequences_are_rejected_at_the_length_prefix() {
        let mut wire = LoopSignalCheckpoint::from_snapshot(maximum_snapshot()).0;
        wire.vertices.0.push(StateHash::new([255; 32]));
        let oversized = postcard::to_allocvec(&wire).unwrap();
        assert!(oversized.len() < MAX_LOOP_CHECKPOINT_BYTES);
        let bytes = postcard::to_allocvec(oversized.as_slice()).unwrap();
        assert!(postcard::from_bytes::<LoopSignalCheckpoint>(&bytes).is_err());
    }

    #[test]
    fn oversized_loop_section_is_rejected_before_decoding() {
        let wire = LoopSignalCheckpoint::from_snapshot(maximum_snapshot()).0;
        let mut oversized = postcard::to_allocvec(&wire.vertices).unwrap();
        oversized.extend(postcard::to_allocvec(&wire.arcs.0.len()).unwrap());
        for index in wire.arcs.0.iter().flat_map(|&(from, to)| [from, to]) {
            // Five-byte varints for valid graph indices ordinarily encoded in three.
            oversized.extend([
                (index as u8 & 0x7f) | 0x80,
                ((index >> 7) as u8 & 0x7f) | 0x80,
                ((index >> 14) as u8 & 0x7f) | 0x80,
                0x80,
                0,
            ]);
        }
        oversized.extend(
            postcard::to_allocvec(&(
                wire.prefix,
                &wire.sparse,
                wire.unavailable,
                &wire.confirmed,
                &wire.provisional,
                wire.epoch_spent,
            ))
            .unwrap(),
        );
        assert!(oversized.len() > MAX_LOOP_CHECKPOINT_BYTES);
        assert_eq!(
            postcard::from_bytes::<WireSnapshot>(&oversized).unwrap(),
            wire
        );
        let bytes = postcard::to_allocvec(oversized.as_slice()).unwrap();
        assert!(postcard::from_bytes::<LoopSignalCheckpoint>(&bytes).is_err());
    }
}
