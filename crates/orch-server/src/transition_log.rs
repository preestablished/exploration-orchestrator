//! Durable duplicate observations and generation-checked updates.

use std::collections::{BTreeMap, BTreeSet};

use orch_clients::{
    input_synth::BurstId,
    snapshot_store::{
        GetMetadataRequest, MetadataExpectation, MetadataGeneration, MetadataKey,
        PutMetadataRequest,
    },
    ClientError, ClientErrorKind, ClientResult,
};
use orch_core::{
    commit::ChildCommit,
    runtime_reasons::{REASON_CAS_OWNERSHIP_LOST, REASON_TRANSITION_LOG_WRITE_FAILED},
    types::{CellKey, CommitDisposition, DiscardReason, NodeId, Novelty, Score, StateHash},
};
use orch_sched::{
    ports::AsyncStore,
    retry::{is_retryable, retry_rpc, RetryPolicy},
};
use serde::{de::DeserializeOwned, Deserialize, Serialize};

pub(crate) const TRANSITION_FORMAT_VERSION: u8 = 2;
const MAX_VALUE_BYTES: usize = 16 * 1024 * 1024;
const MAX_KEY_BYTES: usize = 512;
const MAX_JOBS: u32 = 256;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct TransitionFormatV2 {
    pub version: u8,
    pub experiment_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct TransitionBatchV2 {
    pub version: u8,
    pub experiment_id: String,
    pub batch_seq: u64,
    pub parent: NodeId,
    pub observations: BTreeMap<u32, DuplicateObservation>,
    pub decisions: Option<Vec<Option<SlotDecision>>>,
    pub summary: Option<SealedLoopBatch>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SlotDecision {
    pub commit: ChildCommit,
    pub burst: BurstId,
    pub hash: StateHash,
    pub cell: CellKey,
    pub score_bits: u64,
    pub novelty_bits: u64,
    pub goal: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum SealedSlot {
    Retained(RetainedSlot),
    Resolved { node: NodeId, hash: StateHash },
    Unresolved,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct RetainedSlot {
    pub node: NodeId,
    pub hash: StateHash,
    pub burst: BurstId,
    pub live: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SealedLoopBatch {
    pub slots: Vec<SealedSlot>,
    pub observed_node: NodeId,
    pub score_bits: u64,
    pub raw_goal: bool,
}

pub(crate) struct SealFacts {
    pub expected: usize,
    pub retained: BTreeMap<u32, RetainedSlot>,
    pub observed_node: NodeId,
    pub score_bits: u64,
    pub raw_goal: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct DuplicateObservation {
    pub state_hash: StateHash,
    pub matched: Option<NodeId>,
    pub saw_unresolved: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum DecodeError {
    Malformed(&'static str),
    Scope,
    Version,
}

pub(crate) fn decode<T: DeserializeOwned + Serialize>(bytes: &[u8]) -> Result<T, DecodeError> {
    if bytes.len() > MAX_VALUE_BYTES {
        return Err(DecodeError::Malformed("transition metadata exceeds 16 MiB"));
    }
    let value = postcard::from_bytes(bytes)
        .map_err(|_| DecodeError::Malformed("invalid transition metadata"))?;
    if postcard::to_allocvec(&value).as_deref() != Ok(bytes) {
        return Err(DecodeError::Malformed("noncanonical transition metadata"));
    }
    Ok(value)
}

pub(crate) fn decode_format(
    bytes: &[u8],
    experiment: &str,
) -> Result<TransitionFormatV2, DecodeError> {
    check_version(bytes)?;
    let marker: TransitionFormatV2 = decode(bytes)?;
    check_header(marker.version, &marker.experiment_id, experiment)?;
    Ok(marker)
}

pub(crate) fn decode_batch(
    bytes: &[u8],
    experiment: &str,
    seq: u64,
) -> Result<TransitionBatchV2, DecodeError> {
    check_version(bytes)?;
    let batch: TransitionBatchV2 = decode(bytes)?;
    check_header(batch.version, &batch.experiment_id, experiment)?;
    if batch.batch_seq != seq {
        return Err(DecodeError::Malformed("transition batch sequence mismatch"));
    }
    validate_shape(&batch)?;
    Ok(batch)
}

fn validate_shape(batch: &TransitionBatchV2) -> Result<(), DecodeError> {
    if batch.observations.len() > MAX_JOBS as usize
        || batch.observations.keys().any(|&index| index >= MAX_JOBS)
    {
        return Err(DecodeError::Malformed(
            "transition batch job index out of bounds",
        ));
    }
    if batch
        .observations
        .values()
        .any(|observation| observation.matched.is_none() && !observation.saw_unresolved)
    {
        return Err(DecodeError::Malformed(
            "unmatched transition missing unresolved history",
        ));
    }
    if let Some(decisions) = &batch.decisions {
        if decisions.len() > MAX_JOBS as usize
            || batch
                .observations
                .keys()
                .any(|&index| index as usize >= decisions.len())
            || decisions.iter().flatten().any(|decision| {
                let commit = &decision.commit;
                let retained = matches!(
                    commit.disposition,
                    CommitDisposition::Keep | CommitDisposition::PrunedExhausted
                );
                retained != commit.node_id.is_some()
                    || (commit.disposition != CommitDisposition::Discard(DiscardReason::Duplicate)
                        && commit.duplicate_route.is_some())
                    || Score::new(f64::from_bits(decision.score_bits)).is_err()
                    || Novelty::new(f64::from_bits(decision.novelty_bits)).is_err()
            })
        {
            return Err(DecodeError::Malformed("invalid transition decisions"));
        }
    }
    if let Some(summary) = &batch.summary {
        if summary.slots.len() > MAX_JOBS as usize
            || batch
                .decisions
                .as_ref()
                .is_some_and(|decisions| decisions.len() != summary.slots.len())
            || batch
                .observations
                .keys()
                .any(|&index| index as usize >= summary.slots.len())
            || Score::new(f64::from_bits(summary.score_bits)).is_err()
        {
            return Err(DecodeError::Malformed("invalid first-seal summary"));
        }
        if batch.decisions.as_ref().is_some_and(|decisions| {
            summary.raw_goal != decisions.iter().flatten().any(|decision| decision.goal)
        }) {
            return Err(DecodeError::Malformed(
                "first-seal goal contradicts staged decisions",
            ));
        }
        let mut retained = BTreeSet::new();
        for (index, slot) in summary.slots.iter().enumerate() {
            let observation = batch.observations.get(&(index as u32));
            let matches_ledger = match *slot {
                SealedSlot::Resolved { node, hash } => observation
                    .is_some_and(|obs| obs.matched == Some(node) && obs.state_hash == hash),
                SealedSlot::Unresolved => observation.is_some_and(|obs| obs.saw_unresolved),
                SealedSlot::Retained(slot) => retained.insert(slot.node),
                SealedSlot::Other => true,
            };
            if !matches_ledger {
                return Err(DecodeError::Malformed("invalid first-seal slot identity"));
            }
            if let Some(decisions) = &batch.decisions {
                let planned = decisions[index].as_ref();
                let expected_node = planned.and_then(|decision| decision.commit.node_id);
                if let SealedSlot::Retained(slot) = slot {
                    if planned.is_none_or(|decision| {
                        expected_node != Some(slot.node)
                            || decision.hash != slot.hash
                            || decision.burst != slot.burst
                    }) {
                        return Err(DecodeError::Malformed(
                            "sealed retained slot contradicts staged identity",
                        ));
                    }
                } else if expected_node.is_some() {
                    return Err(DecodeError::Malformed(
                        "sealed summary omits staged retained slot",
                    ));
                }
            }
        }
    }
    Ok(())
}

fn check_version(bytes: &[u8]) -> Result<(), DecodeError> {
    match bytes.first() {
        Some(&TRANSITION_FORMAT_VERSION) => Ok(()),
        Some(_) => Err(DecodeError::Version),
        None => Err(DecodeError::Malformed("invalid transition metadata")),
    }
}

fn check_header(version: u8, experiment_id: &str, expected: &str) -> Result<(), DecodeError> {
    if experiment_id != expected {
        return Err(DecodeError::Scope);
    }
    if version != TRANSITION_FORMAT_VERSION {
        return Err(DecodeError::Version);
    }
    Ok(())
}

pub(crate) fn validate_keys(experiment: &str) -> ClientResult<()> {
    let batch_key = MetadataKey::transition_batch(experiment, u64::MAX);
    let marker_key = MetadataKey::transition_format(experiment);
    let longest = batch_key.as_str().len().max(marker_key.as_str().len());
    if longest > MAX_KEY_BYTES {
        let max_experiment_bytes = MAX_KEY_BYTES.saturating_sub(longest - experiment.len());
        return Err(write_error(ClientError::new(
            ClientErrorKind::InvalidRequest,
            format!("experiment ID exceeds {max_experiment_bytes} UTF-8 bytes"),
        )));
    }
    Ok(())
}

fn write_error(error: ClientError) -> ClientError {
    if error.message().starts_with(REASON_CAS_OWNERSHIP_LOST) {
        return error;
    }
    ClientError::new(
        error.kind(),
        format!("{REASON_TRANSITION_LOG_WRITE_FAILED}: {}", error.message()),
    )
}

fn corrupt(message: impl Into<String>) -> ClientError {
    ClientError::new(ClientErrorKind::DataLoss, message)
}

fn decode_error(error: DecodeError) -> ClientError {
    match error {
        DecodeError::Malformed(message) => corrupt(message),
        DecodeError::Scope => corrupt("transition metadata experiment mismatch"),
        DecodeError::Version => corrupt("unsupported transition format; start a fresh run"),
    }
}

type Stored<T> = Option<(T, MetadataGeneration)>;

async fn read(store: &impl AsyncStore, key: &MetadataKey) -> ClientResult<Stored<Vec<u8>>> {
    match store
        .get_metadata(GetMetadataRequest { key: key.clone() })
        .await
    {
        Ok(row) => Ok(Some((row.value, row.generation))),
        Err(error) if error.kind() == ClientErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn decode_stored<T>(
    row: Stored<Vec<u8>>,
    decode: &impl Fn(&[u8]) -> ClientResult<T>,
) -> ClientResult<Stored<T>> {
    row.map(|(bytes, generation)| Ok((decode(&bytes)?, generation)))
        .transpose()
}

enum MergeRead<T> {
    Cached(Stored<T>),
    Load { after_conflict: bool },
}

struct Ledger<'a, S> {
    store: &'a S,
    retry: &'a RetryPolicy,
    experiment: &'a str,
    owner: Option<MetadataGeneration>,
}

impl<S: AsyncStore> Ledger<'_, S> {
    async fn check_owner(&self) -> ClientResult<()> {
        let Some(expected) = self.owner else {
            return Ok(());
        };
        let request = GetMetadataRequest {
            key: MetadataKey::checkpoint(self.experiment),
        };
        match self.store.get_metadata(request).await {
            Ok(row) if row.generation == expected => Ok(()),
            Ok(_) => Err(self.lost_owner()),
            Err(error) if cas_conflict(&error) || error.kind() == ClientErrorKind::NotFound => {
                Err(self.lost_owner())
            }
            Err(error) => Err(error),
        }
    }

    fn lost_owner(&self) -> ClientError {
        ClientError::new(
            ClientErrorKind::FailedPrecondition,
            format!(
                "{REASON_CAS_OWNERSHIP_LOST}: transition metadata: checkpoint generation changed"
            ),
        )
    }

    async fn reload(
        &self,
        key: &MetadataKey,
        after_conflict: bool,
    ) -> ClientResult<Stored<Vec<u8>>> {
        if after_conflict {
            self.check_owner().await?;
        }
        read(self.store, key).await
    }

    async fn merge<T: Eq + Serialize>(
        &self,
        key: MetadataKey,
        mut next_read: MergeRead<T>,
        decode: impl Fn(&[u8]) -> ClientResult<T>,
        merge: impl Fn(Option<&T>) -> ClientResult<T>,
    ) -> ClientResult<(T, MetadataGeneration)> {
        for attempt in 0..=self.retry.retry_max {
            let row = match next_read {
                MergeRead::Cached(row) => row,
                MergeRead::Load { after_conflict } => match self.reload(&key, after_conflict).await
                {
                    Ok(row) => decode_stored(row, &decode)?,
                    Err(error) if is_retryable(&error) && attempt < self.retry.retry_max => {
                        next_read = MergeRead::Load { after_conflict };
                        tokio::time::sleep(self.retry.backoff(attempt)).await;
                        continue;
                    }
                    Err(error) => return Err(error),
                },
            };
            let value = merge(row.as_ref().map(|(value, _)| value))?;
            if let Some((existing, generation)) = &row {
                if *existing == value {
                    return Ok((value, *generation));
                }
            }
            let bytes =
                postcard::to_allocvec(&value).map_err(|error| corrupt(error.to_string()))?;
            if bytes.len() > MAX_VALUE_BYTES {
                return Err(corrupt("transition metadata exceeds 16 MiB"));
            }
            let request = PutMetadataRequest {
                key: key.clone(),
                value: bytes,
                expected_generation: row
                    .as_ref()
                    .map_or(MetadataExpectation::CreateOnly, |(_, generation)| {
                        MetadataExpectation::Generation(*generation)
                    }),
            };
            let error = match self.store.put_metadata(request).await {
                Ok(response) => return Ok((value, response.generation)),
                Err(error) => error,
            };
            let after_conflict = cas_conflict(&error);
            if !after_conflict && !is_retryable(&error) {
                return Err(error);
            }
            if attempt == self.retry.retry_max {
                if after_conflict {
                    self.check_owner().await?;
                }
                return self.confirm(&key, &decode, &merge, error).await;
            }
            next_read = MergeRead::Load { after_conflict };
            tokio::time::sleep(self.retry.backoff(attempt)).await;
        }
        unreachable!("retry loop returns on its last attempt")
    }

    async fn confirm<T: Eq>(
        &self,
        key: &MetadataKey,
        decode: &impl Fn(&[u8]) -> ClientResult<T>,
        merge: &impl Fn(Option<&T>) -> ClientResult<T>,
        put_error: ClientError,
    ) -> ClientResult<(T, MetadataGeneration)> {
        if let Ok(row) = read(self.store, key).await {
            if let Some((stored, generation)) = decode_stored(row, decode)? {
                if merge(Some(&stored))? == stored {
                    return Ok((stored, generation));
                }
            }
        }
        Err(put_error)
    }
}

fn cas_conflict(error: &ClientError) -> bool {
    matches!(
        error.kind(),
        ClientErrorKind::FailedPrecondition | ClientErrorKind::AlreadyExists
    )
}

pub(crate) async fn write_format(
    store: &impl AsyncStore,
    retry: &RetryPolicy,
    experiment: &str,
) -> ClientResult<()> {
    let marker = TransitionFormatV2 {
        version: TRANSITION_FORMAT_VERSION,
        experiment_id: experiment.to_owned(),
    };
    Ledger {
        store,
        retry,
        experiment,
        owner: None,
    }
    .merge(
        MetadataKey::transition_format(experiment),
        MergeRead::Load {
            after_conflict: false,
        },
        |bytes| decode_format(bytes, experiment).map_err(decode_error),
        |_| Ok(marker.clone()),
    )
    .await
    .map_err(write_error)?;
    Ok(())
}

pub(crate) struct BatchCapture {
    key: MetadataKey,
    empty: TransitionBatchV2,
    stored: Stored<TransitionBatchV2>,
    scorable_hashes: BTreeMap<u32, StateHash>,
}

impl BatchCapture {
    pub async fn load(
        store: &impl AsyncStore,
        retry: &RetryPolicy,
        experiment: &str,
        seq: u64,
        parent: NodeId,
        scorable_hashes: impl IntoIterator<Item = (u32, StateHash)>,
    ) -> ClientResult<Self> {
        let scorable_hashes: BTreeMap<_, _> = scorable_hashes.into_iter().collect();
        if scorable_hashes.keys().any(|&index| index >= MAX_JOBS) {
            return Err(write_error(corrupt("transition job index out of range")));
        }
        let key = MetadataKey::transition_batch(experiment, seq);
        let row = retry_rpc(retry, || read(store, &key))
            .await
            .map_err(write_error)?;
        let mut capture = Self {
            key,
            empty: TransitionBatchV2 {
                experiment_id: experiment.to_owned(),
                version: TRANSITION_FORMAT_VERSION,
                batch_seq: seq,
                parent,
                observations: BTreeMap::new(),
                decisions: None,
                summary: None,
            },
            stored: None,
            scorable_hashes,
        };
        capture.stored = decode_stored(row, &|bytes| capture.decode(bytes)).map_err(write_error)?;
        Ok(capture)
    }

    fn decode(&self, bytes: &[u8]) -> ClientResult<TransitionBatchV2> {
        let batch = decode_batch(bytes, &self.empty.experiment_id, self.empty.batch_seq)
            .map_err(decode_error)?;
        if batch.parent != self.empty.parent {
            return Err(corrupt("transition batch parent mismatch"));
        }
        self.validate_capture(&batch)?;
        Ok(batch)
    }

    fn validate_capture(&self, batch: &TransitionBatchV2) -> ClientResult<()> {
        for (&index, &hash) in &self.scorable_hashes {
            verify_observation(&batch.observations, index, hash)?;
            if batch
                .summary
                .as_ref()
                .is_some_and(|summary| index as usize >= summary.slots.len())
                || batch
                    .decisions
                    .as_ref()
                    .is_some_and(|slots| index as usize >= slots.len())
            {
                return Err(corrupt("active capture lies outside recorded slots"));
            }
            let sealed_hash = match batch
                .summary
                .as_ref()
                .and_then(|summary| summary.slots.get(index as usize))
            {
                Some(SealedSlot::Retained(slot)) => Some(slot.hash),
                Some(SealedSlot::Resolved { hash, .. }) => Some(*hash),
                _ => None,
            };
            if sealed_hash.is_some_and(|expected| expected != hash) {
                return Err(corrupt("sealed slot hash contradicts active capture"));
            }
        }
        Ok(())
    }

    pub fn observations(&self) -> &BTreeMap<u32, DuplicateObservation> {
        self.stored
            .as_ref()
            .map_or(&self.empty.observations, |(batch, _)| &batch.observations)
    }

    pub fn verify(&self, index: u32, hash: StateHash) -> ClientResult<()> {
        verify_observation(self.observations(), index, hash).map_err(write_error)
    }

    pub async fn record(
        &mut self,
        store: &impl AsyncStore,
        retry: &RetryPolicy,
        owner: Option<MetadataGeneration>,
        index: u32,
        hash: StateHash,
        matched: Option<NodeId>,
    ) -> ClientResult<Vec<Option<NodeId>>> {
        if self.scorable_hashes.get(&index) != Some(&hash) {
            return Err(write_error(corrupt(
                "duplicate occurrence lies outside the captured slot",
            )));
        }
        self.verify(index, hash)?;
        let previous = self.observations().get(&index);
        let emit_unresolved = matched.is_none() && !previous.is_some_and(|obs| obs.saw_unresolved);
        let emit_match = matched.is_some() && previous.and_then(|obs| obs.matched).is_none();
        self.merge(store, retry, owner, |batch| {
            verify_observation(&batch.observations, index, hash)?;
            let observation = batch
                .observations
                .entry(index)
                .or_insert(DuplicateObservation {
                    state_hash: hash,
                    matched,
                    saw_unresolved: matched.is_none(),
                });
            observation.saw_unresolved |= matched.is_none();
            observation.matched = observation.matched.or(matched);
            Ok(())
        })
        .await?;
        let mut projections = Vec::new();
        if emit_unresolved {
            projections.push(None);
        }
        if emit_match {
            projections.push(self.observations()[&index].matched);
        }
        Ok(projections)
    }

    pub fn decisions(&self) -> Option<&[Option<SlotDecision>]> {
        self.stored.as_ref()?.0.decisions.as_deref()
    }

    pub fn is_sealed(&self) -> bool {
        self.stored
            .as_ref()
            .is_some_and(|(batch, _)| batch.summary.is_some())
    }

    pub async fn stage(
        &mut self,
        store: &impl AsyncStore,
        retry: &RetryPolicy,
        owner: Option<MetadataGeneration>,
        decisions: Vec<Option<SlotDecision>>,
    ) -> ClientResult<()> {
        // Staging establishes authority for replay before any child effects.
        // Occurrence and seal merges retain the existing conflict-time check.
        let ledger = Ledger {
            store,
            retry,
            experiment: &self.empty.experiment_id,
            owner,
        };
        retry_rpc(retry, || ledger.check_owner())
            .await
            .map_err(write_error)?;
        self.merge(store, retry, owner, |batch| match &batch.decisions {
            Some(existing) if *existing == decisions => Ok(()),
            None if batch.summary.is_none() => {
                batch.decisions = Some(decisions.clone());
                Ok(())
            }
            _ => Err(corrupt("transition decisions changed")),
        })
        .await
    }

    pub async fn seal(
        &mut self,
        store: &impl AsyncStore,
        retry: &RetryPolicy,
        owner: Option<MetadataGeneration>,
        facts: SealFacts,
    ) -> ClientResult<SealedLoopBatch> {
        let scorable = self.scorable_hashes.clone();
        self.merge(store, retry, owner, |batch| {
            if batch.summary.is_some() {
                return Ok(());
            }
            if facts.expected > MAX_JOBS as usize
                || facts
                    .retained
                    .keys()
                    .any(|&index| index as usize >= facts.expected)
                || batch
                    .observations
                    .keys()
                    .any(|&index| index as usize >= facts.expected)
            {
                return Err(corrupt("invalid first-seal slot count"));
            }
            let slots = (0..facts.expected as u32)
                .map(|index| {
                    if let Some(&slot) = facts.retained.get(&index) {
                        return SealedSlot::Retained(slot);
                    }
                    match batch.observations.get(&index) {
                        Some(observation) if scorable.contains_key(&index) => {
                            match observation.matched {
                                Some(node) => SealedSlot::Resolved {
                                    node,
                                    hash: observation.state_hash,
                                },
                                None => SealedSlot::Unresolved,
                            }
                        }
                        _ => SealedSlot::Other,
                    }
                })
                .collect();
            batch.summary = Some(SealedLoopBatch {
                slots,
                observed_node: facts.observed_node,
                score_bits: facts.score_bits,
                raw_goal: facts.raw_goal,
            });
            Ok(())
        })
        .await?;
        Ok(self
            .stored
            .as_ref()
            .and_then(|(batch, _)| batch.summary.clone())
            .expect("confirmed seal"))
    }

    async fn merge(
        &mut self,
        store: &impl AsyncStore,
        retry: &RetryPolicy,
        owner: Option<MetadataGeneration>,
        change: impl Fn(&mut TransitionBatchV2) -> ClientResult<()>,
    ) -> ClientResult<()> {
        let ledger = Ledger {
            store,
            retry,
            experiment: &self.empty.experiment_id,
            owner,
        };
        self.stored = Some(
            ledger
                .merge(
                    self.key.clone(),
                    MergeRead::Cached(self.stored.clone()),
                    |bytes| self.decode(bytes),
                    |current| {
                        let mut batch = current.unwrap_or(&self.empty).clone();
                        change(&mut batch)?;
                        validate_shape(&batch).map_err(decode_error)?;
                        self.validate_capture(&batch)?;
                        Ok(batch)
                    },
                )
                .await
                .map_err(write_error)?,
        );
        Ok(())
    }
}

fn verify_observation(
    observations: &BTreeMap<u32, DuplicateObservation>,
    index: u32,
    hash: StateHash,
) -> ClientResult<()> {
    if index >= MAX_JOBS
        || observations
            .get(&index)
            .is_some_and(|obs| obs.state_hash != hash)
    {
        return Err(corrupt(format!(
            "transition identity mismatch at slot {index}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use orch_fakes::snapshot_store::InMemorySnapshotStore;
    use orch_sched::ports::SyncAdapter;

    fn batch(experiment: &str) -> TransitionBatchV2 {
        TransitionBatchV2 {
            version: TRANSITION_FORMAT_VERSION,
            experiment_id: experiment.into(),
            batch_seq: u64::MAX,
            parent: NodeId::new(u64::MAX),
            observations: BTreeMap::new(),
            decisions: None,
            summary: Some(SealedLoopBatch {
                slots: vec![SealedSlot::Other; MAX_JOBS as usize],
                observed_node: NodeId::ROOT,
                score_bits: 0,
                raw_goal: false,
            }),
        }
    }

    fn encode<T: Serialize>(value: &T) -> Vec<u8> {
        postcard::to_allocvec(value).unwrap()
    }

    #[test]
    fn utf8_key_boundary_and_full_canonical_batch() {
        let experiment = format!("{}a", "é".repeat(235));
        let too_long = "é".repeat(236);
        assert_eq!(
            MetadataKey::transition_batch(&experiment, u64::MAX)
                .as_str()
                .len(),
            512
        );
        assert_eq!(
            MetadataKey::transition_batch(&too_long, u64::MAX)
                .as_str()
                .len(),
            513
        );
        assert!(validate_keys(&experiment).is_ok());
        assert_eq!(
            validate_keys(&too_long).unwrap_err().kind(),
            ClientErrorKind::InvalidRequest
        );
        let mut full = batch(&experiment);
        for index in 0..MAX_JOBS {
            full.observations.insert(
                index,
                DuplicateObservation {
                    state_hash: StateHash::new([255; 32]),
                    matched: Some(NodeId::new(u64::MAX)),
                    saw_unresolved: true,
                },
            );
        }
        let bytes = encode(&full);
        assert!(bytes.len() <= 1024 + 128 * MAX_JOBS as usize);
        assert_eq!(decode_batch(&bytes, &experiment, u64::MAX), Ok(full));
    }

    #[test]
    fn rejects_corrupt_and_misaddressed_values() {
        let mut value = batch("example");
        let bytes = encode(&value);
        assert_eq!(
            decode_batch(&bytes, "other", u64::MAX),
            Err(DecodeError::Scope)
        );
        assert!(decode_batch(&bytes, "example", 0).is_err());
        assert!(decode_batch(&[255], "example", u64::MAX).is_err());
        let mut trailing = bytes;
        trailing.push(0);
        assert!(decode_batch(&trailing, "example", u64::MAX).is_err());
        value.version = 3;
        assert!(decode_batch(&encode(&value), "example", u64::MAX).is_err());
        value.version = TRANSITION_FORMAT_VERSION;
        let mut observation = DuplicateObservation {
            state_hash: StateHash::new([1; 32]),
            matched: None,
            saw_unresolved: true,
        };
        value.observations.insert(256, observation);
        assert!(decode_batch(&encode(&value), "example", u64::MAX).is_err());
        value.observations.clear();
        observation.saw_unresolved = false;
        value.observations.insert(0, observation);
        assert!(decode_batch(&encode(&value), "example", u64::MAX).is_err());
    }

    #[test]
    fn rejects_actual_v1_marker_and_batch_before_v2_body_decode() {
        let marker = encode(&(1u8, "example"));
        let row = encode(&(
            1u8,
            "example",
            0u64,
            NodeId::ROOT,
            BTreeMap::<u32, DuplicateObservation>::new(),
            true,
        ));
        assert_eq!(decode_format(&marker, "example"), Err(DecodeError::Version));
        assert_eq!(decode_batch(&row, "example", 0), Err(DecodeError::Version));
        assert_eq!(
            decode_error(DecodeError::Version).message(),
            "unsupported transition format; start a fresh run"
        );
    }

    #[test]
    fn rejects_repeated_map_keys() {
        let batch = batch("example");
        let obs = DuplicateObservation {
            state_hash: StateHash::new([1; 32]),
            matched: Some(NodeId::ROOT),
            saw_unresolved: false,
        };
        // Postcard maps and sequences both prefix the ordered entries with a length.
        let bytes = encode(&(
            batch.version,
            batch.experiment_id,
            batch.batch_seq,
            batch.parent,
            vec![(1u32, obs), (1u32, obs)],
            batch.decisions,
            batch.summary,
        ));
        assert!(matches!(
            decode_batch(&bytes, "example", u64::MAX),
            Err(DecodeError::Malformed("noncanonical transition metadata"))
        ));
    }

    #[test]
    fn staged_unsealed_rows_round_trip_and_reject_inconsistent_seals() {
        let mut row = batch("example");
        row.summary = None;
        let hash = StateHash::new([1; 32]);
        row.decisions = Some(vec![Some(SlotDecision {
            commit: ChildCommit {
                disposition: CommitDisposition::Keep,
                node_id: Some(NodeId::new(1)),
                duplicate_route: None,
            },
            hash,
            burst: BurstId::new([2; 32]),
            cell: CellKey::new(3),
            score_bits: 1.0f64.to_bits(),
            novelty_bits: 0,
            goal: false,
        })]);
        assert_eq!(
            decode_batch(&encode(&row), "example", u64::MAX),
            Ok(row.clone())
        );
        let retained = RetainedSlot {
            node: NodeId::new(1),
            hash,
            burst: BurstId::new([2; 32]),
            live: true,
        };
        row.summary = Some(SealedLoopBatch {
            slots: vec![SealedSlot::Retained(retained)],
            observed_node: NodeId::new(1),
            score_bits: 1.0f64.to_bits(),
            raw_goal: false,
        });
        assert_eq!(
            decode_batch(&encode(&row), "example", u64::MAX),
            Ok(row.clone())
        );
        for bad in [
            SealedSlot::Retained(RetainedSlot {
                hash: StateHash::new([3; 32]),
                ..retained
            }),
            SealedSlot::Other,
        ] {
            row.summary.as_mut().unwrap().slots[0] = bad;
            assert!(matches!(
                decode_batch(&encode(&row), "example", u64::MAX),
                Err(DecodeError::Malformed(_))
            ));
        }
    }

    #[tokio::test(start_paused = true)]
    async fn invalid_slot_write_preserves_a_readable_sealed_row() {
        let store = SyncAdapter::new(InMemorySnapshotStore::new());
        let retry = RetryPolicy {
            job_timeout: std::time::Duration::ZERO,
            retry_max: 0,
            backoff_base: std::time::Duration::ZERO,
        };
        let mut batch = BatchCapture::load(
            &store,
            &retry,
            "example",
            0,
            NodeId::ROOT,
            [(0, StateHash::new([1; 32]))],
        )
        .await
        .unwrap();
        batch.stage(&store, &retry, None, vec![None]).await.unwrap();
        let facts = |expected| SealFacts {
            expected,
            retained: BTreeMap::new(),
            observed_node: NodeId::ROOT,
            score_bits: 0,
            raw_goal: false,
        };
        let error = batch
            .seal(&store, &retry, None, facts(2))
            .await
            .unwrap_err();
        assert_eq!(error.kind(), ClientErrorKind::DataLoss);
        assert!(error.message().contains("invalid first-seal summary"));
        assert!(!batch.is_sealed());
        let sealed = batch.seal(&store, &retry, None, facts(1)).await.unwrap();
        assert_eq!(sealed.slots, [SealedSlot::Other]);
        let row_before = store
            .get_metadata(GetMetadataRequest {
                key: MetadataKey::transition_batch("example", 0),
            })
            .await
            .unwrap();
        for (index, hash) in [(0, StateHash::new([2; 32])), (1, StateHash::new([1; 32]))] {
            let error = batch
                .record(&store, &retry, None, index, hash, None)
                .await
                .unwrap_err();
            assert_eq!(error.kind(), ClientErrorKind::DataLoss);
            assert!(error.message().contains("outside the captured slot"));
        }
        let row_after = store
            .get_metadata(GetMetadataRequest {
                key: MetadataKey::transition_batch("example", 0),
            })
            .await
            .unwrap();
        assert_eq!(row_before, row_after);
        assert!(
            BatchCapture::load(&store, &retry, "example", 0, NodeId::ROOT, [])
                .await
                .unwrap()
                .is_sealed()
        );
    }

    #[tokio::test(start_paused = true)]
    async fn staging_checks_checkpoint_generation_before_first_put() {
        let store = SyncAdapter::new(InMemorySnapshotStore::new());
        let retry = immediate_retry();
        let key = MetadataKey::checkpoint("example");
        let owner = store
            .put_metadata(PutMetadataRequest {
                key: key.clone(),
                value: vec![1],
                expected_generation: MetadataExpectation::CreateOnly,
            })
            .await
            .unwrap()
            .generation;
        let mut batch = BatchCapture::load(&store, &retry, "example", 0, NodeId::ROOT, [])
            .await
            .unwrap();
        store
            .put_metadata(PutMetadataRequest {
                key,
                value: vec![2],
                expected_generation: MetadataExpectation::Generation(owner),
            })
            .await
            .unwrap();
        let error = batch
            .stage(&store, &retry, Some(owner), vec![None])
            .await
            .unwrap_err();
        assert!(error.message().starts_with(REASON_CAS_OWNERSHIP_LOST));
        assert!(batch.decisions().is_none());
        let error = store
            .get_metadata(GetMetadataRequest {
                key: MetadataKey::transition_batch("example", 0),
            })
            .await
            .unwrap_err();
        assert_eq!(error.kind(), ClientErrorKind::NotFound);
    }

    #[tokio::test(start_paused = true)]
    async fn sealed_occurrence_can_resolve_but_preserves_first_match() {
        let store = SyncAdapter::new(InMemorySnapshotStore::new());
        let retry = RetryPolicy {
            job_timeout: std::time::Duration::ZERO,
            retry_max: 1,
            backoff_base: std::time::Duration::ZERO,
        };
        let owner = store
            .put_metadata(PutMetadataRequest {
                key: MetadataKey::checkpoint("example"),
                value: vec![1],
                expected_generation: MetadataExpectation::CreateOnly,
            })
            .await
            .unwrap()
            .generation;
        let mut first = BatchCapture::load(
            &store,
            &retry,
            "example",
            0,
            NodeId::ROOT,
            [(0, StateHash::new([1; 32]))],
        )
        .await
        .unwrap();
        let mut second = BatchCapture::load(
            &store,
            &retry,
            "example",
            0,
            NodeId::ROOT,
            [(0, StateHash::new([1; 32]))],
        )
        .await
        .unwrap();
        let hash = StateHash::new([1; 32]);
        assert_eq!(
            first
                .record(&store, &retry, Some(owner), 0, hash, None)
                .await
                .unwrap(),
            [None]
        );
        let summary = first
            .seal(
                &store,
                &retry,
                Some(owner),
                SealFacts {
                    expected: 1,
                    retained: BTreeMap::new(),
                    observed_node: NodeId::ROOT,
                    score_bits: 0,
                    raw_goal: false,
                },
            )
            .await
            .unwrap();
        assert_eq!(summary.slots, [SealedSlot::Unresolved]);
        assert_eq!(
            second
                .record(&store, &retry, Some(owner), 0, hash, Some(NodeId::ROOT))
                .await
                .unwrap(),
            [Some(NodeId::ROOT)]
        );
        assert!(second
            .record(&store, &retry, Some(owner), 0, hash, Some(NodeId::new(2)))
            .await
            .unwrap()
            .is_empty());
        assert!(second.verify(0, StateHash::new([2; 32])).is_err());
        let batch = &second.stored.unwrap().0;
        assert_eq!(batch.summary, Some(summary));
        assert_eq!(
            batch.observations[&0],
            DuplicateObservation {
                state_hash: hash,
                matched: Some(NodeId::ROOT),
                saw_unresolved: true,
            }
        );
    }

    #[tokio::test(start_paused = true)]
    async fn seal_conflict_freezes_a_match_confirmed_by_the_reread() {
        let store = SyncAdapter::new(InMemorySnapshotStore::new());
        let retry = immediate_retry();
        let hash = StateHash::new([1; 32]);
        let load = || BatchCapture::load(&store, &retry, "example", 0, NodeId::ROOT, [(0, hash)]);
        let mut first = load().await.unwrap();
        first
            .record(&store, &retry, None, 0, hash, None)
            .await
            .unwrap();
        let mut concurrent = load().await.unwrap();
        concurrent
            .record(&store, &retry, None, 0, hash, Some(NodeId::ROOT))
            .await
            .unwrap();
        let mut stale = load().await.unwrap();
        let sealed = first
            .seal(
                &store,
                &retry,
                None,
                SealFacts {
                    expected: 1,
                    retained: BTreeMap::new(),
                    observed_node: NodeId::ROOT,
                    score_bits: 0,
                    raw_goal: false,
                },
            )
            .await
            .unwrap();
        assert_eq!(
            sealed.slots,
            [SealedSlot::Resolved {
                node: NodeId::ROOT,
                hash
            }]
        );
        let retried = stale
            .seal(
                &store,
                &retry,
                None,
                SealFacts {
                    expected: 1,
                    retained: BTreeMap::new(),
                    observed_node: NodeId::ROOT,
                    score_bits: 1.0f64.to_bits(),
                    raw_goal: true,
                },
            )
            .await
            .unwrap();
        assert_eq!(retried, sealed);
        assert!(first.observations()[&0].saw_unresolved);
    }

    #[tokio::test(start_paused = true)]
    async fn conflict_reread_checks_every_active_hash_before_putting() {
        let store = SyncAdapter::new(InMemorySnapshotStore::new());
        let retry = immediate_retry();
        let hash = StateHash::new([1; 32]);
        let seq = u64::MAX;
        let parent = NodeId::new(u64::MAX);
        let mut pending = BatchCapture::load(
            &store,
            &retry,
            "example",
            seq,
            parent,
            [(0, hash), (1, hash)],
        )
        .await
        .unwrap();
        let mut competing = batch("example");
        competing.observations.insert(
            1,
            DuplicateObservation {
                state_hash: StateHash::new([2; 32]),
                matched: None,
                saw_unresolved: true,
            },
        );
        let key = MetadataKey::transition_batch("example", seq);
        let bytes = encode(&competing);
        let response = store
            .put_metadata(PutMetadataRequest {
                key: key.clone(),
                value: bytes.clone(),
                expected_generation: MetadataExpectation::CreateOnly,
            })
            .await
            .unwrap();

        let error = pending
            .record(&store, &retry, None, 0, hash, Some(parent))
            .await
            .unwrap_err();
        assert_eq!(error.kind(), ClientErrorKind::DataLoss);
        assert!(error.message().contains("slot 1"));
        let row = store
            .get_metadata(GetMetadataRequest { key })
            .await
            .unwrap();
        assert_eq!(row.value, bytes);
        assert_eq!(row.generation, response.generation);
    }

    fn immediate_retry() -> RetryPolicy {
        RetryPolicy {
            job_timeout: std::time::Duration::ZERO,
            retry_max: 2,
            backoff_base: std::time::Duration::ZERO,
        }
    }

    #[tokio::test(start_paused = true)]
    async fn ownership_check_stays_pending_after_failed_conflict_reread() {
        use orch_clients::snapshot_store::*;
        use std::sync::{
            atomic::{AtomicBool, Ordering},
            Mutex,
        };

        struct TakeoverStore {
            inner: Mutex<InMemorySnapshotStore>,
            takeover_on_read: AtomicBool,
        }

        macro_rules! forward {
            ($method:ident, $receiver:ty, $request:ty, $response:ty) => {
                fn $method(self: $receiver, request: $request) -> ClientResult<$response> {
                    self.inner.lock().unwrap().$method(request)
                }
            };
        }

        impl SnapshotStoreClient for TakeoverStore {
            forward!(
                create_node,
                &mut Self,
                CreateNodeRequest,
                CreateNodeResponse
            );
            forward!(
                update_nodes,
                &mut Self,
                UpdateNodesRequest,
                UpdateNodesResponse
            );
            forward!(get_node, &Self, GetNodeRequest, GetNodeResponse);
            forward!(get_children, &Self, GetChildrenRequest, GetChildrenResponse);
            forward!(get_path, &Self, GetPathRequest, GetPathResponse);
            forward!(query_nodes, &Self, QueryNodesRequest, QueryNodesResponse);
            forward!(
                put_metadata,
                &mut Self,
                PutMetadataRequest,
                PutMetadataResponse
            );
            forward!(
                delete_metadata,
                &mut Self,
                DeleteMetadataRequest,
                DeleteMetadataResponse
            );
            forward!(
                prune_subtree,
                &mut Self,
                PruneSubtreeRequest,
                PruneSubtreeResponse
            );

            fn get_metadata(
                &self,
                request: GetMetadataRequest,
            ) -> ClientResult<GetMetadataResponse> {
                let mut inner = self.inner.lock().unwrap();
                if request.key == MetadataKey::transition_batch("example", u64::MAX)
                    && self.takeover_on_read.swap(false, Ordering::Relaxed)
                {
                    inner.put_metadata(PutMetadataRequest {
                        key: MetadataKey::checkpoint("example"),
                        value: vec![2],
                        expected_generation: MetadataExpectation::Unconditional,
                    })?;
                    return Err(ClientError::new(
                        ClientErrorKind::Unavailable,
                        "scripted failed transition reread",
                    ));
                }
                inner.get_metadata(request)
            }
        }

        let store = SyncAdapter::new(TakeoverStore {
            inner: Mutex::new(InMemorySnapshotStore::new()),
            takeover_on_read: AtomicBool::new(false),
        });
        let retry = immediate_retry();
        let owner = store
            .put_metadata(PutMetadataRequest {
                key: MetadataKey::checkpoint("example"),
                value: vec![1],
                expected_generation: MetadataExpectation::CreateOnly,
            })
            .await
            .unwrap()
            .generation;
        let parent = NodeId::new(u64::MAX);
        let mut pending = BatchCapture::load(
            &store,
            &retry,
            "example",
            u64::MAX,
            parent,
            [(0, StateHash::new([1; 32]))],
        )
        .await
        .unwrap();
        let key = MetadataKey::transition_batch("example", u64::MAX);
        let bytes = encode(&batch("example"));
        let existing = store
            .put_metadata(PutMetadataRequest {
                key: key.clone(),
                value: bytes.clone(),
                expected_generation: MetadataExpectation::CreateOnly,
            })
            .await
            .unwrap();
        store
            .service()
            .lock()
            .await
            .takeover_on_read
            .store(true, Ordering::Relaxed);

        let error = pending
            .record(
                &store,
                &retry,
                Some(owner),
                0,
                StateHash::new([1; 32]),
                Some(parent),
            )
            .await
            .unwrap_err();
        assert_eq!(error.kind(), ClientErrorKind::FailedPrecondition);
        assert!(error.message().starts_with(REASON_CAS_OWNERSHIP_LOST));
        let row = store
            .get_metadata(GetMetadataRequest { key })
            .await
            .unwrap();
        assert_eq!(row.generation, existing.generation);
        assert_eq!(row.value, bytes);
    }
}
