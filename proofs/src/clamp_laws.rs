// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-frontier-Z26 (D26) — the clamp conservation theorem's
//! SAMPLED tier: the carried laws and drivers, 4096 shrinkable
//! cases per run, the same carrier the retired-shape precedents
//! set (engine_laws.rs's own four families). Four families:
//!
//! * THE REFERENCE EQUALITY — the kernel's own
//!   `measured_window_bytes` bytes against an independent u128
//!   recomputation (the twin discipline's proof-side shape, the
//!   split-product equality precedent): the u64 datapath
//!   arithmetic (the plain multiply the BPF ISA demands, the
//!   sanitize cap, the band clamp, the cadence-floor branch)
//!   loses NOTHING against the widened reference — for every
//!   sampled (rate, srtt), byte for byte.
//! * THE ORDER LAWS — the census's carrier family for the
//!   three two-call comparison shapes the kani tier retired
//!   (kani_clamp.rs's header holds the census record): the
//!   retune's extend-never-shrink law, the srtt monotonicity,
//!   and the sub-floor byte-exactness contract, 4096 shrinkable
//!   cases each run over the kernel's own bytes.
//! * THE BAND BOUNDARY VECTORS — the law's own edges at exact
//!   values: the zero-rate floor read, the layer1 boundary
//!   rate, the band ceiling's edge, the sanitize cap's
//!   invisibility above the band, the cadence-floor branch
//!   point, and the retune's extension at a satellite-class
//!   RTT. Deterministic, exact — the boundary vectors the
//!   randomized families can be unlucky around.
//! * THE COOPERATIVE DRIVER — random sender schedules through
//!   the model's own segments (clamp_model.rs), the round-trip
//!   lag discipline enforced BY CONSTRUCTION (an acknowledgment
//!   pops only pending sends that are one full round old — the
//!   Tier C lag premise made mechanical, never assumed), the
//!   FULL account asserted after every event, and the composed
//!   bounds at the end: the general row (one window per round,
//!   every schedule) and, when the window is a true in-band
//!   BDP, the quota row (wire volume x 1e6 <= rate x span +
//!   window x 1e6 — the ingress twin of the engine theorem's
//!   aggregate bound, the census's carrier for the retired
//!   in-band conversion shape).

use proptest::prelude::*;

use crate::clamp_model::{SenderAccount, ack_seg, idle_seg, retx_seg, send_seg};
use crate::recwn_core::{
    RECWN_DEFAULT_RTT_US, RECWN_RATE_SANITIZE_CAP, RECWN_WINDOW_MAX_BYTES,
    RECWN_WINDOW_MIN_BYTES, layer1_window, measured_window_bytes, target_window_bytes,
};

/// The sampled tier's own case count (the estate's standing
/// 4096-shrinkable-cases law).
fn cases() -> ProptestConfig {
    ProptestConfig::with_cases(4096)
}

/// The independent widened reference (the twin discipline: a
/// separate u128 implementation, never a call into the bytes it
/// judges). The sanitize cap, the plain product, the band
/// clamp, the cadence-floor branch — every step widened, so any
/// u64-path truncation the datapath could ever take shows as a
/// mismatch.
fn reference_measured_window_bytes(rate_bps: u64, measured_rtt_us: u32) -> u128 {
    let rc = u128::from(rate_bps.min(RECWN_RATE_SANITIZE_CAP));
    let floor = u128::from(RECWN_WINDOW_MIN_BYTES);
    let ceil = u128::from(RECWN_WINDOW_MAX_BYTES);
    let clamped_product = |rtt_us: u128| (rc * rtt_us / 1_000_000).clamp(floor, ceil);
    if u128::from(measured_rtt_us) > u128::from(RECWN_DEFAULT_RTT_US) {
        clamped_product(u128::from(measured_rtt_us))
    } else {
        clamped_product(u128::from(RECWN_DEFAULT_RTT_US))
    }
}

proptest! {
    #![proptest_config(cases())]

    /// THE REFERENCE EQUALITY: for every sampled (rate, srtt),
    /// the kernel's own law bytes answer exactly the widened
    /// reference — the u64 datapath arithmetic loses nothing.
    #[test]
    fn measured_window_bytes_matches_the_widened_reference(
        rate in proptest::num::u64::ANY,
        srtt in proptest::num::u32::ANY,
    ) {
        prop_assert_eq!(
            u128::from(measured_window_bytes(rate, srtt)),
            reference_measured_window_bytes(rate, srtt)
        );
    }

    /// THE ORDER LAWS (the census's carrier family for the
    /// three two-call comparison shapes the kani tier retired —
    /// kani_clamp.rs's header holds the census record): the
    /// extend-never-shrink law (the retune never narrows the
    /// cadence-floor pipe), the srtt monotonicity (a longer
    /// measured link never narrows the window — min/max
    /// generation, never a rejection filter), and the sub-floor
    /// byte-exactness contract (a measured srtt at or below the
    /// 200 ms cadence floor answers the layer1 law BYTE FOR
    /// BYTE).
    #[test]
    fn the_order_laws_of_the_measured_window_hold(
        rate in proptest::num::u64::ANY,
        srtt_a in proptest::num::u32::ANY,
        srtt_b in proptest::num::u32::ANY,
    ) {
        // The ordered pair, generated not filtered.
        let (srtt_lo, srtt_hi) = if srtt_a <= srtt_b {
            (srtt_a, srtt_b)
        } else {
            (srtt_b, srtt_a)
        };
        // The extend-never-shrink law (night-T-3's own contract).
        prop_assert!(
            measured_window_bytes(rate, srtt_hi) >= layer1_window(rate),
            "the retune shrank the cadence-floor pipe"
        );
        // The srtt monotonicity (the pipe only extends).
        prop_assert!(
            measured_window_bytes(rate, srtt_lo) <= measured_window_bytes(rate, srtt_hi),
            "a longer measured link narrowed the window"
        );
        // The sub-floor byte-exactness contract (the v25
        // derivation, byte for byte, at or below the floor).
        if srtt_lo <= RECWN_DEFAULT_RTT_US {
            prop_assert_eq!(measured_window_bytes(rate, srtt_lo), layer1_window(rate));
        }
    }

    /// THE COOPERATIVE DRIVER: random schedules through the
    /// model's segments with the lag discipline enforced by
    /// construction, the full account after every event, and
    /// the composed bounds at the end.
    #[test]
    fn cooperative_driver_preserves_the_account_and_the_window_integral(
        rate in proptest::num::u64::ANY,
        rtt_us in proptest::num::u32::ANY,
        seed in proptest::num::u64::ANY,
        events in 1usize..24,
    ) {
        // A small deterministic RNG (the sampler's own xorshift64*
        // shape): a red replays identically.
        struct Rng(u64);
        impl Rng {
            fn next_u64(&mut self) -> u64 {
                let mut x = self.0;
                x ^= x >> 12;
                x ^= x << 25;
                x ^= x >> 27;
                self.0 = x;
                x.wrapping_mul(0x2545_F491_4F6C_DD1D)
            }
            fn below(&mut self, n: u64) -> u64 {
                if n == 0 { 0 } else { self.next_u64() % n }
            }
        }
        let mut rng = Rng(seed | 1);

        // The lane's own law: the advertised window for this
        // policy rate and the span's round-trip floor, from the
        // KERNEL's own bytes.
        let rate_capped = rate.min(RECWN_RATE_SANITIZE_CAP);
        let window = target_window_bytes(rate, rtt_us);
        let w = u128::from(window);
        // The in-band flag (the quota row's premise): the window
        // IS the raw bandwidth-delay product, neither the
        // two-segment floor nor the one-MiB ceiling moved it.
        let raw = u128::from(rate_capped) * u128::from(rtt_us) / 1_000_000;
        let in_band =
            u128::from(RECWN_WINDOW_MIN_BYTES) <= raw && raw <= u128::from(RECWN_WINDOW_MAX_BYTES)
                && raw == w;

        // The genesis: the empty account (nothing sent, nothing
        // outstanding, nothing acknowledged).
        let mut s = SenderAccount {
            sent_total: 0,
            acked_total: 0,
            in_flight: 0,
            retx_total: 0,
        };
        let now_0: u64 = 1_000_000_000;
        let mut now = now_0;
        // The pending FIFO (send-time keyed): the lag premise's
        // mechanical carrier — an acknowledgment may retire only
        // sends that are one full round old.
        let mut pending: std::collections::VecDeque<(u64, u128)> =
            std::collections::VecDeque::new();

        for _ in 0..events {
            // Time advances in sub-round to multi-round jumps.
            now += rng.below(u64::from(rtt_us).saturating_mul(3) + 1);
            let seg = rng.below(4);
            if seg == 0 {
                // A send attempt (arbitrary size — the refusal
                // path is this driver's own case, the guard's
                // arithmetic read from the account's delta).
                let bytes = rng.below(window.saturating_mul(2) + 1);
                let before = s.in_flight;
                send_seg(&mut s, bytes, w);
                let admitted = s.in_flight - before;
                if admitted > 0 {
                    pending.push_back((now, admitted));
                }
            } else if seg == 1 {
                // An acknowledgment: only pending sends one full
                // round old may retire (the lag discipline BY
                // CONSTRUCTION), from the head only — a real
                // ACK's cumulative discipline.
                let mut due: u128 = 0;
                while let Some(&(t_sent, b)) = pending.front() {
                    if now.saturating_sub(t_sent) >= u64::from(rtt_us) {
                        due += b;
                        pending.pop_front();
                    } else {
                        break;
                    }
                }
                let a = due.min(s.in_flight).min(u128::from(u64::MAX)) as u64;
                ack_seg(&mut s, a, w);
            } else if seg == 2 {
                // A retransmission: wire bytes billed again,
                // booked into the named residue, never the
                // new-data account.
                retx_seg(&mut s, rng.below(70_000));
            } else {
                idle_seg(&mut s);
            }
            // THE FULL ACCOUNT after every event.
            prop_assert!(s.laws_ok(w), "the account broke at event {:?}", s);
        }

        // THE COMPOSED BOUNDS at the sequence's end.
        let span = u128::from(now - now_0);
        let rounds = span / u128::from(rtt_us.max(1));
        // The general row: one window per round-trip plus the
        // first pipe-full, every schedule.
        prop_assert!(
            s.sent_total <= (rounds + 1) * w,
            "the general window-integral row failed: {} sent over {} rounds of window {}",
            s.sent_total,
            rounds,
            w
        );
        // The quota row (the ingress twin of the engine bound),
        // asserted when the window is a true in-band BDP.
        if in_band {
            prop_assert!(
                s.sent_total * 1_000_000
                    <= u128::from(rate_capped) * span + w * 1_000_000,
                "the in-band quota row failed: {} x 1e6 vs rate x {} + window",
                s.sent_total,
                span
            );
        }
    }
}

/// THE BAND BOUNDARY VECTORS: the law's own edges at exact
/// values — deterministic, the shapes the randomized families
/// can be unlucky around. Every vector names its law.
#[test]
fn the_band_boundary_vectors_hold_exactly() {
    use crate::recwn_core::RECWN_MSS_ASSUME_BYTES;
    // The zero-rate floor read (the block verdict's shape: no
    // window can help a lane that delivers nothing).
    assert_eq!(target_window_bytes(0, 200_000), RECWN_WINDOW_MIN_BYTES);
    assert_eq!(target_window_bytes(0, u32::MAX), RECWN_WINDOW_MIN_BYTES);
    // The layer1 boundary rate: 14,600 B/s x 200 ms = 2,920 B —
    // the floor's own edge, the raw product exactly at the band
    // floor (one below it reads the floor).
    assert_eq!(target_window_bytes(14_600, 200_000), 2 * RECWN_MSS_ASSUME_BYTES);
    assert_eq!(target_window_bytes(14_599, 200_000), RECWN_WINDOW_MIN_BYTES);
    // The band ceiling's edge: 5,242,880 B/s x 200 ms = 1 MiB —
    // the raw product exactly at the ceiling (one above it
    // reads the ceiling).
    assert_eq!(target_window_bytes(5_242_880, 200_000), RECWN_WINDOW_MAX_BYTES);
    assert_eq!(target_window_bytes(5_242_881, 200_000), RECWN_WINDOW_MAX_BYTES);
    // The sanitize cap's invisibility: an absurd rate (u64::MAX)
    // and the cap itself (2^32) answer the same window — the
    // clamp is invisible for every real input, the cap's own
    // doc claim at its band position.
    assert_eq!(
        target_window_bytes(u64::MAX, 200_000),
        target_window_bytes(RECWN_RATE_SANITIZE_CAP, 200_000)
    );
    // The cadence-floor branch point: at and below the floor the
    // measured law answers layer1 BYTE FOR BYTE; one above it
    // the measured term takes over (the satellite class).
    assert_eq!(measured_window_bytes(50_000, 200_000), layer1_window(50_000));
    assert_eq!(measured_window_bytes(50_000, 0), layer1_window(50_000));
    assert_eq!(
        measured_window_bytes(50_000, 200_001),
        target_window_bytes(50_000, 200_001)
    );
    // The retune's extension at a satellite-class RTT: a 300 ms
    // measured link widens the window past the cadence-floor
    // derivation (the pipe the floor under-admitted), never
    // below it.
    assert!(measured_window_bytes(50_000, 300_000) > layer1_window(50_000));
    // The satellite window's own arithmetic: 50,000 x 300 ms.
    assert_eq!(measured_window_bytes(50_000, 300_000), 15_000);
}
