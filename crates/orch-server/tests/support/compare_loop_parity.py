#!/usr/bin/env python3
"""Check chronological plateau parity and repeatability at the pinned base."""

import argparse
from pathlib import Path
import re

FIXTURES = ("flat_score_new_states_base_parity", "recorded_loop_prefix_parity")
THRESHOLD = "loop-stall-detected"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def read_trace(path):
    lines = [
        line for line in path.read_text().splitlines()
        if line.startswith(("PARITY_EVENT ", "PARITY_INTENT ", "PARITY_CKPT ", "PARITY_NODE "))
    ]
    timeline = [line for line in lines if line.startswith(("PARITY_EVENT ", "PARITY_INTENT "))]
    checkpoint = [line for line in lines if line.startswith("PARITY_CKPT ")]
    nodes = [line for line in lines if line.startswith("PARITY_NODE ")]
    require(len(checkpoint) == 1 and nodes, f"{path.name}: missing final state")
    for tag in ("PARITY_INTENT ", " batch-completed "):
        require(sum(tag in line for line in timeline) == 6, f"{path.name}: missing {tag}")
    return timeline, checkpoint, nodes


def event_fields(line):
    if line.startswith("PARITY_EVENT "):
        _, ts, kind, payload = line.split(" ", 3)
        return int(ts), kind, payload
    return None, None, None


def uint(payload, key):
    value = re.search(rf'"{key}": U64\((\d+)\)', payload)
    require(value is not None, f"missing {key} in {payload}")
    return int(value[1])


def compare_qualifying(base, branch):
    threshold_indices = [
        i for i, line in enumerate(branch) if event_fields(line)[1] == THRESHOLD
    ]
    require(len(threshold_indices) == 1, "expected exactly one branch threshold")
    require(all(event_fields(line)[1] != THRESHOLD for line in base), "base produced a threshold")
    index = threshold_indices[0]
    require(branch[:index] == base[:index], "chronological prefix differs before threshold")

    ts, _, payload = event_fields(branch[index])
    seq = uint(payload, "batch_seq")
    require(seq == 3 and ts == 4, f"unexpected threshold at seq {seq} / timestamp {ts}")
    require(uint(payload, "scc_states") == 1 and uint(payload, "consecutive_returns") == 3,
            "unexpected threshold evidence")
    completion = max(
        i for i, line in enumerate(branch[:index])
        if event_fields(line)[1] == "batch-completed"
    )
    completed_ts, _, completed_payload = event_fields(branch[completion])
    require(completed_ts + 1 == ts and uint(completed_payload, "batch_seq") == seq,
            "threshold does not follow its batch completion")
    require(all(event_fields(line)[:2] in (
        (ts, "best-score-improved"), (ts, "stall-detected")
    ) for line in branch[completion + 1:index]), "unexpected event before threshold")

    level_ts, kind, level_payload = event_fields(branch[index + 1])
    require((level_ts, kind) == (ts, "escalation-changed"), "missing adjacent escalation")
    require((uint(level_payload, "previous_level"), uint(level_payload, "level")) == (0, 1),
            "unexpected early escalation")
    remaining = branch[index + 2:]
    first_intent = next(
        (i for i, line in enumerate(remaining) if line.startswith("PARITY_INTENT ")),
        None,
    )
    require(first_intent is not None, "threshold was not followed by a fresh intent")
    require(remaining[:first_intent] == base[index:index + first_intent],
            "unexpected event between the threshold and the affected intent")
    baseline = base[index + first_intent].split()
    affected = remaining[first_intent].split()
    require(len(baseline) == len(affected) == 8, "malformed affected intent")
    require(affected[:3] == baseline[:3] == ["PARITY_INTENT", "4", "1"], "unexpected affected intent")
    require((baseline[3], affected[3], baseline[6], affected[6]) == ("120", "180", "0", "1"),
            "incorrect length or level at first affected intent")
    require(baseline[4:6] == affected[4:6] and baseline[7] == affected[7],
            "unrelated changes to affected intent")
    ordinary_at_threshold = lambda timeline: [
        line for line in timeline
        if event_fields(line)[0] == ts
        and event_fields(line)[1] not in (THRESHOLD, "escalation-changed")
    ]
    require(ordinary_at_threshold(base) == ordinary_at_threshold(branch),
            "ordinary events differ at the threshold timestamp")
    for timeline in (base, branch):
        require(sum(event_fields(line)[1] == "escalation-changed" for line in timeline)
                == int(timeline is branch), "unexpected escalation in qualifying fixture")
        require(not any(event_fields(line)[1] == "loop-signal-unavailable" for line in timeline),
                "loop signal became unavailable in qualifying fixture")


def compare_qualifying_final(base, branch):
    for trace, length, level in ((base, "120", "0"), (branch, "180", "1")):
        timeline, checkpoint, _ = trace
        require(checkpoint == [f"PARITY_CKPT 6 {level} 0"],
                "unexpected final ladder level or feature-map version")
        final_intent = next(
            (line.split() for line in timeline if line.startswith("PARITY_INTENT 5 ")),
            None,
        )
        require(final_intent is not None and len(final_intent) == 8,
                "missing or malformed final intent")
        require((final_intent[3], final_intent[6]) == (length, level),
                "last intent did not retain the expected hint and level")


def negative_controls(base, branch):
    corrupted = branch.copy()
    i = next(i for i, line in enumerate(corrupted) if line.startswith("PARITY_INTENT "))
    fields = corrupted[i].split()
    fields[2] = str(int(fields[2]) + 1)
    corrupted[i] = " ".join(fields)
    removed = [line for line in branch if event_fields(line)[1] != THRESHOLD]
    for label, trace, expected in (
        ("changed earlier parent", corrupted, "prefix differs"),
        ("removed threshold", removed, "expected exactly one branch threshold"),
    ):
        try:
            compare_qualifying(base, trace)
        except ValueError as error:
            require(expected in str(error), f"{label} failed for the wrong reason: {error}")
            print(f"PASS negative control ({label}): {error}")
        else:
            raise ValueError(f"{label} passed incorrectly")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("logs", type=Path)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    for fixture in FIXTURES:
        traces = {}
        for rev in ("base", "branch"):
            first, second = [
                read_trace(args.logs / f"{rev}-{run}-{fixture}.log") for run in (1, 2)
            ]
            require(first == second, f"{rev} {fixture}: repeat differs")
            traces[rev] = first
        base, branch = traces["base"], traces["branch"]
        if fixture == FIXTURES[0]:
            require(base == branch, "flat-score discovery differs")
            require(not any(event_fields(line)[1] in (THRESHOLD, "loop-signal-unavailable")
                            for line in branch[0]), "flat-score discovery emitted a loop event")
        else:
            compare_qualifying(base[0], branch[0])
            compare_qualifying_final(base, branch)
            if args.self_test:
                negative_controls(base[0], branch[0])
        print(f"PASS {fixture} ({len(base[0])} base / {len(branch[0])} branch chronological records)")


if __name__ == "__main__":
    main()
