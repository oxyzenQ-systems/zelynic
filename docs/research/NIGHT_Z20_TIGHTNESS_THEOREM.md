<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
-->
<!-- SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial -->

# NIGHT-Z20: The Tightness Theorem — the record

The working record of night-frontier-Z20 (D20, the
adversary/lower-bound tier): what the theorem claims, why the
instrument is shaped the way it is, the calibration that makes the
verdicts trustworthy, and the honest boundary the claim carries.
The ledger entry
([INNOVATIONS.md](../INNOVATIONS.md), D20) is the map; this file is
the record behind it. The machine-checked statement lives in
[proofs/src/kani_tightness.rs](../../proofs/src/kani_tightness.rs);
the committed record is
[verifier-theorem-ledger.json](../../scripts/supermassive/verifier-theorem-ledger.json).

## The hole this rung closes

The interleaving theorem (night-frontier-Z17, D17) proves the
budget core's laws for every schedule — the shipped protocol is
CORRECT. The atomicity census (Z18) pins the objects' RMW
population; the ordering census (Z19) pins the source's Ordering
discipline. What no instrument in the tree had ever pinned is the
OTHER side of the coin: that the protocol is not just correct but
TIGHT — that the two-word belt cannot be closed with a smaller
window at the same instruction cost, and that every layer of the
six-layer verdict path is load-bearing rather than decorative.
"Correct" is a claim about what the protocol does; "tight" is a
claim about what every alternative cannot do. The first is an
upper bound; the second is a lower bound; a tightness claim needs
BOTH, and no limiter in this class has ever published the pair.

The enterprise question it answers is the exact one the IP tier
names: "why can't a competitor build it cheaper?" — answered as a
theorem instead of a claim: any belt that skips the zeroing read
(the one-word family — every cheaper form the architecture can
express) admits the racing-remnant class back, machine-checked;
and the full close (the quiet belt) carries P4 at the live lane's
measured throughput price (the sustain medians the Z17 census
recorded: 56%/62% collapsing to 11%/12%). The design space is
priced at both ends.

## The shape, stated honestly (the gigi discipline, one tier up)

A lower bound over protocols is a quantifier over DESIGNS, and a
design space is not a machine-checkable object in general — so
the theorem is stated against the CENSUS CLASS the architecture
can express, the same honesty the gigi census carried for its wall
classes:

- **the candidate space** is all ONE-WORD belt forms — every
  belt that touches only the generation stamp word (no second
  word, no read-then-CAS two-word window). Three forms exhaust
  the family: the ungated write (the pre-patch bytes), the
  mismatch-gated write (the strongest one-word form short of
  reading the stock), and the stamp re-read (the last shape the
  class expresses). Every one-word form is blind to the stock
  word; the blindness is the violation.
- **the adversarial schedule class** is the single-step tier's
  own conservative over-approximation (every segment from every
  P-state — the class Z17's induction rides, which admits orders
  no verb's program order produces). A green lower bound over
  the over-approximated class is conservative in the buyer's
  direction: if no one-word form survives even the wider class,
  none survives the real one.
- **the instruction cost** is pinned by the Z18/Z19 population
  instruments (244 RMW sites in the objects; the ordering
  signatures in the source), not re-measured here.

## Part A — the belt's lower bound (three exhibits plus the control)

All four machine-checked (kani 0.68.0 / CBMC 6.11.0, the pinned
pair), all deterministic witnesses over the SAME segment machines
the Z17 theorems ride (the fidelity pins carry them to the
kernel's bytes):

1. **the ungated form breaks P4 — the racing remnant** (Z17's
   own finding, restated as the lower bound's first row): a
   stale-stamped leaf with a positive stock; the belt observes
   the mismatch; a racing draw's credit lands (the taint marks
   it dead — the stamp is still stale at the credit); the belt
   writes anyway. The leaf is stamped current holding dead
   tokens. P4 breaks; the ledger P1 holds throughout — the
   violation is the certification, never the conservation.
2. **the mismatch-gated form breaks P4 — the blind write**: the
   same racing credit from a zero-stock genesis (the cleanest
   opening — the gate fires on the mismatch alone, the stock is
   unseen). The gate refuses to re-stamp a stamp it read as
   current, but it never looks at the stock: the racing remnant
   is certified sight-unseen.
3. **the stamp-reread form breaks P4 — the unseen stock**: two
   stamp reads, still no stock read. The credit lands between
   the two observations; both stamp readings agree (the credit
   does not move the stamp), so the re-read changes nothing.
   No number of stamp re-reads can see the credit — the exhibit
   closes the class by exhaustion.
4. **THE CONTROL — the two-word form holds under the same
   adversary**, or the exhibits above prove nothing (the pair is
   the theorem): the shipped gated belt's zeroing CAS is armed
   on the stale observation (100); the racing credit moved the
   stock (100 -> 108); the CAS LOSES; the gated form writes only
   on the verdict — no write. The leaf stays stale-stamped; P4
   holds outright through the refusal; the conservative family
   holds. The separation from the exhibits is exact: the shipped
   form's named residual is the two-word atomicity floor (one
   armed take inside the belt's own write window,
   quantum-bounded) — NOT the racing-remnant class the exhibits
   file.

## Part B — the six-layer necessity census

Every layer of the six-layer verdict path, one ablation witness
per layer, each checked at the tier the layer's own history
measured it:

| # | the layer | the ablation's regression class | the witness tier |
|---|---|---|---|
| 1 | the window gate | the always-active gate removes the INACTIVE branch the --during contract promises | the standing during theorems' contrapositive, anchored by the shipped gate's totality control |
| 2 | the seed clamp | the stock trusted as stored — the minted budget out-delivers every rate (P1 holds; the enforcement promise breaks) | model witness: the hostile 2^63 stock collapses to the burst through the clamp segment, the excess burned |
| 3 | the window-ownership CAS | boost-38's double-credit class — two CPUs, one stale stamp, both credit the same window | model witness: the first taker wins, the second loses on the same stale observation |
| 4 | the sufficiency-verified consume | boost-38's resurrected-consume class — two CPUs load the same stock, both store their own subtraction | model witness: the stale-armed second consume loses; the stock reads 900, exactly one deduction |
| 5 | the ECN debt pair | the lost-update class — the charge the caller never armed | model witness: the stale-armed second charge loses; the debt reads 100, P2 holds |
| 6 | the ring booking | v9's invisible-enforcement class's mirror — an unbooked allow is invisible accounting | the standing ring theorems' contrapositive, anchored by the call-site gate's totality control |

## The calibration (why the verdicts are trustworthy)

Two negative controls were run before any verdict was believed —
the gigi discipline, applied one tier up:

1. **the control's claim flipped** ("the gated belt stamps the
   racing remnant" — FALSE): REFUTED in 0.22 s with a concrete
   kani counterexample. The control harness binds to reachable
   states — not vacuous.
2. **exhibit A1's claim flipped** ("the ungated one-word belt
   preserves P4" — FALSE): REFUTED in 0.21 s. The exhibit
   harnesses bind to the violation states they name — the lower
   bound is a checked falsification, never an existence claim.

Every harness was then re-run green after the restore, and the
full local battery (the eleven Z20 harnesses, the standing Z17
family, the 61 property tests) passed on the clean tree.

## The instruction-cost tradeoff (the ledger's rows)

The two-word belt's marginal cost over any one-word form, the
Z18/Z19 pins' own numbers: one volatile read (the zeroing's stock
observation — a read_once site, the D19 census's family) plus
one CAS site (the zeroing — a cmpxchg instruction in the
objects, the D18 pin's family). The one-word forms skip both —
and the exhibits show what removing them buys: the
racing-remnant class, back. The quiet belt (the full close)
carries P4 outright at the live lane's measured throughput price
— the pair is the theorem: smaller window is impossible without
paying one read plus one CAS; the complete close is possible but
unshippable (the sustained-delivery falsification, the Z17
census's numbers).

## The honest boundary

This is a tightness theorem over the EXPRESSIBLE class — the
one-word belt family and the six shipped layers — not over the
space of all conceivable protocols. A protocol outside the class
(a three-word form, a different ISA, a scheduler change) is
outside the claim. The solver verdicts are per-harness, under
the single-step tier's conservative over-approximation; the
upper bounds' homes are the standing theorems (Z17's shipped and
quiet families, the Z12/Z15 totality family) — the tightness
claim is the PAIR, and the pairing is the boundary: neither side
claims the other's ground.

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
