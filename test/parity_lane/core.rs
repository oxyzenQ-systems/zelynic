// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The twin engine: the userspace replay of the shipped object's
//! group-budget verdict path, compiled from the SAME pure cores the
//! bpfel object builds (`#[path]` inclusions — one copy of each law
//! file, the math.rs duplicate-mod discipline the bin's own test
//! tree rides). The composition below mirrors `enforce.rs`'s group
//! lane call-for-call — the review-pinned seam this lane names as
//! its own residual (the kernel's orchestration cannot be
//! `#[path]`-shared; the twin's mirroring is pinned by the law
//! vectors in `laws.rs` and by the parity verdict itself: a mirror
//! that drifts from the object fails the lane, never passes it).
//!
//! THE MIRRORED PATH (enforce.rs, group_id != 0, windowless row,
//! dormant watchdog, rate > 0 — the shape every parity leg applies):
//!
//!   1. the bucket is created at the FIRST policed packet with
//!      tokens = burst, stamp = that packet's ktime, frac = 0
//!      (get_bucket_ptr's init law) — the first event is therefore
//!      DETERMINISTIC: a full-burst bucket, zero refill;
//!   2. `math::enforce` — refill_window + try_consume + the stats
//!      booking (allow/drop), the whole token law in one call;
//!   3. on ALLOW: `ecn::debt_pay` from the bucket's leftover into
//!      the debt word (the call-site law — allow path only);
//!   4. on DROP with ECT: the CE rescue — the kernel helper marks
//!      (ECT is markable by construction), `ecn::debt_charge` under
//!      the 64 KiB cap, `book_rescue` moves the drop booking to the
//!      allowed column and books the CE pair;
//!   5. the ring wrap: every DELIVERED packet (allow or rescued)
//!      books its bytes through the real `ring_book` at the hook
//!      time, and the per-second series the lane compares rides a
//!      parallel accumulation keyed by the same second (the 8-slot
//!      ring would wrap a leg longer than 8 s; the series does not).
//!
//! CERTAINTY (the measured-physics contract): each event carries a
//! nanosecond interval [lo, hi] bounding the hook's ktime; the twin
//! runs TWO simulations — one evaluating every event at its lo
//! endpoint, one at hi — and a verdict is CERTAIN only when both
//! agree. The schedules' margins (milliseconds of rate-time from
//! every flip boundary) keep the two endpoints on the same side of
//! every boundary the kernel could sit on; an endpoint disagreement
//! is GRAY, excluded from the per-event comparison and held against
//! the ledger's gray budget.

// The production cores, compiled into this test binary — the SAME
// files the BPF object builds (ebpf/src/*, the #[path] wiring the
// math_tests precedent set; one copy per target, the duplicate-mod
// lint's own law).
#[path = "../../ebpf/src/ecn.rs"]
#[allow(dead_code)] // same law: the file ships whole, the twin calls the debt pair
mod ebpf_ecn;
#[path = "../../ebpf/src/math.rs"]
#[allow(dead_code)]
// the whole production core, included wholesale; the twin mirrors the group-lane subset
mod ebpf_math;
#[path = "../../ebpf/src/rate_ring.rs"]
mod ebpf_rate_ring;

use ebpf_ecn::{debt_charge, debt_pay};
use ebpf_math::{Bucket, LimiterStats, Policy, book_rescue, enforce};
use ebpf_rate_ring::{RING_SLOTS, RateRing, RateSlot, ring_book};

/// The loopback IPv4/UDP header overhead the hook's skb->len carries
/// above the payload the sender wrote: 20 bytes of IPv4 header + 8
/// of UDP header (no options, no L2 on loopback — ARPHRD_LOOPBACK's
/// hard_header_len is 0). The kernel books skb->len, not the
/// payload; a twin that booked payload-only would diverge on every
/// event by exactly this constant — the boundary leg's first CI run
/// is the instrument that proves the constant, and the law test in
/// `laws.rs` pins it against a hand-computed vector.
pub const SKB_OVERHEAD_BYTES: u32 = 28;

/// The burst the apply path writes for a plain rate (policy_write's
/// `default_burst(rate).min(MAX_ENFORCABLE_BURST)`): one second of
/// traffic clamped to [64 KiB, 100 MB] — the GSO super-packet floor
/// and the enforcer's trust-boundary ceiling. The clamp bounds live
/// in `src/ebpf/limiter/types.rs` (BURST_FLOOR_BYTES /
/// BURST_CEIL_BYTES), which is not `#[path]`-includable (it embeds
/// the object bytes through OUT_DIR); the twin restates the two
/// numbers HERE, and the boundary leg's low-rate schedule (rate 1kb,
/// burst pinned to the 64 KiB floor) makes the parity lane itself
/// the drift catcher: a tree that moves the floor moves the kernel's
/// burst while the twin's restatement ages, every boundary verdict
/// flips, and the lane fails loudly instead of passing a lie.
pub const TWIN_BURST_FLOOR_BYTES: u64 = 65_536;
pub const TWIN_BURST_CEIL_BYTES: u64 = 100_000_000;

/// The burst law the apply path runs, mirrored (see the constant
/// notes above for the fidelity chain).
pub fn twin_default_burst(rate_bytes_per_sec: u64) -> u64 {
    rate_bytes_per_sec
        .clamp(TWIN_BURST_FLOOR_BYTES, TWIN_BURST_CEIL_BYTES)
        .min(ebpf_math::MAX_ENFORCABLE_BURST)
}

/// The debt cap re-exported for the law tests' ECN boundary vector.
pub use ebpf_ecn::ECN_DEBT_CAP as TWIN_ECN_DEBT_CAP;

/// One predicted verdict: the delivery class the kernel lane hands
/// the ring wrap (enforce.rs returns 1 for allow and for a
/// successful rescue; the CE marking is the ECT lane's own truth).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Delivered unmarked (tokens covered it).
    Allow,
    /// Dropped (non-ECT over budget, or the debt at its cap).
    Drop,
    /// Delivered CE-marked (ECT over budget, debt under the cap).
    Ce,
}

/// The per-event prediction: the verdict each endpoint simulation
/// produced, and whether they agree.
#[derive(Debug, Clone, Copy)]
pub struct EventPrediction {
    pub seq: u64,
    pub lo: Verdict,
    pub hi: Verdict,
    pub certain: bool,
}

/// The aggregate prediction over the certain events plus the gray
/// hull (every gray event delivered somewhere between its two
/// endpoint verdicts; the aggregate comparison runs inside the
/// hull, exact at gray_count == 0 — the ledger's gray budget holds
/// the number near zero).
#[derive(Debug, Default, Clone, Copy)]
pub struct Aggregates {
    pub allowed_packets: u64,
    pub allowed_bytes: u64,
    pub dropped_packets: u64,
    pub dropped_bytes: u64,
    pub ce_packets: u64,
    pub ce_bytes: u64,
    pub gray_count: u64,
    /// The widest the delivered volume could reach across the gray
    /// hull (certain deliveries + every gray event delivered).
    pub gray_delivered_bytes_hi: u64,
}

/// The leg input in engine shape (io.rs parses the JSON document
/// into this; the engine never touches JSON).
pub struct LegInput {
    pub rate_bytes_per_sec: u64,
    pub events: Vec<EngineEvent>,
}

/// One event in engine shape: the payload, the ECT flag, and the
/// nanosecond interval [lo, hi] that bounds the hook's ktime.
pub struct EngineEvent {
    pub seq: u64,
    pub payload_bytes: u32,
    pub ect: bool,
    pub lo_ns: u64,
    pub hi_ns: u64,
}

/// One endpoint simulation: the full group-lane state. The two sims
/// never share state — an endpoint disagreement at event k leaves
/// them on their own trajectories, and later certainty requires
/// them to agree again (a permanent divergence grays every later
/// event and blows the ledger's budget — the honest failure).
struct Sim {
    bucket: Option<Bucket>,
    debt: u64,
    stats: LimiterStats,
    ring: RateRing,
    /// Per-second delivered bytes, parallel to the ring's own
    /// booking (the series the lane compares; the 8-slot ring wraps
    /// long legs, the series does not).
    windows: Vec<(u64, u64)>,
}

impl Sim {
    fn new() -> Self {
        Sim {
            bucket: None,
            debt: 0,
            stats: zeroed_stats(),
            ring: RateRing {
                slots: [RateSlot {
                    window: 0,
                    bytes: 0,
                }; RING_SLOTS as usize],
            },
            windows: Vec::new(),
        }
    }

    /// One event through the mirrored group lane, at this sim's
    /// endpoint time, with the stamp CROSSED to the other endpoint's
    /// previous event (the sound-bounds law: the true hook time of
    /// event k lives anywhere in [lo_k, hi_k] against a previous
    /// stamp anywhere in [lo_{k-1}, hi_{k-1}], so the minimum
    /// admissible credit is lo_k - hi_{k-1} and the maximum is
    /// hi_k - lo_{k-1} — the lo sim pays the first, the hi sim the
    /// second, and every same-endpoint evaluation in between would
    /// only narrow what the two extremes already bound).
    /// `skb_delta` is the fault-injection hook the law tests use to
    /// prove their own teeth (a one-byte shift in the skb-length law
    /// must flip pinned verdicts red; the replay lane passes 0).
    fn step(
        &mut self,
        ev: &EngineEvent,
        endpoint_ns: u64,
        crossed_stamp_ns: u64,
        rate: u64,
        burst: u64,
        skb_delta: u32,
    ) -> Verdict {
        let now = endpoint_ns;
        let skb_len = ev.payload_bytes + SKB_OVERHEAD_BYTES + skb_delta;
        // The first policed packet creates the bucket (get_bucket_ptr's
        // init law): full burst, stamped at its own ktime, frac 0 —
        // no crossing exists yet (the stamp IS this event's time).
        let bkt = self.bucket.get_or_insert(Bucket {
            tokens: burst,
            last_refill_ns: now,
            frac_rem: 0,
        });
        // The crossed stamp (the sound-bounds law above): a plain
        // assignment — the stamp here is the ANALYSIS layer's own
        // variable (which admissible previous-hook-time this sim
        // measures its credit from), not kernel state to conserve;
        // the lo sim measures from the LATEST admissible previous
        // time (the smallest credit), the hi sim from the EARLIEST
        // (the largest), and a backward move for the hi sim is the
        // whole point. A crossed stamp past `now` (overlapping
        // observed intervals) saturates the elapsed to zero — the
        // wide-but-sound direction, never a wrong one.
        bkt.last_refill_ns = crossed_stamp_ns;
        let pol = Policy {
            rate_bps: rate,
            burst_bytes: burst,
            floor_bps: 0,
            ceil_bps: 0,
            group_id: 1,
            flags: 0,
        };
        let v = enforce(&pol, bkt, skb_len, now, Some(&mut self.stats));
        if v == 1 {
            // The debt pay, allow path only (the call-site law). The
            // raw-place shape mirrors the kernel's pointer discipline.
            let tokens_ptr = core::ptr::addr_of_mut!(bkt.tokens);
            let debt_ptr = core::ptr::addr_of_mut!(self.debt);
            debt_pay(tokens_ptr, debt_ptr);
            ring_book(&mut self.ring, now, skb_len);
            self.book_series(now, skb_len);
            return Verdict::Allow;
        }
        // The CE rescue: ECT is markable by construction (the leg's
        // ECT(0) datagrams); non-ECT refuses the helper and drops.
        let debt_ptr = core::ptr::addr_of_mut!(self.debt);
        if ev.ect && debt_charge(debt_ptr, skb_len) {
            book_rescue(&mut self.stats, skb_len);
            ring_book(&mut self.ring, now, skb_len);
            self.book_series(now, skb_len);
            return Verdict::Ce;
        }
        Verdict::Drop
    }

    /// The current token stock (0 before the bucket is born).
    fn tokens(&self) -> u64 {
        self.bucket.map_or(0, |b| b.tokens)
    }

    /// Widen the token stock to a hull value (the gray-event law).
    fn set_tokens(&mut self, tokens: u64) {
        if let Some(b) = self.bucket.as_mut() {
            b.tokens = tokens;
        }
    }

    /// The per-second delivered series, the ring's booking law in
    /// series form (allowed + rescued, keyed by the hook second).
    fn book_series(&mut self, now: u64, len: u32) {
        let second = now / 1_000_000_000;
        match self.windows.last_mut() {
            Some((s, b)) if *s == second => *b += u64::from(len),
            _ => self.windows.push((second, u64::from(len))),
        }
    }
}

/// The full prediction over one leg's event log.
pub struct Prediction {
    pub burst_bytes: u64,
    pub events: Vec<EventPrediction>,
    pub aggregates: Aggregates,
    /// The lo sim's per-second delivered bytes (the ring hull's low
    /// end; the hi sim's is the high end).
    pub windows_lo: Vec<(u64, u64)>,
    pub windows_hi: Vec<(u64, u64)>,
}

/// Replay the leg and predict every verdict. `skb_delta` is the law
/// tests' fault hook (0 in production lanes).
pub fn predict_with_delta(input: &LegInput, skb_delta: u32) -> Prediction {
    let rate = input.rate_bytes_per_sec;
    let burst = twin_default_burst(rate);
    let skb = |ev: &EngineEvent| u64::from(ev.payload_bytes + SKB_OVERHEAD_BYTES + skb_delta);
    let mut lo_sim = Sim::new();
    let mut hi_sim = Sim::new();
    let mut events = Vec::with_capacity(input.events.len());
    let mut agg = Aggregates::default();
    let mut prev: Option<&EngineEvent> = None;
    for ev in &input.events {
        // The crossed stamps (the sound-bounds law, Sim::step's
        // docs): the lo sim's refill starts from the previous
        // event's HI endpoint, the hi sim's from its LO.
        let (lo_cross, hi_cross) = match prev {
            Some(p) => (p.hi_ns, p.lo_ns),
            None => (ev.lo_ns, ev.hi_ns), // the birth event: no crossing
        };
        let hi_tokens_before = hi_sim.tokens();
        let lo = lo_sim.step(ev, ev.lo_ns, lo_cross, rate, burst, skb_delta);
        let hi = hi_sim.step(ev, ev.hi_ns, hi_cross, rate, burst, skb_delta);
        let certain = lo == hi;
        if certain {
            match lo {
                Verdict::Allow => {
                    agg.allowed_packets += 1;
                    agg.allowed_bytes += skb(ev);
                }
                Verdict::Ce => {
                    agg.allowed_packets += 1;
                    agg.allowed_bytes += skb(ev);
                    agg.ce_packets += 1;
                    agg.ce_bytes += skb(ev);
                }
                Verdict::Drop => {
                    agg.dropped_packets += 1;
                    agg.dropped_bytes += skb(ev);
                }
            }
        } else {
            agg.gray_count += 1;
            // The widest delivered hull: this event's volume rides
            // atop the certain deliveries.
            agg.gray_delivered_bytes_hi += skb(ev);
            // THE GRAY HULL (the sound-bounds law's gray half): the
            // true timeline took ONE of the two branches from a
            // state between the sims', so the post-event hull is
            // [the lowest post-branch stock, the highest pre-branch
            // stock] — the drop branch can leave any pre-state
            // untouched, the allow branch can spend from any
            // affordable level. The debt hull is the min/max of the
            // two branches' post-event words (the charge, the plain
            // drop, and the pay each land inside).
            let floor = lo_sim.tokens().min(hi_sim.tokens());
            lo_sim.set_tokens(floor);
            hi_sim.set_tokens(hi_tokens_before.max(hi_sim.tokens()));
            let debt_lo = lo_sim.debt.min(hi_sim.debt);
            let debt_hi = lo_sim.debt.max(hi_sim.debt);
            lo_sim.debt = debt_lo;
            hi_sim.debt = debt_hi;
        }
        events.push(EventPrediction {
            seq: ev.seq,
            lo,
            hi,
            certain,
        });
        prev = Some(ev);
    }
    Prediction {
        burst_bytes: burst,
        events,
        aggregates: agg,
        windows_lo: lo_sim.windows,
        windows_hi: hi_sim.windows,
    }
}

/// The production replay (no fault injection).
pub fn predict(input: &LegInput) -> Prediction {
    predict_with_delta(input, 0)
}

/// The zeroed stats row — the map-init law's own shape (the kernel's
/// hash-map insert zero-fills the value; the twin states it because
/// math.rs ships no Default for the repr(C) row).
fn zeroed_stats() -> LimiterStats {
    LimiterStats {
        packets_allowed: 0,
        packets_dropped: 0,
        bytes_allowed: 0,
        bytes_dropped: 0,
        ce_marked_packets: 0,
        ce_marked_bytes: 0,
        bytes_saved_by_edt: 0,
        bytes_saved_by_ecn: 0,
        measured_srtt_us: 0,
    }
}
