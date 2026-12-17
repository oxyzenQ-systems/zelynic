<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
-->
<!-- SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial -->

# NIGHT-Z18: The Atomicity-Window Census — the record

The working record of night-frontier-Z18 (D18, the atomicity-window
census): what the rung measures, why the instrument is shaped the
way it is, the decoder validation that makes the count trustworthy,
and the honest boundary the claim carries. The ledger entry
([INNOVATIONS.md](../INNOVATIONS.md), D18) is the map; this file is
the record behind it.

## The hole this rung closes

The interleaving theorem (night-frontier-Z17, D17) proves the
budget core's laws for every SCHEDULE — but over the SEGMENT
machines in `proofs/src/`: the dual-compiled Rust primitives the
kernel object builds. Its record names the boundary honestly:
the memory-ordering tier is unchecked, the two-word belt's
atomicity floor is priced as a named residual. What no instrument
in the tree pinned is the OBJECT side of that boundary: the exact
population of BPF_ATOMIC read-modify-write instructions in the
shipped objects. A regression that re-inlined one CAS into a
plain load/store pair (the boost-38 class — the exact race the
v7 rewrite closed) would have landed with every gate green: the
parity gates hash the bytes but say nothing about what they
CONTAIN on the atomic tier, and D17's theorem would still hold
over a source tree that no longer compiles to the instructions
its model assumes. The census binds the two: the model's
primitives and the release bytes now meet at a pinned number.

## The instrument

`scripts/supermassive/verifier-atomic-census.py` — a raw ELF walk,
no kernel, no disassembler. The BPF instruction record is a
fixed-width 8-byte row (opcode, register byte, 16-bit offset,
32-bit imm), so the atomic family is enumerable by hand:

- the opcode byte's class bits (`code & 0x07 == 3`, BPF_STX) plus
  the atomic mode flag (`code & 0xc0 == 0xc0`, BPF_ATOMIC) plus
  the 64-bit width (`code & 0x18 == 0x18`) — which composes to
  exactly `0xdb`, the single opcode byte every 64-bit atomic RMW
  in the objects spells;
- the imm field selects the operation (the 5.12 UAPI ABI):
  `0x00` atomic add (the XADD-era spelling), `0x01` fetch-add,
  `0xe1` xchg, `0xf1` cmpxchg. An imm the census cannot name
  fails the walk outright — the census never blesses an
  instruction it cannot identify.

Three modes, the Z14 discipline: census (prints the population),
`--assert` (the per-section per-operation counts must match the
pinned `verifier-atomic-shape.json` — additions, removals, unknown
imms, and whole-section movements all fail), `--pin-shape` (the
reviewed refresh arm).

## The decoder validation (why the count is trustworthy)

Two independent confirmations were run before pinning:

1. **Bit arithmetic against the UAPI**: `STX(0x03) | DW(0x18) |
   ATOMIC(0xc0) = 0xdb` exactly, and the imm table matches
   include/uapi/linux/bpf.h's `BPF_FETCH` composition (`ADD|FETCH
   = 0x01`, `XCHG = 0xe0|0x01 = 0xe1`, `CMPXCHG = 0xf0|0x01 =
   0xf1`). Every counted site spells opcode byte 0xdb.
2. **A second, differently-shaped decoder**: an exact-`0xdb`
   whole-object byte scan (no class/size decomposition, opcode
   equality only) produced the same totals — and the per-section
   counts sum to the whole-object totals to the instruction
   (limiter: 59 atomic_add / 20 fetch_add / 1 xchg / 164 cmpxchg
   = .text 13/2/1/10 + ingress 23/9/0/77 + egress 23/9/0/77).

A note on capstone, recorded because it is a trap: capstone 5.0's
BPF extended mode labels every `0xdb` site `xadddw` whatever the
imm — its mnemonic table carries the pre-5.12 XADD-era reading
and ignores the imm selector. The census therefore decodes the raw
bytes itself and does not lean on any disassembler; the
cross-check pass surfaced exactly this mislabel (sites with
`imm=0xf1` reported as `xadddw`), which is also why a
disassembler-anchored design would have been weaker than the raw
walk.

## The pinned shape (2026-12-12, v80.5.1-nightly.1 objects)

```
zyntralium-limiter.o   .text              atomic_add=13 cmpxchg=10 fetch_add=2 xchg=1
                    cgroup_skb/ingress atomic_add=23 cmpxchg=77 fetch_add=9
                    cgroup_skb/egress  atomic_add=23 cmpxchg=77 fetch_add=9
                    total: 244 BPF_ATOMIC RMW instructions
zyntralium-observer.o  cgroup_skb/ingress atomic_add=3
                    cgroup_skb/egress  atomic_add=3
                    total: 6 BPF_ATOMIC RMW instructions
```

The counts' reading, tied to the source: the limiter's per-program
sections (ingress/egress, 109 sites each) are the verdict path's
whole RMW population — the window-ownership CAS family, the token
deduction CASes, the debt pair, the belt gate, the draw stamps,
the credit fetch-adds, and the booking counters; the `.text` rows
carry the shared callees (ring_verdict, ecn_rescue, quic_flow_key,
hist_record) that both enforcers reach through the b2b calls. The
observer's six sites are the four counter maps' fetch-adds plus
the two first-packet paths' bookkeeping (NIGHT-improve-29 brought
the observer onto the same ISA — the census pins it stays there).
The one `xchg` is rate_ring's stamped slot swap.

## The negative tests (the anti-gimmick record)

Three were run against the shipped bytes before the gate landed:

- **shape drift**: a pinned count moved (cmpxchg → 999) — the
  assert fails, exit 1, naming the section and the op;
- **byte mutation**: one real `0xdb/0xf1` site in `.text`
  rewritten to `0x7b` (a plain 64-bit store — the boost-38
  regression class made literal) — the assert fails with
  `cmpxchg sites 9 != pinned 10`, the exact arithmetic;
- **missing object**: exit 2, the parse-failure class.

The mutation test is the rung's own falsification story in
miniature: the gate the battery rides is the same gate that caught
a one-byte CAS removal on the real object.

## The honest boundary

The census prices WHAT the shipped objects carry — the exact
population of the instructions whose single-instruction atomicity
the ISA and the verifier guarantee — not the scheduling semantics
BETWEEN them. That tier is D17's, over the same primitives the
census counts the compiled forms of; neither instrument claims the
other's ground. The two named floors stand unchanged: the two-word
atomicity window (one armed take, the quantum-bounded residual)
is a property of the protocol, not of any single instruction, and
the memory-ordering tier remains unchecked by both. What D18 adds
is the enforcement of the boundary: the release artifacts
themselves are now census-bound on the atomic tier, so the claim
"the budget core's RMW discipline rides atomic instructions" is
backed by a gate that runs on every supermassive leg — and fails
the day the bytes stop deserving it.

<!-- ZYNTRALIUM-DISCLAIMER -->
<!--
  Documentation Disclaimer — read before relying on any data point.

  This document may contain stale data, hardcoded counts, or outdated
  file paths and symbol names. Maintainers update source code but may
  forget to sync every doc — perfect sync across every .md file is a
  known maintenance burden with diminishing returns.

  Source code (`src/**/*.rs`, `ebpf/src/**/*.rs`) is the single source of
  truth. Always cross-check against the actual source files before
  relying on any specific number (target count, LOC, rate bound),
  file path, function name, or config key.

  If you find a discrepancy, please open a PR — the doc is wrong, not
  the source.
-->
