#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zyntralium is a Linux eBPF tool; no other OS is supported.

"""harness-sensitivity-census.py — the harness-sensitivity census
(night-frontier-Z27, D27 — the battery's own teeth, counted).

The hole: the whole trust estate rests on instruments — the rootless
pin battery (the test/ tree wired #[path] beside the kernel cores),
the ledger and shape gates (the verifier-* family), the kani
theorems, the live probes. Every one of them is a harness that
answers green or red, and the estate has no instrument for the
failure class academia fears most: the VACUOUS harness — one that
is always green because nothing ever checked whether it can go
red. A battery whose teeth were pulled (a pin weakened, a gate
asserting nothing, a bound comparison that never compares) would
pass every CI lane this repo runs, forever, silently. Mutation
testing is the standard answer; no eBPF project in the wild ships
it. This census is the estate's answer, and it is built to be
auditable by hand.

The mechanism, one law per row: seed a controlled fault into a REAL
law file (a bucket boundary shifted one bit, an off-by-one at a
pinned edge, a column pair swapped, a guard arm narrowed, a ledger
row renamed, a census row dropped, a pinned population count
drifted), run the instrument that owns that law, and REQUIRE it to
go red. A fault the battery still passes is a SURVIVOR, and a
survivor fails the census — that is the whole point: the census is
the one instrument whose green verdict means "the other
instruments can be red". Every kill is printed with the killer's
own error line, so the record shows the teeth, not just the exit
code.

Fail-closed laws (the anti-gimmick core, each one testable):

1. Baseline-first. Every instrument runs once CLEAN before any
   fault is seeded and must answer green. A red baseline means the
   kills that follow would be noise, so the instrument's mutants
   are skipped as BASELINE-RED and the census verdict is red.
2. Anchor-uniqueness. Every mutant names an exact byte anchor and
   the census requires it to appear EXACTLY ONCE in the target
   file. A drifted tree aborts that mutant loudly (an anchor that
   matches zero times cannot seed anything; one that matches twice
   cannot seed one thing) — the census never "helpfully" patches
   the anchor, never guesses.
3. Byte-identical restoration. The census holds the original bytes
   in memory, restores them after every mutant, and re-reads the
   file to prove the sha256 matches. The post-run integrity walk
   re-proves every touched file byte-identical to the startup
   snapshot; any mismatch is a red verdict.
4. Timeout discipline. Every instrument runs under its own
   timeout (the wedge-guard law, one tier over): a wedged run is a
   TIMEOUT row and a red verdict, never a silent hang, never the
   job's cap kill.
5. Kill attribution. A red exit code is only a KILL when the
   INSTRUMENT went red. A mutant that breaks the build never
   reaches its instrument at all — the compiler killed it — and
   counting that as a kill would let a non-compiling catalog
   print a full count no instrument earned. Such a mutant is
   classified UNVIABLE with the compiler's own line in the record,
   counted as an error, never as a kill, and the census goes red.

Two tiers, both per-push (the night-fly-1 law: no test lane rides
a schedule):

- tier "ledgers" — the proof layer's own instruments: the ledger
  gates (verifier-clamp-gate.py, verifier-theorem-gate.py) and the
  shape censuses (verifier-atomic-census.py,
  verifier-subprogram-census.py) over their committed JSON records.
  Pure Python plus pyelftools over the shipped objects — rootless
  on any seat.
- tier "battery" — the engine law layer: four seeded faults in the
  law files themselves (the kernel's histogram ladder, the
  quantile read, the footer's peak pair, the sanitizer's bidi
  guard), each killed by its named pin in the rootless battery the
  musl lane already runs. This tier needs cargo; the
  supermassive lane runs it with the ci.yml musl recipe.

The kani family's own sensitivity is carried by the ledger tier
(the gates that hold the theorems' statements to the tree); seeded
faults inside the solver harnesses themselves are the named open
lane — the reopen lever is recorded in the research doc
(docs/research/NIGHT_Z27_HARNESS_SENSITIVITY_CENSUS.md), the same
honest-boundary shape the Z26 census carries.

Growth law: the catalog below is the pinned census — a mutant
added, edited, or retired is a review event that ships with the
docs in the same commit, exactly like a new kani witness (the
clamp ledger's own law, one tier over).

Three modes, the Z9 shape: census (the verdict), --self-test (the
firmware matrix — rootless, no repo file is touched, the engine's
own laws proven on a synthetic law file), and --tier {ledgers,
battery, all} to choose which tiers run (default: ledgers, the
rootless-anywhere half). Exit 0 on a full kill count with clean
restoration, 1 on any survivor / red baseline / timeout / anchor
abort / unviable mutant / integrity mismatch, 2 on usage errors.

Usage:
    python3 scripts/supermassive/harness-sensitivity-census.py
    python3 scripts/supermassive/harness-sensitivity-census.py --tier all
    python3 scripts/supermassive/harness-sensitivity-census.py --self-test
"""

import hashlib
import shlex
import subprocess
import sys
import tempfile
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
TIER_LEDGERS = "ledgers"
TIER_BATTERY = "battery"
CARGO_PREFIX_DEFAULT = "cargo test --locked --target x86_64-unknown-linux-musl"
LEDGER_TIMEOUT_S = 180
BATTERY_TIMEOUT_S = 600


# The pinned census: ten seeded faults, two tiers (eight at the
# Z27 landing, plus the Z28 L5 row and the Z29 parity lane's
# skb-overhead pin — the growth law's first exercises: a mutant
# added is a review event that ships with the docs in the same
# commit). Each row names
# the file, the exact anchor (must match once), the fault, and the
# instrument that must catch it. The IDs are stable records — the
# census doc and the audit name them by ID.
def build_catalog(cargo_prefix: str) -> list[dict]:
    """The mutant catalog, batteries composed with the cargo prefix
    (the tier-2 instruments run the same musl battery shape the ci.yml
    musl lane runs — kills are only meaningful against the battery CI
    actually ships).

    Target selection, the CI-caught correction (follow-up 1): the
    crate is binary-only — there is no lib target, so a naive
    `--lib <pin>` selector dies with "no library targets found" and
    the census's baseline-first law correctly refused to count kills
    against it. All four battery pins ride the bin target's unit-test
    tree through the #[path] wiring (src/ebpf/limiter/mod.rs →
    wiring.rs → hist_tests.rs, src/ebpf/limiter/hist.rs →
    hist_raw_tests.rs, src/ebpf/render/eagle.rs → eagle_tests.rs,
    src/output/sanitize.rs in-crate), so each instrument selects
    `--bin zyntralium <pin>` — the same harness the musl lane runs when
    it runs plain cargo test."""
    cargo = shlex.split(cargo_prefix)
    return [
        # ── tier ledgers: the proof layer's own instruments ──────────
        {
            "id": "L1-clamp-ledger-row-renamed",
            "tier": TIER_LEDGERS,
            "file": "scripts/supermassive/verifier-clamp-ledger.json",
            "anchor": (
                '"harness": "the_three_round_chain_witnesses_the_accumulation_for_all_states"'
            ),
            "replacement": (
                '"harness": "the_three_round_chain_witnesses_'
                'the_accumulation_for_all_states_renamed_by_fault"'
            ),
            "fault": "a theorem row renamed behind the tree's back",
            "law": "D26 lockstep: every ledger row names a live harness",
            "instrument": [
                "python3",
                "scripts/supermassive/verifier-clamp-gate.py",
                "--assert",
            ],
        },
        {
            "id": "L2-theorem-census-row-dropped",
            "tier": TIER_LEDGERS,
            "file": "scripts/supermassive/verifier-theorem-ledger.json",
            "anchor": (
                "   },\n"
                "   {\n"
                '    "layer": 6,\n'
                '    "name": "the ring booking (the allow-path time-series)",\n'
                '    "necessity": "the booking rides the allow path only (the '
                "call-site law) \u2014 the ablation (no booking) is v9's "
                "invisible-enforcement class's mirror: an unbooked allow is "
                'invisible accounting",\n'
                '    "witness": "layer6_ring_booking_necessity_the_unbooked_allow",\n'
                '    "tier": "the standing ring theorems\' contrapositive, '
                "anchored by the call-site gate's totality control\"\n"
                "   }\n"
                "  ]"
            ),
            "replacement": "   }\n  ]",
            "fault": "a census row dropped from the six-layer verdict",
            "law": "D20 schema: the layer census carries exactly six rows",
            "instrument": [
                "python3",
                "scripts/supermassive/verifier-theorem-gate.py",
                "--assert",
            ],
        },
        {
            "id": "L3-atomic-population-drifted",
            "tier": TIER_LEDGERS,
            "file": "scripts/supermassive/verifier-atomic-shape.json",
            "anchor": '"atomic_add": 13,',
            "replacement": '"atomic_add": 14,',
            "fault": "a pinned atomic population drifted by one site",
            "law": "D18 ratchet: the shipped objects' RMW population is pinned",
            "instrument": [
                "python3",
                "scripts/supermassive/verifier-atomic-census.py",
                "--assert",
            ],
        },
        {
            "id": "L4-subprogram-sites-drifted",
            "tier": TIER_LEDGERS,
            "file": "scripts/supermassive/verifier-subprogram-shape.json",
            "anchor": '"cgroup_skb/egress": 15,',
            "replacement": '"cgroup_skb/egress": 16,',
            "fault": "a pinned b2b call-site count drifted by one site",
            "law": "D11 ratchet: the callee family's call-site census is pinned",
            "instrument": [
                "python3",
                "scripts/supermassive/verifier-subprogram-census.py",
                "--assert",
            ],
        },
        {
            "id": "L5-canonical-root-drifted",
            "tier": TIER_LEDGERS,
            "file": "scripts/supermassive/verifier-dualbuild-ledger.json",
            "anchor": '"cargo_home": "/zyntralium/cargo-home"',
            "replacement": '"cargo_home": "/zyntralium/registry"',
            "fault": "a canonical remap root renamed behind the tree's back",
            "law": "D28 lockstep: the ledger's canonical roots are the constants the builders carry",
            "instrument": [
                "python3",
                "scripts/supermassive/verifier-dualbuild-gate.py",
                "--assert",
            ],
        },
        # ── tier battery: the engine law layer (cargo) ────────────────
        {
            "id": "R1-clz-bucket-edge-shifted",
            "tier": TIER_BATTERY,
            "file": "ebpf/src/hist.rs",
            "anchor": "    if bytes >= 1 << 10 {\n        return 10;",
            "replacement": "    if bytes >= 1 << 11 {\n        return 10;",
            "fault": "the clz bucket boundary shifted one bit",
            "law": "the log2 bucket law: bucket b covers [2^b, 2^(b+1))",
            "instrument": cargo + ["--bin", "zyntralium", "size_bucket_is_ilog2"],
        },
        {
            "id": "R2-quantile-bound-off-by-one",
            "tier": TIER_BATTERY,
            "file": "src/ebpf/limiter/hist.rs",
            "anchor": "        if cum * 1000 >= u128::from(total) * u128::from(permille) {",
            "replacement": "        if cum * 1000 > u128::from(total) * u128::from(permille) {",
            "fault": "the quantile edge off by one (equality no longer completes)",
            "law": "the bucket-bounded read lands on the completing bucket",
            "instrument": cargo + ["--bin", "zyntralium", "quantile_read_is_exact_at_the_boundary"],
        },
        {
            "id": "R3-footer-peak-columns-swapped",
            "tier": TIER_BATTERY,
            "file": "src/ebpf/render/footer_grip.rs",
            "anchor": (
                "        push_session_rate(&mut line, census.peak_dl);\n"
                '        line.push_str(" | ");\n'
                "        push_session_rate(&mut line, census.peak_ul);"
            ),
            "replacement": (
                "        push_session_rate(&mut line, census.peak_ul);\n"
                '        line.push_str(" | ");\n'
                "        push_session_rate(&mut line, census.peak_dl);"
            ),
            "fault": "the dl | ul column pair swapped in the footer's peak line",
            "law": "the ordered pair reads download first, upload second",
            "instrument": cargo
            + ["--bin", "zyntralium", "rate_columns_divide_by_the_measured_span_not_the_cadence"],
        },
        {
            "id": "R4-sanitize-bidi-guard-narrowed",
            "tier": TIER_BATTERY,
            "file": "src/output/sanitize.rs",
            "anchor": "        0x202A..=0x202E   // LRE, RLE, PDF, LRO, RLO",
            "replacement": "        0x202A..=0x202D   // LRE, RLE, PDF, LRO, RLO",
            "fault": "the bidi guard arm narrowed (RLO walks past the gate)",
            "law": "the Trojan-Source family dies at the same choke point",
            "instrument": cargo
            + ["--bin", "zyntralium", "test_sanitize_comm_replaces_every_bidi_format_char"],
        },
        {
            # night-frontier-Z29 (D27's tenth): the twin-parity lane's
            # own teeth — the skb-overhead law the whole lane's
            # verdict arithmetic rides (the hook books the full
            # datagram: IPv4 20 + UDP 8 above the payload). A one-byte
            # shift below breaks the law pin AND every hand-summed
            # boundary vector in the same file; the instrument selects
            # the parity_lane test target (its own [[test]] lane, the
            # same musl battery shape).
            "id": "R10-parity-skb-overhead-shifted",
            "tier": TIER_BATTERY,
            "file": "test/parity_lane/core.rs",
            "anchor": "pub const SKB_OVERHEAD_BYTES: u32 = 28;",
            "replacement": "pub const SKB_OVERHEAD_BYTES: u32 = 27;",
            "fault": "the skb-overhead law shifted one byte below the datagram header",
            "law": "the hook books the full datagram (IPv4 20 + UDP 8)",
            "instrument": cargo
            + [
                "--test",
                "parity_lane",
                "skb_overhead_is_the_loopback_datagram_header",
            ],
        },
    ]


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def run_instrument(argv: list[str], cwd: Path, timeout_s: int) -> tuple:
    """One instrument run under its own timeout. Returns
    (returncode_or_None, timed_out, output_text)."""
    try:
        proc = subprocess.run(
            argv,
            cwd=str(cwd),
            timeout=timeout_s,
            capture_output=True,
            text=True,
            check=False,
        )
        return proc.returncode, False, (proc.stdout + "\n" + proc.stderr)
    except subprocess.TimeoutExpired as exc:
        out = exc.stdout or ""
        if isinstance(out, bytes):
            out = out.decode("utf-8", "replace")
        return None, True, str(out)


def evidence_line(output: str) -> str:
    """The killer's own line: the first FAIL/RED/panic line the
    instrument printed, so the record shows the teeth. Falls back to
    the first non-empty line. Truncated for the census row."""
    marker = (
        "FAIL",
        "RED",
        "panicked",
        "thread '",
        "test result: FAILED",
        "assertion",
        "error[",
        "error:",
        "Error:",
    )
    for line in output.splitlines():
        stripped = line.strip()
        if stripped and any(stripped.startswith(m) for m in marker):
            return stripped[:150]
    for line in output.splitlines():
        stripped = line.strip()
        if stripped:
            return stripped[:150]
    return "(the instrument printed nothing)"


def unviable_line(output: str) -> str:
    """The compiler's own line, when the mutant never reached its
    instrument. cargo answers a broken build with `could not
    compile` / `error[E...]` and a non-zero exit BEFORE any test
    runs; a red exit code of that class is not the instrument's
    teeth, it is the compiler's. Returns the matching line, or an
    empty string when the red came from the instrument itself
    (a test failure prints `error: test failed`, a panic prints
    `thread '...' panicked` — neither matches)."""
    for line in output.splitlines():
        stripped = line.strip()
        if "could not compile" in stripped:
            return stripped[:150]
        if stripped.startswith("error[") and "]" in stripped:
            # error[E0308]: mismatched types — the compiler's code
            # form; the test harness never prints this shape.
            code = stripped[6 : stripped.index("]")]
            if code.startswith("E") and code[1:].isdigit():
                return stripped[:150]
    return ""


def census(mutants: list[dict], root: Path, verbose: bool = True) -> dict:
    """Run the census over a catalog. The fail-closed laws live here:
    baseline-first, anchor-uniqueness, byte-identical restoration,
    per-run timeouts, kill attribution. Returns the verdict dict;
    the caller owns the exit code."""
    rows = []
    killed = 0
    survivors = []
    errors = []
    baselines_red = []

    # Startup snapshot: every file the census can touch, hashed —
    # the post-run integrity walk proves against THIS, not against a
    # re-read that a failed restore could have already corrupted.
    files = sorted({m["file"] for m in mutants})
    startup = {}
    for fp in files:
        path = root / fp
        try:
            startup[fp] = path.read_bytes()
        except OSError as exc:
            errors.append(f"cannot read {fp}: {exc}")
    if errors:
        return {
            "rows": [],
            "killed": 0,
            "survivors": [],
            "errors": errors,
            "baselines_red": [],
            "integrity_ok": False,
        }

    originals = {fp: data for fp, data in startup.items()}

    try:
        # Baseline-first: every distinct instrument runs once clean and
        # must answer green. A red baseline skips that instrument's
        # mutants (kills against a red battery are noise, not proof).
        instruments = sorted({tuple(m["instrument"]) for m in mutants})
        baseline_ok = set()
        for argv in instruments:
            timeout_s = LEDGER_TIMEOUT_S
            mutant = next(m for m in mutants if tuple(m["instrument"]) == argv)
            if mutant["tier"] == TIER_BATTERY:
                timeout_s = BATTERY_TIMEOUT_S
            rc, timed_out, output = run_instrument(list(argv), root, timeout_s)
            if timed_out:
                baselines_red.append(" ".join(argv[:4]) + " ... (baseline TIMEOUT)")
            elif rc != 0:
                baselines_red.append(
                    f"{' '.join(argv[:4])} ... (baseline rc {rc}: {evidence_line(output)})"
                )
            else:
                baseline_ok.add(argv)
                if verbose:
                    print(f"  baseline green: {' '.join(argv)}")
        baseline_red_instruments = set(instruments) - baseline_ok

        for mutant in mutants:
            if tuple(mutant["instrument"]) in baseline_red_instruments:
                rows.append(
                    f"  {mutant['id']}: SKIPPED (its instrument's baseline was red) — "
                    "a kill against a red battery proves nothing"
                )
                errors.append(mutant["id"] + ": baseline red, mutants skipped")
                continue
            fp = mutant["file"]
            path = root / fp
            text = path.read_bytes().decode("utf-8")
            anchor_count = text.count(mutant["anchor"])
            if anchor_count != 1:
                # Fail-closed: never guess, never patch, never skip quietly.
                rows.append(
                    f"  {mutant['id']}: ABORTED (anchor matched {anchor_count} "
                    f"times in {fp} — the tree drifted, the census never "
                    "guesses)"
                )
                errors.append(mutant["id"] + f": anchor matched {anchor_count} times")
                continue
            timeout_s = BATTERY_TIMEOUT_S if mutant["tier"] == TIER_BATTERY else LEDGER_TIMEOUT_S
            try:
                path.write_bytes(
                    text.replace(mutant["anchor"], mutant["replacement"]).encode("utf-8")
                )
                rc, timed_out, output = run_instrument(mutant["instrument"], root, timeout_s)
            finally:
                # Restoration law: byte-identical, verified by re-read.
                path.write_bytes(originals[fp])
            restored = sha256_bytes(path.read_bytes()) == sha256_bytes(originals[fp])
            if not restored:
                rows.append(f"  {mutant['id']}: RESTORE FAILED ({fp} left dirty)")
                errors.append(mutant["id"] + ": restoration failed")
                continue
            build_break = unviable_line(output)
            if timed_out:
                verdict = "TIMEOUT (a wedged instrument is a red verdict, never a pass)"
                errors.append(mutant["id"] + ": instrument timed out")
            elif rc == 0:
                # The whole point: a fault the battery still passes is a
                # SURVIVOR — a vacuity finding, fail the census.
                verdict = "SURVIVOR (the instrument stayed GREEN under the fault)"
                survivors.append(mutant["id"])
            elif build_break:
                # Kill attribution: the build broke before the instrument
                # ran. The compiler's red is not the battery's red — a
                # non-compiling mutant can never be counted as a kill.
                verdict = (
                    "UNVIABLE (the fault broke the build — the compiler "
                    "killed it, not the instrument: "
                    f"{build_break})"
                )
                errors.append(
                    mutant["id"] + ": unviable mutant (build failure — not an instrument kill)"
                )
            else:
                verdict = f"KILLED (rc {rc} — {evidence_line(output)})"
                killed += 1
            rows.append(f"  {mutant['id']}: {verdict}")
    finally:
        # The belt over the suspenders: whatever happened above, put
        # every file back before the integrity walk reads anything.
        for fp, data in originals.items():
            path = root / fp
            if sha256_bytes(path.read_bytes()) != sha256_bytes(data):
                path.write_bytes(data)

    integrity_ok = all(
        sha256_bytes((root / fp).read_bytes()) == sha256_bytes(startup[fp]) for fp in files
    )
    if not integrity_ok:
        errors.append("post-run integrity walk found a mutated file still dirty")
    return {
        "rows": rows,
        "killed": killed,
        "survivors": survivors,
        "errors": errors,
        "baselines_red": baselines_red,
        "integrity_ok": integrity_ok,
    }


def fail(msg: str) -> None:
    print(f"FAIL: sensitivity census: {msg}")
    print(f"::error::sensitivity census: {msg}")


def print_verdict(verdict: dict, tiers: list[str], seeded: int) -> None:
    for row in verdict["rows"]:
        print(row)
    if verdict["baselines_red"]:
        for b in verdict["baselines_red"]:
            print(f"  BASELINE-RED: {b}")
    integrity = "byte-identical (sha256 verified)" if verdict["integrity_ok"] else "DIRTY"
    print(f"restoration: every touched file {integrity}")
    print(
        f"CENSUS ({'+'.join(tiers)}): the battery catches {verdict['killed']} "
        f"of {seeded} seeded faults"
    )


def main() -> int:
    args = sys.argv[1:]
    self_test = False
    tiers = [TIER_LEDGERS]
    cargo_prefix = CARGO_PREFIX_DEFAULT
    i = 0
    while i < len(args):
        if args[i] == "--self-test":
            self_test = True
        elif args[i] == "--tier":
            i += 1
            if i >= len(args) or args[i] not in ("ledgers", "battery", "all"):
                print("usage: --tier {ledgers|battery|all}", file=sys.stderr)
                return 2
            tiers = [TIER_LEDGERS, TIER_BATTERY] if args[i] == "all" else [args[i]]
        elif args[i] == "--cargo-prefix":
            i += 1
            if i >= len(args):
                print("usage: --cargo-prefix <cargo test prefix>", file=sys.stderr)
                return 2
            cargo_prefix = args[i]
        else:
            print(f"usage: unknown argument {args[i]}", file=sys.stderr)
            return 2
        i += 1

    if self_test:
        return firmware_matrix()

    catalog = [m for m in build_catalog(cargo_prefix) if m["tier"] in tiers]
    print("HARNESS SENSITIVITY CENSUS (night-frontier-Z27, D27)")
    print(f"seat: root={REPO_ROOT}")
    print(f"catalog: {len(catalog)} seeded faults, tiers {'+'.join(tiers)}")
    verdict = census(catalog, REPO_ROOT)
    print_verdict(verdict, tiers, len(catalog))
    green = (
        not verdict["survivors"]
        and not verdict["errors"]
        and not verdict["baselines_red"]
        and verdict["integrity_ok"]
        and verdict["killed"] == len(catalog)
    )
    if green:
        print(
            f"::notice::harness-sensitivity census green — "
            f"{verdict['killed']}/{len(catalog)} seeded faults caught, "
            "the verification estate is non-vacuous"
        )
        return 0
    if verdict["survivors"]:
        fail(
            f"{len(verdict['survivors'])} SURVIVOR(S): {', '.join(verdict['survivors'])} — "
            "the battery passed a seeded fault; that instrument's teeth are gone"
        )
    if verdict["baselines_red"]:
        fail("a red baseline: kills against a red battery prove nothing")
    if verdict["errors"]:
        fail(f"{len(verdict['errors'])} census error(s): {verdict['errors'][0]}")
    return 1


# ── the firmware matrix (--self-test) ─────────────────────────────────
#
# The engine's own laws proven on a synthetic workspace: a law file,
# a battery that pins it, and five catalogs — one per law. No repo
# file is touched; everything lives under a TemporaryDirectory.

FIRMWARE_LAW = "LIMIT = 10  # the law's own edge\n"
FIRMWARE_PIN = """\
import sys

text = open(sys.argv[1], encoding="utf-8").read()
if "LIMIT = 10  # the law's own edge" not in text:
    print("FAIL: the pin read a different law: the boundary moved")
    raise SystemExit(1)
print("pin OK: the boundary reads 10")
"""


def write_firmware_workshop(tmp: Path) -> tuple[Path, Path]:
    law = tmp / "law.py"
    pin = tmp / "pin_battery.py"
    law.write_text(FIRMWARE_LAW, encoding="utf-8")
    pin.write_text(FIRMWARE_PIN, encoding="utf-8")
    return law, pin


def firmware_instrument(pin: Path, law: Path) -> list[str]:
    return ["python3", str(pin), str(law)]


def firmware_matrix() -> int:
    """Five rows, one per fail-closed law. The engine under test is
    the SAME census() the live tier runs — the firmware proves the
    laws, not a copy of them."""
    passed = 0
    with tempfile.TemporaryDirectory(prefix="z27-selftest-") as raw:
        tmp = Path(raw)
        law, pin = write_firmware_workshop(tmp)
        pristine = law.read_bytes()

        def check(row_id: str, ok: bool, detail: str) -> bool:
            nonlocal passed
            verdict_row = f"  {row_id}: {'PASS' if ok else 'FAIL'} — {detail}"
            print(verdict_row)
            if ok:
                passed += 1
            return ok

        # Row 1 — the KILL law: a behavioral fault is caught.
        mutant = {
            "id": "fw1-boundary-shifted",
            "tier": TIER_LEDGERS,
            "file": "law.py",
            "anchor": "LIMIT = 10",
            "replacement": "LIMIT = 11",
            "fault": "the boundary moved",
            "law": "the pin owns the edge",
            "instrument": firmware_instrument(pin, law),
        }
        verdict = census([mutant], tmp, verbose=False)
        check(
            "fw1-kill",
            verdict["killed"] == 1
            and not verdict["survivors"]
            and verdict["integrity_ok"]
            and law.read_bytes() == pristine,
            "a seeded fault in the law file went red at the pin, and the file "
            "was restored byte-identical",
        )

        # Row 2 — the SURVIVOR law: a fault the battery still passes
        # is a red verdict (the vacuity detector arms).
        cosmetic = {
            "id": "fw2-cosmetic-comment",
            "tier": TIER_LEDGERS,
            "file": "law.py",
            "anchor": "# the law's own edge",
            "replacement": "# the law's own edge (cosmetic)",
            "fault": "a comment drifted",
            "law": "the pin owns the edge",
            "instrument": firmware_instrument(pin, law),
        }
        verdict = census([cosmetic], tmp, verbose=False)
        check(
            "fw2-survivor-detected",
            verdict["survivors"] == [cosmetic["id"]] and verdict["integrity_ok"],
            "a fault the battery still passed was reported as a SURVIVOR — "
            "the census refuses to call that green",
        )

        # Row 3 — the anchor law: a drifted tree aborts, untouching.
        drifted = {
            "id": "fw3-anchor-gone",
            "tier": TIER_LEDGERS,
            "file": "law.py",
            "anchor": "# this anchor does not exist",
            "replacement": "# patched",
            "fault": "nothing — the anchor is absent",
            "law": "the pin owns the edge",
            "instrument": firmware_instrument(pin, law),
        }
        verdict = census([drifted], tmp, verbose=False)
        check(
            "fw3-anchor-unique",
            verdict["errors"] and verdict["killed"] == 0 and law.read_bytes() == pristine,
            "an anchor matching zero times aborted the mutant loudly and never guessed",
        )

        # Row 4 — the baseline law: a red baseline skips the kills.
        always_red = tmp / "always_red_battery.py"
        always_red.write_text("raise SystemExit(1)\n", encoding="utf-8")
        red_mutant = {
            "id": "fw4-under-a-red-battery",
            "tier": TIER_LEDGERS,
            "file": "law.py",
            "anchor": "LIMIT = 10",
            "replacement": "LIMIT = 11",
            "fault": "the boundary moved",
            "law": "the pin owns the edge",
            "instrument": ["python3", str(always_red), str(law)],
        }
        verdict = census([red_mutant], tmp, verbose=False)
        check(
            "fw4-baseline-first",
            verdict["baselines_red"] and verdict["killed"] == 0,
            "a battery that was red BEFORE any fault was seeded skipped its "
            "mutants — kills against a red battery prove nothing",
        )

        # Row 5 — the timeout law: a wedged instrument is a red row.
        wedged = tmp / "wedged_battery.py"
        wedged.write_text("import time\ntime.sleep(30)\n", encoding="utf-8")
        global_ledger_timeout = LEDGER_TIMEOUT_S
        wedged_mutant = {
            "id": "fw5-wedged-instrument",
            "tier": TIER_LEDGERS,
            "file": "law.py",
            "anchor": "LIMIT = 10",
            "replacement": "LIMIT = 11",
            "fault": "the boundary moved",
            "law": "the pin owns the edge",
            "instrument": ["python3", str(wedged), str(law)],
        }
        # The firmware proves the timeout class quickly: monkeypatch the
        # ledger timeout down to one second (the live tiers keep their
        # real budgets; this row only proves the branch exists).
        globals()["LEDGER_TIMEOUT_S"] = 1
        try:
            verdict = census([wedged_mutant], tmp, verbose=False)
        finally:
            globals()["LEDGER_TIMEOUT_S"] = global_ledger_timeout
        check(
            "fw5-timeout-red",
            bool(verdict["errors"]) and verdict["killed"] == 0,
            "a wedged instrument ended as a TIMEOUT row — a red verdict, never a silent hang",
        )

        # Row 6 — the kill-attribution law: a mutant that breaks the
        # BUILD never reached its instrument. The compiler's red is not
        # the battery's red, and the census must refuse to count it.
        # The fake instrument is green on the pristine law (so the
        # baseline-first law passes it) and answers cargo's own
        # build-failure shape only once the fault is seeded.
        compiler_red = tmp / "compiler_red_battery.py"
        compiler_red.write_text(
            "import sys\n"
            "text = open(sys.argv[1], encoding='utf-8').read()\n"
            "if 'LIMIT = 11' in text:\n"
            '    print("error: could not compile `zyntralium` (bin \\"zyntralium\\") '
            'due to 1 previous error")\n'
            "    raise SystemExit(101)\n"
            "print('pin OK: the boundary reads 10')\n",
            encoding="utf-8",
        )
        unviable_mutant = {
            "id": "fw6-build-broken",
            "tier": TIER_BATTERY,
            "file": "law.py",
            "anchor": "LIMIT = 10",
            "replacement": "LIMIT = 11",
            "fault": "the boundary moved in a way the compiler rejects",
            "law": "the pin owns the edge",
            "instrument": ["python3", str(compiler_red), str(law)],
        }
        verdict = census([unviable_mutant], tmp, verbose=False)
        check(
            "fw6-unviable-not-a-kill",
            verdict["killed"] == 0
            and bool(verdict["errors"])
            and any("unviable mutant" in e for e in verdict["errors"])
            and verdict["integrity_ok"],
            "a mutant that broke the build was classified UNVIABLE — the "
            "compiler's red was never counted as the instrument's kill",
        )

    total = 6
    if passed == total:
        print(
            f"self-test: OK — {passed}/{total} rows, the census engine's own "
            "laws hold (kill, survivor, anchor, baseline, timeout, attribution)"
        )
        return 0
    fail(f"self-test: {total - passed} of {total} rows failed")
    return 1


if __name__ == "__main__":
    sys.exit(main())
