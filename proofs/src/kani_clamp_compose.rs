// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-frontier-Z26 (D26) — the clamp conservation theorem's
//! Tier C: the window-integral composition, the wire-volume
//! bound's own arithmetic (the Z12-decomposed linear form over
//! banded shadow sets, the kani_clamp.rs sibling — the 600-line
//! cap's pure move, one family, two files, one ledger, the Z24/
//! Z25 precedent; the clamp gate counts both).
//!
//! THE COMPOSITION, stated in full:
//!
//! * LEMMA ONE — the one-round recurrence (the step): from P1
//!   (byte conservation) + P2 (the in-flight bound) at one
//!   state, and the STATED round-trip lag premise (every byte
//!   acknowledged at `now` was sent at least one round
//!   earlier), the sender's total never runs one window ahead
//!   of its own past: `sent_now <= sent_lag + window`. This is
//!   the accumulated bound's induction step — the Z17 shape
//!   ("a violation at any depth is a FIRST round failing this
//!   law"), machine-checked for every banded state.
//! * LEMMA TWO — the three-round chained witness (the
//!   telescoping): four lawful states chained by the lag
//!   premise at every round compose `sent_3 <= sent_0 + 3 x
//!   window` — the accumulation verified as pure substitution,
//!   the wiring a single round cannot see. Depth three is the
//!   witnessed shape; deeper chains ride the same induction
//!   plus the sampled tier's 4096-case driver (the boundary
//!   stated, never assumed away — the assembled-driver census
//!   precedent D25 set).
//! * LEMMA THREE — the in-band quota conversion (the clean
//!   row): when the advertised window is a true in-band BDP
//!   (Tier 0's product form: `window x 1e6 <= rate x rtt`) and
//!   the span's round-trip floor is the window's own RTT term,
//!   the accumulated bound converts into the INGRESS TWIN of
//!   the engine theorem's aggregate bound:
//!
//!     sent_delta x 1_000_000 <= rate x span + window x 1_000_000
//!
//!   — the wire volume over any span is the policy's own byte
//!   budget for that span plus ONE window of convergence slack,
//!   in u128 exact arithmetic, the round count pinned by its
//!   defining property (`k x rtt <= span`, multiply-and-
//!   compare, never a division circuit). This assembled shape
//!   stands RETIRED FROM KANI BY CENSUS — the record and its
//!   carrier in the section below — carried by the sampled
//!   tier's cooperative driver family (clamp_laws.rs, the
//!   in-band quota row asserted live over random schedules,
//!   4096 shrinkable cases); the conversion's LAW is pure
//!   substitution over the premises the kept lemmas carry,
//!   and the driver's 4096-case lane is the same carrier the
//!   Z25 census gave its own retired assembly.
//!
//! THE BANDS, stated (the Z12 domain discipline — every shadow
//! banded to its true domain, never a generic ceiling where the
//! law's own bound is tighter): wire counters below 2^63 (the
//! u64 counter class), the window inside the band's own ceiling
//! (2^21, one MiB and margin), the sanitized rate at 2^32, the
//! RTT at the u32 domain, the round count inside 2^32. Every
//! product the composition asserts stays under 2^96 — exact in
//! u128, never a silent wrap.

/// LEMMA ONE — the one-round recurrence: for EVERY banded state
/// carrying P1 (the byte-conservation ledger) and P2 (the
/// in-flight bound), with the round-trip lag premise stated
/// (every acknowledged byte was sent at least one round
/// earlier — the world's propagation promise, assumed never
/// proven, the ktime-premise precedent), the sender's total
/// never exceeds its one-round-ago total plus the window: the
/// window-integral's induction step.
#[kani::proof]
fn the_one_round_recurrence_composes_for_all_states() {
    let sent_now: u128 = kani::any();
    let acked_now: u128 = kani::any();
    let in_flight_now: u128 = kani::any();
    let sent_lag: u128 = kani::any();
    let window: u128 = kani::any();
    kani::assume(sent_now < (1u128 << 63));
    kani::assume(acked_now < (1u128 << 63));
    kani::assume(in_flight_now < (1u128 << 63));
    kani::assume(sent_lag < (1u128 << 63));
    kani::assume(window < (1u128 << 63));
    // P1: the byte-conservation ledger at now.
    kani::assume(sent_now == acked_now + in_flight_now);
    // P2: the in-flight bound at now.
    kani::assume(in_flight_now <= window);
    // The round-trip lag premise: every byte acknowledged at now
    // was on the wire at least one round earlier (the span's
    // round-trip floor — the propagation promise, stated).
    kani::assume(acked_now <= sent_lag);
    assert!(
        sent_now <= sent_lag + window,
        "the one-round recurrence failed: the sender ran more than one window ahead"
    );
}

/// LEMMA TWO — the three-round chained witness: for EVERY four
/// banded lawful states chained by the lag premise at every
/// round, the accumulated bound composes — `sent_3 <= sent_0 +
/// 3 x window`. The telescoping is pure substitution (three
/// applications of the one-round law); this harness pins the
/// CHAIN's wiring at a witnessed depth, the shape a single
/// round's arithmetic cannot see. Deeper chains ride the same
/// induction (a violation at depth k + 1 is a first round
/// failing lemma one) beside the sampled tier's driver family
/// — the boundary stated, the D25 assembled-driver precedent.
#[kani::proof]
fn the_three_round_chain_witnesses_the_accumulation_for_all_states() {
    let sent: [u128; 4] = [kani::any(), kani::any(), kani::any(), kani::any()];
    let acked: [u128; 4] = [kani::any(), kani::any(), kani::any(), kani::any()];
    let in_flight: [u128; 4] = [kani::any(), kani::any(), kani::any(), kani::any()];
    let window: u128 = kani::any();
    for i in 0..4 {
        kani::assume(sent[i] < (1u128 << 63));
        kani::assume(acked[i] < (1u128 << 63));
        kani::assume(in_flight[i] < (1u128 << 63));
        // P1 and P2 at every chained state.
        kani::assume(sent[i] == acked[i] + in_flight[i]);
        kani::assume(in_flight[i] <= window);
    }
    kani::assume(window < (1u128 << 63));
    // The lag premise at every round boundary: the bytes
    // acknowledged by round i+1 were on the wire by round i.
    for i in 0..3 {
        kani::assume(acked[i + 1] <= sent[i]);
    }
    assert!(
        sent[3] <= sent[0] + 3 * window,
        "the three-round chain broke the accumulated one-window-per-round bound"
    );
}

// LEMMA THREE — the in-band quota conversion (the clean
// row): RETIRED FROM KANI BY CENSUS, the record honest (the
// Z25 Tier D discipline). The assembled shape was built and
// measured: five u128 multiplies (the 95-bit rate-times-span
// product, the sent-delta-times-million, the
// rounds-times-window, the rounds-times-rtt, the
// window-times-million) measured at 201,254 variables /
// 1,131,601 clauses, undecided past 400 seconds — deeper than
// every shape the Z25 census recorded, and in the exact
// circuit class the Z12 census retired (multiply-
// monotonicity: the conversion's chain scales the BDP premise
// by the round count and the wire volume by a million, and
// every decomposition route — the k-scaling lemma, the
// product-domain split, the quotient restate — passes through
// a monotone-multiply step the solver must bit-blast whole).
// The conversion's CONTENT lives, carried: the sampled tier's
// cooperative driver family asserts the in-band quota row
// live over 4096 shrinkable random schedules (the premises
// enforced by construction: the driver's window IS the law's
// own target_window_bytes, its lag discipline IS the round-trip
// premise, its in-band flag IS the band's own position), the
// same carrier the Z25 census gave its retired mass identity
// and assembled driver. The reopen levers, named: a solver
// generation that common-subexpresses chained multiplies, or a
// multiply-monotonicity comparator lemma the solver accepts
// as a rewrite — the same doors the Z12/Z25 records hold.
// The retired shape's body (kept out of the compiled tree the
// Tier D way): five banded shadows — sent_delta (< 2^63),
// rounds (< 2^32), window (< 2^21, the band's own ceiling),
// rate_capped (<= 2^32, the sanitize cap), rtt_floor (< 2^32),
// span (< 2^63) — with the accumulated form (sent_delta <=
// (rounds + 1) x window), the round count's defining property
// (rounds x rtt_floor <= span), and the in-band BDP product
// form (window x 1e6 <= rate_capped x rtt_floor) as stated
// premises, asserting the conversion's conclusion
// (sent_delta x 1e6 <= rate_capped x span + window x 1e6).
// The sampled tier's cooperative driver carries exactly this
// assertion over 4096 shrinkable schedules whose premises are
// enforced by construction rather than stated.
