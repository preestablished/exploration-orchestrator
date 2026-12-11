use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::plateau::{EscalationLadder, StallObservation};
use crate::types::StateHash;

pub const VERTEX_CAP: usize = 32_768;
pub const ARC_CAP: usize = 131_072;
pub const SPARSE_CAP: usize = 256;
pub const PROBE_VERTEX_CAP: usize = 1_024;
pub const PROBE_ARC_CAP: usize = 8_192;
pub const MIN_BATCHES: u8 = 3;
pub const MIN_SLOTS: u8 = 16;
const INITIAL_PENALTY_COUNT: u8 = 3;
pub const MAX_PENALTY_COUNT: u8 = 6;
pub const PENALTY_STEP: f64 = 0.25;
pub const MAX_PENALTY: f64 = PENALTY_STEP * (MAX_PENALTY_COUNT - 2) as f64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Unavailable {
    VertexCap,
    ArcCap,
    SparseCap,
    ResumeGap,
    FutureEndpoint,
    TerminalPartial,
    CheckpointBytes,
}

impl Unavailable {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::VertexCap => "vertex_cap",
            Self::ArcCap => "arc_cap",
            Self::SparseCap => "sparse_cap",
            Self::ResumeGap => "resume_gap",
            Self::FutureEndpoint => "future_endpoint",
            Self::TerminalPartial => "terminal_partial",
            Self::CheckpointBytes => "checkpoint_bytes",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum LoopSlot {
    Retained { hash: StateHash, live: bool },
    Resolved(StateHash),
    Unresolved,
    Other,
}

pub struct LoopBatch<'a> {
    pub seq: u64,
    pub parent: StateHash,
    pub slots: &'a [LoopSlot],
}

#[derive(Default)]
pub struct LoopVeto {
    pub score_improved: bool,
    pub invalid_score: bool,
    pub goal: bool,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct LoopOutcome {
    pub applied: bool,
    pub threshold_crossing: Option<LoopThreshold>,
    pub unavailable: Option<Unavailable>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoopThreshold {
    pub batches: u8,
    pub states: usize,
    selectable: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct LoopError(pub &'static str);

impl fmt::Display for LoopError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for LoopError {}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfirmedComponent<Members = Vec<StateHash>> {
    pub members: Members,
    pub penalty_count: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReturnStreak<Members = Vec<StateHash>> {
    pub members: Members,
    pub batches: u8,
    pub slots: u8,
}

impl<Members> ReturnStreak<Members> {
    fn meets_threshold(&self) -> bool {
        self.batches >= MIN_BATCHES && self.slots == MIN_SLOTS
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoopSnapshot {
    pub vertices: Vec<StateHash>,
    pub arcs: Vec<(u32, u32)>,
    pub prefix: u64,
    pub sparse: Vec<u64>,
    pub unavailable: Option<Unavailable>,
    pub confirmed: ConfirmedComponent<Vec<u32>>,
    pub provisional: ReturnStreak<Vec<u32>>,
    pub epoch_spent: bool,
}

type Graph = BTreeMap<StateHash, BTreeSet<StateHash>>;

#[derive(Default)]
pub struct LoopSignal {
    graph: Graph,
    arcs: usize,
    prefix: u64,
    sparse: BTreeSet<u64>,
    unavailable: Option<Unavailable>,
    confirmed: ConfirmedComponent,
    provisional: ReturnStreak,
    epoch_spent: bool,
}

impl LoopSignal {
    pub fn new(root: StateHash) -> Self {
        Self {
            graph: BTreeMap::from([(root, BTreeSet::new())]),
            ..Self::default()
        }
    }

    pub fn confirmed(&self) -> &ConfirmedComponent {
        &self.confirmed
    }

    pub fn penalty(&self) -> f64 {
        PENALTY_STEP * f64::from(self.confirmed.penalty_count.saturating_sub(2))
    }

    pub fn epoch_spent(&self) -> bool {
        self.epoch_spent
    }

    pub fn apply_ladder_observation(
        &mut self,
        ladder: &mut EscalationLadder,
        observation: StallObservation,
        threshold: Option<LoopThreshold>,
    ) {
        let eligible = !self.epoch_spent && threshold.is_some_and(|crossing| crossing.selectable);
        let (_, spent) = ladder.apply_observation_with_loop(observation, eligible);
        self.epoch_spent |= spent;
    }

    pub fn prefix(&self) -> u64 {
        self.prefix
    }

    /// Checks coverage at the durable boundary and through sorted surviving WAL sequences.
    pub fn covers_resume(&self, bound: u64, next: u64, wal: impl IntoIterator<Item = u64>) -> bool {
        if self.unavailable.is_some() || self.prefix < bound {
            return false;
        }
        let mut sparse = self.sparse.iter().copied().peekable();
        let mut expected = self.prefix;
        for seq in wal {
            while sparse.peek() == Some(&expected) {
                sparse.next();
                expected += 1;
            }
            if seq > expected {
                return false;
            }
            if seq == expected {
                expected += 1;
            }
        }
        while sparse.peek() == Some(&expected) {
            sparse.next();
            expected += 1;
        }
        expected == next && sparse.peek().is_none()
    }

    pub fn admitted_hashes(&self) -> impl Iterator<Item = StateHash> + '_ {
        self.graph.keys().copied()
    }

    pub fn unavailable(&self) -> Option<Unavailable> {
        self.unavailable
    }

    pub fn latch(&mut self, reason: Unavailable) -> Option<Unavailable> {
        if self.unavailable.is_some() {
            return None;
        }
        self.unavailable = Some(reason);
        self.graph = Graph::new();
        self.arcs = 0;
        self.sparse = BTreeSet::new();
        self.clear_components();
        Some(reason)
    }

    fn clear_components(&mut self) {
        self.confirmed = ConfirmedComponent::default();
        self.provisional = ReturnStreak::default();
    }

    pub fn apply(
        &mut self,
        batch: LoopBatch<'_>,
        veto: LoopVeto,
        has_selectable_member: impl Fn(&[StateHash]) -> bool,
    ) -> Result<LoopOutcome, LoopError> {
        if batch.seq < self.prefix || self.sparse.contains(&batch.seq) {
            return Ok(LoopOutcome::default());
        }
        if batch.seq == u64::MAX {
            return Err(LoopError("invalid loop sequence"));
        }
        if veto.score_improved {
            self.epoch_spent = false;
        }
        if self.unavailable.is_some() {
            return Ok(LoopOutcome::default());
        }
        let mut outcome = LoopOutcome {
            applied: true,
            ..LoopOutcome::default()
        };
        if let Err(reason) = self.admit(&batch) {
            outcome.applied = false;
            outcome.unavailable = self.latch(reason);
            return Ok(outcome);
        }
        if veto.score_improved || veto.invalid_score || veto.goal {
            self.clear_components();
            return Ok(outcome);
        }

        let eligible = self.eligible(&batch);
        if self.confirmed.members.binary_search(&batch.parent).is_ok() {
            if eligible.as_ref() == Some(&self.confirmed.members) {
                self.confirmed.penalty_count =
                    (self.confirmed.penalty_count + 1).min(MAX_PENALTY_COUNT);
                self.release_unselectable(&has_selectable_member);
                return Ok(outcome);
            }
            self.confirmed = ConfirmedComponent::default();
        }
        let provisional_member = self
            .provisional
            .members
            .binary_search(&batch.parent)
            .is_ok();
        if !provisional_member
            && !self.provisional.members.is_empty()
            && has_selectable_member(&self.provisional.members)
        {
            return Ok(outcome);
        }
        if !provisional_member || eligible.as_ref() != Some(&self.provisional.members) {
            self.provisional = ReturnStreak::default();
        }
        if let Some(members) = eligible {
            if self.provisional.members.is_empty() {
                self.provisional.members = members;
            }
            self.provisional.batches = (self.provisional.batches + 1).min(MIN_SLOTS);
            let slots = batch.slots.len().min(usize::from(MIN_SLOTS)) as u8;
            self.provisional.slots = (self.provisional.slots + slots).min(MIN_SLOTS);
            if self.provisional.meets_threshold() {
                let streak = std::mem::take(&mut self.provisional);
                outcome.threshold_crossing = Some(LoopThreshold {
                    batches: streak.batches,
                    states: streak.members.len(),
                    selectable: has_selectable_member(&streak.members),
                });
                self.confirmed = ConfirmedComponent {
                    members: streak.members,
                    penalty_count: INITIAL_PENALTY_COUNT,
                };
            }
        }
        self.release_unselectable(has_selectable_member);
        Ok(outcome)
    }

    fn release_unselectable(&mut self, has_selectable_member: impl Fn(&[StateHash]) -> bool) {
        if !self.provisional.members.is_empty() && !has_selectable_member(&self.provisional.members)
        {
            self.provisional = ReturnStreak::default();
        }
    }

    fn admit(&mut self, batch: &LoopBatch<'_>) -> Result<(), Unavailable> {
        if !self.graph.contains_key(&batch.parent) {
            return Err(Unavailable::FutureEndpoint);
        }
        let mut retained = BTreeSet::new();
        let mut targets = BTreeSet::new();
        for slot in batch.slots {
            match *slot {
                LoopSlot::Retained { hash, .. } => {
                    retained.insert(hash);
                    targets.insert(hash);
                }
                LoopSlot::Resolved(hash) => {
                    targets.insert(hash);
                }
                LoopSlot::Other | LoopSlot::Unresolved => {}
            }
        }
        if targets
            .iter()
            .any(|hash| !self.graph.contains_key(hash) && !retained.contains(hash))
        {
            return Err(Unavailable::FutureEndpoint);
        }
        let new_vertices = retained
            .iter()
            .filter(|hash| !self.graph.contains_key(hash))
            .count();
        if self.graph.len() + new_vertices > VERTEX_CAP {
            return Err(Unavailable::VertexCap);
        }
        let outgoing = &self.graph[&batch.parent];
        let new_arcs = targets.difference(outgoing).count();
        if self.arcs + new_arcs > ARC_CAP {
            return Err(Unavailable::ArcCap);
        }
        if batch.seq > self.prefix && self.sparse.len() == SPARSE_CAP {
            return Err(Unavailable::SparseCap);
        }
        for hash in retained {
            self.graph.entry(hash).or_default();
        }
        self.graph
            .get_mut(&batch.parent)
            .expect("admitted parent")
            .extend(targets);
        self.arcs += new_arcs;
        if batch.seq == self.prefix {
            self.prefix += 1;
            while self.sparse.remove(&self.prefix) {
                self.prefix += 1;
            }
        } else {
            self.sparse.insert(batch.seq);
        }
        Ok(())
    }

    fn eligible(&self, batch: &LoopBatch<'_>) -> Option<Vec<StateHash>> {
        if batch.slots.is_empty()
            || batch.slots.iter().any(|slot| {
                !matches!(
                    slot,
                    LoopSlot::Resolved(_) | LoopSlot::Retained { live: true, .. }
                )
            })
        {
            return None;
        }
        // A newly admitted retained hash has no outgoing edges. Consequently any
        // batch discovering one necessarily fails the terminal-cycle probe.
        terminal_cycle(batch.parent, |hash| self.graph[hash].iter().copied())
    }

    pub fn snapshot(&self) -> LoopSnapshot {
        let vertices: Vec<_> = self.graph.keys().copied().collect();
        let index = |hash: &StateHash| vertices.binary_search(hash).expect("admitted hash") as u32;
        let indices = |members: &[StateHash]| members.iter().map(index).collect();
        let confirmed = indices(&self.confirmed.members);
        let provisional = indices(&self.provisional.members);
        LoopSnapshot {
            arcs: self
                .graph
                .iter()
                .flat_map(|(from, targets)| targets.iter().map(move |to| (index(from), index(to))))
                .collect(),
            vertices,
            prefix: self.prefix,
            sparse: self.sparse.iter().copied().collect(),
            unavailable: self.unavailable,
            confirmed: ConfirmedComponent {
                members: confirmed,
                penalty_count: self.confirmed.penalty_count,
            },
            provisional: ReturnStreak {
                members: provisional,
                batches: self.provisional.batches,
                slots: self.provisional.slots,
            },
            epoch_spent: self.epoch_spent,
        }
    }

    pub fn restore(snapshot: LoopSnapshot) -> Result<Self, LoopError> {
        let LoopSnapshot {
            vertices,
            arcs,
            prefix,
            sparse,
            unavailable,
            confirmed,
            provisional,
            epoch_spent,
        } = snapshot;
        if vertices.len() > VERTEX_CAP
            || arcs.len() > ARC_CAP
            || sparse.len() > SPARSE_CAP
            || !strictly_sorted(&vertices)
            || !strictly_sorted(&arcs)
            || !strictly_sorted(&sparse)
            || sparse.iter().any(|&seq| seq <= prefix || seq == u64::MAX)
            || unavailable.is_some() && (!vertices.is_empty() || !sparse.is_empty())
            || unavailable.is_none() && vertices.is_empty()
        {
            return Err(LoopError("invalid loop graph or coverage"));
        }
        let hash = |index: u32| {
            vertices
                .get(index as usize)
                .copied()
                .ok_or(LoopError("invalid loop vertex index"))
        };
        let mut graph: Graph = vertices
            .iter()
            .map(|&hash| (hash, BTreeSet::new()))
            .collect();
        for &(from, to) in &arcs {
            graph
                .get_mut(&hash(from)?)
                .expect("indexed vertex")
                .insert(hash(to)?);
        }
        let restore_members = |indices: Vec<u32>| {
            let members = indices
                .into_iter()
                .map(hash)
                .collect::<Result<Vec<_>, _>>()?;
            if let Some(&first) = members.first() {
                if terminal_cycle(first, |h| graph[h].iter().copied()).as_ref() != Some(&members) {
                    return Err(LoopError("invalid loop component"));
                }
            }
            Ok(members)
        };
        let confirmed = ConfirmedComponent {
            members: restore_members(confirmed.members)?,
            penalty_count: confirmed.penalty_count,
        };
        let provisional = ReturnStreak {
            members: restore_members(provisional.members)?,
            batches: provisional.batches,
            slots: provisional.slots,
        };
        let valid_confirmed = if confirmed.members.is_empty() {
            confirmed.penalty_count == 0
        } else {
            (INITIAL_PENALTY_COUNT..=MAX_PENALTY_COUNT).contains(&confirmed.penalty_count)
        };
        let valid_provisional = if provisional.members.is_empty() {
            provisional.batches == 0 && provisional.slots == 0
        } else {
            provisional.batches > 0
                && provisional.batches <= provisional.slots
                && provisional.slots <= MIN_SLOTS
                && !provisional.meets_threshold()
                && provisional.members != confirmed.members
        };
        if !valid_confirmed || !valid_provisional {
            return Err(LoopError("invalid loop component counters"));
        }
        Ok(Self {
            graph,
            arcs: arcs.len(),
            prefix,
            sparse: sparse.into_iter().collect(),
            unavailable,
            confirmed,
            provisional,
            epoch_spent,
        })
    }
}

fn strictly_sorted<T: Ord>(items: &[T]) -> bool {
    items.windows(2).all(|pair| pair[0] < pair[1])
}

fn terminal_cycle<I: Iterator<Item = StateHash>>(
    parent: StateHash,
    outgoing: impl Fn(&StateHash) -> I,
) -> Option<Vec<StateHash>> {
    let mut reached = BTreeSet::from([parent]);
    let mut pending = vec![parent];
    let mut reverse = BTreeMap::<_, Vec<_>>::new();
    let mut arcs = 0;
    while let Some(from) = pending.pop() {
        for to in outgoing(&from) {
            if arcs == PROBE_ARC_CAP {
                return None;
            }
            arcs += 1;
            if !reached.contains(&to) {
                if reached.len() == PROBE_VERTEX_CAP {
                    return None;
                }
                reached.insert(to);
                pending.push(to);
            }
            reverse.entry(to).or_default().push(from);
        }
    }
    if reached.len() == 1 && arcs == 0 {
        return None;
    }
    let mut back = BTreeSet::from([parent]);
    pending.push(parent);
    while let Some(to) = pending.pop() {
        for &from in reverse.get(&to).into_iter().flatten() {
            if back.insert(from) {
                pending.push(from);
            }
        }
    }
    (back.len() == reached.len()).then(|| reached.into_iter().collect())
}

#[cfg(test)]
mod tests;
