// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-frontier-Z26 (D26) — the clamp conservation theorem: the
//! cooperative sender's wire-volume bound, machine-checked. The
//! README's prose claim since schema v25 — "cooperative TCP
//! senders hold their in-flight bytes down BEFORE the bytes cross
//! the link" — was, before this rung, the lane's live evidence
//! (the probe rows, the A/B harness's wire verdict) plus the
//! law's own arithmetic pins (test/ebpf/limiter/recwn_tests.rs's
//! exact-value twins). What no instrument held was the CLAIM's
//! own shape: for EVERY cooperative sender schedule, the wire
//! never carries more than the acknowledged stream plus one
//! clamped window — and, composed with the clamp's own
//! bandwidth-delay law, one window per round-trip. This rung
//! turns the composition into solver verdicts, the Z25 shape one
//! lane over: not a new law, the WHOLE lane.
//!
//! THE SHAPE, three tiers, every boundary stated:
//!
//! * **TIER 0 — the clamp's own arithmetic (the kernel bytes).**
//!   Two theorems over the includeable law itself (`recwn_core`,
//!   ebpf/src/recwn.rs via #[path] — the same bytes the kernel
//!   object builds): the target window's TOTALITY and band
//!   membership for every (u64 rate, u32 rtt) — kani's own
//!   overflow discipline proves the plain u64 multiply
//!   overflow-impossible for every input, the sanitize cap's
//!   claim upgraded from prose to verdict — and the BDP
//!   ceiling in product form (window x 1e6 <= rate x rtt +
//!   the band floor x 1e6, the multiply-and-compare discipline,
//!   never a division circuit): the clamp's window is one
//!   pipe's worth of bytes, never more than the floor's
//!   margin above it. The law's OTHER three arithmetic
//!   contracts — the retune's extend-never-shrink law, the
//!   sub-floor byte-exactness contract, the srtt
//!   monotonicity — stand RETIRED FROM KANI BY CENSUS (the
//!   two-call comparison family; the record and the carrier
//!   below).
//! * **TIER A — the conservation account (the interleaved
//!   tier).** The cooperative-sender model (clamp_model.rs, the
//!   Z17 shape): P1 the byte-conservation ledger, P2 the
//!   in-flight bound, and the three segment families (the
//!   cooperative send's admit guard, the drain's outstanding
//!   guard, the retransmit/idle plumbing). Three single-step
//!   preservation harnesses — for EVERY (P1 + P2) state, every
//!   segment preserves the account — so by the Z17 induction
//!   ("a violation is a first law-failing segment") every
//!   interleaving of every length preserves it. The retransmit
//!   verb books its own named column and is bounded by NO
//!   window law (the lossy-link physics the ECN lane owns) —
//!   the residue is carried, never conflated.
//! * **TIER C — the window-integral composition** (the sibling
//!   file kani_clamp_compose.rs, the 600-line cap's pure move):
//!   the one-round recurrence (sent-now <= sent-lag + window,
//!   from P1 + P2 + the stated round-trip lag premise) and
//!   the three-round chained witness (the telescoping
//!   accumulation machine-checked at depth three — deeper
//!   chains ride the same induction shape plus the sampled
//!   tier's 4096-case driver). The in-band quota conversion —
//!   the ingress twin of D25's aggregate bound (sent-delta x
//!   1e6 <= rate x span + window x 1e6) — stands RETIRED FROM
//!   KANI BY CENSUS with its record and carrier below: every
//!   decomposition route passes through the
//!   multiply-monotonicity class the Z12 census itself retired.
//!
//! THE CENSUS, honest (the retired shapes, measured, with
//! their carriers — the Z25 Tier D discipline):
//!   * the TWO-CALL COMPARISON family (three shapes, every one
//!     measured grinding past the local ceilings at ~14.7k
//!     variables, SAT checks deep): the extend-never-shrink law,
//!     the sub-floor byte-exactness contract, the srtt
//!     monotonicity — each compares two independent executions
//!     of the law's const-division circuit (measured_window
//!     versus layer1_window, or two measured windows at
//!     different srtts), and CBMC does not common-subexpress
//!     even IDENTICAL calls — the same division-inversion
//!     circuit class the Z12 census named and retired with.
//!     Carried by the sampled tier's order-laws family
//!     (clamp_laws.rs, 4096 shrinkable cases) beside the
//!     reference-equality family and the boundary vectors.
//!   * the IN-BAND QUOTA CONVERSION (the clean row's assembled
//!     form): measured at 201,254 variables / 1,131,601
//!     clauses, undecided past 400 seconds — five u128
//!     multiplies including the 95-bit rate-times-span product
//!     and the chained k-times-window-times-million, deeper
//!     than every shape the Z25 census recorded. Every
//!     decomposition route (the k-scaling lemma, the
//!     product-domain split) passes through the
//!     multiply-monotonicity class the Z12 census retired from
//!     kani — the same wall. Carried by the sampled tier's
//!     cooperative driver family (the in-band quota row
//!     asserted live over random schedules, 4096 shrinkable
//!     cases). The reopen levers, named: a solver generation
//!     that common-subexpresses chained multiplies or the
//!     duplicated law call, or a multiply-monotonicity
//!     comparator lemma the solver accepts as a rewrite —
//!     the same doors the Z12/Z25 records hold.
//!
//! THE HONEST BOUNDARY, stated (the rows this theorem does NOT
//! carry): the clean quota conversion rides the in-band premises
//! (the raw BDP inside the [2 x MSS, 1 MiB] band, the span's
//! round-trip floor equal to the window's own RTT term). On the
//! band's floor edge (a tiny rate whose window the two-segment
//! floor lifts) the window EXCEEDS one BDP by the floor's
//! margin, and on a short link (a round-trip below the 200 ms
//! cadence floor) the window admits rate x 200ms of pipe while
//! the rounds cycle faster — the honest multiple the recwn
//! header itself names ("on a genuinely 50 ms link the window
//! now admits 4x that link's BDP"). In both positions the
//! GENERAL row still holds (one window per round-trip, every
//! schedule) — the conversion's slack terms are what the
//! premises price. Retransmission volume is OUTSIDE the
//! new-data bound (its own column, unbounded by any window
//! law); a non-cooperative sender is OUTSIDE the model (the
//! README's remaining-drops honesty — the policer still owns
//! that class).
//!
//! THE CALIBRATION (the ledger's own law): the negative
//! controls — the cooperative guard dropped (a sender past the
//! window), the drain's outstanding guard inverted (an ACK
//! minting negative in-flight), and the one-round recurrence
//! with the lag premise dropped — are run-by-run instruments,
//! refuted on the calibration run and recorded in
//! verifier-clamp-ledger.json; the committed tree carries only
//! the green theorem harnesses.

use crate::clamp_model::{SenderAccount, ack_seg, idle_seg, retx_seg, send_seg};
use crate::recwn_core::{
    RECWN_RATE_SANITIZE_CAP, RECWN_WINDOW_MAX_BYTES, RECWN_WINDOW_MIN_BYTES,
    target_window_bytes,
};

// ── Tier 0: the clamp's own arithmetic (the kernel bytes) ───────────

/// THE TOTALITY AND BAND THEOREM: for EVERY (u64 rate, u32
/// rtt) — the full hostile domain, no sanitize premise — the
/// kernel's own `target_window_bytes` answers inside the
/// [2 x MSS, 1 MiB] band. kani's overflow discipline carries
/// the second half: the law's PLAIN u64 multiply (the BPF ISA's
/// no-widening-multiply constraint that forbids the checked
/// form) is proven overflow-impossible for every input here —
/// the sanitize cap's own doc claim ("overflow-impossible by
/// construction"), upgraded from prose to verdict. The
/// block-verdict shape (rate zero reading as the floor) rides
/// the band, not a panic.
#[kani::proof]
fn the_target_window_is_total_and_banded_for_all_inputs() {
    let rate: u64 = kani::any();
    let rtt_us: u32 = kani::any();
    let w = target_window_bytes(rate, rtt_us);
    assert!(w >= RECWN_WINDOW_MIN_BYTES, "the window fell under the band floor");
    assert!(w <= RECWN_WINDOW_MAX_BYTES, "the window rose past the band ceiling");
}

/// THE BDP CEILING, product form: for EVERY (rate, rtt), the
/// window never exceeds one bandwidth-delay product plus the
/// band floor's margin — `window x 1,000,000 <= rate_capped x
/// rtt + floor x 1,000,000`, in u128 exact arithmetic, the
/// quotient pinned by the multiply-and-compare discipline (the
/// Z24 discipline: never a division circuit). This is Tier C's
/// stated premise: the clamp's window is one pipe's worth of
/// bytes, never more than the floor's margin above it.
#[kani::proof]
fn the_window_never_exceeds_its_bdp_plus_the_band_floor_for_all_inputs() {
    let rate: u64 = kani::any();
    let rtt_us: u32 = kani::any();
    let w = u128::from(target_window_bytes(rate, rtt_us));
    let rate_capped = u128::from(rate.min(RECWN_RATE_SANITIZE_CAP));
    let rtt = u128::from(rtt_us);
    let floor = u128::from(RECWN_WINDOW_MIN_BYTES);
    assert!(
        w * 1_000_000 <= rate_capped * rtt + floor * 1_000_000,
        "the window exceeded one BDP plus the band floor's margin"
    );
}

// THE EXTEND-NEVER-SHRINK LAW: RETIRED FROM KANI BY CENSUS —
// the two-call comparison family (measured_window versus
// layer1_window: two independent const-division circuits, no
// CSE even on identical calls), every shape grinding past the
// local ceilings at ~14.7k variables, the same
// division-inversion class the Z12 census named. Carried by
// the sampled tier's order-laws family (clamp_laws.rs, 4096
// shrinkable cases). The law itself, for the record: for
// every (rate, measured srtt), the retune's window never
// falls below the cadence-floor derivation — night-T-3's own
// contract ("the retune can only extend the pipe, never
// shrink it").

// THE SUB-FLOOR BYTE-EXACTNESS CONTRACT: RETIRED FROM KANI BY
// CENSUS with the family above (the equality of two law
// executions grinds the same circuit). Carried by the sampled
// tier's order-laws family and the reference-equality family.
// The law itself, for the record: for every rate and every
// measured srtt below the 200 ms cadence floor, the runtime
// law answers the v25 derivation BYTE FOR BYTE (the retune's
// contract that a short link answers the exact layer1
// window).

// THE MONOTONICITY LAW: RETIRED FROM KANI BY CENSUS with the
// family above (two measured windows at different srtts —
// the same two-call shape). Carried by the sampled tier's
// order-laws family. The law itself, for the record: for
// every rate and every pair of measured RTTs, a longer
// measured link never narrows the window — the pipe only
// extends (the satellite class the floor under-admitted).

// ── Tier A: the conservation account's preservation ─────────────────

/// The account's shared pre-state: an arbitrary banded world
/// carrying the FULL induction hypothesis — never hidden inside
/// a constructor (the Z25 any_account_world discipline).
fn any_sender_state() -> (SenderAccount, u128) {
    let s = SenderAccount {
        sent_total: kani::any(),
        acked_total: kani::any(),
        in_flight: kani::any(),
        retx_total: kani::any(),
    };
    let window: u128 = kani::any();
    kani::assume(s.banded());
    kani::assume(window < (1u128 << 90));
    kani::assume(s.laws_ok(window));
    (s, window)
}

/// THE SEND FAMILY's preservation: for EVERY (P1 + P2) state
/// and every send the cooperative guard faces, the account
/// holds. The admitted path moves both of P1's sides equally
/// inside P2's guard; the refused path books nothing — a real
/// sender's split-into-fits sequence is a sequence of these
/// segments, and the guard is the sequence's arithmetic floor.
#[kani::proof]
fn every_send_segment_preserves_the_conservation_account_for_all_states() {
    let (mut s, window) = any_sender_state();
    let bytes: u64 = kani::any();
    send_seg(&mut s, bytes, window);
    assert!(s.laws_ok(window), "a send segment broke the conservation account");
}

/// THE ACK FAMILY's preservation: for EVERY (P1 + P2) state
/// and every acknowledgment, the account holds. The drain
/// retires only bytes actually outstanding (the guard that
/// keeps P1's ledger from minting); a real ACK's SACK/dupack
/// arithmetic is this same retire-only-what-is-outstanding
/// discipline, stated at the byte floor.
#[kani::proof]
fn every_ack_segment_preserves_the_conservation_account_for_all_states() {
    let (mut s, window) = any_sender_state();
    let acked: u64 = kani::any();
    ack_seg(&mut s, acked, window);
    assert!(s.laws_ok(window), "an ack segment broke the conservation account");
}

/// THE PLUMBING FAMILY's preservation: for EVERY (P1 + P2)
/// state, the retransmit and idle segments keep the account —
/// the plumbing never touches the new-data columns (the
/// retransmit books its own named residue, bounded by NO window
/// law, carried so no harness can silently conflate the two
/// volume classes). The induction's completeness demands every
/// verb carry the account, not only the ones that move it.
#[kani::proof]
fn every_plumbing_segment_preserves_the_conservation_account_for_all_states() {
    let (mut s, window) = any_sender_state();
    let bytes: u64 = kani::any();
    let seg: u8 = kani::any();
    match seg % 2 {
        0 => {
            retx_seg(&mut s, bytes);
        }
        _ => {
            idle_seg(&mut s);
        }
    }
    assert!(s.laws_ok(window), "a plumbing segment broke the conservation account");
}
