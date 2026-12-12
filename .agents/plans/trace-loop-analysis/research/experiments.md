# Disposable planning experiments

No production implementation or repository test suite was run. Two isolated temporary Cargo projects were created outside all source repositories and removed after completion.

1. Cargo example/dev-dependency probe: a main package had only a dev-dependency on a tiny local helper; `cargo run --offline --quiet --example check` exited 0 and printed `example uses dev-dependency`. This falsifies the claim that examples cannot use dev-dependencies; no new runtime xtask dependency is needed.
2. Standalone scorer oracle feasibility: external root with its own [workspace], path dependencies on pinned scorer-features/scorer-novelty and separate temporary target; `cargo check --offline --quiet` exited 0 with no diagnostics. The source referenced scorer_features::parse_feature_map, ::compile and scorer_novelty::canonical_hash. Dependency workspace inheritance resolved successfully. See oracle-probe.json. This does not compare any canonical vectors or execute a workload.

Both probes used existing local tools/cache, no login/configuration changes, no network generation route changes and no source edits. Full implementation gates remain proposed.
