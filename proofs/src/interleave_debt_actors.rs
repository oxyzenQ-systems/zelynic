// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-frontier-Z22: the debt pair's actor half, split beside
//! interleave_actors.rs at the 600-line LOC law (the sibling-split
//! lineage the sock family already rides): the two advance fns
//! walk the kernel's own program order one micro-step at a time;
//! the observation locals they share are pub(crate) for exactly
//! this sibling's access, the same discipline the sock sibling
//! landed.

use crate::interleave_model::{Target, World};
use crate::interleave_segments::{debt_charge_seg, debt_pay_forgive_seg, debt_pay_tokens_seg};
use crate::math_core::tokens_read;

use super::interleave_actors::Actor;

impl Actor {
    // ── debt_charge's program order (two written-out attempts) ───
    pub(crate) fn advance_charge(&mut self, w: &mut World, pkt_len: u32) -> bool {
        match self.pc {
            0 => {
                self.observed = w.debt.tokens;
                self.pc = 1;
            }
            1 => {
                if debt_charge_seg(w, pkt_len, self.observed) {
                    self.verdict = true;
                    self.done = true;
                    return true;
                }
                self.pc = 2;
            }
            2 => {
                self.observed = w.debt.tokens;
                self.pc = 3;
            }
            3 => {
                debt_charge_seg(w, pkt_len, self.observed);
                self.verdict = false;
                self.done = true;
            }
            _ => {
                self.verdict = false;
                self.done = true;
            }
        }
        self.done
    }

    // ── debt_pay's program order (the over-pay window exposed) ───
    pub(crate) fn advance_pay(&mut self, w: &mut World, target: Target) -> bool {
        match self.pc {
            0 => {
                self.outstanding = w.debt.tokens;
                self.pc = if self.outstanding == 0 { 9 } else { 1 };
            }
            1 => {
                self.observed = match target {
                    crate::interleave_model::Target::Pool => tokens_read(&w.pool),
                    crate::interleave_model::Target::Leaf => {
                        if w.born {
                            tokens_read(&w.leaf)
                        } else {
                            self.pc = 9;
                            return self.done;
                        }
                    }
                };
                self.pc = 2;
            }
            2 => match debt_pay_tokens_seg(w, target, self.outstanding, self.observed) {
                Some(p) => {
                    self.pay = p;
                    self.pc = 4;
                }
                None => self.pc = 5,
            },
            4 => {
                self.fresh_obs = w.debt.tokens;
                self.pc = 3;
            }
            3 => {
                debt_pay_forgive_seg(w, self.pay, self.fresh_obs);
                self.pc = 9;
            }
            5 => {
                self.observed = match target {
                    crate::interleave_model::Target::Pool => tokens_read(&w.pool),
                    crate::interleave_model::Target::Leaf => {
                        if w.born {
                            tokens_read(&w.leaf)
                        } else {
                            self.pc = 9;
                            return self.done;
                        }
                    }
                };
                self.pc = 6;
            }
            6 => match debt_pay_tokens_seg(w, target, self.outstanding, self.observed) {
                Some(p) => {
                    self.pay = p;
                    self.pc = 7;
                }
                None => self.pc = 9,
            },
            7 => {
                self.fresh_obs = w.debt.tokens;
                self.pc = 8;
            }
            8 => {
                debt_pay_forgive_seg(w, self.pay, self.fresh_obs);
                self.pc = 9;
            }
            9 => {
                self.done = true;
            }
            _ => {
                self.done = true;
            }
        }
        self.done
    }
}
