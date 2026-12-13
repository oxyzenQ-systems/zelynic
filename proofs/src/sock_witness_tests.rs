// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-frontier-Z22 rung 2: the sock belt's witness pins, split
//! beside property_tests.rs at the 600-line LOC law (the
//! sibling-split lineage).

// ── night-frontier-Z22 rung 2: the sock belt's witness pins ────────
// The pairing witness: prime -> callback applies THE prime's rate.
// The heals witness: prime -> removal -> callback answers the OS
// default — the removal heals on the very first callback.

#[test]
fn sock_pairing_witness_prime_then_callback_applies_the_prime_rate() {
    let mut w = crate::interleave_model::World::genesis(
        crate::math_core::Bucket {
            tokens: 0,
            last_refill_ns: 0,
            frac_rem: 0,
        },
        crate::math_core::Bucket {
            tokens: 0,
            last_refill_ns: 0,
            frac_rem: 0,
        },
        0,
        7,
        true,
    );
    let mut prime =
        crate::interleave_actors::Actor::new(crate::interleave_actors::Verb::SockPrime {
            rate: crate::interleave_sampler::SOCK_RATE,
        });
    prime.run(&mut w);
    let mut cb = crate::interleave_actors::Actor::new(crate::interleave_actors::Verb::SockCallback);
    cb.run(&mut w);
    let (gen_obs, live_obs, applied) = cb.sock_outcome();
    assert!(
        w.sock_pairing_ok(applied, gen_obs, live_obs),
        "the sequential prime->callback pairs the prime's own rate"
    );
    assert_eq!(applied, Some(crate::interleave_sampler::SOCK_RATE));
}

#[test]
fn sock_heals_witness_removal_then_callback_answers_the_os_default() {
    let mut w = crate::interleave_model::World::genesis(
        crate::math_core::Bucket {
            tokens: 0,
            last_refill_ns: 0,
            frac_rem: 0,
        },
        crate::math_core::Bucket {
            tokens: 0,
            last_refill_ns: 0,
            frac_rem: 0,
        },
        0,
        7,
        true,
    );
    let mut prime =
        crate::interleave_actors::Actor::new(crate::interleave_actors::Verb::SockPrime {
            rate: crate::interleave_sampler::SOCK_RATE,
        });
    prime.run(&mut w);
    let removed_gen = w.g_live;
    let mut mutate =
        crate::interleave_actors::Actor::new(crate::interleave_actors::Verb::Mutate { bump: 1 });
    mutate.run(&mut w);
    let mut cb = crate::interleave_actors::Actor::new(crate::interleave_actors::Verb::SockCallback);
    cb.run(&mut w);
    let (gen_obs, live_obs, applied) = cb.sock_outcome();
    assert!(
        w.sock_heals_ok(applied, gen_obs, live_obs, removed_gen),
        "the removal heals on the very first callback"
    );
    assert_eq!(applied, None, "the OS default, never the removed rate");
}
