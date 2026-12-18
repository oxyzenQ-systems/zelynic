// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-frontier-Z30 (D30, the fail-open observability-independence
//! theorem): the for-all tier over the verdict path's relationship with
//! its own bookkeeping. The estate's standing posture — every
//! observability lane fails open (a stats insert that loses its race,
//! a full map, a missed debt row, an unsampled packet must never move
//! a verdict) — was written as prose in the datapath's own comments
//! and as examples in the rootless pins. This tier turns it into
//! machine-checked theorems over the SAME #[path]-included bytes the
//! kernel object builds:
//!
//!  * THE book-column lemma — for EVERY stats row and packet, the
//!    plain booking moves exactly its class's two columns and
//!    leaves every other word bit-identical (the CE pair, the
//!    saved words, the srtt ratchet untouched). THE FULL
//!    stats-blind equivalence (the Some-run's verdict and bucket
//!    identical to the None-run's, for all inputs) was censused
//!    like the Z12 shapes before it: the doubled enforce circuit
//!    measured past the one-harness fifteen-minute ceiling on this
//!    solver generation (two consecutive cancelled seats, the
//!    sibling lemmas green around it), so the for-all tier states
//!    the DECIDABLE lemmas and the equivalence law rides the
//!    SAMPLED tier — proofs/src/property_tests.rs's
//!    `enforce_is_stats_blind`, 4096 shrinkable cases per push —
//!    beside the fault battery's streams and the kernel leg's
//!    saturated maps. The reopen lever, the Z12 shape's own: a
//!    lemma decomposition that splits the equivalence into
//!    per-seam obligations the solver decides, or a wider seat.
//!  * THE debt-refusal theorem — for EVERY (debt, packet length),
//!    `debt_charge` succeeds only inside the 64 KiB cap and then
//!    lands exactly, and a refusal leaves the word untouched (the
//!    rescue lane's fail-open: a debt at its cap, or a packet
//!    larger than the whole cap, drops exactly as the pre-ECN
//!    verdict did);
//!  * THE rescue-column theorem — for EVERY stats row (hostile
//!    pre-state included) and packet length, `book_rescue` moves
//!    exactly its seven columns — the drop pair retired by the
//!    wrapping subtract, the allowed pair, the CE pair, the ECN
//!    saved word — and never touches the measured-srtt tail (the
//!    booking's own totality; a correction that wandered would be
//!    the silent-ledger lie class the counter law exists to kill).
//!
//! The D29 lane's own scope note names the composition seam this
//! family leaves to its siblings: the kani tier proves the CORE
//! laws for all inputs; the rootless fault battery
//! (test/ebpf/limiter/failopen_tests.rs) drives the composed
//! verdict path call-for-call with the observability lanes forced
//! to their failure postures; the supermassive leg runs the same
//! law against a real kernel with the pinned maps at capacity
//! (verifier-failopen-test.py). Three tiers, one law.
//!
//! Domain honesty (the standing kani_cores posture): the harnesses
//! quantify over the single-threaded semantics the for-all tier of
//! this estate has always pinned — the CAS sequences lower to
//! their sequential meaning under the model, so a lost CAS (the
//! SMP retry classes) is pinned by the Z17 interleaving family,
//! not here. What this tier adds is orthogonal: with NO
//! interleaving at all, no observability lane may move a verdict —
//! the precondition the SMP theorems compose on top of.

use crate::ecn_core;
use crate::math_core::{self, Bucket, LimiterStats, MAX_ENFORCABLE_BURST, Policy};

/// The standing policy constructor (kani_cores.rs's shape, restated
/// beside its source the SYSTEM_MAX_RATE note documents).
fn pol(rate: u64, burst: u64) -> Policy {
    Policy {
        rate_bps: rate,
        burst_bytes: burst,
        floor_bps: 0,
        ceil_bps: 0,
        group_id: 0,
        flags: 0,
    }
}

}

/// THE book-column lemma (night-frontier-Z30, D30, the censused
/// family's third seat): for EVERY stats row (hostile pre-state
/// included, the whole seventy-two bytes arbitrary) and EVERY
/// packet length, the plain booking `math::book` moves exactly the
/// two columns its verdict class names and leaves every other word
/// bit-identical — the CE pair, both saved words, and the v33
/// srtt ratchet untouched. Together with the rescue-column theorem
/// and the debt cap-refusal this is the for-all half of the
/// booking's honesty; the verdict's own independence from the row
/// rides the sampled tier (the census record in the module header).
#[kani::proof]
fn book_moves_exactly_its_class_columns_for_all_states() {
    let before = LimiterStats {
        packets_allowed: kani::any(),
        packets_dropped: kani::any(),
        bytes_allowed: kani::any(),
        bytes_dropped: kani::any(),
        ce_marked_packets: kani::any(),
        ce_marked_bytes: kani::any(),
        bytes_saved_by_edt: kani::any(),
        bytes_saved_by_ecn: kani::any(),
        measured_srtt_us: kani::any(),
    };
    let allowed: bool = kani::any();
    let len: u32 = kani::any();
    let mut row = before;
    math_core::book(&mut row, allowed, len);
    let mass = u64::from(len);
    if allowed {
        assert_eq!(
            row.packets_allowed,
            before.packets_allowed.wrapping_add(1),
            "the allowed count"
        );
        assert_eq!(
            row.bytes_allowed,
            before.bytes_allowed.wrapping_add(mass),
            "the allowed mass"
        );
        assert_eq!(row.packets_dropped, before.packets_dropped, "an allow touched the drop count");
        assert_eq!(row.bytes_dropped, before.bytes_dropped, "an allow touched the dropped mass");
    } else {
        assert_eq!(row.packets_allowed, before.packets_allowed, "a drop touched the allow count");
        assert_eq!(row.bytes_allowed, before.bytes_allowed, "a drop touched the allowed mass");
        assert_eq!(
            row.packets_dropped,
            before.packets_dropped.wrapping_add(1),
            "the dropped count"
        );
        assert_eq!(
            row.bytes_dropped,
            before.bytes_dropped.wrapping_add(mass),
            "the dropped mass"
        );
    }
    assert_eq!(row.ce_marked_packets, before.ce_marked_packets, "the CE pair");
    assert_eq!(row.ce_marked_bytes, before.ce_marked_bytes, "the CE mass");
    assert_eq!(row.bytes_saved_by_ecn, before.bytes_saved_by_ecn, "the ECN saved word");
    assert_eq!(row.bytes_saved_by_edt, before.bytes_saved_by_edt, "the retired word");
    assert_eq!(row.measured_srtt_us, before.measured_srtt_us, "the srtt ratchet");
}

/// THE debt-refusal theorem (night-frontier-Z30, D30): for EVERY
/// (debt word, packet length) a charge succeeds ONLY when the landed
/// word stays at or under the 64 KiB cap, lands exactly when it
/// succeeds, and a refusal — the cap-saturated word, the packet
/// larger than the whole cap, the hostile pre-state — leaves the
/// word bit-identical. This is the rescue lane's fail-open made
/// for-all: the over-budget ECT packet whose debt cannot charge
/// meets exactly the drop verdict the pre-ECN datapath carried,
/// never a fourth verdict class, and the debt word is never left
/// half-moved by a failed attempt.
#[kani::proof]
fn debt_charge_never_exceeds_the_cap_for_all_states() {
    let debt: u64 = kani::any();
    let len: u32 = kani::any();
    let mut word = debt;
    // The raw-place call shape the kernel lane rides (the access
    // discipline the debt pair's own docs carry).
    let debt_ptr = core::ptr::addr_of_mut!(word);
    let charged = ecn_core::debt_charge(debt_ptr, len);
    let want = u64::from(len);
    if charged {
        assert!(
            word <= ecn_core::ECN_DEBT_CAP,
            "a charge landed above the cap"
        );
        assert_eq!(word, debt.wrapping_add(want), "the charge landed wrong");
        assert!(
            debt <= ecn_core::ECN_DEBT_CAP,
            "a word already above the cap charged"
        );
    } else {
        assert_eq!(word, debt, "a refused charge moved the word");
        assert!(
            debt.saturating_add(want) > ecn_core::ECN_DEBT_CAP,
            "a charge inside the cap was refused"
        );
    }
}

/// THE rescue-column theorem (night-frontier-Z30, D30): for EVERY
/// stats row — hostile or drifted pre-state included, the whole
/// seventy-two bytes arbitrary — and EVERY packet length,
/// `book_rescue` moves exactly its seven columns: the legacy drop
/// pair retired by the wrapping subtracts (the fetch_add(u64::MAX)
/// form the exactness derives from), the allowed pair the plain
/// booking would have written, the CE pair, and the ECN saved word
/// one-for-one — and the measured-srtt tail (the v33 ratchet's own
/// word) is untouched. A correction that wandered — a column
/// skipped, a double subtraction, a stray write into the ratchet —
/// is the silent-ledger lie class the counter law exists to kill;
/// this theorem is the for-all wall against it.
#[kani::proof]
fn book_rescue_moves_exactly_its_columns_for_all_states() {
    // Field-wise symbolism (the Arbitrary note): LimiterStats is a
    // PRODUCTION repr(C) row — kani's derive never touches the law
    // bytes, so the hostile pre-state is built one symbolic u64 at a
    // time, the same totality over all seventy-two bytes.
    let before = LimiterStats {
        packets_allowed: kani::any(),
        packets_dropped: kani::any(),
        bytes_allowed: kani::any(),
        bytes_dropped: kani::any(),
        ce_marked_packets: kani::any(),
        ce_marked_bytes: kani::any(),
        bytes_saved_by_edt: kani::any(),
        bytes_saved_by_ecn: kani::any(),
        measured_srtt_us: kani::any(),
    };
    let len: u32 = kani::any();
    let mut row = before;
    math_core::book_rescue(&mut row, len);
    let mass = u64::from(len);
    assert_eq!(
        row.packets_allowed,
        before.packets_allowed.wrapping_add(1),
        "the allowed count"
    );
    assert_eq!(
        row.bytes_allowed,
        before.bytes_allowed.wrapping_add(mass),
        "the allowed mass"
    );
    assert_eq!(
        row.packets_dropped,
        before.packets_dropped.wrapping_add(u64::MAX),
        "the drop count retirement"
    );
    assert_eq!(
        row.bytes_dropped,
        before.bytes_dropped.wrapping_add(mass.wrapping_neg()),
        "the drop mass retirement"
    );
    assert_eq!(
        row.ce_marked_packets,
        before.ce_marked_packets.wrapping_add(1),
        "the CE count"
    );
    assert_eq!(
        row.ce_marked_bytes,
        before.ce_marked_bytes.wrapping_add(mass),
        "the CE mass"
    );
    assert_eq!(
        row.bytes_saved_by_ecn,
        before.bytes_saved_by_ecn.wrapping_add(mass),
        "the one-for-one saved word"
    );
    assert_eq!(row.bytes_saved_by_edt, before.bytes_saved_by_edt, "the retired word moved");
    assert_eq!(
        row.measured_srtt_us, before.measured_srtt_us,
        "a booking touched the srtt ratchet"
    );
}
