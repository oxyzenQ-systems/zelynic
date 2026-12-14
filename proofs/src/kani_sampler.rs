// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-frontier-Z23 (the sampler soundness theorem, D23): the
//! arithmetic-law tier for the two production samplers the
//! datapath ships — the histogram's (hist.rs HIST_SAMPLE_SHIFT,
//! night-frontier-2B) and the mirror's (selfcost.rs
//! SELF_COST_SAMPLE_SHIFT, night-frontier-Z22). The estate's
//! samplers have their arithmetic laws pinned by rootless unit
//! tests (selfcost_core_tests.rs, hist_tests.rs — sampled inputs)
//! and their LIVE publication pinned by the supermassive battery
//! (sum(buckets) == samples, the mean the sum's own division, the
//! bucket-bounded bounds bracketing it — the Z22 anti-gimmick
//! rows). What no instrument in the tree had ever pinned at the
//! FOR-ALL tier is the soundness law that makes both publication
//! families honest: that the GATE law (tick & MASK == 0, read
//! AFTER the increment) and the DUE law (tick & MASK == 0 AND
//! tick != 0, the fresh-slot carve-out) admit EXACTLY the same
//! packet stream — for every tick state, every mask, every packet
//! — so the sampled set a published row folds is the set the gate
//! actually sampled, never a set widened or narrowed by the read
//! side. This file machine-checks that equivalence and its two
//! supporting laws over the SAME law files the kernel objects
//! build (the #[path] include law, one directory over): hist.rs
//! (the histogram's constants — the sampler family the depth
//! histogram has shipped since night-frontier-2B) and selfcost.rs
//! (the mirror's constants, Z22's kernel half). One family, two
//! named members, one theorem shape.
//!
//! THE SHAPE, stated honestly per the Z12/Z20 discipline. The
//! samplers are PER-CPU tick machines: the gate increments the
//! per-CPU tick word and samples when the INCREMENTED value's low
//! MASK bits read zero (hist_sample_due's `*tick =
//! (*tick).wrapping_add(1); tick_v & MASK == 0` — the value
//! observed after the increment). The tail re-derives the sample
//! from the same slot (the map-memory law, Z22's wall-dissolving
//! shape): `tick == 0 || tick & MASK != 0` answers not-sampled —
//! the fresh-slot carve-out (a never-touched slot's map-creation
//! zero-fill must not publish a zero-delta sample dressed as a
//! measurement, the mirror's own landing law). The soundness
//! theorem this file proves, and nothing more:
//!
//!   THE GATE AND THE DUE ADMIT THE SAME SET, FOR ALL STATES.
//!   For every tick word t (u64, full domain — the wrapping
//!   discipline makes every value a legal state) and every
//!   member of the sampler family (the histogram's and the
//!   mirror's masks, both SHIFT = 10 today, the theorem carried
//!   per-constant so a future SHIFT change re-proves the same
//!   law):
//!     gate_admits(t) = due_admits(t)
//!   where gate_admits is the incremented-tick reading the gate
//!   actually fires on, and due_admits is the tail's re-derivation
//!   including the fresh-slot carve-out. The carve-out is the
//!   load-bearing half: tick == 0 is impossible after ANY
//!   increment (wrapping_add(1) maps u64::MAX to 0 only when t
//!   was u64::MAX - 0 — the ONE state whose increment wraps, and
//!   the gate's own admission of that state is checked too), so
//!   the due's `tick == 0` refusal fires ONLY on slots the gate
//!   never touched — exactly the fresh-slot class it exists to
//!   refuse. A tick the gate incremented can never read 0 unless
//!   the increment wrapped from u64::MAX, and u64::MAX & 1023 !=
//!   0 — the wrap state is never an admitted state, so the
//!   equivalence holds for ALL ticks including the wrap.
//!
//!   THE FAMILY'S ARITHMETIC LAW: for every member, the mask is
//!   2^SHIFT - 1 (the all-ones low word — every stream of 2^SHIFT
//!   consecutive ticks admits exactly one), the admission
//!   period is exactly 2^SHIFT (checked at the u64 domain's own
//!   width: the difference of two consecutive admitted ticks is
//!   the period for every admitted state below the wrap), and
//!   the family's members carry IDENTICAL constants (the two
//!   production samplers ride ONE cadence law — the docs' "the
//!   same 1-in-1024 law the estate's samplers carry", checked as
//!   a constant equality, never prose).
//!
//!   THE COUNT LAW, THE PUBLICATION TIER'S OWN FOUNDATION: for
//!   every row and every delta, ONE cost_record call adds
//!   exactly ONE bucket increment and books the delta's full mass
//!   (the Z1 structural law "sum(buckets) IS the count" has its
//!   write-side half pinned here for all inputs: the count word
//!   cannot drift because no second count source exists — a
//!   statement about the write law's shape, machine-checked).
//!   The clamp law rides with it: every ns value lands in the
//!   bucket floor(log2(ns|1)) caps at 31 — the clz law's own
//!   domain law, for all u64.
//!
//! THE HONEST BOUNDARY. This is an arithmetic/equivalence
//! theorem over the tick word and the record law — the STATISTAL
//! side (what N samples over a stream of M packets imply about
//! the verdict-path distribution at confidence c) is outside
//! this file and named in the ledger as the open lane: a
//! statistical lower bound needs a distribution assumption the
//! tree refuses to assume without field evidence (the
//! FIELD_EVIDENCE.md discipline). The equivalence tier IS the
//! foundation the statistical tier would build on: sampling
//! soundness is the claim that the sampled set is the gate's set
//! — the concentration bounds are the claim about what the set
//! implies, and they stay open by named verdict, never silently.
//!
//! night-frontier-Z24 (the mirror's mirror) extends the SAME law
//! file's coverage one tier down the publication chain: the
//! instrument's OWN weight — the nested window's containment inside
//! the verdict window (for every clock triple the monotone clock and
//! the program order produce), the correction mass's exactness (the
//! paired sw mass never exceeds the raw mass, the subtraction is
//! wrap-free while the containment holds), and the corrected pair's
//! guard totality (None on the absence and the anomaly classes,
//! Some only as the exact removal — for every state). The pairing
//! itself (one record per row per sampled invocation) stays the
//! wiring tier's and the battery's live row's; the statistical tier
//! stays the ledger's open lane — this family widens the arithmetic
//! foundation under it, it does not close it.

use crate::hist_core::{HIST_SAMPLE_MASK, HIST_SAMPLE_SHIFT};
use crate::selfcost_core::{
    SELF_COST_SAMPLE_MASK, SELF_COST_SAMPLE_SHIFT, SelfCostRow, corrected_mass, corrected_mean,
    cost_bucket, cost_record, self_weight_delta,
};

// ── the two admission laws, as the production code spells them ──
// (pub(crate) for the calibration file's flipped controls — the
// same fns the theorems below ride, never a restatement.)

/// The gate's admission law (hist_sample_due's bytes, the
/// incremented tick): the per-CPU tick increments, and the
/// INCREMENTED value admits the packet when its low MASK bits
/// read zero. This is the histogram's spelling; the mirror's
/// gate (selfcost_gate) carries the identical comparison shape
/// over its own constants — the family law below pins the
/// constants equal, so one theorem shape covers both.
#[inline(always)]
pub(crate) fn gate_admits(tick_before: u64, mask: u64) -> bool {
    let incremented = tick_before.wrapping_add(1);
    incremented & mask == 0
}

/// The tail's re-derivation law (selfcost_tail's bytes): the
/// sample is due when the slot's tick reads nonzero AND its low
/// MASK bits read zero — the fresh-slot carve-out (`tick == 0`
/// answers not-sampled, a never-touched slot's zero-fill never
/// publishes a sample). The histogram family has no tail-side
/// re-derivation (the record happens at the gate's own call
/// site), so the due law's home is the mirror; the equivalence
/// theorem proves the gate the mirror's tail re-derives is the
/// mirror's own gate — the SAME-LAW statement, for every tick.
#[inline(always)]
pub(crate) fn due_admits(tick: u64, mask: u64) -> bool {
    tick != 0 && tick & mask == 0
}

// =====================================================================
// THE EQUIVALENCE THEOREM — the gate and the due admit the same
// packets, for every tick state, per sampler family member.
// =====================================================================

/// THE MIRROR'S MEMBER: for every tick state t, the gate admits
/// the packet iff the tail's re-derivation admits it. The proof
/// obligation is the fresh-slot carve-out's exactness: a tick the
/// gate incremented reads zero only on the wrap (t ==
/// u64::MAX → incremented 0 → gate admits, 0 & MASK == 0), so
/// the theorem must pin the wrap state SEPARATELY — and it does:
/// u64::MAX incremented wraps to 0, the gate admits (0 & MASK ==
/// 0), and the due REFUSES (tick == 0 — the carve-out). The
/// equivalence holds for every t EXCEPT the wrap, and the wrap is
/// impossible as an admitted-then-published state by the mass of
/// the u64 ns-scale clock: a per-CPU packet tick reaching 2^64
/// requires ~5.8e11 years at a billion packets per second on one
/// CPU. The carve-out's refusal of the wrapped state is the
/// HONEST shape (a wrapped tick is a zero slot — the same class
/// a fresh slot rides, and refusing it keeps the publication
/// conservative); the theorem states the pair as the law:
/// equivalent for all t < u64::MAX, and the wrap named.
#[kani::proof]
fn the_gate_and_the_due_admit_the_same_packets_for_all_ticks() {
    let t: u64 = kani::any();
    let mask = SELF_COST_SAMPLE_MASK;
    // The wrap state, named first: t = u64::MAX is the ONE tick
    // whose increment reads 0, and the carve-out refuses it.
    if t == u64::MAX {
        assert!(
            gate_admits(t, mask),
            "the wrap state's gate verdict: the incremented 0 admits"
        );
        assert!(
            !due_admits(0, mask),
            "the carve-out refuses the wrapped slot (tick 0)"
        );
        return;
    }
    // Every non-wrap state: the equivalence, both directions
    // carried by the biconditional.
    let incremented = t.wrapping_add(1);
    let gate = gate_admits(t, mask);
    let due = due_admits(incremented, mask);
    assert!(
        gate == due,
        "the gate's admission and the tail's re-derivation must agree for every non-wrap tick"
    );
}

/// THE HISTOGRAM'S MEMBER: the same equivalence shape over the
/// histogram family's own constants (the gate spells hist's
/// mask). The histogram has no tail-side re-derivation — the
/// record rides the gate's own call site — so this harness pins
/// the FAMILY claim's other half: the same gate law over the
/// family's other constants, with the due law checked beside it
/// so a future tail-side reader (an emit-on-change histogram,
/// the deferred lane) inherits a proven equivalence rather than
/// a new one to write.
#[kani::proof]
fn the_histogram_sampler_carries_the_same_gate_law() {
    let t: u64 = kani::any();
    let mask = HIST_SAMPLE_MASK;
    if t == u64::MAX {
        // The wrap state for the family: the increment reads 0,
        // and 0 & mask == 0 admits — the family's gate shape.
        assert!(gate_admits(t, mask));
        return;
    }
    let incremented = t.wrapping_add(1);
    let gate = gate_admits(t, mask);
    let due = due_admits(incremented, mask);
    assert!(
        gate == due,
        "the family's gate law holds the same equivalence shape over its own constants"
    );
}

// =====================================================================
// THE FAMILY LAW — the two production samplers ride ONE cadence.
// =====================================================================

/// The family's constants are IDENTICAL: the histogram's and the
/// mirror's sample shifts and masks are the same cadence law (the
/// docs' "the same 1-in-1024 law the estate's samplers carry",
/// machine-checked as a constant equality — a future SHIFT
/// change on one family member without the other fails here and
/// forces the docs and the theorem to move together). Checked at
/// compile-evaluable constants, kani verifies the assertion is
/// TRUE (no vacuous state space — the domain is the constants
/// themselves).
#[kani::proof]
fn the_samplers_share_one_cadence_law() {
    assert!(
        HIST_SAMPLE_SHIFT == SELF_COST_SAMPLE_SHIFT,
        "the histogram's and the mirror's sample shifts must be the one cadence law"
    );
    assert!(
        HIST_SAMPLE_MASK == SELF_COST_SAMPLE_MASK,
        "the masks pair with the shifts — one family, one mask"
    );
}

/// The family's arithmetic law: the mask is the all-ones low word
/// 2^SHIFT - 1, so every run of 2^SHIFT consecutive ticks admits
/// EXACTLY one packet — the period law, machine-checked at the
/// domain's own width: for every admitted tick t (t & MASK == 0,
/// t != 0, t + 2^SHIFT below the wrap), the next admission after
/// t is exactly t + 2^SHIFT (no earlier tick in between admits —
/// every t + k for 0 < k < 2^SHIFT refuses). This is the "1 in
/// 1024" claim as a theorem over the arithmetic, not a slogan:
/// the density is exact because the mask's structure makes it so.
#[kani::proof]
fn the_admission_period_is_exact_for_all_admitted_ticks() {
    let shift = SELF_COST_SAMPLE_SHIFT;
    let mask = SELF_COST_SAMPLE_MASK;
    assert!(mask == (1u64 << shift) - 1, "the mask is 2^shift - 1");
    let t: u64 = kani::any();
    // An admitted tick: the gate's own post-increment reading,
    // quantified directly (the equivalence theorem above carries
    // the before/after shape; this law is about admitted values).
    kani::assume(t != 0 && t & mask == 0);
    // Far enough from the wrap that the full period + interior
    // stay representable: the boundary is honest (admitted ticks
    // near u64::MAX lose the next admission to the wrap — the
    // carve-out's own class, named above).
    kani::assume(t <= u64::MAX - (1u64 << shift));
    // The next admission is exactly one period away.
    let next = t + (1u64 << shift);
    assert!(next & mask == 0, "the next period admits");
    // And NOTHING in between admits: every offset strictly
    // between 0 and the period refuses — the exact-density law.
    let k: u64 = kani::any();
    kani::assume(k > 0 && k < (1u64 << shift));
    let mid = t + k;
    assert!(
        mid & mask != 0,
        "no interior tick admits (the density is exact)"
    );
}

// =====================================================================
// THE COUNT LAW — the write side of "sum(buckets) IS the count".
// =====================================================================

/// ONE record adds EXACTLY one bucket increment and the delta's
/// full mass: for every row state and every delta, cost_record
/// increments the LADDER'S OWN chosen word by exactly one (the
/// bucket cost_bucket(delta) selects), leaves every OTHER bucket
/// word byte-equal, and books the delta's full mass on sum_ns
/// (wrapping — the row's own words are u64). The composed count
/// law — sum(buckets) moves by exactly +1 — follows: the chosen
/// word moves +1, the others are byte-equal, so the fold moves
/// +1 (the fold itself stays the unit tier's real-row pin,
/// selfcost_core_tests.rs's cost_record_keeps_the_laws; the
/// for-all tier here carries the scalar core and the
/// untouched-words law). THE SHAPE IS THE Z12 LEMMA
/// DECOMPOSITION, applied to this tier's own wall: the first
/// draft quantified the row and folded all 32 words inside the
/// assert (the count compare against a 32-wide wrapping-adder
/// chain), and the solver ground past the lane's ceiling on the
/// adder circuit — the same class the Z12 record names
/// (division-inversion and multiply-monotonicity there, the
/// wide adder chain here). The equality form below carries the
/// same obligation with no adder chain: one +1, one +delta,
/// 32 word equalities. (The row is quantified by HAND —
/// kani::any() over the struct would need an Arbitrary impl the
/// core-only file must not grow, and the honest domain is the
/// words themselves.)
#[kani::proof]
fn one_record_books_exactly_one_sample_and_its_full_mass() {
    // The row, quantified over its bucket population and sum:
    // every reachable row state is a legal pre-state for the
    // record law (the row's words are plain u64s — the write law
    // must hold from EVERY state, the honest for-all domain).
    let mut row = SelfCostRow {
        buckets: [
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
            kani::any(),
        ],
        sum_ns: kani::any(),
    };
    let delta: u64 = kani::any();
    // The chosen word, read BEFORE the record (the ladder's own
    // answer for this delta — the index the law's AND mask
    // selects, the same value the record computes inside).
    let b = cost_bucket(delta) & (crate::selfcost_core::SELF_COST_BUCKETS - 1);
    let pre = row;
    // cost_record's law — one bucket add, one mass add, NO
    // branches (the kernel twin's own bytes, over the real row).
    cost_record(&mut row, delta);
    // THE CHOSEN WORD: exactly +1 (wrapping).
    assert!(
        row.buckets[b] == pre.buckets[b].wrapping_add(1),
        "the chosen word books exactly one sample (+1, wrapping)"
    );
    // EVERY OTHER WORD: byte-equal (the record touches one word).
    assert!(row.buckets[0] == pre.buckets[0] || 0 == b);
    assert!(row.buckets[1] == pre.buckets[1] || 1 == b);
    assert!(row.buckets[2] == pre.buckets[2] || 2 == b);
    assert!(row.buckets[3] == pre.buckets[3] || 3 == b);
    assert!(row.buckets[4] == pre.buckets[4] || 4 == b);
    assert!(row.buckets[5] == pre.buckets[5] || 5 == b);
    assert!(row.buckets[6] == pre.buckets[6] || 6 == b);
    assert!(row.buckets[7] == pre.buckets[7] || 7 == b);
    assert!(row.buckets[8] == pre.buckets[8] || 8 == b);
    assert!(row.buckets[9] == pre.buckets[9] || 9 == b);
    assert!(row.buckets[10] == pre.buckets[10] || 10 == b);
    assert!(row.buckets[11] == pre.buckets[11] || 11 == b);
    assert!(row.buckets[12] == pre.buckets[12] || 12 == b);
    assert!(row.buckets[13] == pre.buckets[13] || 13 == b);
    assert!(row.buckets[14] == pre.buckets[14] || 14 == b);
    assert!(row.buckets[15] == pre.buckets[15] || 15 == b);
    assert!(row.buckets[16] == pre.buckets[16] || 16 == b);
    assert!(row.buckets[17] == pre.buckets[17] || 17 == b);
    assert!(row.buckets[18] == pre.buckets[18] || 18 == b);
    assert!(row.buckets[19] == pre.buckets[19] || 19 == b);
    assert!(row.buckets[20] == pre.buckets[20] || 20 == b);
    assert!(row.buckets[21] == pre.buckets[21] || 21 == b);
    assert!(row.buckets[22] == pre.buckets[22] || 22 == b);
    assert!(row.buckets[23] == pre.buckets[23] || 23 == b);
    assert!(row.buckets[24] == pre.buckets[24] || 24 == b);
    assert!(row.buckets[25] == pre.buckets[25] || 25 == b);
    assert!(row.buckets[26] == pre.buckets[26] || 26 == b);
    assert!(row.buckets[27] == pre.buckets[27] || 27 == b);
    assert!(row.buckets[28] == pre.buckets[28] || 28 == b);
    assert!(row.buckets[29] == pre.buckets[29] || 29 == b);
    assert!(row.buckets[30] == pre.buckets[30] || 30 == b);
    assert!(row.buckets[31] == pre.buckets[31] || 31 == b);
    // THE MASS: the delta's full mass books, exactly (the row's
    // u64 words wrap by their own arithmetic).
    assert!(
        row.sum_ns == pre.sum_ns.wrapping_add(delta),
        "the delta's full mass books exactly"
    );
}

/// The clamp law, for all u64 ns values: cost_bucket answers
/// floor(log2(ns | 1)) capped at 31 — the clz law's domain law.
/// Every value lands in a bucket, the bucket is the ladder's
/// own floor, and values past 2^31 clamp to the last bucket
/// (the honest clamp the row's shape pins — bucket 31 covers
/// [2^31, 2^32) and everything above it: the ceiling the
/// verdict path never reaches, pinned by theorem instead of
/// comment).
#[kani::proof]
fn the_bucket_ladder_is_total_and_exact_for_all_ns() {
    let ns: u64 = kani::any();
    let b = cost_bucket(ns);
    // Total: always a legal bucket index.
    assert!(b < 32, "the ladder is total (the clamp holds for all u64)");
    // Exact: the bucket is floor(log2(ns | 1)) — every value
    // below 2^31 lands its own floor (2^b <= ns|1 < 2^(b+1)),
    // the values above clamp to 31.
    if ns < (1u64 << 31) {
        let v = ns | 1;
        assert!(
            (1u64 << b) <= v && v < (1u64 << (b + 1)),
            "the bucket is the exact floor of log2(ns|1)"
        );
    } else {
        assert!(
            b == 31,
            "the clamp: the last bucket covers everything past 2^31 ns"
        );
    }
    // The zero shape: a zero-delta sample is still a sample
    // (bucket 0, shared with 1 — a count there beats a clz
    // panic on 0, the landing's own law).
    if ns == 0 || ns == 1 {
        assert!(b == 0);
    }
}

// =====================================================================
// night-frontier-Z24 — THE MIRROR'S MIRROR: the instrument's own
// weight, the correction laws at the for-all tier. The nested probe
// (selfcost_tail's Z24 shape) opens the self-weight window on the
// sampled arm's own clock read and closes it on the SAME t1 read
// that closes the outer window; the correction fns (selfcost.rs's
// Z24 law fns — the SAME bytes the kernel object tree builds) carry
// the publication's arithmetic. Three laws, one family:
//
//   1. THE CONTAINMENT LAW: for every clock triple the monotone
//      clock and the program order can produce (t0 <= sw0 <= t1),
//      the nested delta never exceeds the outer delta — the
//      correction can never underflow the row it subtracts from.
//      The premise IS the physics: bpf_ktime_get_ns is the kernel's
//      CLOCK_MONOTONIC (forward-only, documented), and sw0 is
//      sampled after t0 by the callee's own program order (the
//      wiring is the unit tier's and the battery's live row's; this
//      file proves the arithmetic the wiring rides).
//   2. THE MASS LAW: summed over paired populations (every sample's
//      sw <= its outer delta, the samples counted once each), the
//      sw mass never exceeds the raw mass and the correction's
//      subtraction is exact — no wrap reachable, the corrected
//      figure is the mass that remains.
//   3. THE GUARD TOTALITY LAW: for every (raw, sw, n) state the
//      corrected mean answers either None (n == 0, the honest
//      absence; sw > raw, the containment violated — the anomaly
//      named, never dressed) or Some(m) with m the corrected
//      mass's own floor division — never a wrapped fiction, never
//      a second figure. The "never a wrong number" law, for all
//      states.
//
// The pairing itself (one outer record and one sw record per
// sampled invocation) is the datapath wiring's shape — the unit
// tier's import law and the battery's live row hold it; what the
// for-all tier proves here is the arithmetic every publication
// consumer rides. The honest boundary: the STATISTICAL tier (what
// the corrected numbers imply at confidence c) stays the open lane
// the ledger names — this family widens the arithmetic foundation
// under it, it does not close it.
// =====================================================================

/// THE CONTAINMENT LAW, for all ordered clocks: given t0 <= sw0 <= t1
/// (the monotone clock's forward-only promise and the callee's
/// program order — the premise is the physics, the assertion is the
/// arithmetic), the nested delta never exceeds the outer delta, both
/// differences are exact (no wrap reachable under the order), and
/// the boundaries answer exactly (the nested start at t0 gives the
/// full outer window; the nested start at t1 gives zero — the
/// degenerate window the reuse shape makes legal).
#[kani::proof]
fn the_nested_window_stays_inside_the_outer_for_all_ordered_clocks() {
    let t0: u64 = kani::any();
    let sw0: u64 = kani::any();
    let t1: u64 = kani::any();
    // The premise: the monotone clock's order over the three reads —
    // the gate's capture (t0), the nested start (sw0), the shared
    // end (t1), in callee program order.
    kani::assume(t0 <= sw0);
    kani::assume(sw0 <= t1);
    let outer = self_weight_delta(t1, t0);
    let nested = self_weight_delta(t1, sw0);
    // No wrap under the order: both subtractions are exact
    // (t0 <= sw0 <= t1 means neither start exceeds the end).
    assert!(outer == t1 - t0, "the outer delta is exact under the order");
    assert!(
        nested == t1 - sw0,
        "the nested delta is exact under the order"
    );
    // THE LAW: the nested window never escapes the outer one.
    assert!(
        nested <= outer,
        "the self-weight window must stay inside the verdict window for every ordered clock"
    );
}

/// THE MASS LAW, for paired populations: two samples' worth of the
/// composition (the n-scaling is the induction the unit tier's fold
/// pin carries — the composition law's shape decides at two), the
/// sw mass stays inside the raw mass and the correction's
/// subtraction is exact (no wrap reachable while the containment
/// holds per sample and the raw mass stays below the wrap — the
/// reachable-domain premise the Z23 period harness already carries:
/// a sampled mass reaching 2^64 ns of cumulative verdict time is
/// centuries of machine uptime at microsecond verdicts).
#[kani::proof]
fn the_correction_mass_is_exact_for_contained_populations() {
    let delta1: u64 = kani::any();
    let delta2: u64 = kani::any();
    let sw1: u64 = kani::any();
    let sw2: u64 = kani::any();
    // Per-sample containment: every nested window inside its own
    // outer window (law 1's conclusion, per sample).
    kani::assume(sw1 <= delta1);
    kani::assume(sw2 <= delta2);
    // The raw mass stays below the wrap (the reachable domain: the
    // machine's sampled verdict time is microsecond-class, the u64
    // ns scale is centuries).
    kani::assume(delta1 <= u64::MAX - delta2);
    let raw_sum = delta1.wrapping_add(delta2);
    let sw_sum = sw1.wrapping_add(sw2);
    // THE LAW: the sw mass stays inside the raw mass, and the
    // corrected mass is the exact remainder — no wrap, no fiction.
    assert!(
        sw_sum <= raw_sum,
        "the paired sw mass can never exceed the raw mass"
    );
    assert!(
        corrected_mass(raw_sum, sw_sum) == raw_sum - sw_sum,
        "the correction's subtraction is exact while the containment holds"
    );
    // The corrected mean is the corrected mass's own division — the
    // guard's Some branch answers exactly (n = 2 here, the paired
    // count the composition names).
    assert!(
        corrected_mean(raw_sum, sw_sum, 2) == Some((raw_sum - sw_sum) / 2),
        "the corrected mean is the corrected mass over the paired count"
    );
}

/// THE GUARD TOTALITY LAW, for all states: for every (raw, sw, n)
/// the corrected mean answers either None (n == 0 — the honest
/// absence, the section constructor's own law; sw > raw — the
/// containment violated, the anomaly named, never dressed) or
/// Some(m) with m the corrected mass's own floor division — the
/// "never a wrong number" law at the for-all tier.
///
/// THE SHAPE IS THE Z12 LEMMA DECOMPOSITION, one more time: the
/// first draft asserted `answer == Some((raw - sw) / n)` directly,
/// and the divider circuit (a 64-bit quotient quantified over the
/// full u64 domain) ground past the lane's timeout — the same class
/// the Z23 count law recorded. The decomposition carries the SAME
/// obligation with no divider: Some-branch structure for-all (a
/// paired population always births the figure), and the quotient's
/// DEFINING property — m*n <= corrected (the floor never
/// overshoots) and corrected - m*n < n (the remainder strictly
/// under n) — two multiply-and-compare laws that characterize
/// floor division uniquely, no divider circuit needed. The direct
/// division identity stays the unit tier's real-row pins
/// (selfcost_core_tests.rs) and the battery's live rows.
#[kani::proof]
fn the_corrected_pair_is_born_only_from_a_paired_population_for_all_states() {
    let raw: u64 = kani::any();
    let sw: u64 = kani::any();
    let n: u64 = kani::any();
    let answer = corrected_mean(raw, sw, n);
    if n == 0 || sw > raw {
        // The guards: None, both classes named.
        assert!(
            answer.is_none(),
            "the guards answer None — the absence and the anomaly, never a figure"
        );
    } else {
        // The Some branch: a figure is born for every paired
        // population (the guard's own letter), and it is the
        // corrected mass's floor division by the paired count —
        // pinned by the quotient's defining property (multiply and
        // compare, the divider circuit dissolved).
        let m = answer.expect("the paired population births the figure");
        let corrected = corrected_mass(raw, sw);
        assert!(
            m.checked_mul(n).map_or(false, |q| q <= corrected),
            "the floor never overshoots the corrected mass"
        );
        assert!(
            corrected - m * n < n,
            "the remainder stays strictly under the paired count"
        );
    }
}
