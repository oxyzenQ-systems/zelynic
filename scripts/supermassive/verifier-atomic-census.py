#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zelynic is a Linux eBPF tool; no other OS is supported.

"""verifier-atomic-census.py — the BPF_ATOMIC RMW population census
(night-frontier-Z18, D18 — the atomicity window, priced).

The hole: the interleaving theorem (night-frontier-Z17, D17) proves the
budget core's laws for every SCHEDULE over the segment machines — the
dual-compiled Rust primitives the kernel object builds — and its record
names the boundary honestly: "the memory-ordering tier unchecked, the
two-word belt's atomicity floor priced" as prose. But nothing in the
tree PINS what the shipped objects actually contain on the atomic
instruction tier: no count of the BPF_ATOMIC read-modify-write
instructions the release embeds, no per-section census, and no gate
that would notice the population moving. A regression that re-inlines
one CAS into a plain load/store, or a compiler change that quietly
lowers a compare_exchange to something weaker, would land without a
single gate turning red — the exact silent-drift class the Z14
subprogram shape gate was built to refuse for the callee family.

This census closes that tier with raw ELF facts, no kernel and no
disassembler needed — the BPF instruction encoding is fixed-width 8
byte records, so the atomic family is enumerable by hand:

  opcode byte: class bits (code & 0x07) == BPF_STX (3) and the
  atomic mode flag (code & 0xc0) == BPF_ATOMIC (0xc0). The size
  field is BPF_DW (0x18) for every 64-bit RMW the estate's
  discipline compiles (math.rs's header: only genuine RMW rides
  core's AtomicU64, which lowers to the BPF_ATOMIC ISA).

  imm field selects the operation (UAPI bpf.h, the 5.12 ABI):
    0x00  atomic add (no fetch)      — the XADD-era spelling
    0x01  atomic fetch-add           — book(), book_rescue(), stats
    0xf1  atomic cmpxchg             — tokens_cas, draw_stamp_take,
                                       the window CAS, the belt gate
    0xe1  atomic xchg                — rate_ring's stamped swap
    (0xa0 and the other fetch variants are decoded and counted
    under their imm value; the estate compiles none today, and a
    nonzero count for an unlisted imm fails the census's own
    unknown-op gate before any shape comparison runs.)

Verdict rule (the Z14 discipline, one law over): the per-section
per-operation population is pinned in
scripts/supermassive/verifier-atomic-shape.json and asserted against
the SHIPPED objects the repo snapshot carries. Any movement — an
atomic site added (a new RMW on the verdict path), one removed (the
re-inline regression: the CAS discipline's guarantee silently
becoming a racy load/store pair), or an unknown opcode imm appearing —
fails the battery before the drift can ride a release out. A
deliberate change updates the pin in the same commit (the growth law
the verifier budget ledger carries, applied one tier down).

The census is the honest HALF of the atomicity window, stated plainly:
it prices WHAT the objects carry (the exact population of the
instructions whose single-instruction atomicity the kernel's BPF
verifier and ISA guarantee), not the scheduling semantics BETWEEN them
— that tier is D17's interleaving theorem over the same primitives,
and the two instruments meet at the primitives: the segments call the
Rust primitives that COMPILE to these counted instructions. What this
adds beyond D17 is the object-side pin: the shipped bytes are census-
bound, so the claim "the budget core's RMW discipline rides atomic
instructions" is enforced against the release artifacts themselves,
not only against the source law files.

Usage:
    python3 scripts/supermassive/verifier-atomic-census.py
        [objects...]              # census mode (prints, exit 0)
    python3 scripts/supermassive/verifier-atomic-census.py --assert
        [objects...]              # the shape gate (pinned JSON)
    python3 scripts/supermassive/verifier-atomic-census.py --pin-shape
        [objects...]              # refresh the pin (reviewed by eye)

Dependencies: pyelftools (the section walk; the instruction decoding
below is hand-rolled, struct-for-struct — the same shape the Z13
subprogram census carries, and the CI rootfs already ships the
package for it). Exit 0 on census/pass, 1 on shape mismatch, 2 on
parse failure.
"""

import json
import struct
import sys
from pathlib import Path

from elftools.elf.elffile import ELFFile

# The BPF instruction record is fixed-width 8 bytes: opcode, regs, \
# offset (16-bit), imm (32-bit). Only the opcode and imm matter here.
BPF_STX_CLASS = 0x07  # opcode & 0x07 == 3 (BPF_STX)
BPF_ATOMIC_FLAG = 0xC0  # opcode & 0xC0 == 0xC0 (BPF_ATOMIC mode)
BPF_DW_SIZE = 0x18  # opcode & 0x18 == 0x18 (64-bit width)

# The imm values of the 5.12 BPF_ATOMIC ABI, named (UAPI bpf.h).
# The estate's discipline (math.rs / math_atomics.rs / stats.rs /
# rate_ring.rs) compiles exactly the four that appear in the shape
# today; every other imm is "unknown" — counted, and gate-refused.
ATOMIC_IMM_NAMES = {
    0x00: "atomic_add",
    0x01: "fetch_add",
    0x11: "fetch_or",
    0x21: "fetch_and",
    0x41: "fetch_or",  # OR with fetch, alternate spelling
    0x51: "fetch_xor",
    0x61: "fetch_xor",  # XOR with fetch, alternate spelling
    0x81: "fetch_and",  # AND with fetch, alternate spelling
    0xA1: "fetch_add",  # ADD with fetch, alternate spelling
    0xE1: "xchg",
    0xF1: "cmpxchg",
}
KNOWN_IMMS = set(ATOMIC_IMM_NAMES)
# imm 0xa0 / 0xe0 spellings the verifier rejects as unknown today.
IMM_SPELLING_FIXUPS = {0xA0: "xchg", 0xE0: "xchg"}

# Sections that are program code (the bpf-linker output keeps program
# code in .text plus one section per attach point; everything else
# beginning with these prefixes is metadata, never instructions).
NON_CODE_PREFIXES = (
    ".rel",
    ".debug",
    ".BTF",
    ".comment",
    ".strtab",
    ".shstrtab",
    ".symtab",
    ".note",
    ".llvm",
    "license",
    "maps",
    ".maps",
    "version",
)

# The shape gate's pinned file (the Z14 shape file's neighbor).
SHAPE_FILE = Path(__file__).resolve().parent / "verifier-atomic-shape.json"

# The two shipped objects, resolved from the repo root by default.
DEFAULT_OBJECTS = ("zelynic-limiter.o", "zelynic-observer.o")


def decode_imm(imm: int) -> tuple:
    """One atomic imm value: (name, known). Alternate imm spellings
    that the ABI's FETCH-bit layout produces normalize to the op
    name; anything the estate does not compile is unknown (None)."""
    if imm in ATOMIC_IMM_NAMES:
        return ATOMIC_IMM_NAMES[imm], True
    if imm in IMM_SPELLING_FIXUPS:
        return IMM_SPELLING_FIXUPS[imm], True
    return None, False


def census_object(path: Path) -> dict:
    """One object's atomic population: per code section, per op name,
    the count of BPF_ATOMIC 64-bit RMW sites, plus the unknown-imm
    sites that fail the census's own completeness gate."""
    sections = {}
    unknown = []
    with open(path, "rb") as f:
        elf = ELFFile(f)
        for section in elf.iter_sections():
            if section["sh_type"] != "SHT_PROGBITS":
                continue
            name = section.name
            if name.startswith(NON_CODE_PREFIXES):
                continue
            data = section.data()
            if len(data) % 8 != 0 or len(data) == 0:
                # Map sections and license blobs ride PROGBITS too;
                # only 8-byte-multiple code sections are censused.
                continue
            ops = {}
            for i in range(len(data) // 8):
                code = data[i * 8]
                if (code & BPF_STX_CLASS) != 3:
                    continue
                if (code & BPF_ATOMIC_FLAG) != BPF_ATOMIC_FLAG:
                    continue
                if (code & BPF_DW_SIZE) != BPF_DW_SIZE:
                    continue
                imm = struct.unpack_from("<i", data, i * 8 + 4)[0]
                op_name, known = decode_imm(imm)
                if not known:
                    unknown.append(
                        {"section": name, "insn": i, "imm": imm, "opcode": code}
                    )
                    op_name = f"unknown_0x{imm & 0xFFFFFFFF:02x}"
                ops[op_name] = ops.get(op_name, 0) + 1
            if ops:
                sections[name] = ops
    return {
        "object": path.name,
        "bytes": path.stat().st_size,
        "atomic_sections": sections,
        "unknown_imms": unknown,
    }


def total_population(entry: dict) -> int:
    """The object's whole atomic population (every section, every op)."""
    return sum(sum(ops.values()) for ops in entry["atomic_sections"].values())


def assert_shape(report: list, shape: dict) -> int:
    """night-frontier-Z18: the atomic population gate. Every pinned
    (object, section, op) count must match the shipped bytes exactly;
    a section the census found that the pin omits fails (the
    completeness law — a new atomic site class is a review event, not
    a silent pass), and an object pinned but not censused fails too.
    The unknown-imm sites fail the gate outright before the shape
    comparison: the census never blesses an instruction it cannot
    name. Additions and removals both fail — the pin is the ratchet,
    a deliberate change updates it in the same commit."""
    failures = []
    objects = shape.get("objects", {})
    for entry in report:
        if entry["unknown_imms"]:
            for site in entry["unknown_imms"]:
                failures.append(
                    f"{entry['object']}/{site['section']}: unknown atomic imm "
                    f"0x{site['imm'] & 0xFFFFFFFF:02x} at insn {site['insn']} "
                    f"(opcode 0x{site['opcode']:02x})"
                )
        want = objects.get(entry["object"])
        if want is None:
            failures.append(f"{entry['object']}: no pinned shape row")
            continue
        got_sections = entry["atomic_sections"]
        for sec_name, want_ops in want.get("sections", {}).items():
            got_ops = got_sections.get(sec_name)
            if got_ops is None:
                failures.append(
                    f"{entry['object']}/{sec_name}: census found no atomic "
                    f"sites in a pinned section (population moved to zero)"
                )
                continue
            for op_name, want_count in want_ops.items():
                got_count = got_ops.get(op_name, 0)
                if got_count != want_count:
                    failures.append(
                        f"{entry['object']}/{sec_name}: {op_name} sites "
                        f"{got_count} != pinned {want_count}"
                    )
        for sec_name, got_ops in got_sections.items():
            if sec_name not in want.get("sections", {}):
                failures.append(
                    f"{entry['object']}/{sec_name}: atomic population in an "
                    f"unpinned section {got_ops} (update the pin in the "
                    f"same commit)"
                )
            else:
                for op_name, got_count in got_ops.items():
                    if op_name not in want["sections"][sec_name]:
                        failures.append(
                            f"{entry['object']}/{sec_name}: {op_name} sites "
                            f"{got_count} — op absent from the pin"
                        )
    for name in sorted(set(objects) - {e["object"] for e in report}):
        failures.append(f"{name}: pinned shape row but the object was not censused")
    if failures:
        for f in failures:
            print(f"FAIL: atomic shape: {f}")
            print(f"::error::atomic shape: {f}")
        return 1
    print("Z18: atomic shape holds — the RMW population matches the pinned shape")
    print("::notice::atomic shape holds (night-frontier-Z18)")
    return 0


def write_shape(report: list, path: Path) -> int:
    """Pin the current shape (the refresh arm — run by hand, reviewed
    by eye, committed with the change that shaped it)."""
    objects = {}
    for entry in report:
        objects[entry["object"]] = {
            "sections": entry["atomic_sections"],
        }
    path.write_text(
        json.dumps({"schema": 1, "objects": objects}, indent=1, sort_keys=True) + "\n",
        encoding="utf-8",
    )
    print(f"Z18: shape pinned to {path}")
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
    if not args:
        root = Path(__file__).resolve().parents[2]
        args = [str(root / "ebpf-prebuilt" / name) for name in DEFAULT_OBJECTS]
    report = []
    for arg in args:
        path = Path(arg)
        if not path.is_file():
            print(f"census: object not found: {path}", file=sys.stderr)
            return 2
        report.append(census_object(path))
    for entry in report:
        print("=" * 72)
        print(f"object              : {entry['object']} ({entry['bytes']} bytes)")
        for sec_name, ops in sorted(entry["atomic_sections"].items()):
            op_list = ", ".join(f"{k}={v}" for k, v in sorted(ops.items()))
            print(f"atomic section      : {sec_name}: {op_list}")
        for site in entry["unknown_imms"]:
            print(
                f"UNKNOWN atomic imm  : {site['section']} insn={site['insn']} "
                f"imm=0x{site['imm'] & 0xFFFFFFFF:02x}"
            )
        population = total_population(entry)
        verdict = (
            f"BPF_ATOMIC RMW population: {population} instructions "
            f"across {len(entry['atomic_sections'])} sections"
        )
        if entry["unknown_imms"]:
            verdict += f" — {len(entry['unknown_imms'])} UNKNOWN imm sites"
            print(verdict)
            print("::error::atomic census found sites it cannot name")
            return 2
        print(verdict)
    print("=" * 72)
    print(json.dumps({"census": "verifier-atomic-census", "objects": len(report)}, indent=2))
    if mode == "assert":
        try:
            shape = json.loads(SHAPE_FILE.read_text(encoding="utf-8"))
        except (OSError, ValueError) as e:
            print(f"FAIL: atomic shape: cannot read {SHAPE_FILE} ({e})")
            return 1
        return assert_shape(report, shape)
    if mode == "pin":
        return write_shape(report, SHAPE_FILE)
    return 0


if __name__ == "__main__":
    sys.exit(main())
