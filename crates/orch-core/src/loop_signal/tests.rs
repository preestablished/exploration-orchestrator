use super::*;

fn hash(n: u32) -> StateHash {
    let mut bytes = [0; 32];
    bytes[..4].copy_from_slice(&n.to_be_bytes());
    StateHash::new(bytes)
}

fn retain(n: u32) -> LoopSlot {
    LoopSlot::Retained {
        hash: hash(n),
        live: true,
    }
}

fn apply(signal: &mut LoopSignal, seq: u64, parent: u32, slots: &[LoopSlot]) -> LoopOutcome {
    signal
        .apply(
            LoopBatch {
                seq,
                parent: hash(parent),
                slots,
            },
            LoopVeto::default(),
            |_| true,
        )
        .unwrap()
}

#[test]
fn loop_signal_member_observations_and_closure() {
    let mut signal = LoopSignal::new(hash(0));
    apply(&mut signal, 0, 0, &[retain(1), retain(3)]);
    apply(&mut signal, 1, 1, &[retain(2)]);
    apply(&mut signal, 2, 2, &[LoopSlot::Resolved(hash(1)); 6]);
    apply(&mut signal, 3, 3, &[retain(4)]);
    apply(&mut signal, 4, 1, &[LoopSlot::Resolved(hash(2)); 6]);
    assert_eq!(
        apply(&mut signal, 5, 2, &[LoopSlot::Resolved(hash(1)); 6])
            .threshold_crossing
            .map(|crossing| crossing.batches),
        Some(3)
    );
    assert_eq!(signal.confirmed.members, [hash(1), hash(2)]);
    assert_eq!(signal.penalty(), 0.25);
    apply(&mut signal, 6, 3, &[LoopSlot::Resolved(hash(1))]);
    assert_eq!(signal.penalty(), 0.25);
    apply(&mut signal, 7, 1, &[LoopSlot::Resolved(hash(3)); 6]);
    assert_eq!(signal.penalty(), 0.0);
    assert!(signal.provisional.members.is_empty()); // 3 has an exit to 4.
    assert_eq!(
        LoopSignal::restore(signal.snapshot()).unwrap().snapshot(),
        signal.snapshot()
    );
}

#[test]
fn loop_signal_expanding_cycle_restarts_streak() {
    let mut signal = LoopSignal::new(hash(0));
    apply(&mut signal, 0, 0, &[retain(1), retain(2)]);
    apply(&mut signal, 1, 2, &[LoopSlot::Resolved(hash(1))]);
    for seq in 2..5 {
        apply(&mut signal, seq, 1, &[LoopSlot::Resolved(hash(1)); 6]);
    }
    assert_eq!(signal.confirmed.members, [hash(1)]);
    apply(&mut signal, 5, 1, &[LoopSlot::Resolved(hash(2)); 6]);
    assert!(signal.confirmed.members.is_empty());
    assert_eq!(signal.provisional.members, [hash(1), hash(2)]);
    assert_eq!(signal.provisional.batches, 1);
    let mut restored = LoopSignal::restore(signal.snapshot()).unwrap();
    apply(
        &mut restored,
        6,
        2,
        &[LoopSlot::Unresolved, LoopSlot::Resolved(hash(1))],
    );
    assert!(restored.provisional.members.is_empty());
}

#[test]
fn loop_signal_slot_and_batch_thresholds() {
    let mut signal = LoopSignal::new(hash(0));
    let restore = |signal: &LoopSignal| {
        let snapshot = signal.snapshot();
        assert_eq!(
            LoopSignal::restore(snapshot.clone()).unwrap().snapshot(),
            snapshot
        );
    };
    for seq in 0..16 {
        assert_eq!(
            apply(&mut signal, seq, 0, &[retain(0)])
                .threshold_crossing
                .map(|crossing| crossing.batches),
            (seq == 15).then_some(16)
        );
        restore(&signal);
    }
    for seq in 16..21 {
        assert_eq!(
            apply(&mut signal, seq, 0, &[retain(0)])
                .threshold_crossing
                .map(|crossing| crossing.batches),
            None
        );
        restore(&signal);
    }
    assert_eq!(signal.penalty(), 1.0);
    apply(&mut signal, 21, 0, &[]);
    for seq in 22..25 {
        assert_eq!(
            apply(&mut signal, seq, 0, &[retain(0); 16])
                .threshold_crossing
                .map(|crossing| crossing.batches),
            (seq == 24).then_some(3)
        );
        restore(&signal);
    }
}

#[test]
fn loop_signal_releases_exhausted_provisional() {
    let mut signal = LoopSignal::new(hash(0));
    apply(&mut signal, 0, 0, &[retain(1), retain(2)]);
    for seq in 1..=3 {
        signal
            .apply(
                LoopBatch {
                    seq,
                    parent: hash(1),
                    slots: &[retain(1)],
                },
                LoopVeto::default(),
                |_| seq < 3,
            )
            .unwrap();
    }
    assert!(signal.provisional.members.is_empty());
    for seq in 4..=6 {
        apply(&mut signal, seq, 2, &[retain(2); 6]);
    }
    assert_eq!(signal.confirmed.members, [hash(2)]);
}

#[test]
fn loop_signal_three_hop_and_input_order() {
    let mut signal = LoopSignal::new(hash(0));
    let mut reversed = LoopSignal::new(hash(0));
    apply(&mut signal, 0, 0, &[retain(1), retain(3)]);
    apply(&mut reversed, 0, 0, &[retain(3), retain(1)]);
    assert_eq!(signal.snapshot(), reversed.snapshot());
    apply(&mut signal, 1, 1, &[retain(2)]);
    apply(&mut signal, 2, 2, &[retain(4)]);
    apply(&mut signal, 3, 4, &[LoopSlot::Resolved(hash(1))]);
    for seq in 4..=5 {
        apply(&mut signal, seq, 1, &[LoopSlot::Resolved(hash(2)); 8]);
    }
    assert_eq!(signal.confirmed.members, [hash(1), hash(2), hash(4)]);
}

#[test]
fn loop_signal_sparse_coverage_and_unavailable_reasons() {
    let mut signal = LoopSignal::new(hash(0));
    for seq in (1..=SPARSE_CAP as u64).rev() {
        assert!(apply(&mut signal, seq, 0, &[]).applied);
    }
    assert!(!apply(&mut signal, 1, 0, &[]).applied);
    let mut restored = LoopSignal::restore(signal.snapshot()).unwrap();
    apply(&mut restored, 0, 0, &[]);
    assert_eq!(restored.prefix(), SPARSE_CAP as u64 + 1);
    assert_eq!(
        apply(&mut signal, SPARSE_CAP as u64 + 1, 0, &[]).unavailable,
        Some(Unavailable::SparseCap)
    );
    for reason in [
        Unavailable::VertexCap,
        Unavailable::ArcCap,
        Unavailable::SparseCap,
        Unavailable::ResumeGap,
        Unavailable::FutureEndpoint,
        Unavailable::TerminalPartial,
        Unavailable::CheckpointBytes,
    ] {
        let mut signal = LoopSignal::new(hash(0));
        signal.epoch_spent = true;
        assert_eq!(signal.latch(reason), Some(reason));
        assert_eq!(
            apply(&mut signal, 0, 0, &[retain(0)]),
            LoopOutcome::default()
        );
        let mut restored = LoopSignal::restore(signal.snapshot()).unwrap();
        assert!(restored.epoch_spent);
        assert_eq!(
            apply(&mut restored, 0, 0, &[retain(0)]),
            LoopOutcome::default()
        );
        assert_eq!(restored.unavailable(), Some(reason));
    }
}

#[test]
fn loop_signal_graph_caps() {
    let mut signal = LoopSignal::new(hash(0));
    for n in 1..VERTEX_CAP as u32 {
        apply(&mut signal, u64::from(n - 1), n - 1, &[retain(n)]);
    }
    assert_eq!(signal.graph.len(), VERTEX_CAP);
    let mut restored = LoopSignal::restore(signal.snapshot()).unwrap();
    assert_eq!(
        apply(
            &mut restored,
            VERTEX_CAP as u64,
            0,
            &[retain(VERTEX_CAP as u32)]
        )
        .unavailable,
        Some(Unavailable::VertexCap)
    );
    for n in 0..VERTEX_CAP as u32 {
        let degree = if n + 1 == VERTEX_CAP as u32 { 4 } else { 3 };
        let targets: Vec<_> = (0..degree)
            .map(|i| LoopSlot::Resolved(hash((n + VERTEX_CAP as u32 - i) % VERTEX_CAP as u32)))
            .chain([LoopSlot::Other])
            .collect();
        apply(
            &mut signal,
            VERTEX_CAP as u64 - 1 + u64::from(n),
            n,
            &targets,
        );
    }
    assert_eq!(signal.arcs, ARC_CAP);
    let mut restored = LoopSignal::restore(signal.snapshot()).unwrap();
    assert_eq!(
        apply(
            &mut restored,
            (2 * VERTEX_CAP) as u64,
            0,
            &[LoopSlot::Resolved(hash(2))]
        )
        .unavailable,
        Some(Unavailable::ArcCap)
    );
}

#[test]
fn loop_signal_probe_caps() {
    use std::cell::Cell;
    let read = Cell::new(0);
    assert!(terminal_cycle(hash(0), |_| {
        (1..100_000).map(hash).inspect(|_| read.set(read.get() + 1))
    })
    .is_none());
    assert_eq!(read.get(), PROBE_VERTEX_CAP);
    let ring = |n: usize| {
        terminal_cycle(hash(0), |h| {
            [hash(
                (u32::from_be_bytes(h.0[..4].try_into().unwrap()) + 1) % n as u32,
            )]
            .into_iter()
        })
    };
    assert_eq!(ring(PROBE_VERTEX_CAP).unwrap().len(), PROBE_VERTEX_CAP);
    assert!(ring(PROBE_VERTEX_CAP + 1).is_none());
    let bipartite = |extra: bool| {
        terminal_cycle(hash(0), |h| {
            let from = u32::from_be_bytes(h.0[..4].try_into().unwrap());
            let range = if from < 64 { 64..128 } else { 0..64 };
            range.chain((extra && from == 0).then_some(0)).map(hash)
        })
    };
    assert_eq!(bipartite(false).unwrap().len(), 128);
    assert!(bipartite(true).is_none());
}

#[test]
fn loop_signal_resume_coverage_distinguishes_reordering_and_missing_wal() {
    let mut signal = LoopSignal::new(hash(0));
    apply(&mut signal, 0, 0, &[retain(0); 6]);
    apply(&mut signal, 2, 0, &[retain(0); 6]);
    let mut restored = LoopSignal::restore(signal.snapshot()).unwrap();
    assert!(!restored.covers_resume(3, 3, []));
    assert!(!restored.covers_resume(1, 4, [3]));
    assert!(!restored.covers_resume(1, 1, []));
    assert!(restored.covers_resume(1, 4, [1, 2, 3]));
    assert_eq!(
        apply(&mut restored, 1, 0, &[retain(0); 6])
            .threshold_crossing
            .map(|crossing| crossing.batches),
        Some(3)
    );
    assert!(restored.covers_resume(3, 3, []));
    assert!(restored.covers_resume(2, 3, [2]));
}

#[test]
fn loop_signal_member_veto_and_future_endpoint_keep_ordinary_coverage_rules() {
    let mut signal = LoopSignal::new(hash(0));
    for seq in 0..3 {
        apply(&mut signal, seq, 0, &[retain(0); 6]);
    }
    signal.epoch_spent = true;
    let veto = |signal: &mut LoopSignal, seq, veto| {
        signal
            .apply(
                LoopBatch {
                    seq,
                    parent: hash(0),
                    slots: &[retain(0); 6],
                },
                veto,
                |_| true,
            )
            .unwrap()
    };
    assert!(
        !veto(
            &mut signal,
            0,
            LoopVeto {
                score_improved: true,
                ..LoopVeto::default()
            }
        )
        .applied
    );
    assert!(signal.epoch_spent);
    assert_eq!(signal.penalty(), 0.25);
    assert!(
        veto(
            &mut signal,
            3,
            LoopVeto {
                goal: true,
                ..LoopVeto::default()
            }
        )
        .applied
    );
    assert_eq!(signal.penalty(), 0.0);
    assert!(signal.epoch_spent);
    assert!(
        veto(
            &mut signal,
            4,
            LoopVeto {
                score_improved: true,
                ..LoopVeto::default()
            }
        )
        .applied
    );
    assert!(!signal.epoch_spent);
    assert_eq!(
        apply(&mut signal, 5, 0, &[LoopSlot::Resolved(hash(2))]).unavailable,
        Some(Unavailable::FutureEndpoint)
    );
    assert_eq!(
        apply(&mut signal, 6, 0, &[retain(0)]),
        LoopOutcome::default()
    );
}

#[test]
fn loop_signal_invalid_sequence_cannot_reset_epoch() {
    let mut signal = LoopSignal::new(hash(0));
    signal.epoch_spent = true;
    let before = signal.snapshot();
    assert!(signal
        .apply(
            LoopBatch {
                seq: u64::MAX,
                parent: hash(0),
                slots: &[]
            },
            LoopVeto {
                score_improved: true,
                ..LoopVeto::default()
            },
            |_| true,
        )
        .is_err());
    assert_eq!(signal.snapshot(), before);
}

#[test]
fn loop_signal_outside_batch_checks_selectable_provisional_members_once() {
    let mut signal = LoopSignal::new(hash(0));
    apply(&mut signal, 0, 0, &[retain(1), retain(2)]);
    apply(&mut signal, 1, 1, &[retain(1); 6]);
    let checks = std::cell::Cell::new(0);
    signal
        .apply(
            LoopBatch {
                seq: 2,
                parent: hash(2),
                slots: &[retain(2); 6],
            },
            LoopVeto::default(),
            |members| {
                assert_eq!(members, [hash(1)]);
                checks.set(checks.get() + 1);
                true
            },
        )
        .unwrap();
    assert_eq!(checks.get(), 1);
    assert_eq!(signal.provisional.members, [hash(1)]);
    assert_eq!(signal.provisional.batches, 1);
}
