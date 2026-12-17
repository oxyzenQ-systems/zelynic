#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zyntralium is a Linux eBPF tool; no other OS is supported.

"""verifier-sampler-gate.py — the sampler soundness theorem's ledger gate
(night-frontier-Z23, D23 — the arithmetic/equivalence tier, pinned;
night-frontier-Z24, D24 — the mirror's mirror's correction laws, the
same gate one family wider).

The hole: the sampler soundness theorem (proofs/src/kani_sampler.rs,
the nine kani harnesses the proofs lane runs — six Z23 sampler rows
plus three Z24 correction rows) is the estate's first
instrument that proves the SAMPLER family's laws for all states —
the gate/tail equivalence (the sampled set the publication folds
is the set the gate actually sampled), the one-cadence family law,
the exact admission period, the count law's write half, and the
bucket ladder's totality. But the theorem's STATEMENT — which
harnesses exist, which law each carries, what the calibration
refuted, where the honest boundary sits — is prose in a .rs doc
header and a committed JSON. Nothing pins the ledger's own
consistency against the tree: a harness renamed, a law row
dropped, a workflow listing deleted would land with every CI lane
green (the proofs lane runs only the harnesses proofs.yml lists —
a dropped row is a dropped THEOREM, silently).

This gate closes that, the Z20 theorem-gate shape applied to the
sampler family: it asserts the committed
scripts/supermassive/verifier-sampler-ledger.json against the
TREE — every ledger row must name a harness that exists in
proofs/src/kani_sampler.rs today (the completeness law, one
direction), every #[kani::proof] harness in the file must carry
a ledger row (the completeness law, the other direction — a new
witness is a review event, never a silent pass), and the proofs
workflow must list every harness (the wiring law: a theorem not
run is a theorem not held, the Z9 lane's own discipline).

Three modes, the Z9 shape: assert (the gate), --self-test
(rootless, no tree needed — validates the JSON against its own
schema), and census (prints the cross-counts). Exit 0 on pass, 1
on a red row, 2 on a parse failure.

Usage:
    python3 scripts/supermassive/verifier-sampler-gate.py --assert
    python3 scripts/supermassive/verifier-sampler-gate.py --self-test
    python3 scripts/supermassive/verifier-sampler-gate.py
"""

import json
import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
LEDGER = REPO_ROOT / "scripts" / "supermassive" / "verifier-sampler-ledger.json"
# The family's files: the Z23 sampler file and its Z24 sibling (the
# 600-line law's pure move — one family, two files, one ledger; the
# census sums the harnesses across both).
SAMPLER_FILES = (
    REPO_ROOT / "proofs" / "src" / "kani_sampler.rs",
    REPO_ROOT / "proofs" / "src" / "kani_selfweight.rs",
)
PROOF_WORKFLOW = REPO_ROOT / ".github" / "workflows" / "proofs.yml"

HARNESS_RE = re.compile(r"^#\[kani::proof\]\s*$", re.M)
NAME_RE = re.compile(r"^fn ([a-z0-9_]+)\(", re.M)

REQUIRED_KEYS = (
    "schema",
    "theorem",
    "family",
    "statement",
    "theorem_file",
    "harnesses",
    "calibration",
    "boundary",
)
HARNESS_KEYS = ("harness", "law", "role")
CALIBRATION_KEYS = ("negative_control_1", "negative_control_2", "negative_control_3")


def fail(msg: str) -> None:
    print(f"FAIL: sampler gate: {msg}")
    print(f"::error::sampler gate: {msg}")


def harnesses_in_file(path: Path) -> list:
    """Every kani harness in the sampler file: the fn names that
    directly follow a #[kani::proof] attribute."""
    text = path.read_text(encoding="utf-8")
    names = []
    proofs = list(HARNESS_RE.finditer(text))
    for m in proofs:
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
    harnesses = ledger.get("harnesses", [])
    if len(harnesses) != 9:
        errors.append(
            f"harnesses must carry exactly 9 rows (the theorem census: six Z23 "
            f"sampler rows + three Z24 correction rows), got {len(harnesses)}"
        )
    for i, row in enumerate(harnesses):
        for key in HARNESS_KEYS:
            if key not in row:
                errors.append(f"harnesses[{i}] missing '{key}'")
    cal = ledger.get("calibration", {})
    for n in CALIBRATION_KEYS:
        if n not in cal:
            errors.append(f"calibration missing '{n}'")
    if "open_lane" not in ledger:
        errors.append("missing 'open_lane' (the named statistical tier, open by verdict)")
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
        print(
            "self-test: OK — the ledger holds (schema, 9 harness rows: six Z23 "
            "sampler + three Z24 correction, 3 calibrations, the open lane named)"
        )
        return 0
    if errors:
        for e in errors:
            fail(e)
        return 1

    # The tree tier: every ledger row names a live harness; every
    # live harness carries a ledger row; every harness rides the
    # proofs workflow. The census spans the family's BOTH files (the
    # Z24 sibling split — one family, two files, one ledger).
    missing_files = [str(p) for p in SAMPLER_FILES if not p.is_file()]
    if missing_files:
        fail(f"the theorem files are absent: {missing_files}")
        return 1
    file_harnesses = set()
    for sampler_file in SAMPLER_FILES:
        file_harnesses |= set(harnesses_in_file(sampler_file))
    ledger_harnesses = {row.get("harness") for row in ledger["harnesses"]}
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
        "Z23/Z24: sampler ledger holds — "
        f"{len(file_harnesses)} harnesses, ledger and workflow in lockstep"
    )
    print("::notice::sampler ledger holds (night-frontier-Z23 + Z24)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
