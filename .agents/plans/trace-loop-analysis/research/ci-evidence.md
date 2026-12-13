# CI evidence

Read from `.github/workflows/ci.yaml` in each repository at the brief revisions. These are proposed execution gates, not checks run during planning. Existing nightly corpus and manual KVM lanes are outside this host-only exporter/analysis change; no workflow edits are planned. New regression tests go in workspace-discovered test targets and run on both current matrix architectures.

## reference-workload per-PR rust job
Requires sibling control-plane, determinism-hypervisor, snapshot-store and guest-sdk checkouts and stable Rust with rustfmt/clippy. Run from its repository root on x86_64 and aarch64:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p xtask -- deny
cargo build --workspace --locked
cargo test --workspace --locked
cargo run --locked -p refwork-featuremap -- validate feature-maps/demo-game.yaml --scoring scoring/demo-game.yaml
cargo run --locked -p refwork-featuremap -- schema > /tmp/feature-map.schema.json
diff -u schema/feature-map.schema.json /tmp/feature-map.schema.json
cargo test --release --locked -p xtask --test determinism -- --include-ignored
cargo test --release --locked -p xtask --test zero_alloc
```

Exact existing hash-chain extraction step (bash):

```sh
set -euo pipefail
out=$(cargo run --locked --release -p xtask -- hash-chain --frames 10000)
echo "$out"
chain=$(echo "$out" | sed -nE 's/.*chain=([0-9a-f]{64}).*/\1/p')
test -n "$chain" || { echo "could not extract a 64-hex chain"; exit 1; }
echo "$chain" > "/tmp/hash-$(uname -m).txt"
```

The cross-arch job downloads these per-architecture artifacts to `hashes/` then runs:

```sh
set -euo pipefail
ls -l hashes
x=$(cat hashes/hash-x86_64.txt)
a=$(cat hashes/hash-aarch64.txt)
echo "x86_64:  $x"
echo "aarch64: $a"
test "$x" = "$a" || { echo "CROSS-ARCH HASH MISMATCH"; exit 1; }
echo "cross-arch chained hashes identical"
```

## exploration-orchestrator per-PR jobs
Requires sibling control-plane, stable Rust with clippy/rustfmt. Both x86_64 and aarch64 run:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo build --workspace
cargo test -p orch-core core_validation
cargo test --workspace --all-features
cargo test -p orch-server --test seed_gate
TIER2_ENABLE=1 cargo test -p orchestratord --test tier2_chaos -- --nocapture
```

The final line is the separate tier2-chaos-smoke job with a 30-minute workflow bound. It must not be omitted from a claimed CI-equivalent pass. Neither feature-specific test filters nor a single local architecture establish the full matrix result.
