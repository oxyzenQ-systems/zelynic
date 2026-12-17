#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zyntralium is a Linux eBPF tool; no other OS is supported.

"""verifier-theorem-gate.py — the tightness theorem's ledger gate
(night-frontier-Z20, D20 — the adversary/lower-bound tier, pinned).

The hole: the tightness theorem (proofs/src/kani_tightness.rs, the
eleven kani harnesses the proofs lane runs) is the first instrument
in the tree that proves a LOWER bound — that no one-word belt form
preserves P4, that every layer of the six-layer verdict path is
load-bearing. But the theorem's STATEMENT — which exhibits exist,
which forms they close, what the instruction tradeoff is, where the
upper bounds live — is prose in a .rs doc header. Nothing pins the
ledger's own consistency: a harness renamed, an exhibit dropped, a
layer row removed from the census, would land with every CI lane
green (the proofs lane runs only the harnesses proofs.yml lists —
a dropped row is a dropped THEOREM, silently).

This gate closes that: it asserts the committed
scripts/supermassive/verifier-theorem-ledger.json against the
TREE — every ledger row must name a harness that exists in
proofs/src/kani_tightness.rs today (the completeness law, one
direction), every #[kani::proof] harness in the file must carry a
ledger row (the completeness law, the other direction — a new
witness is a review event, never a silent pass), and the proofs
workflow must list every harness (the wiring law: a theorem not
run is a theorem not held, the Z9 lane's own discipline).

Three modes, the Z9 shape: assert (the gate), --self-test
(rootless, no tree needed — validates the JSON against its own
schema), and census (prints the cross-counts). Exit 0 on pass, 1
on a red row, 2 on a parse failure.

Usage:
    python3 scripts/supermassive/verifier-theorem-gate.py --assert
    python3 scripts/supermassive/verifier-theorem-gate.py --self-test
    python3 scripts/supermassive/verifier-theorem-gate.py
"""

import json
import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
LEDGER = REPO_ROOT / "scripts" / "supermassive" / "verifier-theorem-ledger.json"
TIGHTNESS = REPO_ROOT / "proofs" / "src" / "kani_tightness.rs"
PROOF_WORKFLOW = REPO_ROOT / ".github" / "workflows" / "proofs.yml"

HARNESS_RE = re.compile(r"^#\[kani::proof\]\s*$", re.M)
NAME_RE = re.compile(r"^fn ([a-z0-9_]+)\(", re.M)

REQUIRED_KEYS = ("schema", "theorem", "statement", "part_a", "part_b", "instruction_cost")
PART_A_KEYS = ("lower_bound", "exhibits", "control", "the_class_is_closed_by")
PART_B_KEYS = ("census", "layers")
LAYER_KEYS = ("layer", "name", "necessity", "witness", "tier")


def fail(msg: str) -> None:
    print(f"FAIL: theorem gate: {msg}")
    print(f"::error::theorem gate: {msg}")


def harnesses_in_file(path: Path) -> list:
    """Every kani harness in the tightness file: the fn names that
    directly follow a #[kani::proof] attribute."""
    text = path.read_text(encoding="utf-8")
    names = []
    proofs = list(HARNESS_RE.finditer(text))
    for i, m in enumerate(proofs):
        rest = text[m.end() :]
        nm = re.match(r"\s*fn ([a-z0-9_]+)\(", rest)
        if nm:
            names.append(nm.group(1))
    return names


def workflow_rows(path: Path) -> set:
    """Every harness name the proofs workflow lists (the matrix
    entries under the kani job's harness key, plus any in the
    workflow's run blocks)."""
    text = path.read_text(encoding="utf-8")
    return set(re.findall(r"- ([a-z0-9_]{20,})\n", text)) | set(
        re.findall(r'"([a-z0-9_]{20,})"', text)
    )


def validate_schema(ledger: dict) -> list:
    """--self-test's own tier: the ledger's shape, checked against
    the schema this gate owns (the Z9 rootless-audit shape)."""
    errors = []
    for key in REQUIRED_KEYS:
        if key not in ledger:
            errors.append(f"missing top-level key '{key}'")
    pa = ledger.get("part_a", {})
    for key in PART_A_KEYS:
        if key not in pa:
            errors.append(f"part_a missing '{key}'")
    exhibits = pa.get("exhibits", [])
    if len(exhibits) != 3:
        errors.append(
            f"part_a.exhibits must carry exactly 3 rows (the class census), got {len(exhibits)}"
        )
    for i, ex in enumerate(exhibits):
        for key in ("harness", "form", "adversary", "violation"):
            if key not in ex:
                errors.append(f"part_a.exhibits[{i}] missing '{key}'")
    pb = ledger.get("part_b", {})
    for key in PART_B_KEYS:
        if key not in pb:
            errors.append(f"part_b missing '{key}'")
    layers = pb.get("layers", [])
    if len(layers) != 6:
        errors.append(
            f"part_b.layers must carry exactly 6 rows (the six-layer census), got {len(layers)}"
        )
    for row in layers:
        for key in LAYER_KEYS:
            if key not in row:
                errors.append(f"part_b.layers[..] missing '{key}'")
    cal = ledger.get("calibration", {})
    for n in ("negative_control_1", "negative_control_2"):
        if n not in cal:
            errors.append(f"calibration missing '{n}'")
    if "boundary" not in ledger:
        errors.append("missing 'boundary' (the honest boundary, stated")
    return errors


def main() -> int:
    args = sys.argv[1:]
    mode = "census"
    if args and args[0] == "--assert":
        mode = "assert"
        args = args[1:]
    elif args and args[0] == "--self-test":
        mode = "self-test"
        args = args[1:]
    try:
        ledger = json.loads(LEDGER.read_text(encoding="utf-8"))
    except (OSError, ValueError) as e:
        fail(f"cannot read the ledger ({e})")
        return 2
    errors = validate_schema(ledger)
    if mode == "self-test":
        if errors:
            for e in errors:
                fail(f"self-test: {e}")
            return 1
        print("self-test: OK — the ledger holds (schema, 3 exhibits, 6 layers, 2 calibrations)")
        return 0
    if errors:
        for e in errors:
            fail(e)
        return 1

    # The tree tier: every ledger row names a live harness; every
    # live harness carries a ledger row; every harness rides the
    # proofs workflow.
    if not TIGHTNESS.is_file():
        fail(f"the tightness file is absent at {TIGHTNESS}")
        return 1
    file_harnesses = set(harnesses_in_file(TIGHTNESS))
    ledger_harnesses = set()
    for ex in ledger["part_a"]["exhibits"]:
        ledger_harnesses.add(ex.get("harness"))
    ledger_harnesses.add(ledger["part_a"]["control"].get("harness"))
    for row in ledger["part_b"]["layers"]:
        ledger_harnesses.add(row.get("witness"))
    ledger_harnesses.discard(None)
    wf_harnesses = workflow_rows(PROOF_WORKFLOW) if PROOF_WORKFLOW.is_file() else set()

    reds = []
    missing_in_file = sorted(h for h in ledger_harnesses if h not in file_harnesses)
    for h in missing_in_file:
        reds.append(f"ledger row '{h}' names no harness in the file (renamed or dropped)")
    missing_in_ledger = sorted(h for h in file_harnesses if h not in ledger_harnesses)
    for h in missing_in_ledger:
        reds.append(f"harness '{h}' carries no ledger row (a new witness is a review event)")
    missing_in_wf = sorted(h for h in file_harnesses if h not in wf_harnesses)
    for h in missing_in_wf:
        reds.append(
            f"harness '{h}' is not listed in proofs.yml (a theorem not run is a theorem not held)"
        )

    if mode == "census":
        print(f"file harnesses    : {len(file_harnesses)}")
        print(f"ledger rows       : {len(ledger_harnesses)}")
        print(f"workflow listings : {len(wf_harnesses & file_harnesses)}/{len(file_harnesses)}")
        for r in reds:
            print(f"  RED: {r}")
        return 1 if reds else 0
    if reds:
        for r in reds:
            fail(r)
        return 1
    print(
        "Z20: theorem ledger holds — "
        f"{len(file_harnesses)} harnesses, ledger and workflow in lockstep"
    )
    print("::notice::theorem ledger holds (night-frontier-Z20)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
