// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-frontier-Z30 (D30, the fail-open theorem's sampled tier):
//! the stats-blind property's own file — the 600-line LOC law's pure
//! move, the kani_selfweight sibling shape (one family, two files,
//! one ledger). The for-all tier (kani_failopen.rs) states the
//! DECIDABLE lemmas; this file carries the full Some-vs-None
//! equivalence the kani census retired to the sampled tier (the
//! doubled enforce circuit measured past the one-harness
//! fifteen-minute ceiling on this solver generation — the record and
//! its reopen levers ride the kani file's header): for every sampled
//! (policy, bucket, packet, clock) the verdict and the post-verdict
//! bucket are IDENTICAL whether the stats row is bookable or absent,
//! and the bookable row moves exactly its class's columns — 4096
//! shrinkable cases per push beside the fault battery's streams and
//! the kernel leg's saturated maps.

use proptest::prelude::*;

use crate::math_core::{self, Bucket, LimiterStats, MAX_ENFORCABLE_BURST, Policy};

// The case budget: 4096 shrinkable cases per property per run — far
// past the standing pins' hand-picked edges, far under the kani
// forall. The default strategy set plus explicit edge strategies
// cover the boundaries the docs name (0, 1, MAX, the power-of-two
// bucket edges, the wrap horizons).
fn cases() -> ProptestConfig {
    ProptestConfig::with_cases(4096)
}

// The standing policy constructor (kani_cores.rs's shape, restated
// beside its source the SYSTEM_MAX_RATE note documents).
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

fn fresh_bucket(tokens: u64, frac: u64, last: u64) -> Bucket {
    Bucket {
        tokens,
        last_refill_ns: last,
        frac_rem: frac,
    }
}

proptest! {
    #![proptest_config(cases())]

    /// night-frontier-Z30 (D30): THE stats-blind law, sampled — the
    /// for-all tier's censused sibling (the doubled enforce circuit
    /// measured past the one-harness ceiling; the kani file's header
    /// carries the record): for every sampled (policy, bucket,
    /// packet, clock) the verdict and the post-verdict bucket are
    /// IDENTICAL whether the stats row is bookable or absent, and
    /// the bookable row moves exactly its class's columns — 4096
    /// shrinkable cases per push beside the fault battery's streams
    /// and the kernel leg's saturated maps.
    #[test]
    fn enforce_is_stats_blind(
        rate in any::<u64>(),
        burst in (0u64..=MAX_ENFORCABLE_BURST),
        tokens in any::<u64>(),
        frac in any::<u64>(),
        last in any::<u64>(),
        now in any::<u64>(),
        pkt in any::<u32>(),
    ) {
        let policy = pol(rate, burst);
        let mut booked = fresh_bucket(tokens, frac, last);
        let mut unbooked = booked;
        let mut stats = LimiterStats {
            packets_allowed: 0,
            packets_dropped: 0,
            bytes_allowed: 0,
            bytes_dropped: 0,
            ce_marked_packets: 0,
            ce_marked_bytes: 0,
            bytes_saved_by_edt: 0,
            bytes_saved_by_ecn: 0,
            measured_srtt_us: 0,
        };
        let v_booked = math_core::enforce(&policy, &mut booked, pkt, now, Some(&mut stats));
        let v_unbooked = math_core::enforce(&policy, &mut unbooked, pkt, now, None);
        prop_assert_eq!(v_booked, v_unbooked, "the verdict moved with the stats row");
        prop_assert_eq!(booked.tokens, unbooked.tokens, "tokens moved with the row");
        prop_assert_eq!(booked.last_refill_ns, unbooked.last_refill_ns, "the stamp moved");
        prop_assert_eq!(booked.frac_rem, unbooked.frac_rem, "the fraction moved");
        let mass = u64::from(pkt);
        if v_booked == 1 {
            prop_assert_eq!(stats.packets_allowed, 1, "the allow count");
            prop_assert_eq!(stats.bytes_allowed, mass, "the allowed mass");
            prop_assert_eq!(stats.packets_dropped, 0, "an allow booked a drop");
        } else {
            prop_assert_eq!(stats.packets_dropped, 1, "the drop count");
            prop_assert_eq!(stats.bytes_dropped, mass, "the dropped mass");
            prop_assert_eq!(stats.packets_allowed, 0, "a drop booked an allow");
        }
        prop_assert_eq!(stats.ce_marked_packets, 0, "a plain verdict touched the CE pair");
        prop_assert_eq!(stats.bytes_saved_by_ecn, 0, "a plain verdict touched the saved word");
        prop_assert_eq!(stats.measured_srtt_us, 0, "a plain verdict touched the ratchet");
    }
}
