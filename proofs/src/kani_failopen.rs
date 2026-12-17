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
//!  * THE stats-blind theorem — for EVERY (policy, bucket, packet,
//!    clock) in the hostile domain, `enforce` answers the same
//!    verdict and leaves the same bucket whether the stats row is
//!    bookable or absent, and a bookable row moves exactly the
//!    columns the verdict class names (the fail-open contract the
//!    `Option<&mut LimiterStats>` seam carries, proven for all
//!    inputs rather than by the fault-injection examples);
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

/// A zeroed stats row (the get_stats_ptr initializer's own shape —
/// the row every first policed packet books into).
fn zero_stats() -> LimiterStats {
    LimiterStats {
        packets_allowed: 0,
        packets_dropped: 0,
        bytes_allowed: 0,
        bytes_dropped: 0,
        ce_marked_packets: 0,
        ce_marked_bytes: 0,
        bytes_saved_by_edt: 0,
        bytes_saved_by_ecn: 0,
        measured_srtt_us: 0,
    }
}

/// THE stats-blind theorem (night-frontier-Z30, D30): for EVERY
/// (rate, burst inside its representability contract, tokens, stamp,
/// fraction, packet, clock) — hostile persistent-map state included,
/// rate UNBOUNDED the way the standing enforce theorem quantifies —
/// the verdict and the post-verdict bucket are IDENTICAL whether the
/// stats row is bookable (`Some`) or absent (`None`: the lost insert
/// race, the full map, the degraded pin — every fault posture the
/// datapath's own comments name), and the bookable run's row moves
/// exactly the columns its verdict class names. Two consequences in
/// one check: no observability lane feeds the verdict, and no verdict
/// class corrupts the ledger's shape.
///
/// The two calls share one harness on purpose (the Z12 census
/// lesson, restated): a single symbolic domain feeding both runs is
/// one merged circuit — the verdict equality is checked against the
/// SAME inputs, never against two independent symbolic domains that
/// could differ where the law claims they cannot.
#[kani::proof]
fn enforce_is_stats_blind_for_all_inputs() {
    let rate: u64 = kani::any();
    let burst: u64 = kani::any();
    kani::assume(burst <= MAX_ENFORCABLE_BURST);
    let tokens: u64 = kani::any();
    let frac: u64 = kani::any();
    let last: u64 = kani::any();
    let now: u64 = kani::any();
    let pkt: u32 = kani::any();
    let policy = pol(rate, burst);
    let mut booked = Bucket {
        tokens,
        last_refill_ns: last,
        frac_rem: frac,
    };
    let mut unbooked = booked;
    let mut stats = zero_stats();
    let v_booked = math_core::enforce(&policy, &mut booked, pkt, now, Some(&mut stats));
    let v_unbooked = math_core::enforce(&policy, &mut unbooked, pkt, now, None);
    // The verdict is a function of (policy, bucket, packet, clock)
    // alone — the stats row never enters it.
    assert_eq!(v_booked, v_unbooked, "the verdict moved with the stats row");
    // The bucket the verdict spends from is the same state either way:
    // the booking lane neither lends nor borrows tokens.
    assert_eq!(booked.tokens, unbooked.tokens, "tokens moved with the row");
    assert_eq!(
        booked.last_refill_ns, unbooked.last_refill_ns,
        "the refill stamp moved with the row"
    );
    assert_eq!(booked.frac_rem, unbooked.frac_rem, "the fraction moved with the row");
    // The bookable row carries exactly the class the verdict names —
    // the booking law (math::book) pinned for all inputs, and the
    // whole rest of the row (the CE tail, the saved words, the srtt
    // ratchet) untouched by a plain verdict.
    assert_eq!(stats.measured_srtt_us, 0, "a plain verdict touched the srtt tail");
    assert_eq!(stats.ce_marked_packets, 0, "a plain verdict touched the CE pair");
    assert_eq!(stats.bytes_saved_by_ecn, 0, "a plain verdict touched the saved word");
    assert_eq!(stats.bytes_saved_by_edt, 0, "the retired word moved");
    if v_booked == 1 {
        assert_eq!(stats.packets_allowed, 1, "the allow count");
        assert_eq!(stats.bytes_allowed, u64::from(pkt), "the allowed mass");
        assert_eq!(stats.packets_dropped, 0, "an allow booked a drop");
        assert_eq!(stats.bytes_dropped, 0, "an allow booked dropped mass");
    } else {
        assert_eq!(stats.packets_allowed, 0, "a drop booked an allow");
        assert_eq!(stats.bytes_allowed, 0, "a drop booked allowed mass");
        assert_eq!(stats.packets_dropped, 1, "the drop count");
        assert_eq!(stats.bytes_dropped, u64::from(pkt), "the dropped mass");
    }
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
