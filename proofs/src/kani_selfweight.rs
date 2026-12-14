// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-frontier-Z24 (the mirror's mirror): the instrument's own
//! weight, the correction laws at the for-all tier — the sampler
//! theorem family's sibling file (the 600-line law's pure move, the
//! NIGHT-improve-44 rule: one family, two files, one ledger — the
//! sampler gate counts both). The nested probe (selfcost_tail's Z24
//! shape) opens the self-weight window on the sampled arm's own clock
//! read and closes it on the SAME t1 read that closes the outer
//! window; the correction fns (selfcost.rs's Z24 law fns — the SAME
//! bytes the kernel object tree builds, the #[path] include law) carry
//! the publication's arithmetic. Three laws, one family:
//!
//!   1. THE CONTAINMENT LAW: for every clock triple the monotone
//!      clock and the program order can produce (t0 <= sw0 <= t1),
//!      the nested delta never exceeds the outer delta — the
//!      correction can never underflow the row it subtracts from.
//!      The premise IS the physics: bpf_ktime_get_ns is the kernel's
//!      CLOCK_MONOTONIC (forward-only, documented), and sw0 is
//!      sampled after t0 by the callee's own program order (the
//!      wiring is the unit tier's and the battery's live row's; this
//!      file proves the arithmetic the wiring rides).
//!   2. THE MASS LAW: summed over paired populations (every sample's
//!      sw <= its outer delta, the samples counted once each), the
//!      sw mass never exceeds the raw mass and the correction's
//!      subtraction is exact — no wrap reachable, the corrected
//!      figure is the mass that remains.
//!   3. THE GUARD TOTALITY LAW: for every (raw, sw, n) state the
//!      corrected mean answers either None (n == 0, the honest
//!      absence; sw > raw, the containment violated — the anomaly
//!      named, never dressed) or Some(m) with m the corrected
//!      mass's own floor division — never a wrapped fiction, never
//!      a second figure. The "never a wrong number" law, for all
//!      states.
//!
//! The pairing itself (one outer record and one sw record per
//! sampled invocation) is the datapath wiring's shape — the unit
//! tier's import law and the battery's live row hold it; what the
//! for-all tier proves here is the arithmetic every publication
//! consumer rides. The honest boundary: the STATISTICAL tier (what
//! the corrected numbers imply at confidence c) stays the open lane
//! the ledger names — this family widens the arithmetic foundation
//! under it, it does not close it.

use crate::selfcost_core::{corrected_mass, corrected_mean, self_weight_delta};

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
