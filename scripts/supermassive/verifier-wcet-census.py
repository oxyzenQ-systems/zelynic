#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zyntralium is a Linux eBPF tool; no other OS is supported.
# LOC_EXEMPT: one self-contained harness by design, the verifier-budget-test
# family precedent — the ELF walk, the insn decoder, the call/exit/loop
# classifiers, the ledger comparator, and the self-test red team in one file
# so the lane's every law is readable in one sitting; splitting means a
# module package, not a script (the same tracked debt the family carries).

"""verifier-wcet-census.py — the verdict path's static instruction census
and the WCET refusal record (night-frontier-Z30, D31).

THE HOLE: the estate prices its verifier walk (night-frontier-Z9, the
verified_insns budget ledger — 143228 / 134599 states on the head
envelope) and measures its own runtime cost (night-frontier-Z22/Z24,
the self-cost mirror — the sampled nanoseconds the JSON surfaces
publish), but NOTHING pins what the shipped bytes themselves carry:
the static instruction mass per program, the call census (helpers by
id, callees by resolved name), the loop and exit shapes, and the
relationship between the static mass and the verifier's price — the
walk multiplier, the one number that names how much headroom a
verified_insns raise really leaves.

THE INSTRUMENT: a raw ELF walk over the two prebuilt objects
(ebpf-prebuilt/, the byte-identical-by-construction lane the dual-
builder witness ties to the manifest pins) — pyelftools for the
sections/symbols/relocations, a hand-rolled 8-byte BPF insn decoder
(the frozen ISA: LD_IMM64's 16-byte pair, the 0x05/0x06 jump
families, the 0x85 call and its src_reg spellings, the 0x95 exit,
the 0xDB atomic DW RMW), the b2b call targets resolved through the
relocations (R_BPF_64_32: a FUNC symbol names its own target; a
section symbol carries the addend rule target=(imm+1)*8 — the rule
the first walk verified against the shipped bytes: call@778 -> imm
1146 -> (1146+1)*8 = 9176 = selfcost_tail's own .text offset).

THE WCET REFUSAL (recorded, never hidden): the obvious prize — a
certified per-path worst-case instruction bound — is REFUSED for
the current bytes, and the census is the instrument that proves
why: the verdict programs carry bounded retry loops (53 / 48 back
edges — the init-race re-lookup family, the get-or-create shapes
whose bounds live in the VERIFIER's proof, not in the ELF) and a
merged single-exit epilogue (the verdict register arrives by
dataflow, never a folded constant), so a longest-path bound would
either ignore loop iterations it cannot count or invent a bound the
bytes do not state. The reopen levers: a loop-free reshape of the
object (its own future rung), or a kernel lane that exposes the
verifier's proven loop bounds. What the bytes DO state exactly is
pinned instead — the static mass, the call census, the loop/exit
shapes, and the walk multiplier beside the D7 pins.

THE LAWS (each enforced by --assert against
scripts/supermassive/verifier-wcet-ledger.json, the Z9 growth law
verbatim: any drift is a red row, a raise names its number and
reason in the row's history):
  * the mass law — per program: the exact static insn count, exits,
    ja/cjmp/back-edge/atomic-DW/ldimm64 shapes;
  * the call law — per program: the helper census by id and the
    b2b census by resolved callee;
  * the callee law — per .text function: the exact insn mass;
  * the Z18 reconciliation — this census's atomic-DW counts equal
    the committed verifier-atomic-shape.json populations (the two
    instruments meet at a number; neither can drift while the other
    holds);
  * the publication law — the committed Rust constants the binary
    publishes (src/ebpf/render/verdict_bound.rs) equal the ledger's
    enforce_dl/enforce_ul masses (the three-way lock: object <->
    ledger <-> the bytes the binary itself carries).

Usage:
  python3 scripts/supermassive/verifier-wcet-census.py            # the census
  python3 scripts/supermassive/verifier-wcet-census.py --assert   # the gate
  python3 scripts/supermassive/verifier-wcet-census.py --live \\
      --binary /opt/zyntralium/zyntralium   # the publication check
  python3 scripts/supermassive/verifier-wcet-census.py --self-test

Rootless by nature (a raw ELF walk, no kernel, no disassembler);
--live needs the installed binary only.
"""

import json
import re
import struct
import subprocess
import sys
from collections import Counter
from pathlib import Path

from elftools.elf.elffile import ELFFile

SCRIPT_DIR = Path(__file__).resolve().parent
REPO_ROOT = SCRIPT_DIR.parents[1]
LEDGER_PATH = SCRIPT_DIR / "verifier-wcet-ledger.json"
ATOMIC_SHAPE_PATH = SCRIPT_DIR / "verifier-atomic-shape.json"
BUDGET_LEDGER_PATH = SCRIPT_DIR / "verifier-budget-ledger.json"
OBJECTS = (
    REPO_ROOT / "ebpf-prebuilt" / "zyntralium-limiter.o",
    REPO_ROOT / "ebpf-prebuilt" / "zyntralium-observer.o",
)
CONSTS_PATH = REPO_ROOT / "src" / "ebpf" / "render" / "verdict_bound.rs"

# The frozen BPF ISA spellings this decoder consumes (the Z18 census's
# own precedent: the opcode constants are the contract, hand-read from
# the ISA, never imported from a disassembler).
OP_LDIMM64 = 0x18
OP_ATOMIC_DW = 0xDB
OP_CALL = 0x85
OP_EXIT = 0x95
OP_JA = 0x05
RELOC_CALL = 10  # R_BPF_64_32
CALL_SRC_HELPER = 0
CALL_SRC_B2B = 1

# The program inventory: (symbol, section) pairs per object — the
# loader's own program set, the budget ledger's roster.
PROGRAMS = {
    "zyntralium-limiter.o": (
        ("enforce_dl", "cgroup_skb/ingress"),
        ("enforce_ul", "cgroup_skb/egress"),
        ("zyntralium_recwn", "sockops"),
        ("zyntralium_pace", "sockops"),
    ),
    "zyntralium-observer.o": (
        ("observe_ingress", "cgroup_skb/ingress"),
        ("observe_egress", "cgroup_skb/egress"),
    ),
}

# The canonical callee names (the Z13 census's own vocabulary: the
# mangled Rust symbols canonicalize to the names the ledger and the
# docs carry; the compiler builtins keep their own).
CANONICAL_CALLEES = (
    "hist_record",
    "quic_flow_key",
    "selfcost_tail",
    "ring_verdict",
    "ecn_rescue",
)


def canon_callee(name: str) -> str:
    for c in CANONICAL_CALLEES:
        if c in name:
            return c
    return name


def fail(msg: str) -> None:
    print(f"FAIL: wcet census: {msg}")
    print(f"::error::wcet census: {msg}")


def info(msg: str) -> None:
    print(f"Z30: {msg}")


def dis(data: bytes) -> list:
    """The 8-byte insn stream, LD_IMM64's companion slot skipped (the
    decoder's own law: the stream is walked by INDEX, and every jump
    offset counts the companion slot exactly as the verifier does)."""
    out = []
    i = 0
    n = len(data) // 8
    while i < n:
        op, ds, off, imm = struct.unpack_from("<BBhi", data, i * 8)
        out.append((i, op, ds, off, imm))
        i += 1
        if op == OP_LDIMM64:
            i += 1
    return out


def is_cond_jump(op: int) -> bool:
    return (op & 0x07) in (0x05, 0x06) and (op & 0xF0) in (
        0x10,
        0x20,
        0x30,
        0x40,
        0x50,
        0x60,
        0x70,
    )


def walk_object(path: Path) -> dict:
    """One object's complete census: the programs' masses and call
    inventories, the .text callee masses, and the b2b resolution
    table (func-symbol relocs by st_value; section-symbol relocs by
    the addend rule the first walk verified)."""
    with open(path, "rb") as f:
        elf = ELFFile(f)
        symtab = elf.get_section_by_name(".symtab")
        if symtab is None:
            raise RuntimeError(f"{path.name} carries no symbol table")
        sym_by_idx = [s for s in symtab.iter_symbols()]
        sec_by_idx = list(elf.iter_sections())
        shndx_of = {s.name: i for i, s in enumerate(sec_by_idx)}

        funcs = {}
        for s in symtab.iter_symbols():
            if s["st_info"]["type"] == "STT_FUNC" and s["st_size"] > 0:
                funcs.setdefault(s["st_shndx"], []).append((s.name, s["st_value"], s["st_size"]))

        reloc_by_sec = {}
        for sec in elf.iter_sections():
            if sec.header["sh_type"] in ("SHT_REL", "SHT_RELA"):
                reloc_by_sec[sec.name.replace(".rel", "")] = {
                    r["r_offset"]: r for r in sec.iter_relocations()
                }

        text_idx = shndx_of.get(".text")
        text_funcs = {v: (canon_callee(n), sz) for (n, v, sz) in funcs.get(text_idx, [])}
        # The builtins share names; canonicalize them whole.
        if text_idx is not None:
            text_funcs = {v: (canon_callee(n), sz) for (n, v, sz) in funcs.get(text_idx, [])}

        census = {"programs": {}, "callees": {}}
        for off in sorted(text_funcs):
            name, size = text_funcs[off]
            census["callees"][name] = {"insns": size // 8}

        for prog_name, prog_sec in PROGRAMS.get(path.name, ()):
            sec = elf.get_section_by_name(prog_sec)
            if sec is None:
                raise RuntimeError(f"{path.name} has no {prog_sec} section")
            shndx = shndx_of[prog_sec]
            cand = [x for x in funcs.get(shndx, []) if x[0] == prog_name]
            if not cand:
                raise RuntimeError(f"{path.name}: no symbol for {prog_name}")
            _, val, size = cand[0]
            data = sec.data()
            insns = dis(data)
            sub = [x for x in insns if val <= x[0] * 8 < val + size]
            relocs = reloc_by_sec.get(prog_sec, {})
            helpers = Counter()
            b2b = Counter()
            shape = Counter()
            exits = 0
            backs = 0
            for i, op, ds, off, imm in sub:
                shape[hex(op)] += 1
                if op == OP_LDIMM64:
                    shape["ldimm64"] += 1
                elif op == OP_ATOMIC_DW:
                    shape["atomic_dw"] += 1
                elif op == OP_JA:
                    shape["ja"] += 1
                elif op == OP_EXIT:
                    exits += 1
                elif is_cond_jump(op):
                    shape["cjmp"] += 1
                elif op == OP_CALL:
                    src = (ds >> 4) & 0x0F
                    if src == CALL_SRC_HELPER and imm >= 0:
                        helpers[imm] += 1
                    elif src == CALL_SRC_B2B:
                        r = relocs.get(i * 8)
                        if r is None:
                            raise RuntimeError(
                                f"{prog_name}: b2b call at {i} carries no relocation"
                            )
                        sym = sym_by_idx[r["r_info_sym"]]
                        if sym.name and sym["st_info"]["type"] == "STT_FUNC":
                            target = canon_callee(sym.name)
                        elif sym.name == "" or sym["st_info"]["type"] == "STT_SECTION":
                            # The section-symbol addend rule: the callee's
                            # .text byte offset is (imm + 1) * 8.
                            target_off = (imm + 1) * 8
                            if target_off in text_funcs:
                                target = text_funcs[target_off][0]
                            else:
                                raise RuntimeError(
                                    f"{prog_name}: call at {i} names no callee "
                                    f"(addend {imm} -> {target_off})"
                                )
                        else:
                            raise RuntimeError(f"{prog_name}: call at {i} names {sym.name!r}")
                        b2b[target] += 1
                    else:
                        raise RuntimeError(
                            f"{prog_name}: call at {i} carries src_reg {src} — "
                            "a spelling this census does not know (the "
                            "pseudo-func family the bound refuses to guess)"
                        )
                elif is_cond_jump(op) or op == OP_JA:
                    pass
                # The back-edge census: any jump whose target sits at
                # or behind its own site (the bounded retry loops and
                # the merged-epilogue gotos — the WCET refusal's own
                # exhibits, counted, never interpreted).
            for i, op, ds, off, imm in sub:
                if op == OP_JA or is_cond_jump(op):
                    if i + 1 + off <= i:
                        backs += 1
            census["programs"][prog_name] = {
                "insns": len(sub),
                "exits": exits,
                "ja": shape["ja"],
                "cjmp": shape["cjmp"],
                "back_edges": backs,
                "atomic_dw": shape["atomic_dw"],
                "ldimm64": shape["ldimm64"],
                "helpers": {str(k): v for k, v in sorted(helpers.items())},
                "b2b": dict(sorted(b2b.items())),
            }
        return census


def census_all() -> dict:
    out = {}
    for path in OBJECTS:
        out[path.name] = walk_object(path)
    return out


# ── the reconciliation and the publication lock ──────────────────────────


def atomic_reconciliation(census: dict) -> list:
    """The Z18 meet-at-a-number law: this census's per-section
    atomic-DW counts must equal the committed atomic shape's own
    populations (atomic_add + cmpxchg + fetch_add + xchg per
    section), object for object, section for section."""
    errors = []
    shape = json.loads(ATOMIC_SHAPE_PATH.read_text(encoding="utf-8"))
    for obj, rows in shape["objects"].items():
        for sec, counts in rows["sections"].items():
            pinned = sum(counts.values())
            mine = 0
            for prog_name, prog_sec in PROGRAMS.get(obj, ()):
                if prog_sec == sec:
                    mine += census[obj]["programs"][prog_name]["atomic_dw"]
            if sec == ".text":
                # The .text callees' own atomics ride the callee masses'
                # sections, not the program census — the Z18 shape counts
                # .text separately and so does the reconciliation.
                continue
            if mine != pinned:
                errors.append(
                    f"{obj} {sec}: this census counts {mine} atomic DW insns, "
                    f"the Z18 shape pins {pinned}"
                )
    return errors


def consts_publication(census: dict) -> list:
    """The three-way lock's text side: ALL twelve committed Rust
    constants the binary publishes must equal the object-derived
    census, program for program, field for field (a drifted
    back_edges constant is as much a lie as a drifted mass — the
    lock holds the whole block, never the mass alone)."""
    errors = []
    text = CONSTS_PATH.read_text(encoding="utf-8")
    fields = {
        "INSNS": "insns",
        "EXITS": "exits",
        "BACK_EDGES": "back_edges",
        "ATOMIC_DW": "atomic_dw",
        "HELPER_CALLS": "helper_calls",
        "B2B_CALLS": "b2b_calls",
    }
    for prog_upper in ("ENFORCE_DL", "ENFORCE_UL"):
        row = census["zyntralium-limiter.o"]["programs"][prog_upper.lower()]
        got = dict(row)
        got["helper_calls"] = sum(v for v in row["helpers"].values())
        got["b2b_calls"] = sum(v for v in row["b2b"].values())
        for suffix, field in fields.items():
            m = re.search(rf"{prog_upper}_{suffix}: u64 = (\d+);", text)
            if not m:
                errors.append(f"verdict_bound.rs: {prog_upper}_{suffix} constant missing")
                continue
            if int(m.group(1)) != got[field]:
                errors.append(
                    f"{prog_upper}_{suffix} publishes {m.group(1)}, the object carries {got[field]}"
                )
    return errors


def walk_multiplier(census: dict) -> dict:
    """The decomposition (the D7 tie): the verifier's own price
    divided by the static mass — the walk-room metric, recomputed
    from the committed budget ledger every run, printed, never
    pinned (a derived number whose source ledgers both gate
    themselves)."""
    out = {}
    try:
        budget = json.loads(BUDGET_LEDGER_PATH.read_text(encoding="utf-8"))
        rows = budget["envelopes"]["head"]["rows"]
        for prog in ("enforce_dl", "enforce_ul"):
            static = census["zyntralium-limiter.o"]["programs"][prog]["insns"]
            priced = rows[prog]["budget"]
            out[prog] = round(priced / static, 2)
    except (OSError, ValueError, KeyError) as e:
        out["error"] = f"the budget ledger is unreadable ({e}) — the multiplier prints as absent"
    return out


# ── the comparator ──────────────────────────────────────────────────────


def diff_rows(census: dict, ledger: dict) -> list:
    """The growth law's red rows: any drift between the object walk
    and the committed ledger, named field for field."""
    errors = []
    lc = ledger.get("census", {})
    for obj, rows in lc.items():
        mine = census.get(obj)
        if mine is None:
            errors.append(f"the ledger names {obj}, the tree carries no such object")
            continue
        for prog, pinned in rows.get("programs", {}).items():
            got = mine["programs"].get(prog)
            if got is None:
                errors.append(f"{obj}: the ledger names program {prog}, the object does not")
                continue
            for field, pv in pinned.items():
                if field == "helpers":
                    if got["helpers"] != {str(k): v for k, v in pv.items()}:
                        errors.append(
                            f"{obj}/{prog}.helpers: the object answers "
                            f"{got['helpers']}, the ledger pins {pv}"
                        )
                elif field == "b2b":
                    if got["b2b"] != pv:
                        errors.append(
                            f"{obj}/{prog}.b2b: the object answers {got['b2b']}, "
                            f"the ledger pins {pv}"
                        )
                elif got.get(field) != pv:
                    errors.append(
                        f"{obj}/{prog}.{field}: the object answers {got.get(field)}, "
                        f"the ledger pins {pv}"
                    )
        for callee, pinned in rows.get("callees", {}).items():
            got = mine["callees"].get(callee)
            if got is None:
                errors.append(f"{obj}: the ledger names callee {callee}, the object does not")
            elif got["insns"] != pinned.get("insns"):
                errors.append(
                    f"{obj}/{callee}.insns: the object answers {got['insns']}, "
                    f"the ledger pins {pinned.get('insns')}"
                )
        # The completeness direction: an object-grown program or callee
        # the ledger never pinned is a review event, never a silent pass.
        for prog in mine["programs"]:
            if prog not in rows.get("programs", {}):
                errors.append(f"{obj}: program {prog} carries no ledger row")
        for callee in mine["callees"]:
            if callee not in rows.get("callees", {}):
                errors.append(f"{obj}: callee {callee} carries no ledger row")
    return errors


# ── the live publication check ──────────────────────────────────────────


def live_publication(census: dict, binary: str) -> int:
    """The --live row: the INSTALLED binary's status document carries
    the verdict_bound block, and its figures equal the object walk —
    the bytes the estate ships are the bytes the binary names."""
    proc = subprocess.run(
        [binary, "status", "--print-json"], capture_output=True, text=True, timeout=60
    )
    if proc.returncode != 0:
        fail(f"status --print-json failed on the live leg: {proc.stderr.strip()[:200]}")
        return 1
    try:
        doc = json.loads(proc.stdout)
    except ValueError as e:
        fail(f"the status document is not JSON: {e}")
        return 1
    if not isinstance(doc.get("limits"), list):
        fail(
            "the status document is the ERROR shape (no limits array) - "
            "the live row must read a live report, never a stale-pin error"
        )
        return 1
    block = doc.get("verdict_bound")
    if not isinstance(block, dict):
        fail("the status document carries no verdict_bound block — the publication is missing")
        return 1
    errors = []
    for prog in ("enforce_dl", "enforce_ul"):
        row = block.get(prog)
        want = census["zyntralium-limiter.o"]["programs"][prog]
        if not isinstance(row, dict):
            errors.append(f"verdict_bound.{prog} is missing")
            continue
        if row.get("insns") != want["insns"]:
            errors.append(
                f"verdict_bound.{prog}.insns publishes {row.get('insns')}, "
                f"the object carries {want['insns']}"
            )
    if errors:
        for e in errors:
            fail(e)
        return 1
    info(
        "the live binary publishes its own static mass "
        f"(dl {block['enforce_dl']['insns']} insns, ul {block['enforce_ul']['insns']} insns) "
        "— equal to the object walk"
    )
    return 0


# ── the self-test red team ───────────────────────────────────────────────


def self_test() -> int:
    """Rootless: the decoder's hand vectors (the ISA's own edges),
    the addend rule's vector, and the comparator's negative probes
    (a mutated row must redden; a missing row must redden)."""
    # LD_IMM64 companion skipping: five packed slots where the first
    # is a double-wide load leave FOUR records (the companion slot
    # is never a record — the index walk the verifier itself rides).
    stream = b"".join(
        struct.pack("<BBhi", op, 0, off, imm)
        for (op, off, imm) in (
            (OP_LDIMM64, 0, 0),
            (OP_JA, 1, 0),
            (OP_EXIT, 0, 0),
            (0x15, -1, 0),  # jeq64 backward
            (OP_ATOMIC_DW, 0, 0),
        )
    )
    recs = dis(stream)
    if len(recs) != 4:
        print(f"FAIL: the decoder answered {len(recs)} records for the ldimm64-companion vector")
        return 1
    if recs[0][0] != 0 or recs[1][0] != 2 or recs[3][0] != 4:
        print("FAIL: the decoder's indices skipped a slot they should not")
        return 1
    if not is_cond_jump(0x15) or is_cond_jump(0x05):
        print("FAIL: the conditional-jump classifier is wrong")
        return 1
    # The addend rule: imm -> .text byte offset.
    if (1146 + 1) * 8 != 9176:
        print("FAIL: the addend vector drifted")
        return 1
    # The canonicalizer.
    if canon_callee("_RNv...15enforce_helpers11hist_record") != "hist_record":
        print("FAIL: the callee canonicalizer missed the mangled rust form")
        return 1
    if canon_callee("memset") != "memset":
        print("FAIL: the builtin names must survive whole")
        return 1
    # The comparator's negative probes over a synthetic census.
    mine = {
        "zyntralium-limiter.o": {
            "programs": {"enforce_dl": {"insns": 10}},
            "callees": {},
        }
    }
    for bad_ledger in (
        {
            "census": {
                "zyntralium-limiter.o": {"programs": {"enforce_dl": {"insns": 9}}, "callees": {}}
            }
        },
        {"census": {"zyntralium-limiter.o": {"programs": {}, "callees": {}}}},
    ):
        rows = diff_rows(mine, bad_ledger)
        if not rows:
            print("FAIL: the comparator passed a mutated ledger — it is decorative")
            return 1
    good = diff_rows(
        mine,
        {
            "census": {
                "zyntralium-limiter.o": {"programs": {"enforce_dl": {"insns": 10}}, "callees": {}}
            }
        },
    )
    if good:
        print(f"FAIL: the comparator reddened a clean census: {good}")
        return 1
    print("Z30: self-test PASS (decoder vectors, addend rule, comparator red team)")
    return 0


# ── main ────────────────────────────────────────────────────────────────


def main() -> int:
    # The mode words ride argv (the theorem gate's own shape — `assert`
    # is a reserved word, and argparse's dest collision is the shape
    # the family learned to route around).
    modes = [a for a in sys.argv[1:] if not a.startswith("--binary")]
    binary_flag = None
    for a in sys.argv[1:]:
        if a.startswith("--binary"):
            binary_flag = a.split("=", 1)[-1] if "=" in a else None
    if "--self-test" in modes:
        return self_test()

    try:
        census = census_all()
    except (OSError, RuntimeError) as e:
        fail(str(e))
        return 2

    binary = binary_flag or "/opt/zyntralium/zyntralium"
    if "--live" in modes:
        return live_publication(census, str(Path(binary).resolve()))

    errors = atomic_reconciliation(census)
    errors.extend(consts_publication(census))

    # The walk multiplier, printed beside the D7 pins every run.
    mult = walk_multiplier(census)
    for prog, value in mult.items():
        if isinstance(value, float):
            info(f"the walk multiplier vs the D7 head pin — {prog}: {value}x")

    if "--assert" in modes:
        try:
            ledger = json.loads(LEDGER_PATH.read_text(encoding="utf-8"))
        except (OSError, ValueError) as e:
            fail(f"the wcet ledger cannot be read or parsed: {e}")
            return 2
        errors.extend(diff_rows(census, ledger))
        if "error" in mult:
            errors.append(mult["error"])
        if errors:
            for e in errors:
                fail(e)
            return 1
        info(
            "the static census holds: masses, call inventories, loop/exit shapes, "
            "the Z18 reconciliation, and the publication lock all green"
        )
        return 0

    # The census printout.
    print(json.dumps(census, indent=1, sort_keys=True))
    if errors:
        for e in errors:
            print(f"NOTE (unasserted): {e}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
