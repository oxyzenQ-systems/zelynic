// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-frontier-Z25 (D25) — the engine theorem's SAMPLED tier:
//! the carried laws the census retired from kani, 4096
//! shrinkable cases per run, the same carrier the retired
//! forward-clock refill fidelity precedent set. Four families:
//!
//!  * THE MASS IDENTITY — one refill_credits call's whole credit
//!    plus its new fraction never exceeds the window's true
//!    rate-times-elapsed product (computed independently in u128,
//!    the kernel's own one-second cap mirrored) plus the healthy
//!    fraction the bytes carried: the exact arithmetic wall the
//!    kani census measured undecided in three shapes (the file
//!    header's record), carried here exhaustively-randomized with
//!    shrinking on every red.
//!  * THE SPLIT-PRODUCT EQUALITY — the kernel's split-multiply
//!    reassembly (p1 x 2^32 + p2 over the capped elapsed, the
//!    products shadow's own increment shape) equals the true u128
//!    product for every sampled input: the account's anchor is
//!    the mathematically exact product, never an approximation.
//!  * THE DRIVER FAMILY — random packet sequences through the
//!    verdict path's own program order (the refill's direct
//!    driver, the fresh-read consume, the ECN lane's kernel-order
//!    debt pair: the allow-path pay, the over-budget charge),
//!    asserting the FULL engine account after every packet — the
//!    order laws, the mass law, and the fresh-read bank, plus the
//!    composed conservative and tight bounds at the end. This is
//!    the capstone driver's own content, the shape the assembled
//!    kani pipeline could not carry.
//!  * THE MONOTONICITY MICRO-LAW — for nonnegative rates, the
//!    rate-times-owned product never exceeds the rate-times-span
//!    product when the owned windows lie inside the span: the
//!    final dt conversion's own arithmetic (the
//!    multiply-monotonicity circuit class the Z12 census retired
//!    from kani), sampled here in its exact integer form.

use proptest::prelude::*;

use crate::interleave_model::{Target, World};

/// The sampled tier's own case count (the estate's standing
/// 4096-shrinkable-cases law).
fn cases() -> ProptestConfig {
    ProptestConfig::with_cases(4096)
}

use crate::ecn_core::{ECN_DEBT_CAP, debt_charge, debt_pay};
use crate::interleave_segments::{consume_seg, run_refill_direct};
use crate::math_core::{
    Bucket, MAX_ENFORCABLE_BURST, NS_PER_SEC, Policy, refill_credits, tokens_read,
};

/// The sampled policy domain (the interleave family's own
/// sampler band, stated beside it): rates and bursts inside the
/// enforceable contracts, clocks inside the u64 span.
/// The system's policy-rate ceiling (src/ebpf/limiter/types.rs's
/// MAX_RATE, restated beside its source the kani_cores.rs way).
const SYSTEM_MAX_RATE: u64 = 1_000_000_000_000;

fn sampled_rate() -> impl Strategy<Value = u64> {
    (0u64..SYSTEM_MAX_RATE / 1_000 + 1).prop_map(|k| k * 1_000)
}

fn sampled_burst() -> impl Strategy<Value = u64> {
    (0u64..MAX_ENFORCABLE_BURST / 100 + 1).prop_map(|k| k * 100)
}

fn policy_of(rate: u64, burst: u64) -> Policy {
    Policy {
        rate_bps: rate,
        burst_bytes: burst,
        floor_bps: 0,
        ceil_bps: 0,
        group_id: 0,
        flags: 0,
    }
}

/// The true rate-times-elapsed product over the kernel's own
/// one-second cap (u128, exact — never the u64 reassembly).
fn true_product(rate: u64, elapsed_ns: u64) -> u128 {
    let capped = if elapsed_ns > NS_PER_SEC {
        NS_PER_SEC
    } else {
        elapsed_ns
    };
    u128::from(rate) * u128::from(capped)
}

/// The kernel's split-multiply reassembly, widened (the products
/// shadow's own increment shape).
fn split_product(rate: u64, elapsed_ns: u64) -> u128 {
    let capped = if elapsed_ns > NS_PER_SEC {
        NS_PER_SEC
    } else {
        elapsed_ns
    };
    let hi = rate >> 32;
    let lo = rate & 0xFFFF_FFFF;
    let p1 = capped * hi;
    let p2 = capped * lo;
    (u128::from(p1) << 32) + u128::from(p2)
}

proptest! {
    #![proptest_config(cases())]

    /// THE MASS IDENTITY: for every sampled (rate, burst, elapsed,
    /// fraction), the credit's whole plus its new fraction never
    /// exceeds the window's true product plus the healthy fraction
    /// the bytes carried — the load-bearing per-window law the
    /// composed mass premise states.
    #[test]
    fn refill_credit_mass_identity_holds(
        rate in sampled_rate(),
        burst in sampled_burst(),
        elapsed in proptest::num::u64::ANY,
        frac in proptest::num::u64::ANY,
    ) {
        let (whole, new_frac) = refill_credits(rate, burst, elapsed, frac);
        let healthy = if frac < NS_PER_SEC { frac } else { 0 };
        prop_assert!(
            u128::from(whole) * u128::from(NS_PER_SEC) + u128::from(new_frac)
                <= true_product(rate, elapsed) + u128::from(healthy)
        );
    }

    /// THE SPLIT-PRODUCT EQUALITY: the kernel's split-multiply
    /// reassembly (the account's products anchor) equals the true
    /// u128 product for every sampled input — the anchor is exact.
    #[test]
    fn split_product_reassembly_equals_the_true_product(
        rate in proptest::num::u64::ANY,
        elapsed in proptest::num::u64::ANY,
    ) {
        prop_assert_eq!(split_product(rate, elapsed), true_product(rate, elapsed));
    }

    /// THE MONOTONICITY MICRO-LAW: for nonnegative rates, the
    /// owned-windows product never exceeds the span product — the
    /// dt conversion's own arithmetic, sampled in exact integer
    /// form.
    #[test]
    fn nonnegative_multiplication_is_monotone_over_the_window_chain(
        rate in proptest::num::u64::ANY,
        span in proptest::num::u64::ANY,
        owned in proptest::num::u64::ANY,
    ) {
        // The owned windows generated INSIDE the span (the law's
        // own premise — never a rejection filter).
        let owned = owned % (span / 2 + 1);
        prop_assert!(u128::from(rate) * u128::from(owned)
            <= u128::from(rate) * u128::from(span));
    }

    /// THE DRIVER FAMILY: random packet sequences through the
    /// verdict path's own program order, the FULL account asserted
    /// after every packet — the order laws, the mass law, and the
    /// fresh-read bank (the capstone driver's own content, the
    /// shape the assembled kani pipeline could not carry), plus
    /// the composed conservative and tight bounds at the end.
    #[test]
    fn verdict_path_driver_preserves_the_full_engine_account(
        rate in sampled_rate(),
        burst in sampled_burst(),
        seed in proptest::num::u64::ANY,
        pkt_count in 1usize..24,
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
        let pol = policy_of(rate, burst);

        // The genesis: the apply path's own reachable class — a
        // zero-bucket birth (tokens zero, fraction zero, the debt
        // word zero, the stamp at the clock's origin).
        let now0 = 1_000_000_000u64;
        let mut w = World::genesis(
            Bucket { tokens: 0, last_refill_ns: now0, frac_rem: 0 },
            Bucket { tokens: 0, last_refill_ns: 0, frac_rem: 0 },
            0,
            0,
            true,
        );
        // The engine tier's own genesis contract: the stock inside
        // one burst (the seed-clamp ceiling the apply path rides).
        w.pool0 = 0;
        w.leaf0 = 0;
        assert!(w.engine_account_ok(), "the genesis state must satisfy the account");
        assert!(w.tight_bank_ok(), "the genesis state must satisfy the bank");

        let mut now = now0;
        for _ in 0..pkt_count {
            now += rng.below(200_000_000);
            let pkt = rng.below(70_000) as u32;
            let ect = rng.below(2) == 0;

            // The verdict path's own program order (the driver).
            run_refill_direct(&mut w, &pol, now);
            let observed = tokens_read(&w.pool);
            let allowed = consume_seg(&mut w, Target::Pool, pkt, observed);
            if allowed {
                // The allow-path pay, the kernel bytes.
                let stock_before = tokens_read(&w.pool);
                let debt_before = w.debt_word();
                let mut k_tokens = stock_before;
                let mut k_debt = debt_before;
                let k_ptr_t = &mut k_tokens as *mut u64;
                let k_ptr_d = &mut k_debt as *mut u64;
                // The harness's own live, 8-aligned u64 locals —
                // the fidelity lemma's own shape (debt_pay is a
                // safe fn over raw pointers).
                debt_pay(k_ptr_t, k_ptr_d);
                w.pool.tokens = k_tokens;
                w.debt.tokens = k_debt;
                w.paid += u128::from(stock_before - k_tokens);
                w.forgiven += u128::from(debt_before - k_debt);
            } else if ect {
                // The over-budget charge, the kernel bytes.
                let debt_before = w.debt_word();
                let mut k_debt = debt_before;
                let k_ptr_d = &mut k_debt as *mut u64;
                // SAFETY: same shape as the pay above.
                let landed = debt_charge(k_ptr_d, pkt);
                w.debt.tokens = k_debt;
                if landed {
                    w.marked += u128::from(pkt);
                }
            }

            // THE FULL ACCOUNT after every packet: the order laws,
            // the conservation ledger, the debt cap, the mass law,
            // and the fresh-read bank.
            prop_assert!(w.ledger_ok());
            prop_assert!(w.debt_capped());
            prop_assert!(w.engine_account_ok());
            prop_assert!(w.tight_bank_ok());
            prop_assert!(w.forgiven <= w.paid);
        }

        // THE COMPOSED BOUNDS at the sequence's end (the Tier C
        // forms, asserted live on the driven state): the
        // conservative row's named residues and the tight row's
        // documented bound, the genesis remainder zero at this
        // lane's zero-bucket birth.
        let ns = u128::from(NS_PER_SEC);
        let delivered = w.spent + w.marked;
        let dt = u128::from(now - now0);
        // The conservative bound (the mass law's own form, the
        // split anchor exact by the equality law above).
        prop_assert!(
            delivered * ns
                <= u128::from(burst) * ns + w.products
                    + (w.windows + w.unpaired + u128::from(ECN_DEBT_CAP)) * ns
        );
        // The tight bound: the documented headline, byte-for-byte
        // (the genesis remainder zero at the zero-bucket birth).
        prop_assert!(delivered * ns <= u128::from(burst) * ns + w.products + u128::from(ECN_DEBT_CAP) * ns);
        // The dt conversion (the monotonicity micro-law's own
        // application): the products never exceed rate x span.
        prop_assert!(w.products <= u128::from(rate) * dt);
        // And the clock's own span bound on the owned windows.
        prop_assert!(w.owned_ns <= dt);
    }
}
