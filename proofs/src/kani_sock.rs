// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-frontier-Z22 rung 2: the sock belt's kani harnesses, split
//! beside kani_interleave.rs at the 600-line LOC law (the sibling-
//! split lineage; the hostile genesis rides the parent's any_world).

use crate::interleave_sock::{sock_cb_rate_seg, sock_prime_gen_seg, sock_prime_rate_seg};
use crate::kani_interleave::any_world;

// ── night-frontier-Z22 rung 2: the sock belt's segment laws, for-all
// states (the refill/consume family's kani shape).

#[kani::proof]
fn sock_prime_pair_the_row_for_all_states() {
    let rate: u64 = kani::any();
    kani::assume(rate != 0);
    let gen_obs: u64 = kani::any();
    let mut w = any_world();
    let before_gen = w.sock_gen;

    // The refresh's first store: the rate lands, the generation does
    // not move yet — a callback reading the row between the stores
    // sees the OLD generation (stale, the OS default, the torn
    // window's own safety).
    sock_prime_rate_seg(&mut w, rate);
    assert_eq!(w.sock_rate, rate);
    assert_eq!(w.sock_gen, before_gen, "the gen write has not landed");
    sock_prime_gen_seg(&mut w, gen_obs);
    assert_eq!(w.sock_gen, gen_obs);
    let _ = before_gen;
}

#[kani::proof]
fn sock_callback_accept_only_on_agreement_for_all_states() {
    let mut w = any_world();
    let gen_obs: u64 = kani::any();
    let live_obs: u64 = kani::any();
    let accepted = sock_cb_rate_seg(&mut w, gen_obs, live_obs);
    if gen_obs != live_obs {
        assert!(!accepted, "a disagreement never accepts");
    } else if w.sock_rate == 0 {
        assert!(!accepted, "a zero rate is the fabricated-shape refusal");
    }
    // The heals law for all states: a callback whose both reads sit
    // past the removal's generation applies nothing.
    let removed_gen: u64 = kani::any();
    if gen_obs > removed_gen && live_obs > removed_gen {
        assert!(w.sock_heals_ok(None, gen_obs, live_obs, removed_gen));
    }
}
