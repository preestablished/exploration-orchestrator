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
    Deserialize, Deserializer, Serialize,
};

use super::MAX_LOOP_CHECKPOINT_BYTES;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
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

impl From<LoopSnapshot> for LoopSignalCheckpoint {
    fn from(value: LoopSnapshot) -> Self {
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
}

impl LoopSignalCheckpoint {
    pub fn restore(self) -> Result<LoopSignal, LoopError> {
        let wire = self.0;
        LoopSignal::restore(LoopSnapshot {
            vertices: wire.vertices.0,
            arcs: wire.arcs.0,
            prefix: wire.prefix,
            sparse: wire.sparse.0,
            unavailable: wire.unavailable,
            confirmed: (wire.confirmed.0 .0, wire.confirmed.1),
            provisional: (
                wire.provisional.0 .0,
                wire.provisional.1,
                wire.provisional.2,
            ),
            epoch_spent: wire.epoch_spent,
        })
    }

    pub(super) fn check_size(&self) -> Result<(), String> {
        let size = postcard::experimental::serialized_size(self).map_err(|e| e.to_string())?;
        if size > MAX_LOOP_CHECKPOINT_BYTES {
            return Err("loop checkpoint exceeds 2 MiB".to_owned());
        }
        Ok(())
    }

    pub(super) fn validate(&self) -> Result<(), String> {
        self.check_size()?;
        self.clone().restore().map_err(|error| error.to_string())?;
        Ok(())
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
        let arcs = ((count - 4)..count)
            .flat_map(|from| (0..count).map(move |to| (from, to)))
            .collect();
        let snapshot = LoopSnapshot {
            vertices,
            arcs,
            prefix: 0,
            sparse: ((u64::MAX - SPARSE_CAP as u64 - 1)..(u64::MAX - 1)).collect(),
            unavailable: None,
            confirmed: (Vec::new(), 0),
            provisional: (Vec::new(), 0, 0),
            epoch_spent: false,
        };
        let wire = LoopSignalCheckpoint::from(snapshot.clone());
        let bytes = postcard::to_allocvec(&wire).unwrap();
        assert!(bytes.len() <= MAX_LOOP_CHECKPOINT_BYTES, "{}", bytes.len());
        let decoded: LoopSignalCheckpoint = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(decoded.restore().unwrap().snapshot(), snapshot);
    }

    #[test]
    fn oversized_loop_sequences_are_rejected_at_the_length_prefix() {
        let length = postcard::to_allocvec(&(VERTEX_CAP + 1)).unwrap();
        assert!(postcard::from_bytes::<LoopSignalCheckpoint>(&length).is_err());
    }
}
