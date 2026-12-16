// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-frontier-Z26 (D26) — the cooperative-sender conservation
//! account: the clamp theorem's model tier, the Z17 shape applied
//! one lane over. The estate's clamp (night-spark-2 / night-T-3,
//! ebpf/src/recwn.rs — the kernel bytes the proofs crate includes
//! as `recwn_core`) advertises a rate-shaped receive window, and
//! the claim the README has carried in prose since schema v25 —
//! "cooperative TCP senders hold their in-flight bytes down
//! BEFORE the bytes cross the link" — is a statement about every
//! conformant sender's every schedule. This file is that
//! statement's machine: a minimal segment model of the
//! cooperative sender's own obligation (RFC 9293's sender-side
//! window law, abstracted to byte arithmetic), the same
//! two-instrument discipline every core rides (the kani tier
//! proves the single-step preservation that carries every
//! schedule length; the property tier drives long random
//! sequences with the full account asserted after every event).
//!
//! THE MODEL, stated honestly (every premise named, never
//! hidden):
//!
//! * The account's four columns — `sent_total` (NEW-DATA bytes
//!   the sender put on the wire, sequence space), `acked_total`
//!   (new-data bytes the receiver has acknowledged),
//!   `in_flight` (sent, unacknowledged), and `retx_total` (the
//!   retransmission residue — see the boundary note below). All
//!   u128 proof-side shadows, banded by the harnesses (< 2^90:
//!   no real span's byte counts approach the band, and every
//!   arithmetic fact below stays overflow-free inside it).
//! * LAW P1 (the byte-conservation ledger): `sent_total ==
//!   acked_total + in_flight` — bytes never mint, never vanish.
//!   The wire-exposure corollary the README's claim names —
//!   `sent - acked <= window` — is P1 and P2 together.
//! * LAW P2 (the in-flight bound): `in_flight <= window` — the
//!   cooperative obligation itself: a conformant sender never
//!   holds more than the advertised window outstanding.
//! * The segments, three families (the induction's completeness
//!   demands every verb carry the account):
//!   - `send_seg` — the cooperative admit guard: a send is
//!     admitted only when `in_flight + bytes <= window`; a
//!     refused send books NOTHING (a real sender splits a large
//!     write into a sequence of admits — the model's whole-or-
//!     nothing shape is that sequence's arithmetic floor).
//!   - `ack_seg` — the drain: an acknowledgment may retire only
//!     bytes actually outstanding (`acked <= in_flight`); a
//!     guarded-refusal shape mirrors `send_seg`'s.
//!   - `retx_seg` / `idle_seg` — the plumbing family:
//!     retransmission books its bytes into its OWN named column
//!     and touches the new-data account not at all; the idle
//!     segment moves nothing.
//!
//! THE BOUNDARY, stated plainly (the residues this theorem does
//! NOT claim):
//!
//! * RETRANSMISSION is unbounded by any window law — a lossy
//!   link can retransmit one window's bytes many times, and
//!   those wire bytes bill quota again (the README's own
//!   asymmetry, and the ECN lane's one-for-one physics). The
//!   theorem's volume claims are NEW-DATA claims; `retx_total`
//!   is carried so no harness can silently conflate the two.
//! * TIME enters the theorem at the composition tier as the
//!   STATED round-trip premise class (an acknowledgment counted
//!   at `t` is for data sent at least one round earlier — the
//!   world's propagation promise, assumed never proven, the
//!   ktime-premise precedent). The account itself is
//!   schedule-free arithmetic, exactly the budget core's own
//!   shape before D17 composed time into it.
//! * The window is FIXED over the theorem's span (the socket's
//!   establishment clamp; the per-RTT re-derive the runtime lane
//!   carries re-lands the same law while the rate stands). A
//!   rate change mid-span ends the span — the honest scoping
//!   the README's "rate changes mid-window" limitation already
//!   owns.

/// The cooperative-sender conservation account (P1 + P2's four
/// columns). A law library in the vt_model precedent's sense:
/// one implementation, both instruments below it, pinned by
/// conformance — never a restatement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SenderAccount {
    /// NEW-DATA bytes the sender put on the wire (sequence space —
    /// a retransmitted byte does not grow this column).
    pub sent_total: u128,
    /// NEW-DATA bytes the receiver has acknowledged.
    pub acked_total: u128,
    /// NEW-DATA bytes outstanding (sent, unacknowledged).
    pub in_flight: u128,
    /// The retransmission residue: wire bytes billed again for
    /// data this account already sent. Carried as its own named
    /// column so no law can silently book it into the new-data
    /// bound — and bounded by NO window law (the lossy-link
    /// physics the ECN lane owns, not this theorem).
    pub retx_total: u128,
}

impl SenderAccount {
    /// The band premise every harness states beside its
    /// `kani::any()` / proptest generation (the Z17 domain
    /// discipline: the band is the world's own ceiling — no
    /// real span's byte counts approach it — and it keeps every
    /// arithmetic fact below overflow-free in u128).
    pub fn banded(&self) -> bool {
        let band = 1u128 << 90;
        self.sent_total < band
            && self.acked_total < band
            && self.in_flight < band
            && self.retx_total < band
    }

    /// LAW P1 (the byte-conservation ledger) + LAW P2 (the
    /// in-flight bound) — the account's full induction
    /// hypothesis, the P1-and-P2 pair the preservation
    /// harnesses assume on the pre-state and assert on the
    /// post-state. The wire-exposure corollary (`sent - acked ==
    /// in_flight <= window`) is this conjunction's rearrangement.
    pub fn laws_ok(&self, window: u128) -> bool {
        self.sent_total == self.acked_total + self.in_flight && self.in_flight <= window
    }
}

/// The SEND family's one verb: the cooperative admit guard. A
/// conformant sender never holds more than the advertised window
/// outstanding, so the segment admits `bytes` only when
/// `in_flight + bytes <= window`; a refused send books nothing.
/// The whole-or-nothing shape is the arithmetic floor of a real
/// sender's split-into-fits sequence: every split is a sequence
/// of admits, each one this same guard.
pub fn send_seg(s: &mut SenderAccount, bytes: u64, window: u128) {
    let b = u128::from(bytes);
    if s.in_flight + b <= window {
        s.sent_total += b;
        s.in_flight += b;
    }
}

/// The ACK family's one verb: the drain. An acknowledgment may
/// retire only bytes actually outstanding (`acked <= in_flight`)
/// — the receiver's own bookkeeping obligation, the guard that
/// keeps P1's ledger from minting. A guarded refusal books
/// nothing (a real ACK for bytes never sent is the corruption
/// class this guard refuses, not a modeled behavior).
pub fn ack_seg(s: &mut SenderAccount, acked: u64, window: u128) {
    let a = u128::from(acked);
    if a <= s.in_flight {
        s.in_flight -= a;
        s.acked_total += a;
    }
    // The window parameter rides the signature so every family
    // carries the same law's shape; the drain never consults it
    // (the advertised window bounds sends, not acknowledges).
    let _ = window;
}

/// The PLUMBING family's retransmit verb: wire bytes billed
/// again for data the account already sent. Books its OWN named
/// column and touches the new-data account not at all — the
/// preservation the plumbing family owes the induction is the
/// account's UNTOUCHED shape, the Z25 plumbing precedent.
pub fn retx_seg(s: &mut SenderAccount, bytes: u64) {
    s.retx_total += u128::from(bytes);
}

/// The PLUMBING family's idle verb: time passes, nothing moves.
/// Carried so the induction's completeness includes the verb
/// that changes nothing — the segment every real schedule is
/// mostly made of.
pub fn idle_seg(_s: &mut SenderAccount) {}
