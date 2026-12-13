// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The watchdog wording's three-document-state pins, split beside
//! display_json_tests.rs at the 600-line LOC law (the sibling-split
//! lineage; the fixture fn shapes ride their own copies exactly
//! like the label/pacing/quota siblings carry theirs).

use super::*;

/// Watchdog wording: the three-document states. Some(0) and None are
/// the same "enforcing" state (pin mode never arms the watchdog —
/// deadline 0 is its dormant representation); a future deadline is
/// "active"; a past one is "expired".
#[test]
fn status_json_watchdog_wording_pins_all_three_states() {
    let no_policies: Vec<(u32, PolicyRaw)> = Vec::new();
    let id = IdentityMap::new();

    // Dormant: deadline 0, and the None display-contract variant.
    assert_eq!(
        status_json(
            &[],
            &[],
            &[],
            &id,
            Some(0),
            &RingReads::absent(),
            &[],
            &inert_recwn(),
            None,
            0,
            0
        )
        .watchdog,
        "enforcing"
    );
    assert_eq!(
        status_json(
            &no_policies,
            &[],
            &[],
            &id,
            None,
            &RingReads::absent(),
            &[],
            &inert_recwn(),
            None,
            0,
            0
        )
        .watchdog,
        "enforcing"
    );

    // Armed and still in the future (u64::MAX is safely above any
    // monotonic clock).
    assert_eq!(
        status_json(
            &[],
            &[],
            &[],
            &id,
            Some(u64::MAX),
            &RingReads::absent(),
            &[],
            &inert_recwn(),
            None,
            0,
            0
        )
        .watchdog,
        "active"
    );

    // Armed but past — improve-65: the snapshot IS the clock here
    // (mono_now 2 is beyond deadline 1; the boundary itself — a
    // deadline exactly at the snapshot instant — reads expired,
    // the deadline having been reached).
    assert_eq!(
        status_json(
            &[],
            &[],
            &[],
            &id,
            Some(1),
            &RingReads::absent(),
            &[],
            &inert_recwn(),
            None,
            0,
            2
        )
        .watchdog,
        "expired"
    );
    // The boundary pinned, not just stated: deadline exactly AT the
    // snapshot instant reads expired (d > now is false at equality —
    // the deadline was reached, not still pending).
    assert_eq!(
        status_json(
            &[],
            &[],
            &[],
            &id,
            Some(5),
            &RingReads::absent(),
            &[],
            &inert_recwn(),
            None,
            0,
            5
        )
        .watchdog,
        "expired"
    );
    // And one nanosecond before the deadline: still pending (active).
    assert_eq!(
        status_json(
            &[],
            &[],
            &[],
            &id,
            Some(5),
            &RingReads::absent(),
            &[],
            &inert_recwn(),
            None,
            0,
            4
        )
        .watchdog,
        "active"
    );
}
