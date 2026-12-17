#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zyntralium is a Linux eBPF tool; no other OS is supported.

"""verifier-failopen-gate.py — the fail-open theorem's ledger gate
(night-frontier-Z30, D30 — the family's lockstep, pinned).

The hole: the D30 family is three instruments in three seats — the
kani theorems (proofs/src/kani_failopen.rs), the rootless fault
battery (test/ebpf/limiter/failopen_tests.rs), and the live legs
(verifier-failopen-test.py) — and the theorem's own statement lives
in prose across three headers plus the committed ledger. Nothing
pins the family's consistency: a harness renamed, a battery law
dropped, a workflow row deleted, an init.sh row removed, would land
with every other lane green (the Z20 gate's own hole, one family
over).

This gate closes it, the Z20 shape verbatim: every ledger row must
name an instrument that exists in the tree today, every instrument
must carry its ledger row (a new witness is a review event, never a
silent pass), and every lane that RUNS the family must list it (a
theorem not run is a theorem not held):

  * kani_harnesses  <-> every #[kani::proof] fn in kani_failopen.rs,
                        and every one of them listed in the proofs
                        workflow's one-harness matrix;
  * rootless_laws   <-> every #[test] fn in failopen_tests.rs;
  * rootless_battery, the leg names <-> the live script's own leg
    set and the supermassive-init verifier rows that run them.

Modes, the Z9 shape: --assert (the gate), --self-test (rootless,
validates the JSON against its own schema), default (prints the
cross-counts). Exit 0 on pass, 1 on a red row, 2 on a parse
failure.

Usage:
    python3 scripts/supermassive/verifier-failopen-gate.py --assert
    python3 scripts/supermassive/verifier-failopen-gate.py --self-test
    python3 scripts/supermassive/verifier-failopen-gate.py
"""

import json
import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
LEDGER = REPO_ROOT / "scripts" / "supermassive" / "verifier-failopen-ledger.json"
KANI_FILE = REPO_ROOT / "proofs" / "src" / "kani_failopen.rs"
BATTERY_FILE = REPO_ROOT / "test" / "ebpf" / "limiter" / "failopen_tests.rs"
LIVE_SCRIPT = REPO_ROOT / "scripts" / "supermassive" / "verifier-failopen-test.py"
PROOF_WORKFLOW = REPO_ROOT / ".github" / "workflows" / "proofs.yml"
INIT_SCRIPT = REPO_ROOT / "scripts" / "ci" / "supermassive-init.sh"

HARNESS_RE = re.compile(r"#\[kani::proof\]")
TEST_RE = re.compile(r"#\[test\]")
FN_RE = re.compile(r"fn ([a-z0-9_]+)\(")


def fail(msg: str) -> None:
    print(f"FAIL: failopen gate: {msg}")
    print(f"::error::failopen gate: {msg}")


def names_after_attr(path: Path, attr_re) -> list:
    """Every fn name that directly follows the given attribute
    (the theorem gate's own extractor, restated)."""
    text = path.read_text(encoding="utf-8")
    names = []
    for m in attr_re.finditer(text):
        rest = text[m.end() :]
        nm = re.match(r"\s*fn ([a-z0-9_]+)\(", rest)
        if nm:
            names.append(nm.group(1))
    return names


def audit_schema(ledger: dict) -> list:
    """--self-test's tier: the ledger's own shape."""
    errors = []
    if ledger.get("schema") != 1:
        errors.append(f"schema must be 1, got {ledger.get('schema')!r}")
    if ledger.get("armed") is not True:
        errors.append("armed must be true — the lane's laws are absolute")
    law = ledger.get("law")
    if not isinstance(law, dict):
        errors.append("law must be an object")
    else:
        for key in ("what", "absolute_law", "anti_gimmick_law"):
            if not isinstance(law.get(key), str) or not law.get(key):
                errors.append(f"law.{key} must be a non-empty string")
    legs = ledger.get("legs")
    if not isinstance(legs, dict) or not legs:
        errors.append("legs must be a non-empty object")
    else:
        for name, row in legs.items():
            if not isinstance(row, dict):
                errors.append(f"legs.{name} must be an object")
                continue
            if not isinstance(row.get("law"), str) or not row.get("law"):
                errors.append(f"legs.{name}.law must be a non-empty string")
            hist = row.get("history")
            if not isinstance(hist, list) or not hist:
                errors.append(f"legs.{name}.history must be a non-empty list")
            elif hist[0].get("kind") != "pin":
                errors.append(f"legs.{name}: history must open with a pin")
    if not isinstance(ledger.get("kani_harnesses"), list) or not ledger.get("kani_harnesses"):
        errors.append("kani_harnesses must be a non-empty list")
    if not isinstance(ledger.get("rootless_battery"), str) or not ledger.get("rootless_battery"):
        errors.append("rootless_battery must name the battery file")
    if not isinstance(ledger.get("rootless_laws"), list) or not ledger.get("rootless_laws"):
        errors.append("rootless_laws must be a non-empty list")
    return errors


def cross_counts(ledger: dict) -> dict:
    """The tree-vs-ledger diff (the --assert tier)."""
    rows = {}
    kani_tree = names_after_attr(KANI_FILE, HARNESS_RE)
    kani_ledger = list(ledger.get("kani_harnesses", []))
    rows["kani_in_tree_not_ledger"] = sorted(set(kani_tree) - set(kani_ledger))
    rows["kani_in_ledger_not_tree"] = sorted(set(kani_ledger) - set(kani_tree))

    battery_tree = names_after_attr(BATTERY_FILE, TEST_RE)
    battery_ledger = list(ledger.get("rootless_laws", []))
    rows["battery_in_tree_not_ledger"] = sorted(set(battery_tree) - set(battery_ledger))
    rows["battery_in_ledger_not_tree"] = sorted(set(battery_ledger) - set(battery_tree))

    workflow = PROOF_WORKFLOW.read_text(encoding="utf-8")
    workflow_rows = set(re.findall(r"- ([a-z0-9_]{20,})\n", workflow))
    rows["harnesses_missing_from_workflow"] = sorted(set(kani_ledger) - workflow_rows)

    live = LIVE_SCRIPT.read_text(encoding="utf-8")
    live_legs = set(re.findall(r'"([a-z]+)"\)', live)) & {"saturated", "absent"}
    ledger_legs = set(ledger.get("legs", {}))
    rows["legs_in_ledger_not_live"] = sorted(ledger_legs - live_legs)
    rows["legs_in_live_not_ledger"] = sorted(live_legs - ledger_legs)

    init = INIT_SCRIPT.read_text(encoding="utf-8")
    if "verifier-failopen-test.py" not in init:
        rows["init_missing_rows"] = [
            "the supermassive-init verifier battery does not run the live legs"
        ]
    else:
        rows["init_missing_rows"] = []
    if "verifier-failopen-gate.py" not in init:
        rows.setdefault("init_missing_rows", []).append(
            "the supermassive-init verifier battery does not run this gate"
        )
    return rows


def main() -> int:
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    try:
        ledger = json.loads(LEDGER.read_text(encoding="utf-8"))
    except (OSError, ValueError) as e:
        fail(f"the failopen ledger cannot be read or parsed: {e}")
        return 2
    errors = audit_schema(ledger)
    if errors:
        for e in errors:
            fail(e)
        return 2 if not isinstance(ledger, dict) else 1
    if mode == "--self-test":
        print("failopen gate: self-test PASS (schema audit green)")
        return 0
    try:
        rows = cross_counts(ledger)
    except OSError as e:
        fail(f"a family file is missing: {e}")
        return 2
    if mode == "--assert":
        red = any(rows.values())
        for key, val in rows.items():
            if val:
                fail(f"{key}: {val}")
        if red:
            return 1
        print(
            "failopen gate: PASS (the family is in lockstep: "
            f"{len(ledger['kani_harnesses'])} kani harnesses, "
            f"{len(ledger['rootless_laws'])} rootless laws, "
            f"{len(ledger['legs'])} live legs, every lane wired)"
        )
        return 0
    for key, val in rows.items():
        print(f"failopen gate: {key}: {val if val else 'green'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
