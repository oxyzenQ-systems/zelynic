#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zyntralium is a Linux eBPF tool; no other OS is supported.

"""verifier-engine-gate.py — the engine theorem's ledger gate
(night-frontier-Z25, D25 — the aggregate bound, machine-checked).

The hole: the engine theorem (proofs/src/kani_engine.rs, the eight
kani harnesses the proofs lane runs, plus the four sampled-tier
carrier families in proofs/src/engine_laws.rs) is the estate's
first instrument that proves the COMPOSED aggregate bound — the
conservation ledger (Z17's D17), the refill mass, the debt
pairing, and the genesis contracts in one machine-checked form.
But the theorem's STATEMENT — which harnesses exist, which law
each carries, what the census retired and what carries it, where
the honest boundary sits — is prose in a .rs doc header and a
committed JSON. Nothing pins the ledger's own consistency against
the tree: a harness renamed, a law row dropped, a workflow
listing deleted would land with every CI lane green (the proofs
lane runs only the harnesses proofs.yml lists — a dropped row is
a dropped THEOREM, silently).

This gate closes that, the Z20/Z23 gate shape applied to the
engine family: it asserts the committed
scripts/supermassive/verifier-engine-ledger.json against the
TREE — every ledger row must name a harness that exists in
proofs/src/kani_engine.rs today (the completeness law, one
direction), every #[kani::proof] harness in the file must carry
a ledger row (the completeness law, the other direction — a new
witness is a review event, never a silent pass), and the proofs
workflow must list every harness (the wiring law: a theorem not
run is a theorem not held, the Z9 lane's own discipline). The
sampled carrier file is asserted present with its four families
by name (the census's carried laws never silently deleted).

Three modes, the Z9 shape: assert (the gate), --self-test
(rootless, no tree needed — validates the JSON against its own
schema), and census (prints the cross-counts). Exit 0 on pass, 1
on a red row, 2 on a parse failure.

Usage:
    python3 scripts/supermassive/verifier-engine-gate.py --assert
    python3 scripts/supermassive/verifier-engine-gate.py --self-test
    python3 scripts/supermassive/verifier-engine-gate.py
"""

import json
import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
LEDGER = REPO_ROOT / "scripts" / "supermassive" / "verifier-engine-ledger.json"
# The family's files: the engine tier (Tier 0 + Tier A + the
# census records) and its Tier C sibling (the composition lemmas
# — the 600-line cap's pure move, the Z24 sibling-split
# precedent; one family, two files, one ledger, the census sums
# the harnesses across both).
ENGINE_FILES = (
    REPO_ROOT / "proofs" / "src" / "kani_engine.rs",
    REPO_ROOT / "proofs" / "src" / "kani_compose.rs",
)
SAMPLED = REPO_ROOT / "proofs" / "src" / "engine_laws.rs"
PROOF_WORKFLOW = REPO_ROOT / ".github" / "workflows" / "proofs.yml"

HARNESS_RE = re.compile(r"^#\[kani::proof\]\s*$", re.M)

REQUIRED_KEYS = (
    "schema",
    "theorem",
    "family",
    "statement",
    "theorem_file",
    "harnesses",
    "calibration",
    "census",
    "boundary",
)
HARNESS_KEYS = ("harness", "law", "role")
CENSUS_KEYS = ("retired_from_kani", "carried_by_the_sampled_tier", "reopen_lever")

# The sampled tier's four carried families, asserted by name (the
# census's carrier never silently deleted).
SAMPLED_FAMILIES = (
    "refill_credit_mass_identity_holds",
    "split_product_reassembly_equals_the_true_product",
    "nonnegative_multiplication_is_monotone_over_the_window_chain",
    "verdict_path_driver_preserves_the_full_engine_account",
)


def fail(msg: str) -> None:
    print(f"FAIL: engine gate: {msg}")
    print(f"::error::engine gate: {msg}")


def harnesses_in_files(paths) -> list:
    """Every kani harness in the family's files: the fn names that
    directly follow a #[kani::proof] attribute (the census sums
    the harnesses across both files)."""
    names = []
    for path in paths:
        text = path.read_text(encoding="utf-8")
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
    if len(harnesses) != 8:
        errors.append(
            f"harnesses must carry exactly 8 rows (the theorem census: one "
            f"Tier 0 pairing + three Tier A preservation + four Tier C "
            f"composition rows), got {len(harnesses)}"
        )
    for i, row in enumerate(harnesses):
        for key in HARNESS_KEYS:
            if key not in row:
                errors.append(f"harnesses[{i}] missing '{key}'")
    cal = ledger.get("calibration", {})
    for n in ("negative_control_1", "negative_control_2", "negative_control_3"):
        if n not in cal:
            errors.append(f"calibration missing '{n}'")
    census = ledger.get("census", {})
    for key in CENSUS_KEYS:
        if key not in census:
            errors.append(f"census missing '{key}'")
    if "open_lane" not in ledger:
        errors.append("missing 'open_lane' (the statistical tier, open by verdict)")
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
        print("self-test: OK — the ledger holds (schema, 8 harnesses, 3 calibrations, census)")
        return 0
    if errors:
        for e in errors:
            fail(e)
        return 1

    # The tree tier: every ledger row names a live harness; every
    # live harness carries a ledger row; every harness rides the
    # proofs workflow; the sampled carrier's four families exist.
    for path in ENGINE_FILES:
        if not path.is_file():
            fail(f"the engine family's file is absent at {path}")
            return 1
    file_harnesses = set(harnesses_in_files(ENGINE_FILES))
    ledger_harnesses = set()
    for row in ledger["harnesses"]:
        ledger_harnesses.add(row.get("harness"))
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

    # The sampled tier's carried families (the census's carriers).
    if not SAMPLED.is_file():
        reds.append(f"the sampled carrier file is absent at {SAMPLED}")
    else:
        sampled_text = SAMPLED.read_text(encoding="utf-8")
        for fam in SAMPLED_FAMILIES:
            if f"fn {fam}(" not in sampled_text:
                reds.append(
                    f"the sampled carrier's family '{fam}' is absent — the census's "
                    "carried law was dropped (retire it in the ledger, never silently)"
                )

    if mode == "census":
        print(f"file harnesses    : {len(file_harnesses)}")
        print(f"ledger rows       : {len(ledger_harnesses)}")
        print(f"workflow listings : {len(wf_harnesses & file_harnesses)}/{len(file_harnesses)}")
        print(f"sampled carriers  : {len(SAMPLED_FAMILIES)} named")
        for r in reds:
            print(f"  RED: {r}")
        return 1 if reds else 0
    if reds:
        for r in reds:
            fail(r)
        return 1
    print(
        "Z25: engine ledger holds — "
        f"{len(file_harnesses)} harnesses, ledger and workflow in lockstep, "
        f"{len(SAMPLED_FAMILIES)} sampled carriers present"
    )
    print("::notice::engine ledger holds (night-frontier-Z25)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
