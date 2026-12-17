<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
-->
<!-- SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial -->

# NIGHT-Z24: The Self-Weight Correction Laws — the record

The working record of night-frontier-Z24 (D24, the mirror's
mirror): what the instrument claims, why it is shaped the way it
is, the arithmetic that makes the correction trustworthy, the
calibration behind the verdicts, the measured numbers the
battery's live rows answered, and the honest boundary the claim
carries. The ledger entry
([INNOVATIONS.md](../INNOVATIONS.md), D24) is the map; this file
is the record behind it. The machine-checked statement lives in
[proofs/src/kani_selfweight.rs](../../proofs/src/kani_selfweight.rs);
the committed record is
[verifier-sampler-ledger.json](../../scripts/supermassive/verifier-sampler-ledger.json)
(the Z24 sibling rows), kept in lockstep with the tree by
[verifier-sampler-gate.py](../../scripts/supermassive/verifier-sampler-gate.py).

## The hole this rung closes

Z22's mirror published the verdict path's per-packet wall time —
a number no other limiter in the class carries. But the
publication's own arithmetic quoted the instrument's cost as the
work's cost: the sampled arm's clock reads, the scratch RMW, and
the record writes all sit inside the very window the row
publishes. The claim "the mean errs HIGH" was true but unpriced
— prose honesty, not a measured figure. The hole is the
observer's observer: no tier anywhere in the estate priced the
tool's own bias, so every consumer of the mirror's numbers read
a figure inflated by the mirror itself, with no way to subtract
what was never named. Z24 prices it, corrects it, and proves the
correction's arithmetic for all states.

## The instrument (schema v37)

Two additive per-CPU maps — `selfcost_sw_dl/ul` — carry the
nested probe's distribution in the SAME 264-byte `SelfCostRow`
shape the outer rows ride. The design law is one shape, one
record law, one fold: a second row type would be a second law
to keep in lockstep for nothing. The nested probe opens on the
sampled arm's own clock read and closes on the SAME t1 read that
closes the outer window — one extra clock read per sampled
packet, never two; the unsampled arm never reaches the probe
(the NIGHT-lts-2 law holds: a packet that does not sample pays
one map RMW, nothing else). The window prices the tail's
in-window machinery (the t0 scratch read, the exit clock's own
cost); the head before it — the callee's entry, the scratch
pointer's resolution, the tick read, the mask check — stays the
NAMED STATIC RESIDUAL, priced in the verifier budget ledger's
own instruction count and never converted to nanoseconds (an
instruction is not a nanosecond; pretending otherwise would be
the first lie of the pair). The outer window's v36 meaning
holds byte for byte: the sw0 prologue rides inside it is exactly
what the sw row itself prices. The schema bump to v37 is
REQUIRED, not polite — a pinned v36 object lacks the sw maps
entirely, and the forced reload re-pins the full v37 set.

## The correction laws, in three harnesses

The for-all tier over the same law bytes the kernel objects build
(selfcost.rs's Z24 correction fns, the `#[path]` include law —
the proofs crate compiles the SAME file the eBPF tree builds):

1. **The containment law** (the harness
   `the_nested_window_stays_inside_the_outer_for_all_ordered_clocks`):
   for every clock triple t0 <= sw0 <= t1 — the monotone clock's
   forward-only promise plus the callee's program order as the
   premise — the nested delta never exceeds the outer delta and
   both differences are exact. The correction can never
   underflow the row it subtracts from; the boundaries answer
   exactly (the nested start at t0 gives the full outer window,
   at t1 gives zero). The premise IS the physics;
   the assertion is the arithmetic.
2. **The mass law** (the harness
   `the_correction_mass_is_exact_for_contained_populations`):
   summed over paired populations — every sample's sw <= its own
   outer delta, the composition decided at two samples, the
   n-scaling the induction the unit tier's fold pin carries —
   the sw mass never exceeds the raw mass, `corrected_mass` is
   the exact remainder (no wrap reachable), and the corrected
   mean is the corrected mass's own division.
3. **The guard totality law** (the harness
   `the_corrected_pair_is_born_only_from_a_paired_population_for_all_states`):
   for every (raw, sw, n) state the corrected mean answers
   either None — n == 0, the honest absence; sw > raw, the
   containment violated, the anomaly named, never dressed — or
   Some(m) with m the corrected mass's own floor division. The
   quotient is pinned by its DEFINING property (m*n <= corrected,
   corrected - m*n < n: multiply-and-compare, the divider
   circuit dissolved); the first draft's direct division assert
   grounded past the lane timeout, the Z12 lemma-decomposition
   lesson applied one more tier down. The direct identity stays
   the unit tier's pins and the battery's live rows.

The pairing itself — one outer record and one sw record per
sampled invocation — is the datapath wiring's shape: the unit
tier's import law and the battery's live row hold it; what the
for-all tier proves here is the arithmetic every publication
consumer rides.

## The calibration (why the verdicts are trustworthy)

Three negative controls, each claim flipped on the calibration
run (2026-12-14, kani 0.68.0 / CBMC 6.11.0, sed flip/revert
passes over the committed bytes — the git-checkout lesson's own
shape, never a committed harness):

- the containment inverted (the nested window ESCAPES the
  outer one): REFUTED with a concrete kani counterexample — the
  harness binds to ordered states where the nested window sits
  inside, the claim is falsifiable, never vacuous;
- the mass law inverted (the paired sw mass EXCEEDS the raw
  mass): REFUTED with a concrete counterexample — the harness
  binds to contained populations where the subtraction is exact;
- the guard totality inverted (the guard classes answer
  SOME): REFUTED with a concrete counterexample — the None
  answer is load-bearing, never a vacuous pass.

## The measured numbers (the battery's live rows)

The supermassive engine battery's Z24 anti-gimmick row drives
real policed traffic at the volume law's deterministic point —
thousands of selfcost samples per direction — and the row's own
detail line answers the measured figures:

On the engine best-specs leg (run 49317226182, job 151754923810,
the night-frontier-Z24 stage 7 object f1efdbf, the boot log's own
rows): the download half sampled 733 verdicts — raw mean_ns 861,
the instrument's own weight sw mean_ns 78, corrected_mean_ns
783. The instrument's own fraction of the published figure is
9.06 percent (78 of 861): the raw mirror was quoting one part
tool for every ten parts work. The corrected pair is exact on
the same population (861 minus 78 equals 783 — the battery's
live row and the mass law agree on the same 733 samples), and
the corrected figure errs HIGH by the named static residual
only. The upload half rode the honest null (not sampled on this
leg's loopback physics — the row gates on a valid pair, never on
both halves' presence; the asymmetry is physics' to own, the
Z22 row's own law).

The verifier's own walk price rides the Z9 ledger's growth law
in the same commit: enforce_dl +120 states (143228 vs 143108,
+0.08 percent), enforce_ul +320 (134599 vs 134279, +0.24
percent) — the honest price of a tool that prices its own bias,
named in both rows' history (run 49317226182, job 151754923772,
the night-frontier-Z24 stage 7 object f1efdbf, head envelope,
kernel 7.3.0-15-generic).

## The honest boundary, and the open lane named

This is an arithmetic/correction tier over ordered clocks and
paired populations. The STATISTICAL tier — what the corrected
numbers imply about the verdict-path distribution at confidence
c — stays the open lane the sampler ledger names by verdict,
never silently: a concentration bound needs a distribution
assumption the tree refuses to assume without field evidence
(the FIELD_EVIDENCE.md discipline). The Z23 equivalence tier and
this correction tier together are the foundation the
statistical tier would build on: sampling soundness is the
claim the sampled set is the gate's set; the self-weight
correction is the claim the published figure is the work's own;
the concentration bounds are the claim about what the corrected
set implies at confidence.

## Why never-done

No per-app bandwidth limiter in this class corrects its own
observer effect. The published "enforcement cost" is everywhere
else the tool's own weight dressed as the work's — unpriced,
unnamed, and unprovable after the fact. Here the tool prices
its own bias (a nested window the battery reads live), the
correction's arithmetic is machine-checked for all states
(three theorems, three refuted negative controls), the pairing
law refuses a mismatched population instead of correcting it,
and the battery's anti-gimmick row fails the push that would
quote the flattered figure.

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
