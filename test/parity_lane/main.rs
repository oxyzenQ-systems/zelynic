// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The twin-parity lane's test target (night-frontier-Z29, D29).
//!
//! THE ASK (the owner's approved research, 2026-12-17): the estate's
//! pure cores (`ebpf/src/math.rs`, `ecn.rs`, `rate_ring.rs`, ...) are
//! `#[path]`-compiled into BOTH trees — the bpfel object the kernel
//! verifies and the native test binary the laws pin — but no CI lane
//! ever proved the two compilations of the SAME source answer a
//! verdict question identically. Kani proves the twin's laws
//! (D17/D25/D26), the supermassive battery proves the OBJECT's bands
//! (mmspa-vs-legacy, the engine legs), and the seam between them —
//! same source, different codegen — was trust. That seam is the D7
//! failure class in miniature: silent, and widest exactly when a
//! toolchain pin bump or a kernel floor raise recompiles one side.
//!
//! THE LANE: a generated adversarial schedule drives the SHIPPED
//! object on a real kernel (the supermassive verifier battery, both
//! envelopes) while the twin — THIS target, compiled natively from
//! the same `#[path]`-included cores — replays the same event log
//! and predicts every verdict. The comparison is per event and
//! exact, gated by a measured-physics certainty contract:
//!
//!  * every event carries a nanosecond interval [lo, hi] that
//!    bounds the hook's ktime (the sender's pre/post sendto clocks
//!    on the egress leg, the send-completion to recv-return clocks
//!    on the ingress leg — loopback physics puts the hook inside
//!    the interval by construction);
//!  * the twin evaluates the event at BOTH endpoints; the verdict
//!    is CERTAIN only when both agree (a verdict that could flip
//!    inside the interval is GRAY — excluded, counted, and held
//!    against the ledger's gray budget);
//!  * the schedules are built with margins (milliseconds of
//!    rate-time away from every verdict boundary) so gray stays
//!    near zero — the margins dwarf the measured intervals, and
//!    both numbers are pinned per leg in the parity ledger.
//!
//! THE SCOPE, named honestly: the lane proves the GROUP-BUDGET
//! verdict path — the `app::app` shared-bucket lane `enforce.rs`
//! runs through plain `math::enforce` (the token pool, the ECN
//! debt pair, the ring booking, the stats booking; the legacy FCFS
//! shape the group lane documents). It is the arithmetic every
//! other lane rides through `refill_window`/`try_consume`; the DRR
//! and CAKE compositions above it are the lane's growth rungs, not
//! its v1 claim. The histogram's sampled aggregates are OUT of
//! scope by physics (the 1-in-1024 per-CPU sampler is
//! nondeterministic by design — parity over a sample set would be
//! parity with noise).
//!
//! THE TARGET'S SHAPE: a standalone `[[test]]` target on purpose
//! (the integration twin is the bin's own test tree — this lane
//! must build DORMANT, `--no-default-features`, no nested nightly,
//! so the stage job can compile it for the musl VM rootfs beside
//! the release payload without paying the eBPF toolchain twice).
//! The laws run in every `cargo test`; the REPLAY entry
//! (`parity_lane_replay`) is the VM's instrument — it reads the
//! leg's event log from `ZYNTRALIUM_PARITY_INPUT` and writes the
//! prediction document to `ZYNTRALIUM_PARITY_OUTPUT`.

mod core;
mod io;

#[cfg(test)]
mod laws;
#[cfg(test)]
mod replay;
