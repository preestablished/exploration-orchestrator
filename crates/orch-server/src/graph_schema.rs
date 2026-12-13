//! Versioned graph interchange, strict JSON boundary and checked analyzer input.
use crate::loop_analysis::{GraphInput, GraphNode, GraphObservation, ScanCoverage};
use orch_checkpoint::ExperimentState;
use orch_core::types::{NodeId, NodeStatus, StateHash};
use serde::{
    de::{self, MapAccess, SeqAccess, Visitor},
    Deserialize, Serialize,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphError(pub String);
impl fmt::Display for GraphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for GraphError {}
pub(crate) fn error(location: &str) -> GraphError {
    GraphError(format!("invalid {location}"))
}

/// Integer-only JSON with recursively sorted objects and rejecting map insertion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Json {
    Null,
    Bool(bool),
    I64(i64),
    U64(u64),
    String(String),
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}
impl<'de> Deserialize<'de> for Json {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Json;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("integer-only JSON without duplicate keys")
            }
            fn visit_unit<E: de::Error>(self) -> Result<Json, E> {
                Ok(Json::Null)
            }
            fn visit_none<E: de::Error>(self) -> Result<Json, E> {
                Ok(Json::Null)
            }
            fn visit_bool<E: de::Error>(self, v: bool) -> Result<Json, E> {
                Ok(Json::Bool(v))
            }
            fn visit_i64<E: de::Error>(self, v: i64) -> Result<Json, E> {
                Ok(Json::I64(v))
            }
            fn visit_u64<E: de::Error>(self, v: u64) -> Result<Json, E> {
                Ok(Json::U64(v))
            }
            fn visit_str<E: de::Error>(self, v: &str) -> Result<Json, E> {
                Ok(Json::String(v.into()))
            }
            fn visit_string<E: de::Error>(self, v: String) -> Result<Json, E> {
                Ok(Json::String(v))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<Json, A::Error> {
                let mut v = Vec::new();
                while let Some(x) = a.next_element()? {
                    v.push(x);
                }
                Ok(Json::Array(v))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<Json, A::Error> {
                let mut m = BTreeMap::new();
                while let Some((k, v)) = a.next_entry::<String, Json>()? {
                    if m.insert(k, v).is_some() {
                        return Err(de::Error::custom("duplicate JSON key"));
                    }
                }
                Ok(Json::Object(m))
            }
        }
        d.deserialize_any(V)
    }
}
impl Json {
    pub fn as_u64(&self) -> Option<u64> {
        match self {
            Self::U64(n) => Some(*n),
            Self::I64(n) => u64::try_from(*n).ok(),
            _ => None,
        }
    }
}
pub fn parse_strict<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T, GraphError> {
    let value: Json = serde_json::from_slice(bytes).map_err(|_| error("JSON object"))?;
    decode_fields(value)
}
fn decode_fields<T: serde::de::DeserializeOwned>(value: Json) -> Result<T, GraphError> {
    serde_json::from_value(serde_json::to_value(value).map_err(|_| error("document fields"))?)
        .map_err(|_| error("document fields"))
}

// Leave room for the graph envelope beneath serde_json's recursion limit.
fn check_attrs(attrs: &BTreeMap<String, Json>) -> Result<(), GraphError> {
    let mut pending: Vec<_> = attrs.values().map(|v| (v, 1usize)).collect();
    while let Some((value, depth)) = pending.pop() {
        if depth > 120 {
            return Err(error("attribute nesting"));
        }
        match value {
            Json::Array(a) => pending.extend(a.iter().map(|v| (v, depth + 1))),
            Json::Object(m) => pending.extend(m.values().map(|v| (v, depth + 1))),
            _ => {}
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Hex32(pub [u8; 32]);
impl Hex32 {
    pub fn parse(s: &str) -> Result<Self, GraphError> {
        if s.len() != 64
            || !s
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(error("hex32"));
        }
        let mut bytes = [0; 32];
        for (i, v) in bytes.iter_mut().enumerate() {
            *v = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).map_err(|_| error("hex32"))?;
        }
        Ok(Self(bytes))
    }
    pub fn hex(&self) -> String {
        self.0.iter().map(|b| format!("{b:02x}")).collect()
    }
}
impl Serialize for Hex32 {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.hex())
    }
}
impl<'de> Deserialize<'de> for Hex32 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Self::parse(&String::deserialize(d)?).map_err(de::Error::custom)
    }
}

macro_rules! string_enum {
    ($name:ident,[$($variant:ident => $wire:literal),* $(,)?]) => {
        #[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
        #[serde(try_from="String")]
        pub enum $name {$(#[serde(rename=$wire)] $variant),*}
        impl TryFrom<String> for $name {
            type Error=GraphError;
            fn try_from(value:String)->Result<Self,Self::Error> {
                match value.as_str() {$($wire=>Ok(Self::$variant),)* _=>Err(error("enum value"))}
            }
        }
    }
}
macro_rules! enum_codec {
    ($name:ident,$original:ident,[$($variant:ident => $wire:literal),* $(,)?]) => {
        string_enum!($name,[$($variant=>$wire),*]);
        impl From<$original> for $name {fn from(v:$original)->Self {match v {$($original::$variant=>Self::$variant),*}}}
        impl From<$name> for $original {fn from(v:$name)->Self {match v {$($name::$variant=>Self::$variant),*}}}
    }
}
enum_codec!(StatusV1,NodeStatus,[Frontier=>"frontier",Expanded=>"expanded",Pruned=>"pruned",Goal=>"goal"]);
enum_codec!(CheckpointV1,ExperimentState,[Pending=>"pending",Running=>"running",Paused=>"paused",Stopped=>"stopped",GoalReached=>"goal_reached",BudgetExhausted=>"budget_exhausted",Failed=>"failed"]);
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoverageV1 {
    pub checkpoint_status: CheckpointV1,
    pub checkpoint_end_exclusive: u64,
    pub end_batch_exclusive: u64,
    pub missing_batches: Vec<u64>,
    pub unsealed_batches: Vec<u64>,
    pub sealed_batch_count: u64,
    pub node_row_count: u64,
    pub unknown_tail: bool,
}
impl From<&ScanCoverage> for CoverageV1 {
    fn from(c: &ScanCoverage) -> Self {
        Self {
            checkpoint_status: c.checkpoint_status.into(),
            checkpoint_end_exclusive: c.checkpoint_end_exclusive,
            end_batch_exclusive: c.end_batch_exclusive,
            missing_batches: c.missing_batches.clone(),
            unsealed_batches: c.unsealed_batches.clone(),
            sealed_batch_count: c.sealed_batch_count,
            node_row_count: c.node_row_count as u64,
            unknown_tail: c.unknown_tail,
        }
    }
}
impl CoverageV1 {
    fn checked(&self) -> Result<ScanCoverage, GraphError> {
        Ok(ScanCoverage {
            checkpoint_status: self.checkpoint_status.into(),
            checkpoint_end_exclusive: self.checkpoint_end_exclusive,
            end_batch_exclusive: self.end_batch_exclusive,
            missing_batches: self.missing_batches.clone(),
            unsealed_batches: self.unsealed_batches.clone(),
            sealed_batch_count: self.sealed_batch_count,
            node_row_count: usize::try_from(self.node_row_count)
                .map_err(|_| error("coverage count"))?,
            unknown_tail: self.unknown_tail,
        })
    }
}

string_enum!(TraceHashBasis,[ProjHash=>"proj_hash",FeatDigest=>"feat_digest",WramDigest=>"wram_digest"]);
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum GraphSourceV1 {
    Store {
        experiment_id: String,
        config_hash: Hex32,
    },
    Trace {
        hash_basis: TraceHashBasis,
        collapse_runs: bool,
        scan_complete: bool,
        frames_read: u64,
        visit_count: u64,
        #[serde(deserialize_with = "required_option")]
        final_node: Option<u64>,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraphNodeV1 {
    pub id: u64,
    #[serde(deserialize_with = "required_option")]
    pub parent: Option<u64>,
    pub depth: u64,
    pub state_hash: Hex32,
    #[serde(deserialize_with = "required_option")]
    pub snapshot_ref: Option<Hex32>,
    #[serde(deserialize_with = "required_option")]
    pub input_log_ref: Option<Hex32>,
    pub status: StatusV1,
    pub expand_count: u64,
    pub attrs: BTreeMap<String, Json>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum LabelV1 {
    Burst { value: Hex32 },
    Choice { value: String },
}
string_enum!(EdgeKind,[Tree=>"tree",Duplicate=>"duplicate"]);
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraphEdgeV1 {
    pub kind: EdgeKind,
    pub from: u64,
    #[serde(deserialize_with = "required_option")]
    pub to: Option<u64>,
    pub state_hash: Hex32,
    #[serde(deserialize_with = "required_option")]
    pub label: Option<LabelV1>,
    #[serde(deserialize_with = "required_option")]
    pub batch_seq: Option<u64>,
    #[serde(deserialize_with = "required_option")]
    pub job_idx: Option<u32>,
    pub saw_unresolved: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SelectionRecordV1 {
    pub seq: u64,
    pub node_id: u64,
    #[serde(deserialize_with = "required_option")]
    pub label: Option<LabelV1>,
    pub attrs: BTreeMap<String, Json>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExplorationGraphV1 {
    pub schema: String,
    pub schema_version: u32,
    pub source: GraphSourceV1,
    pub coverage: CoverageV1,
    pub nodes: Vec<GraphNodeV1>,
    pub edges: Vec<GraphEdgeV1>,
    #[serde(deserialize_with = "required_option")]
    pub selection_log: Option<Vec<SelectionRecordV1>>,
}
struct CheckedGraph<'a> {
    nodes: BTreeMap<u64, &'a GraphNodeV1>,
    // Tree jobs participate in uniqueness but carry no duplicate observation.
    jobs: BTreeMap<(u64, u32), Option<GraphObservation>>,
    coverage: ScanCoverage,
}
impl ExplorationGraphV1 {
    pub fn parse(bytes: &[u8]) -> Result<Self, GraphError> {
        #[derive(Deserialize)]
        struct Envelope {
            schema: String,
            schema_version: u64,
        }
        if bytes.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{') {
            return Err(error("schema envelope"));
        }
        // Inspect the version without applying v1 payload restrictions.
        let envelope: Envelope =
            serde_json::from_slice(bytes).map_err(|_| error("schema envelope"))?;
        if envelope.schema != "exploration-graph" || envelope.schema_version != 1 {
            return Err(error("schema version"));
        }
        let value: Json = serde_json::from_slice(bytes).map_err(|_| error("JSON object"))?;
        let Json::Object(ref m) = value else {
            return Err(error("schema envelope"));
        };
        let object_rows = |value: Option<&Json>, has_label: bool| {
            matches!(value, Some(Json::Array(rows)) if rows.iter().all(|row| match row {
                Json::Object(fields) => !has_label || matches!(fields.get("label"),Some(Json::Null | Json::Object(_))),
                _ => false,
            }))
        };
        if !matches!(m.get("source"), Some(Json::Object(_)))
            || !matches!(m.get("coverage"), Some(Json::Object(_)))
            || !object_rows(m.get("nodes"), false)
            || !object_rows(m.get("edges"), true)
            || !(matches!(m.get("selection_log"), Some(Json::Null))
                || object_rows(m.get("selection_log"), true))
        {
            return Err(error("document object shape"));
        }
        let mut graph: Self = decode_fields(value)?;
        graph.canonicalize();
        graph.validate()?;
        Ok(graph)
    }
    pub fn canonicalize(&mut self) {
        self.nodes.sort_by_key(|n| n.id);
        self.edges.sort_by_key(|e| match e.kind {
            EdgeKind::Tree => (0, e.to.unwrap_or(0), 0, 0),
            EdgeKind::Duplicate => (1, 0, e.batch_seq.unwrap_or(0), e.job_idx.unwrap_or(0)),
        });
        if let Some(s) = &mut self.selection_log {
            s.sort_by_key(|s| s.seq);
        }
    }
    pub fn bytes(&self) -> Result<Vec<u8>, GraphError> {
        self.validate()?;
        let mut c = self.clone();
        c.canonicalize();
        let mut b = serde_json::to_vec(&c).map_err(|_| error("serialization"))?;
        b.push(b'\n');
        Ok(b)
    }
    pub fn validate(&self) -> Result<(), GraphError> {
        self.checked().map(|_| ())
    }
    pub fn to_graph_input(&self) -> Result<GraphInput, GraphError> {
        let checked = self.checked()?;
        Ok(GraphInput {
            nodes: checked
                .nodes
                .values()
                .map(|n| GraphNode {
                    node_id: NodeId(n.id),
                    parent: n.parent.map(NodeId),
                    state_hash: StateHash(n.state_hash.0),
                    status: n.status.into(),
                    expand_count: n.expand_count,
                })
                .collect(),
            observations: checked.jobs.into_values().flatten().collect(),
            coverage: checked.coverage,
        })
    }
    fn checked(&self) -> Result<CheckedGraph<'_>, GraphError> {
        if self.schema != "exploration-graph" || self.schema_version != 1 {
            return Err(error("schema version"));
        }
        let mut nodes = BTreeMap::new();
        for n in &self.nodes {
            check_attrs(&n.attrs)?;
            if nodes.insert(n.id, n).is_some() {
                return Err(error("duplicate node ID"));
            }
        }
        let empty_trace =
            matches!(self.source, GraphSourceV1::Trace { frames_read: 0, .. }) && nodes.is_empty();
        if !empty_trace
            && !nodes
                .get(&0)
                .is_some_and(|n| n.parent.is_none() && n.depth == 0)
        {
            return Err(error("root"));
        }
        for n in nodes.values() {
            if n.id != 0
                && n.parent
                    .and_then(|p| nodes.get(&p))
                    .and_then(|p| p.depth.checked_add(1))
                    != Some(n.depth)
            {
                return Err(error("parent/depth"));
            }
        }
        let c = &self.coverage;
        if c.node_row_count != nodes.len() as u64
            || c.end_batch_exclusive < c.checkpoint_end_exclusive
        {
            return Err(error("coverage count/bounds"));
        }
        let mut seen = BTreeSet::new();
        for list in [&c.missing_batches, &c.unsealed_batches] {
            let mut prev = None;
            for &seq in list {
                if seq >= c.end_batch_exclusive
                    || prev.is_some_and(|p| p >= seq)
                    || !seen.insert(seq)
                {
                    return Err(error("coverage batches"));
                }
                prev = Some(seq);
            }
        }
        if c.sealed_batch_count.checked_add(seen.len() as u64) != Some(c.end_batch_exclusive) {
            return Err(error("coverage accounting"));
        }
        let missing: BTreeSet<_> = c.missing_batches.iter().copied().collect();
        let mut trees = BTreeSet::new();
        let mut jobs = BTreeMap::new();
        for e in &self.edges {
            if !nodes.contains_key(&e.from)
                || e.batch_seq.is_some() != e.job_idx.is_some()
                || e.batch_seq
                    .is_some_and(|b| b >= c.end_batch_exclusive || missing.contains(&b))
            {
                return Err(error("edge endpoint/provenance"));
            }
            if let Some(to) = e.to {
                if nodes.get(&to).map(|n| n.state_hash) != Some(e.state_hash) {
                    return Err(error("edge target hash"));
                }
            }
            let observation = match e.kind {
                EdgeKind::Tree => {
                    let to = e.to.ok_or_else(|| error("tree target"))?;
                    if nodes[&to].parent != Some(e.from) || e.saw_unresolved || !trees.insert(to) {
                        return Err(error("tree edge"));
                    }
                    None
                }
                EdgeKind::Duplicate => {
                    let key = (
                        e.batch_seq.ok_or_else(|| error("duplicate provenance"))?,
                        e.job_idx.ok_or_else(|| error("duplicate provenance"))?,
                    );
                    if e.to.is_none() && !e.saw_unresolved {
                        return Err(error("duplicate observation"));
                    }
                    Some(GraphObservation {
                        batch_seq: key.0,
                        job_idx: key.1,
                        parent: NodeId(e.from),
                        matched: e.to.map(NodeId),
                        state_hash: StateHash(e.state_hash.0),
                        saw_unresolved: e.saw_unresolved,
                    })
                }
            };
            if let (Some(batch), Some(job)) = (e.batch_seq, e.job_idx) {
                if jobs.insert((batch, job), observation).is_some() {
                    return Err(error("duplicate job provenance"));
                }
            }
        }
        if trees.len() != nodes.len().saturating_sub(1) {
            return Err(error("tree completeness"));
        }
        if let Some(records) = &self.selection_log {
            let mut seqs = BTreeSet::new();
            for s in records {
                check_attrs(&s.attrs)?;
                if !nodes.contains_key(&s.node_id) || !seqs.insert(s.seq) {
                    return Err(error("selection record"));
                }
            }
        }
        match &self.source {
            GraphSourceV1::Store { experiment_id, .. } => {
                if experiment_id.is_empty() || !c.unknown_tail {
                    return Err(error("store source"));
                }
            }
            GraphSourceV1::Trace {
                collapse_runs,
                scan_complete,
                frames_read,
                visit_count,
                final_node,
                ..
            } => {
                if !scan_complete
                    || *visit_count != nodes.len() as u64
                    || *final_node != nodes.keys().next_back().copied()
                    || c.checkpoint_status != CheckpointV1::Stopped
                    || c.checkpoint_end_exclusive != 0
                    || c.end_batch_exclusive != 0
                    || c.unknown_tail
                    || self.edges.iter().any(|e| {
                        e.kind != EdgeKind::Tree || e.label.is_some() || e.batch_seq.is_some()
                    })
                    || self.selection_log.is_some()
                {
                    return Err(error("trace source/coverage"));
                }
                let mut cursor = 0u64;
                let mut last = None;
                for (i, n) in nodes.values().enumerate() {
                    let get = |k| {
                        n.attrs
                            .get(k)
                            .and_then(Json::as_u64)
                            .ok_or_else(|| error("frame range"))
                    };
                    let start = get("frame_start")?;
                    let end = get("frame_end")?;
                    let count = get("frame_count")?;
                    if n.id != i as u64
                        || n.depth != i as u64
                        || n.parent != n.id.checked_sub(1)
                        || n.status != StatusV1::Frontier
                        || n.expand_count != 0
                        || n.snapshot_ref.is_some()
                        || n.input_log_ref.is_some()
                        || start != cursor
                        || end.checked_sub(start).and_then(|v| v.checked_add(1)) != Some(count)
                        || !collapse_runs && count != 1
                        || *collapse_runs && last == Some(n.state_hash)
                    {
                        return Err(error("trace visit"));
                    }
                    cursor = end
                        .checked_add(1)
                        .ok_or_else(|| error("frame range overflow"))?;
                    last = Some(n.state_hash);
                }
                if cursor != *frames_read {
                    return Err(error("trace frame count"));
                }
            }
        }
        Ok(CheckedGraph {
            nodes,
            jobs,
            coverage: c.checked()?,
        })
    }
}

fn required_option<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> Result<Option<T>, D::Error> {
    Option::<T>::deserialize(d)
}
