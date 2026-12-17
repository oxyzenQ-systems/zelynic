<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
-->
<!-- SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial -->

# NIGHT-Z19: The Ordering-Tier Census — the record

The working record of night-frontier-Z19 (D19, the ordering-tier
census): the happens-before argument the rung pins, why the
instrument is shaped the way it is, the negative tests that make
the gate trustworthy, and the honest boundary the claim carries.
The ledger entry
([INNOVATIONS.md](../INNOVATIONS.md), D19) is the map; this file is
the record behind it.

## The hole this rung closes

Two records named the same boundary and left it open. The
interleaving theorem (night-frontier-Z17, D17) proves the budget
core's laws over value-semantics machines and says so plainly:
"the memory-ordering tier is unchecked". The atomicity-window
census (night-frontier-Z18, D18) pinned the OBJECT half one tier
down — the exact BPF_ATOMIC RMW population of the shipped bytes —
and repeated the same sentence at its own boundary: "the
memory-ordering tier remains unchecked by both". What no instrument
in the tree pinned is the ORDERING tier itself: the
`Ordering::` arguments every RMW call site carries in the source —
the strongest memory-ordering discipline each site is allowed to
claim. A regression that quietly lowered one window-ownership CAS
from `AcqRel/Acquire` to `Relaxed/Relaxed` (the exact spelling the
seed clamp and the host-cas heal already use — one intent, one
copy-paste away from landing on a stronger site) would compile to
byte-different objects, pass the parity gates only after a refresh
that no law interrogates, keep D18's census counting the SAME
method family (a cmpxchg is a cmpxchg — the object census cannot
see which Rust ordering produced it), and keep D17's theorem
holding over a model whose ordering premise the source no longer
satisfies. No gate turns red. That is the silent-drift class this
rung exists to refuse, at the tier where it lives: the source.

## The happens-before argument (what the AcqRel pairs claim)

The estate's RMW discipline is two-leveled, and the census pins
both:

- **The AcqRel/Acquire CAS pairs** — 6 sites (math.rs:399 the
  window-ownership CAS, math.rs:539 the sufficiency-verified
  deduction, math_atomics.rs:44/68 the exported tokens/stamp
  primitives, ecn.rs:124 the debt-charge CAS, rate_ring.rs:169 the
  ring stamp) are the sites whose SUCCESS establishes a
  synchronizes-with edge: under the Rust memory model an
  AcqRel RMW that reads-from a release write (or another AcqRel
  RMW) on the same location makes the winner's prior writes visible
  to the next reader that acquires. In the kernel's execution of
  these objects the edge is stronger still: the JIT lowers every
  BPF_ATOMIC to a lock-prefixed instruction on x86-64 (TSO), and a
  locked instruction is a full fence — sequentially consistent for
  practical purposes. So the window-ownership handoff ("exactly one
  CPU credits the window") is ordered as written: the loser's
  next-packet load observes either the pre-window or post-window
  token count, never a torn intermediate.
- **The Relaxed counters and clamps** — the remaining 25 RMW sites
  (fetch_add on every booking counter, the Relaxed CAS clamps and
  state transitions) claim nothing but single-instruction
  atomicity: their correctness is arithmetic (a lost increment is
  impossible; a contended clamp miss retries next packet), which
  is exactly D17's model tier, and they deliberately do NOT pay an
  ordering they do not need — the verifier budget and the cache
  line traffic both stay honest.

The load/store half of the tier rides the kernel's own pattern:
the BPF ISA has RMW atomics but no atomic load/store, so aligned
64-bit LD/ST are single instructions and naturally atomic, and the
source forbids compiler elision with volatile forms — READ_ONCE /
WRITE_ONCE discipline, 50 forms pinned per file (math.rs 11,
hist.rs 10, recwn_flow.rs 9, pace_flow.rs 6, socket_flow.rs 5,
drr_flow.rs 3, math_atomics.rs 3, rate_ring.rs 3, enforce.rs 2,
cake_flow.rs 2, quic_flow.rs 1, ecn.rs 1; the remaining five
inventory files carry none). The census counts the definitions with
the uses — the population is the discipline's whole footprint in
the file, deterministic and drift-sensitive in the same direction
either way.

What this argument is NOT: a proof that the composed protocol is
memory-model-correct on every architecture. It is the pinning of
the premise D17's model needs — "the source spells the ordering
discipline the model assumes" — enforced against every future
commit, plus the architecture argument (x86-64 TSO locked
instructions) that makes the shipped envelope's execution of that
discipline total-ordered per location. The two-word atomicity
floor and the live/throughput tier boundaries D17 drew stand
unchanged.

## The instrument

`scripts/supermassive/verifier-ordering-census.py` — a raw source
walk over `ebpf/src/`, no kernel, no ELF, no dependencies (the
object half is D18's instrument; this is the source half's).

- **The RMW census**: every `.compare_exchange(` / `.fetch_add(` /
  `.swap(` site in the 8 RMW-carrying inventory files, pinned by
  (file, line, method, ordering signature). The walk runs on a
  comment-stripped image of the source (line comments, block
  comments; prose like `A/** (the subtree contract)` inside a `//`
  comment is consumed by the line-comment rule first — the trap
  enforce.rs:110 carries, which would otherwise open a phantom
  block comment and eat the rest of the file).
- **The volatile census**: the per-file population of
  `read_once(`/`write_once(` calls and direct
  `read_volatile()`/`write_volatile()` forms, definitions
  included — the READ_ONCE/WRITE_ONCE discipline's footprint.
- **Three modes**, the Z14/Z18 discipline: census (prints every
  site and signature), `--assert` (the shape gate: every pinned
  row must match exactly), `--pin-shape` (the reviewed refresh
  arm). The gate runs rootlessly — no kernel, no binary, no build
  — so it rides the verifier battery beside Z14/Z18 and can run
  on any host.
- **The reconciliation law**: after the shape holds, the source's
  method families must reconcile with D18's object pin — the
  source carries compare_exchange/fetch_add/swap sites, and the
  object pin carries cmpxchg/atomic_add+fetch_add/xchg
  instructions; a source family with no object instructions (or
  the reverse) is a reconciliation break: the bytes no longer
  descend from the discipline this census pins. The two tiers now
  meet at a number, and neither can drift while the other holds.

## The pinned shape (2026-12-13, v80.5.1-nightly.1 tree)

```
ebpf/src/math.rs          6 sites: 3x CAS(AcqRel,Acquire) + 1x CAS(Relaxed,Relaxed)x3
ebpf/src/math_atomics.rs 14 sites: 2x CAS(AcqRel,Acquire), 2x add(AcqRel), 10x add(Relaxed)
ebpf/src/drr_flow.rs       1 site : CAS(Relaxed,Relaxed)
ebpf/src/quic_flow.rs      1 site : CAS(Relaxed,Relaxed)
ebpf/src/enforce_helpers  4 sites: fetch_add(Relaxed)
ebpf/src/ecn.rs            1 site : CAS(AcqRel,Acquire)
ebpf/src/rate_ring.rs      4 sites: 2x add(AcqRel), CAS(AcqRel,Acquire), swap(AcqRel)
ebpf/src/stats.rs          3 sites: fetch_add(Relaxed)
                           — 34 RMW sites total; 50 volatile forms across 14 files
```

The signature rows' reading, tied to the source: the six
AcqRel/Acquire CAS pairs are the synchronizing family (window
ownership, sufficiency-verified deduction, the exported
tokens/stamp primitives, the debt charge, the ring stamp); the
one swap(AcqRel) is rate_ring's stamped slot swap (the D18
`xchg=1` object site's source form); the AcqRel fetch_adds ride
the token credit path (math.rs:414 — the window winner's credit,
ordered against its own CAS'd stamp); every Relaxed site is a
pure-arithmetic counter or clamp whose correctness D17's model
already owns. The observer's whole booking tier is Relaxed
fetch_add — three sites, three atomic_add instructions per
section in the object, the NIGHT-improve-29 ISA convergence pinned
at both tiers now.

## The negative tests (the anti-gimmick record)

Seven were run before the gate landed, each red as designed:

1. **ordering drift**: math.rs:399's window-ownership CAS lowered
   `AcqRel→Relaxed` — the assert fails exit 1 with
   `math.rs:399: compare_exchange(AcqRel,Acquire) -> compare_exchange(Relaxed,Acquire)`,
   the exact two-sided arithmetic;
2. **site removal**: ecn.rs's debt-charge CAS deleted — exit 1,
   `ecn.rs:124: pinned compare_exchange(AcqRel,Acquire) — the site is gone`;
3. **new RMW site**: a Relaxed fetch_add injected into enforce.rs
   (a file pinned with an empty RMW row) — exit 1,
   `enforce.rs:50: found fetch_add(Relaxed) — absent from the pin`;
4. **missing source file**: exit 2, the parse-failure class;
5. **ghost pin row**: a `ghost.rs` row added to the shape —
   exit 1, `ghost.rs: pinned ordering row but the file was not
   censused`;
6. **volatile drift**: one drr_flow read_volatile call demoted to
   a plain deref — exit 1,
   `drr_flow.rs: volatile sites 2 != pinned 3`;
7. **the comment-stripper trap** (found by test 3's first run
   going GREEN on an injected site): enforce.rs:110's `A/**`
   prose inside a `//` comment opened a phantom block comment
   under the naive stripper and blanked the remainder of the file
   — the census saw nothing. The stripper now consumes line
   comments to end-of-line FIRST, and the census re-verified all
   14 files' counts against the raw-grep ground truth before the
   pin landed. The trap is the rung's own falsification story:
   the first version of the instrument had a hole exactly where
   no test was looking, and the negative test that failed to fail
   is what exposed it.

## The honest boundary

The census pins the SOURCE side of the ordering tier: the exact
Ordering discipline every RMW site spells, and the volatile
population that guards the load/store half — enforced against
every future commit by a rootless gate that rides the verifier
battery. What it does not claim:

- **The JIT-image tier is argument, not census.** The claim "the
  kernel's JIT lowers every BPF_ATOMIC to a lock-prefixed
  instruction on x86-64" is architecture knowledge (TSO; the
  locked RMW is a full fence), not an instrumented fact pinned
  per release. A per-kernel JIT-image census (the disassembly
  walk over the loaded programs) is a named future rung — the
  reopen lever this record leaves — and it is NOT built here
  because the shipped envelopes are x86-64-only today (the
  release matrix's four platforms are x86-64 variants) and the
  argument's scope is the shipped envelope's own architecture.
- **The composition proof is still D17's model tier.** That the
  AcqRel pairs synchronize as the protocol needs is an argument
  from the Rust memory model plus the TSO argument above; a
  machine-checked happens-before composition (the memory-model
  tier of the interleaving theorem) remains open — this rung
  makes the premise inspectable and immutable, not the theorem.
- **The two-word atomicity floor** (one armed take, the
  quantum-bounded residual) stands unchanged — it is a property
  of the protocol, not of any ordering argument.

What D19 adds over D17+D18: the seam between the model's ordering
premise and the source's actual discipline is now pinned by a
gate that runs on every supermassive leg — and fails the day a
commit quietly weakens it.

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
