# Loop detection

Status: Ready

Planning only. Implementation has not occurred. Target branch `feat/loop-detection` at `6f5475345bbd845a1e1f2859fb6dbb2a3730bde5`.

## Application context

```json
{
  "application_context": {
    "has_active_users": false,
    "backward_compatibility_required": false,
    "feature_flags": "not-applicable",
    "confirmation_digest": "ae93eb8571d867fecd875da626dd2cbce0126a5424a0a28829dc855602796d1d",
    "confirmed_at": "2026-12-10T00:00:00-05:00"
  }
}
```

Matt supplied the calendar date. The timestamp uses midnight Eastern to represent that date. Ship directly on fresh runs, with no feature flag or legacy-format migration.

## Outcomes

This change adds durable exploration telemetry and an offline analysis library. The orchestrator records each matched duplicate occurrence with the source node, matched node and canonical state hash in storage and events. The analyzer combines stored parent-child rows and duplicate transitions, identifies cycles, observed attractor candidates and terminal strongly connected components, and reports member states. Forward tree edges and duplicate returns together explain cycles. The existing fake runner and storage exercise the whole path. The documentation amendment dates the commit and event contract changes.

The single-parent tree, scorer hash definition, selection and plateau decisions retain their existing behavior. Defer plateau integration, UI, M6 infrastructure and private trace analysis. Use the existing fake clients and clean-room materials.

## Evidence

`orch-core::commit` already returns `ChildCommit::duplicate_route`. The server's live commit and replay paths each apply duplicate bookkeeping and emit `node-pruned`. A duplicate flag can lack a route. The emitter is lossy, and checkpointing can remove replay intents. The stored node rows already carry parent edges and canonical hashes in their attrs. See the [evidence brief](research/brief.md) and [source checks](research/verified-addenda.md).

## Design and panel

Use an orchestrator-owned, per-batch transition ledger over existing store metadata. Stable occurrence keys preserve repeated edges and make replay idempotent. Project the records to a dedicated event, then combine the durable duplicate observations with stored parent links and state hashes for offline SCC analysis. This design limits writes to the relevant batch, reuses node rows, and avoids putting graph history in every checkpoint. The [decision record](research/decision.md) compares proposals and records adopted ideas.

Opus, Sol and Grok completed the [proposal round](research/proposals/pass-1/transport.json), [refinement](research/refinement/pass-1/transport.json), and [focused follow-up](research/refinement/pass-2/transport.json). The original workflow’s final reviewed packet SHA-256 is `01ca21c7e1ec651217c26ddbce2cb2416f2bffa7897766fad99aebefdae344e7`. The final text incorporates the [recorded dispositions](research/refinement/dispositions.md), including retaining ordinary checkpoint behavior, appending new replay observations after a seal, and resolving an earlier unmatched verdict only after an actual matched replay. Two additional independent reviews by [Fable](research/plan-reviews/fable.md) and [Astra](research/plan-reviews/astra.md) were verified against source. See the [30 dispositions](research/plan-reviews/dispositions.md). Opus, Sol and Grok completed the additional [focused panel](research/plan-reviews/focused/transport.json) on snapshot `8abd275f15946f2b9c7ee32c260ab1f94e9ba3d8f945ff68029503822ebd1cce`. Grok completed on [retry](research/plan-reviews/focused/grok-retry.json) after the first attempt timed out. The text includes the verified follow-up corrections recorded in the dispositions. No open planning blocker remains. Incomplete batch coverage and unmatched duplicate observations qualify report closure. Canonical hashes ignore volatile fields, and the graph omits unexplored inputs. A terminal SCC is evidence about recorded states and transitions.

The local typed store boundary already carries opaque metadata and the event envelope already supports string event names and payload bytes. There are no planned changes to `determinism-proto`, external file requests, or shared contract pins. If implementation finds an actual shared schema dependency, stop the affected work and ask the control-plane contract owner for an accepted request and usable pin through the documented cross-repository workflow.

Planning verification covered the document links, application-context digest, workspace package metadata, and a plan-only Git change inventory. The implementation and runtime gates in the handoff remain to be run.

## Work packages

1. [Capture transitions](01-transition-capture.md) defines recording and retention.
2. [Analyze the stored state-hash graph](02-offline-analysis.md) defines report semantics and validation.
3. [Amend the documentation](03-documentation.md) defines the dated contract update.
4. [Execution handoff](04-execution-handoff.md) gives the integration gates and follow-up.
