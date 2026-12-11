use std::collections::BTreeMap;

use orch_clients::{scorer::*, ClientError, ClientErrorKind, ClientResult};
use orch_core::types::{CellKey, Score, StateHash};
use orch_fakes::scorer::FakeScorer;

#[derive(Clone, Copy)]
pub struct Verdict {
    pub state: u8,
    pub score: f64,
    pub duplicate: bool,
    pub prune: bool,
}

impl Verdict {
    pub fn keep(state: u8, score: f64) -> Self {
        Self {
            state,
            score,
            duplicate: false,
            prune: false,
        }
    }

    pub fn duplicate(state: u8) -> Self {
        Self {
            duplicate: true,
            ..Self::keep(state, 0.0)
        }
    }
}

#[derive(Clone, Copy)]
pub enum MalformedResponse {
    Short,
    Reordered,
}

pub struct ScriptedScorer {
    pub inner: FakeScorer,
    pub script: BTreeMap<&'static str, Verdict>,
    pub malformed: Option<MalformedResponse>,
    pub reject_rebin: bool,
}

macro_rules! forward {
    ($method:ident, $request:ty, $response:ty) => {
        fn $method(&mut self, request: $request) -> ClientResult<$response> {
            self.inner.$method(request)
        }
    };
}

impl StateScorerClient for ScriptedScorer {
    fn load_feature_map(
        &mut self,
        request: LoadFeatureMapRequest,
    ) -> ClientResult<LoadFeatureMapResponse> {
        if request.rebin && self.reject_rebin {
            return Err(ClientError::new(
                ClientErrorKind::InvalidRequest,
                "scripted rebin failure",
            ));
        }
        self.inner.load_feature_map(request)
    }

    forward!(
        load_scoring_program,
        LoadScoringProgramRequest,
        LoadScoringProgramResponse
    );
    forward!(
        checkpoint_archive,
        CheckpointArchiveRequest,
        CheckpointArchiveResponse
    );
    forward!(
        restore_archive,
        RestoreArchiveRequest,
        RestoreArchiveResponse
    );
    forward!(replay_commits, ReplayCommitsRequest, ReplayCommitsResponse);

    fn score_batch(&mut self, request: ScoreBatchRequest) -> ClientResult<ScoreBatchResponse> {
        let root = request.client_batch_id == "root";
        let mut response = self.inner.score_batch(request)?;
        for result in &mut response.results {
            let verdict = self.script[result.node_ref.as_str()];
            result.state_hash = StateHash::new([verdict.state; 32]);
            result.progress_score = Score::new(verdict.score).unwrap();
            result.novelty_detail.cell_key = CellKey::new(0);
            result.duplicate = verdict.duplicate;
            result.prune = verdict.prune;
            result.goal_hit = false;
        }
        if !root {
            match self.malformed {
                Some(MalformedResponse::Short) => {
                    response.results.pop();
                }
                Some(MalformedResponse::Reordered) => response.results.reverse(),
                None => {}
            }
        }
        Ok(response)
    }
}
