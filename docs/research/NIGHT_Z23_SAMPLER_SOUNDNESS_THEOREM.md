<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
-->
<!-- SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial -->

# NIGHT-Z23: The Sampler Soundness Theorem — the record

The working record of night-frontier-Z23 (D23, the
arithmetic/equivalence tier): what the theorem claims, why the
instrument is shaped the way it is, the calibration that makes
the verdicts trustworthy, and the honest boundary the claim
carries. The ledger entry
([INNOVATIONS.md](../INNOVATIONS.md), D23) is the map; this file
is the record behind it. The machine-checked statement lives in
[proofs/src/kani_sampler.rs](../../proofs/src/kani_sampler.rs);
the committed record is
[verifier-sampler-ledger.json](../../scripts/supermassive/verifier-sampler-ledger.json),
kept in lockstep with the tree by
[verifier-sampler-gate.py](../../scripts/supermassive/verifier-sampler-gate.py).

## The hole this rung closes

The estate ships two production samplers on the same law: the
depth histogram's (hist.rs, `HIST_SAMPLE_SHIFT` since
night-frontier-2B) and the self-cost mirror's (selfcost.rs,
`SELF_COST_SAMPLE_SHIFT`, night-frontier-Z22). Both had their
arithmetic pinned two ways — the rootless unit tests (sampled
inputs: the ladder boundaries, the row shapes, the record law's
count) and the live battery (the Z22 anti-gimmick rows:
`sum(buckets) == samples`, the mean the sum's own division, the
bucket-bounded bounds bracketing it, on real policed traffic).
What no instrument in the tree had ever pinned at the FOR-ALL
tier is the SOUNDNESS law both publication families stand on:
that the gate's admission decision and the tail's re-derivation
admit EXACTLY the same packet stream, for every tick state — so
the sampled set a published row folds is the set the gate
actually sampled, never a set widened or narrowed by the read
side. The distinction matters because the two halves of the
mirror read the tick word at different program points (the gate
at the wrapper's entry, the tail inside the b2b callee — the
map-memory shape Z22 landed to dissolve the register-carried
wall), and a publication is honest only if the two readings
agree on the same packet, always.

The owner's named candidate ("Mirror Sampling Soundness
Theorem", the Z22 pendalaman): the sampler has an arithmetic law
(sum == samples); the statistical law (a confidence bound on N
samples against M verdicts) is the deeper rung. This rung lands
the arithmetic tier whole and names the statistical tier as the
open lane it honestly is — the two-tier split the record states
plainly below.

## The theorem, in six harnesses

All six live in proofs/src/kani_sampler.rs and ride the proofs
lane's kani matrix (one harness per matrix job, the Z12 return
shape — a grind can never starve a sibling's verdict):

1. **The gate/tail equivalence, the mirror's member**
   (`the_gate_and_the_due_admit_the_same_packets_for_all_ticks`):
   for every tick word t (full u64 domain, the wrapping
   discipline makes every value a legal state),
   `gate_admits(t) == due_admits(t+1)`. The gate's shape is
   hist_sample_due's own bytes (the increment, then the
   mask test on the INCREMENTED value); the due's shape is
   selfcost_tail's own bytes (tick != 0 AND tick & MASK == 0 —
   the fresh-slot carve-out). The load-bearing half is the
   carve-out's exactness: a tick the gate incremented reads
   zero only on the wrap (t == u64::MAX), and u64::MAX & 1023
   != 0, so the wrap is never an admitted state — the carve-out
   refuses exactly the class it exists to refuse (slots the gate
   never touched), and the one wrap state is named in the
   harness rather than assumed away.
2. **The same gate law, the histogram's member**
   (`the_histogram_sampler_carries_the_same_gate_law`): the
   equivalence shape over hist's own constants. The histogram
   has no tail-side re-derivation today (the record rides the
   gate's own call site) — this harness pins the family claim's
   other half so a future tail-side reader (the deferred
   emit-on-change histogram) inherits a proven equivalence
   rather than a new one to write.
3. **The one-cadence family law**
   (`the_samplers_share_one_cadence_law`): the histogram's and
   the mirror's shifts and masks are equal constants. The docs
   say "the same 1-in-1024 law the estate's samplers carry";
   this harness makes the sentence a checked equality — a
   future SHIFT change on one family member without the other
   fails here and forces the docs and the theorem to move
   together.
4. **The exact admission period**
   (`the_admission_period_is_exact_for_all_admitted_ticks`): for
   every admitted tick t (nonzero, mask-clean, below the wrap
   margin), the next admission is exactly t + 2^SHIFT, and every
   interior offset refuses. The "1 in 1024" density is a
   theorem over the mask's structure, not a slogan: exact
   density, never approximate.
5. **The count law's write half**
   (`one_record_books_exactly_one_sample_and_its_full_mass`):
   for every row state and every delta, ONE cost_record call
   increments the ladder's chosen word by exactly one
   (wrapping), leaves every other bucket word byte-equal, and
   books the delta's full mass on sum_ns (wrapping). The Z1
   structural law — "sum(buckets) IS the count; no second
   count source exists" — has its write-side half machine-
   checked here over the full u64 delta domain and every
   bucket population: the count cannot drift because the record
   law's shape cannot produce a drift (chosen word +1, others
   byte-equal, so the fold moves +1 — the fold itself stays the
   unit tier's real-row pin).
6. **The bucket ladder's totality**
   (`the_bucket_ladder_is_total_and_exact_for_all_ns`):
   cost_bucket is total over all u64 (the clamp holds), exact
   below 2^31 (2^b <= ns|1 < 2^(b+1)), and clamps to 31 above.
   The clz law (C77's four-instruction fix) had its boundaries
   pinned by sampled unit tests; the for-all domain law is
   this harness.

## The shape, stated honestly

The harnesses compile the path-included law files (the
`#[path]` attribute's own include law) that the kernel objects
build — hist.rs and selfcost.rs, the fuzz harnesses' own
family — so a theorem this lane verifies is a
theorem the datapath runs. The gate/due fns in the theorem file
are the production comparisons restated as pure functions (the
kernel's own forms carry the map pointers; the comparison
bytes are the same), and the constants are the included files'
own. The row is quantified by hand (every bucket word and the
mass as kani::any() fields) because SelfCostRow carries no
Arbitrary impl — the core-only file must not grow one, and the
honest domain is the words themselves: every bucket
population, every mass.

## The calibration (why the verdicts are trustworthy)

Three negative controls were run before any verdict was
believed — the gigi discipline, the Z20 precedent applied to
this tier. Each theorem's claim was flipped in a
never-committed calibration harness and run under the pinned
kani 0.68.0 / CBMC 6.11.0:

1. **the equivalence inverted** ("the gate and the due DISAGREE
   for every non-wrap tick"): REFUTED in 0.021s with a concrete
   counterexample — the flipped assert failed exactly where the
   two laws agree, proving the real harness binds to states
   where agreement is a claim, never a vacuous pass.
2. **the count law inverted** ("one record books TWO samples"):
   REFUTED — the flipped assert failed on the record's own
   single increment; the harness binds to the record law's
   real effect.
3. **the family law inverted** ("the two samplers ride
   DIFFERENT shifts"): REFUTED — the constants' equality; the
   family harness carries the constants as its domain.

All six theorem harnesses were then run green individually
(the committed matrix shape), each in well under a second —
after the one circuit wall the tier hit became its own shape
lesson: the count law's first draft folded all 32 bucket words
inside the assert (a 32-wide wrapping-adder chain), and the
solver ground past every ceiling on the adder circuit — the
Z12 lemma-decomposition lesson applied one more tier down (one
+1, one +delta, 32 word EQUALITIES: same obligation, no adder
chain, seconds). The fold itself stays the unit tier's
real-row pin (selfcost_core_tests.rs).

## The honest boundary, and the open lane named

This is an arithmetic/equivalence theorem over the tick word
and the record law. The STATISTICAL tier — what N samples over
a stream of M packets imply about the verdict-path distribution
at confidence c — is open by named verdict, never silently: a
concentration bound (Hoeffding/Chernoff class) needs a
distribution assumption the tree refuses to assume without
field evidence, and the FIELD_EVIDENCE.md discipline is the
instrument that would earn it. The equivalence tier is the
foundation the statistical tier would build on: sampling
SOUNDNESS is the claim that the sampled set is the gate's set;
the concentration bounds are the claim about what the set
implies. The owner's candidate rung ("Mirror Sampling
Soundness Theorem") is thereby landed at its arithmetic tier
whole, with the statistical tier recorded as the open lane in
the ledger JSON (`open_lane`) — the same honesty the deferred
ledger carries for every named-but-unbuilt rung.

One more boundary, the same sentence the Z20 record carries
adapted: the gate/due equivalence is over the TICK WORD's
arithmetic, per CPU, per program invocation — the cross-CPU
fold's publication laws are the userspace mirror's own
(fold_self_cost, bucket_bounded_bounds: the rootless pins and
the battery's live rows), and nothing here re-measures them;
the theorem proves the write side sound so those read-side laws
have a sound foundation under them.

## Why never-done

No per-app bandwidth limiter in this class publishes its own
per-packet enforcement cost (Z22's claim), and none carries a
machine-checked proof that the publication's sampler is
SOUND — that the gate and the read side admit the same set, that
the count is structurally un-driftable, that the density is
exact. The claim "sampled 1-in-1024" is prose in every other
tree; here it is six theorems deep with three refuted negative
controls behind them and a ledger gate holding the record in
lockstep with the tree on every push.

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
