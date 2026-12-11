use std::{fmt, marker::PhantomData};

use orch_core::{
    loop_signal::{
        LoopError, LoopSignal, LoopSnapshot, Unavailable, ARC_CAP, PROBE_VERTEX_CAP, SPARSE_CAP,
        VERTEX_CAP,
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
    confirmed: (Bounded<u32, PROBE_VERTEX_CAP>, u8),
    provisional: (Bounded<u32, PROBE_VERTEX_CAP>, u8, u8),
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
            confirmed: (Bounded(value.confirmed.0), value.confirmed.1),
            provisional: (
                Bounded(value.provisional.0),
                value.provisional.1,
                value.provisional.2,
            ),
            epoch_spent: value.epoch_spent,
        })
    }

    pub fn restore(self) -> Result<LoopSignal, LoopError> {
        let wire = self.0;
        let (confirmed, confirmed_batches) = wire.confirmed;
        let (provisional, provisional_batches, provisional_slots) = wire.provisional;
        LoopSignal::restore(LoopSnapshot {
            vertices: wire.vertices.0,
            arcs: wire.arcs.0,
            prefix: wire.prefix,
            sparse: wire.sparse.0,
            unavailable: wire.unavailable,
            confirmed: (confirmed.0, confirmed_batches),
            provisional: (provisional.0, provisional_batches, provisional_slots),
            epoch_spent: wire.epoch_spent,
        })
    }

    pub(super) fn validate(&self) -> Result<(), String> {
        self.clone().restore().map_err(|error| error.to_string())?;
        Ok(())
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

    #[test]
    fn structural_limits_fit_loop_checkpoint_budget() {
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
        let snapshot = LoopSnapshot {
            vertices,
            arcs,
            prefix: 0,
            sparse: ((u64::MAX - SPARSE_CAP as u64 - 1)..(u64::MAX - 1)).collect(),
            unavailable: None,
            confirmed: (confirmed, 6),
            provisional: (provisional, 2, 16),
            epoch_spent: false,
        };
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
    fn oversized_loop_sequences_are_rejected_at_the_length_prefix() {
        let length = postcard::to_allocvec(&(VERTEX_CAP + 1)).unwrap();
        let bytes = postcard::to_allocvec(length.as_slice()).unwrap();
        assert!(postcard::from_bytes::<LoopSignalCheckpoint>(&bytes).is_err());
    }

    #[test]
    fn oversized_loop_section_is_rejected_before_decoding() {
        let oversized = vec![0u8; MAX_LOOP_CHECKPOINT_BYTES + 1];
        let bytes = postcard::to_allocvec(oversized.as_slice()).unwrap();
        assert!(postcard::from_bytes::<LoopSignalCheckpoint>(&bytes).is_err());
    }
}
