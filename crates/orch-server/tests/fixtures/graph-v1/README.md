# Synthetic graph and report goldens

corridor.json is a hand-built store schema fixture, not a journal backup.
Its two retained states witness a tree step and duplicate return; a separate
unresolved duplicate qualifies observed closure. Actual simulation-journal
hashes use orch-fakes/grid-state/v1, while generic store hashes preserve their
producing scorer's identity without certifying a hash algorithm.

stay.rows.jsonl contains two equal projected frames. Uncollapsed import has
two visits and a quotient self-loop; collapsed import has one two-frame visit
and no cycle. Their report goldens pin collapse_runs false/true. The corridor
report pins collapse_runs, trace_boundary and termination_reason null for a
store. All hashes, attrs and data here are synthetic.

The report goldens come from the existing analyzer; tests independently pin
cycle/count/witness/coverage semantics and full document bytes. Runner and real
journal CLI tests separately prove shared-loader equality, actual provenance,
byte determinism and nonmutating store inspection.
