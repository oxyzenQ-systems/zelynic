// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-frontier-Z22 rung 2: the sock_ops hint belt's segments — the
//! recwn_flow.rs/pace_flow.rs generation belt as a segment machine,
//! the same discipline the DRR leaf belt rides (belt_zero/stamp above).
//! The row is (rate, generation); the PRIME writes rate FIRST and
//! generation LAST (the seq-lock write order the kernel's comment
//! pins); the CALLBACK reads row.gen, then the live generation, then
//! the rate — accept only on `row_gen == g_live` (the OS default on
//! any mismatch). One model difference is load-bearing and honest:
//! a freshly-CREATED row is born atomically with its init pair (the
//! helper's own F_CREATE atomicity — one allocation carrying both
//! words), so the torn window exists ONLY in the refresh path's
//! two-store rewrite, which is what these two micro-steps model.
//!
//! The state the belt needs lives on World: `sock_rate` / `sock_gen`
//! (the row) and the live generation `g_live` the mutate verb already
//! bumps. The policy-removal story is the mutate's own: after the
//! bump the ingress path stops re-priming, so the sampler spawns no
//! SockPrime after a Mutate has run (the spawn law lives with the
//! sampler; the theorem tier holds regardless — a straggler prime
//! whose observation predates the removal writes the row's OLD
//! generation, which reads stale, which heals).

use crate::interleave_model::World;

/// Segment S1 (the prime's refresh path, first store): the RATE word
/// lands. The caller observed the live generation beforehand (the
/// prime's own gen_now read) — the generation write follows and
/// pairs the row with it. A NULL-create path never reaches here
/// (the row is born atomically with the init pair, the helper's own
/// atomicity — no torn window at birth).
pub fn sock_prime_rate_seg(w: &mut World, rate: u64) {
    w.sock_rate = rate;
}

/// Segment S2 (the prime's refresh path, second store): the
/// GENERATION word lands LAST — the seq-lock write order's whole
/// point. From this micro-step on, a callback whose gen-read sees
/// `gen_obs` pairs it with the rate just written (the read order is
/// gen-then-rate, so a reader that accepted the generation reads a
/// rate no older than the pair's own write — the pairing law the
/// theorem tier holds).
pub fn sock_prime_gen_seg(w: &mut World, gen_obs: u64) {
    w.sock_gen = gen_obs;
}

/// Segment S3 (the callback's first read): the row's generation,
/// volatile (the kernel's own READ_ONCE discipline — every
/// observation is its own micro-step, the staleness scheduled).
pub fn sock_cb_gen_seg(w: &mut World) -> u64 {
    w.sock_gen
}

/// Segment S4 (the callback's second read): the live generation.
pub fn sock_cb_live_seg(w: &mut World) -> u64 {
    w.g_live
}

/// Segment S5 (the callback's accept + rate read): the accepted
/// verdict (gen == live, the belt's own comparison) and the rate the
/// callback would apply. The OS default is the honest absence — the
/// verdict rides the actor, not the segment.
pub fn sock_cb_rate_seg(w: &mut World, gen_obs: u64, live_obs: u64) -> bool {
    gen_obs == live_obs && w.sock_rate != 0
}

// ── the sock belt's ACTOR half (night-frontier-Z22 rung 2) — the
// micro-step program order split beside the segments (the sibling-
// split lineage, the 600-line LOC law): the impl rides the same
// crate, the two observation locals are pub(crate) for exactly this
// sibling's access.

impl crate::interleave_actors::Actor {
    /// The sock callback's outcome (night-frontier-Z22 rung 2): the
    /// two generation observations and the applied rate (None = the
    /// OS default — the honest absence, never a zero rate).
    pub fn sock_outcome(&self) -> (u64, u64, Option<u64>) {
        (
            self.sock_gen_obs,
            self.sock_live_obs,
            if self.verdict && self.outstanding != 0 {
                Some(self.outstanding)
            } else {
                None
            },
        )
    }
    pub(crate) fn advance_sock_prime(&mut self, w: &mut World, rate: u64) -> bool {
        match self.pc {
            0 => {
                // The prime's own generation observation (the gen_now
                // read) — its own micro-step, the staleness scheduled.
                self.gen_obs = w.g_live;
                self.pc = 1;
            }
            1 => {
                // The refresh's first store: the rate lands.
                sock_prime_rate_seg(w, rate);
                self.pc = 2;
            }
            2 => {
                // The refresh's second store: the generation lands
                // LAST — the seq-lock write order's whole point. The
                // row now pairs (rate, gen_obs); a callback whose
                // reads see this gen pairs with this rate.
                sock_prime_gen_seg(w, self.gen_obs);
                self.done = true;
            }
            _ => self.done = true,
        }
        self.done
    }

    pub(crate) fn advance_sock_callback(&mut self, w: &mut World) -> bool {
        match self.pc {
            0 => {
                // The row's generation read, volatile.
                self.sock_gen_obs = sock_cb_gen_seg(w);
                self.pc = 1;
            }
            1 => {
                // The live generation read, volatile.
                self.sock_live_obs = sock_cb_live_seg(w);
                self.pc = 2;
            }
            2 => {
                // The belt's own accept: gen == live, else the OS
                // default (the row answers nothing).
                if self.sock_gen_obs != self.sock_live_obs {
                    self.done = true;
                    return true;
                }
                self.pc = 3;
            }
            3 => {
                // The accepted row's rate read, volatile.
                let rate = w.sock_rate;
                let accepted = sock_cb_rate_seg(w, self.sock_gen_obs, self.sock_live_obs);
                self.verdict = accepted;
                // The pairing law's own record: the applied rate (the
                // accepted row's word) — the theorem tier asserts the
                // pairing and heals laws over the schedule's outcome.
                self.outstanding = rate;
                self.done = true;
            }
            _ => self.done = true,
        }
        self.done
    }
}
