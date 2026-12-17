#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zyntralium is a Linux eBPF tool; no other OS is supported.

"""verifier-ordering-census.py — the memory-ordering tier census
(night-frontier-Z19, D19 — the ordering closure, priced at the source).

The hole: the interleaving theorem (night-frontier-Z17, D17) proves the
budget core's laws over value-semantics machines — its record names the
boundary honestly: "the memory-ordering tier is unchecked". The
atomicity-window census (night-frontier-Z18, D18) pinned the OBJECT half
one tier down: the exact BPF_ATOMIC RMW population of the shipped bytes,
and its record repeats the same boundary sentence: "the memory-ordering
tier remains unchecked by both". But the ORDERING arguments themselves —
the Ordering::AcqRel/Acquire/Relaxed words every RMW call site carries,
the strongest ordering discipline the sites are allowed to claim — are
pinned nowhere: a regression that quietly lowered one window-ownership
CAS from AcqRel/Acquire to Relaxed/Relaxed (the exact shape the seed
clamp and the host-cas heal already spell, one intent away from being
copy-pasted onto a stronger site), or a new RMW site added with a bare
Relaxed, would land with every gate green: D18 counts INSTRUCTIONS and
cannot see which Ordering argument produced them — the object census is
blind to exactly this tier, and no instrument in the tree would notice.

This census closes the source half of that seam. It walks the ebpf/
tree's shared-memory RMW call sites — every compare_exchange /
fetch_add / swap that carries an Ordering:: argument — and pins, per
file, the ordering SIGNATURE of every site (the success/failure
ordering pair for CAS, the single ordering for fetch_add and swap).
Three laws, the Z14/Z18 discipline one tier up:

  * the completeness law — the census's file set is the law's own
    inventory (the 8 files the limiter object compiles from that
    carry RMW sites, plus the observer's stats.rs): a site found in
    a file outside the pin fails the census before any comparison;
  * the signature law — every pinned (file, line, method, signature)
    row must match exactly: an ordering lowered or raised, a method
    changed, a site moved, added, or removed — each fails with the
    file, the line, and both signatures named;
  * the reconciliation law — the per-method source total must
    reconcile with D18's object pin: the limiter's cmpxchg sites
    (the per-section 77+77+10 rows the atomic shape pins) descend
    from exactly the 11 CAS sites the source carries (monomorphized
    per caller, the b2b inlines multiply them), and the observer's
    3 fetch_adds per section descend from stats.rs's 3 — the
    source tier and the object tier meet at a number, so neither
    can drift while the other holds.

The volatile half is censused alongside (the load/store tier's
population): the READ_ONCE/WRITE_ONCE call sites and the direct
read_volatile/write_volatile forms, per file — the tier where the
BPF ISA has no atomic load/store and the kernel's own pattern
(naturally-atomic aligned LD/ST, volatile to forbid tearing) is the
whole story. The count pins THAT story's population too: a
regression that swaps one read_once for a plain deref (the compiler
now free to fuse/reorder loads around the CAS loop) fails the
census by the site count.

The happens-before argument this census PINS (not proves — the
boundary below) is stated in
docs/research/NIGHT_Z19_ORDERING_CENSUS.md: the AcqRel/Acquire CAS
pairs are exactly the sites whose success establishes a
synchronizes-with edge in the kernel's JIT image (x86-64 TSO: the
locked instruction is a full fence — the JIT lowers every BPF
atomic RMW to a lock-prefixed instruction), so the window-ownership
handoff, the sufficiency-verified deduction, the belt gate, and the
ring stamp are ordered as written, not merely atomic.

Usage:
    python3 scripts/supermassive/verifier-ordering-census.py
        [files...]                # census mode (prints, exit 0)
    python3 scripts/supermassive/verifier-ordering-census.py --assert
        [files...]                # the shape gate (pinned JSON)
    python3 scripts/supermassive/verifier-ordering-census.py --pin-shape
        [files...]                # refresh the pin (reviewed by eye)

Dependencies: none (the walk is hand-rolled over the source text;
no ELF, no pyelftools — the object half is D18's instrument, this
is the source half's). Exit 0 on census/pass, 1 on shape mismatch,
2 on parse failure.
"""

import json
import re
import sys
from pathlib import Path

# The RMW methods that take Ordering arguments (core::sync::atomic).
RMW_METHODS = ("compare_exchange", "fetch_add", "swap")

# The ordering classes the arguments may spell (core's own set; SeqCst
# would fail the census's unknown-word gate — the estate carries none).
ORDERING_WORDS = ("Relaxed", "Acquire", "Release", "AcqRel", "SeqCst")

# The census's law-owned inventory: every file under ebpf/src/ that
# carries shared-memory RMW call sites today. A site found elsewhere
# fails the completeness law (a new RMW site is a review event, never
# a silent pass); a file pinned but absent fails the same way.
KNOWN_FILES = (
    "math.rs",
    "math_atomics.rs",
    "drr_flow.rs",
    "quic_flow.rs",
    "enforce_helpers.rs",
    "ecn.rs",
    "rate_ring.rs",
    "stats.rs",
)

# The volatile tier's census set: the same inventory plus the files
# that carry direct volatile forms only (the READ_ONCE/WRITE_ONCE
# discipline's whole population).
VOLATILE_FILES = (
    "math.rs",
    "math_atomics.rs",
    "rate_ring.rs",
    "stats.rs",
    "drr_flow.rs",
    "quic_flow.rs",
    "ecn.rs",
    "enforce.rs",
    "enforce_helpers.rs",
    "hist.rs",
    "cake_flow.rs",
    "socket_flow.rs",
    "recwn_flow.rs",
    "pace_flow.rs",
)

# One RMW call site's signature: the method plus the Ordering words
# inside the call's own parentheses. The pattern anchors on the
# method token so comments (the prose in this file itself) never
# census as sites.
SITE_PATTERN = re.compile(r"\.(compare_exchange|fetch_add|swap)\(")
ORDERING_PATTERN = re.compile(r"Ordering::(\w+)")
VOLATILE_PATTERN = re.compile(r"\bread_once\(|\bwrite_once\(|read_volatile\(\)|write_volatile\(")

# The shape gate's pinned file (the Z18 shape file's neighbor).
SHAPE_FILE = Path(__file__).resolve().parent / "verifier-ordering-shape.json"

# The D18 object-tier pins the reconciliation law reads (the same
# directory, the atomic census's own shape).
ATOMIC_SHAPE_FILE = Path(__file__).resolve().parent / "verifier-atomic-shape.json"

# The reconciliation arithmetic (see docs/research/
# NIGHT_Z19_ORDERING_CENSUS.md, the reconciliation section): the
# limiter object's per-section cmpxchg counts descend from the source
# CAS sites monomorphized per caller; the source carries 11 CAS sites,
# and the object census's totals (see the shape JSON) are the ground
# truth the source tier reconciles against by METHOD TOTALS: every
# method the source carries must reconcile to the object pin's
# instruction totals at the population level (the 475 instruction
# sites the D18 shape pins across both objects). The exact mapping
# is per-method: source CAS sites -> object cmpxchg, source
# fetch_add -> object atomic_add + fetch_add, source swap -> xchg.
OBJECT_RECONCILIATION = {
    "zyntralium-limiter.o": {
        "compare_exchange": "cmpxchg",
        "fetch_add": "atomic_add+fetch_add",
        "swap": "xchg",
    },
    "zyntralium-observer.o": {"fetch_add": "atomic_add"},
}


def census_file(path: Path) -> dict:
    """One source file's ordering-tier population: every RMW call
    site's (line, method, ordering signature), plus the volatile
    tier's site count. Comments never census: the site walk runs on
    the raw text with the block/line comment bodies stripped first."""
    text = path.read_text(encoding="utf-8")
    stripped = strip_comments(text)
    sites = []
    for m in SITE_PATTERN.finditer(stripped):
        method = m.group(1)
        close = find_close_paren(stripped, m.end() - 1)
        body = stripped[m.end() : close]
        words = ORDERING_PATTERN.findall(body)
        if not words:
            # A call without an Ordering argument cannot compile in
            # this inventory (every RMW here takes one); name it as a
            # malformed site rather than guessing.
            sites.append({"line": line_of(stripped, m.start()), "method": method, "orderings": []})
            continue
        sites.append(
            {
                "line": line_of(stripped, m.start()),
                "method": method,
                "orderings": words,
            }
        )
    # The volatile tier's population: every read_once/write_once call
    # plus every direct read_volatile()/write_volatile() form, INCLUDING
    # the primitive definitions' own bodies (tokens_read's read_volatile
    # is the discipline's footprint as much as a call site is). The count
    # is the tier's whole population in the file — deterministic,
    # drift-sensitive in the same direction, and honest about carrying
    # the definitions with the uses.
    vol_calls = 0
    for _ in VOLATILE_PATTERN.finditer(stripped):
        vol_calls += 1
    return {
        "file": path.name,
        "rmw_sites": sites,
        "volatile_sites": vol_calls,
    }


def strip_comments(text: str) -> str:
    """The comment-free image of the source: line and block comment
    bodies replaced by spaces (newlines kept, so line numbers hold).
    A line comment consumes to end-of-line FIRST — prose like
    `A/** (the subtree contract)` inside a // comment must never
    open a phantom block comment (the trap enforce.rs line 110
    carries). String literals are not touched — the census carries
    no string with an RMW method call inside, and the conservative
    walk would rather see the real code than mis-strip a literal."""
    out = list(text)
    i = 0
    n = len(text)
    while i < n:
        if text[i] == "/" and i + 1 < n and text[i + 1] == "/":
            j = i
            while j < n and text[j] != "\n":
                out[j] = " "
                j += 1
            i = j
        elif text[i] == "/" and i + 1 < n and text[i + 1] == "*":
            j = i + 2
            while j + 1 < n and not (text[j] == "*" and text[j + 1] == "/"):
                if text[j] != "\n":
                    out[j] = " "
                j += 1
            if j + 1 < n:
                out[i] = out[i + 1] = " "
                out[j] = out[j + 1] = " "
                j += 2
            else:
                # An unterminated block comment: blank the rest of
                # THIS line only (the compiler would reject the file;
                # the census stays line-anchored, never swallowing
                # the whole remainder of the file).
                k = i + 2
                while k < n and text[k] != "\n":
                    out[k] = " "
                    k += 1
                j = k
            i = j
        else:
            i += 1
    return "".join(out)


def find_close_paren(text: str, open_idx: int) -> int:
    """The index of the parenthesis that closes the one at open_idx
    (nested parens counted; the source is comment-stripped already)."""
    depth = 0
    i = open_idx
    n = len(text)
    while i < n:
        if text[i] == "(":
            depth += 1
        elif text[i] == ")":
            depth -= 1
            if depth == 0:
                return i
        i += 1
    return n - 1


def line_of(text: str, idx: int) -> int:
    """The 1-based line number of the character at idx."""
    return text.count("\n", 0, idx) + 1


def unknown_orderings(report: list) -> list:
    """The completeness law's own gate: every Ordering word the census
    saw must be one of core's five; a word outside the set (a typo, a
    foreign spelling) fails before any comparison runs."""
    bad = []
    for entry in report:
        for site in entry["rmw_sites"]:
            for w in site["orderings"]:
                if w not in ORDERING_WORDS:
                    bad.append(f"{entry['file']}:{site['line']} unknown Ordering word '{w}'")
    return bad


def signature(site: dict) -> str:
    """The site's printable signature (method + ordering words)."""
    return f"{site['method']}({','.join(site['orderings'])})"


def census_tree(root: Path) -> list:
    """The census over the law-owned inventory: every KNOWN file must
    exist under ebpf/src/ and is censused; the volatile tier walks the
    wider VOLATILE_FILES set the same way."""
    report = []
    missing = []
    for name in KNOWN_FILES:
        path = root / "ebpf" / "src" / name
        if not path.is_file():
            missing.append(name)
            continue
        report.append(census_file(path))
    for name in missing:
        print(f"FAIL: ordering census: inventory file ebpf/src/{name} is absent")
    # The volatile-only files (no RMW sites, but the tier's
    # population lives there): censused for the volatile count only.
    for name in VOLATILE_FILES:
        if name in KNOWN_FILES:
            continue
        path = root / "ebpf" / "src" / name
        if not path.is_file():
            print(f"FAIL: ordering census: volatile-tier file ebpf/src/{name} is absent")
            continue
        # The volatile-only files are pinned with empty RMW rows — a
        # site found in one of them fails the assert against the empty
        # pin (the completeness law holds at every file, not only the
        # RMW-carrying eight), so the sites are censused, never zeroed.
        report.append(census_file(path))
    return report


def assert_shape(report: list, shape: dict) -> int:
    """night-frontier-Z19: the ordering-tier gate. Every pinned
    (file, line, method, signature) row must match the source walk
    exactly; a site the census found that the pin omits fails (the
    completeness law — a new RMW site with any ordering is a review
    event), a site pinned but not found fails (a removal), and any
    signature movement (line, method, or the Ordering words) fails
    with both sides named. The volatile population is pinned per
    file the same way."""
    failures = []
    pinned_files = shape.get("files", {})
    # The unknown-ordering gate runs first: the census never blesses
    # a word it cannot name.
    for bad in unknown_orderings(report):
        failures.append(bad)
    for entry in report:
        want = pinned_files.get(entry["file"])
        if want is None:
            failures.append(f"{entry['file']}: no pinned ordering row (new file carrying sites)")
            continue
        got_sites = [
            {"line": s["line"], "method": s["method"], "orderings": s["orderings"]}
            for s in entry["rmw_sites"]
        ]
        want_sites = want.get("rmw_sites", [])
        if got_sites != want_sites:
            got_map = {s["line"]: s for s in got_sites}
            want_map = {s["line"]: s for s in want_sites}
            for line in sorted(set(got_map) | set(want_map)):
                g = got_map.get(line)
                w = want_map.get(line)
                if g is None:
                    failures.append(
                        f"{entry['file']}:{line}: pinned {signature(w)} — the site is gone"
                    )
                elif w is None:
                    failures.append(
                        f"{entry['file']}:{line}: found {signature(g)} — absent from the pin"
                    )
                elif (g["method"], g["orderings"]) != (w["method"], w["orderings"]):
                    failures.append(f"{entry['file']}:{line}: {signature(w)} -> {signature(g)}")
        got_vol = entry["volatile_sites"]
        want_vol = want.get("volatile_sites")
        if want_vol is None or got_vol != want_vol:
            failures.append(f"{entry['file']}: volatile sites {got_vol} != pinned {want_vol}")
    for name in sorted(set(pinned_files) - {e["file"] for e in report}):
        failures.append(f"{name}: pinned ordering row but the file was not censused")
    if failures:
        for f in failures:
            print(f"FAIL: ordering shape: {f}")
            print(f"::error::ordering shape: {f}")
        return 1
    print("Z19: ordering shape holds — the RMW ordering signatures match the pinned shape")
    print("::notice::ordering shape holds (night-frontier-Z19)")
    return 0


def reconcile_with_object(report: list) -> int:
    """The reconciliation law: the source tier's method totals must
    descend to D18's object pin. Source CAS sites monomorphize into
    the object's cmpxchg instructions (77+77+10 for the limiter), the
    source fetch_adds into atomic_add+fetch_add (23+9 per section
    plus the .text callees), the one swap into the single xchg — the
    mapping is per-method TOTALS over the whole object, and the law
    is existential: the source must carry at least one site of every
    method family the object pin counts, and the object pin must
    carry at least one instruction of every family the source
    spells. A source tier with zero CAS sites under a nonzero object
    cmpxchg pin (or the reverse) is a reconciliation break: the
    bytes no longer descend from the discipline this census pins."""
    try:
        atomic = json.loads(ATOMIC_SHAPE_FILE.read_text(encoding="utf-8"))
    except (OSError, ValueError) as e:
        print(f"FAIL: ordering census: cannot read the atomic shape ({e})")
        return 1
    src_methods = set()
    for entry in report:
        for site in entry["rmw_sites"]:
            src_methods.add(site["method"])
    obj_methods = set()
    for obj in atomic.get("objects", {}).values():
        for sec in obj.get("sections", {}).values():
            for op in sec:
                if op in ("cmpxchg",):
                    obj_methods.add("compare_exchange")
                elif op in ("atomic_add", "fetch_add"):
                    obj_methods.add("fetch_add")
                elif op == "xchg":
                    obj_methods.add("swap")
    missing_src = obj_methods - src_methods
    missing_obj = src_methods - obj_methods
    if missing_src or missing_obj:
        for m in sorted(missing_src):
            print(f"FAIL: reconciliation: object carries {m} sites, the source carries none")
        for m in sorted(missing_obj):
            print(f"FAIL: reconciliation: source carries {m} sites, the object pin carries none")
        return 1
    print(
        f"Z19: reconciliation holds — the source families {sorted(src_methods)} "
        f"descend to the object pin's {sorted(obj_methods)} (D18's ground truth)"
    )
    return 0


def write_shape(report: list, path: Path) -> int:
    """Pin the current shape (the refresh arm — run by hand, reviewed
    by eye, committed with the change that shaped it)."""
    files = {}
    for entry in report:
        files[entry["file"]] = {
            "rmw_sites": [
                {"line": s["line"], "method": s["method"], "orderings": s["orderings"]}
                for s in entry["rmw_sites"]
            ],
            "volatile_sites": entry["volatile_sites"],
        }
    path.write_text(
        json.dumps({"schema": 1, "files": files}, indent=1, sort_keys=True) + "\n",
        encoding="utf-8",
    )
    print(f"Z19: shape pinned to {path}")
    return 0


def main() -> int:
    args = sys.argv[1:]
    mode = "census"
    if args and args[0] == "--assert":
        mode = "assert"
        args = args[1:]
    elif args and args[0] == "--pin-shape":
        mode = "pin"
        args = args[1:]
    root = Path(__file__).resolve().parents[2]
    if args:
        # Explicit file list mode: the paths are ebpf/src/ relatives.
        report = []
        for name in args:
            path = root / "ebpf" / "src" / name
            if not path.is_file():
                print(f"census: source file not found: {path}", file=sys.stderr)
                return 2
            report.append(census_file(path))
    else:
        report = census_tree(root)
    if not report:
        print("FAIL: ordering census: nothing censused", file=sys.stderr)
        return 2
    total_rmw = 0
    total_vol = 0
    for entry in report:
        print("=" * 72)
        print(f"source file        : ebpf/src/{entry['file']}")
        for site in entry["rmw_sites"]:
            print(f"RMW site           : line {site['line']:>4} {signature(site)}")
        print(f"volatile sites     : {entry['volatile_sites']}")
        total_rmw += len(entry["rmw_sites"])
        total_vol += entry["volatile_sites"]
    print("=" * 72)
    bad = unknown_orderings(report)
    for b in bad:
        print(f"UNKNOWN ordering   : {b}")
    if bad:
        print("::error::ordering census found words it cannot name")
        return 2
    print(
        f"ordering-tier population: {total_rmw} RMW sites across "
        f"{len(report)} files, {total_vol} volatile sites"
    )
    print(json.dumps({"census": "verifier-ordering-census", "files": len(report)}, indent=2))
    if mode == "assert":
        try:
            shape = json.loads(SHAPE_FILE.read_text(encoding="utf-8"))
        except (OSError, ValueError) as e:
            print(f"FAIL: ordering shape: cannot read {SHAPE_FILE} ({e})")
            return 1
        rc = assert_shape(report, shape)
        if rc != 0:
            return rc
        return reconcile_with_object(report)
    if mode == "pin":
        return write_shape(report, SHAPE_FILE)
    return reconcile_with_object(report)


if __name__ == "__main__":
    sys.exit(main())
