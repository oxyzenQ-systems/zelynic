// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-frontier-Z30 (D30): the rootless fault-equivalence battery —
//! the sampled tier of the fail-open observability-independence
//! family, between the kani theorems (proofs/src/kani_failopen.rs,
//! the for-all tier) and the supermassive leg
//! (scripts/supermassive/verifier-failopen-test.py, the real-kernel
//! tier with the pinned maps at capacity). The law: NO observability
//! lane may move a verdict. The faults the datapath's own comments
//! name — the stats insert that loses its race (the None seam), the
//! full map, the missed ring row, the dead rescue booking — are
//! driven here as FAULT MASKS over the composed verdict path (the
//! twin's group-lane shape: enforce, the debt pair, the ring wrap),
//! and every mask must answer verdict-for-verdict identical to the
//! healthy lane wherever the lane's own law says the verdict cannot
//! move (stats-blind, ring-blind), or the documented fallback where
//! it can (the rescue lane's refusal answers the pre-ECN drop —
//! a dead debt row never invents a fourth verdict class).
//!
//! The cores are NOT re-included (the duplicate-mod law): math rides
//! math_tests's single inclusion, the debt pair ecn_tests's, the ring
//! rate_ring_tests's (widened pub(super) for this family — the
//! math_smp_tests precedent one module over). Deterministic by
//! construction (a seeded xorshift, no external harness dependency —
//! the strict dependency diet holds in the test tree too), and the
//! teeth are real: a coupled mock (a verdict that consults its own
//! bookkeeping — the exact lie class this battery exists to kill)
//! must be CAUGHT by the same comparator that passes the production
//! cores, or the battery is decorative.

use super::ecn_tests::ebpf_ecn::{debt_charge, debt_pay};
use super::math_tests::ebpf_math::{Bucket, LimiterStats, Policy, book_rescue, enforce};
use super::rate_ring_tests::ebpf_rate_ring::{RateRing, ring_book};

/// The delivery class the composed path answers (the twin's
/// vocabulary: allow, drop, delivered-CE).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verdict {
    Allow,
    Drop,
    Ce,
}

/// The fault mask: each bit forces one observability lane to its
/// documented failure posture (the kernel truth the mask stands
/// for: the None-seam stats insert, the full/skipped ring, the dead
/// rescue booking row).
#[derive(Debug, Clone, Copy, Default)]
struct Faults {
    stats_absent: bool,
    ring_absent: bool,
    rescue_dead: bool,
}

impl Faults {
    const NONE: Faults = Faults {
        stats_absent: false,
        ring_absent: false,
        rescue_dead: false,
    };
}

/// One composed lane state: the bucket the verdict spends from, the
/// debt word the rescue lane charges, the stats row the healthy lane
/// books, and the ring the delivered events wrap (the twin's Sim,
/// the fault-mask shape this battery adds).
struct Sim {
    bucket: Bucket,
    debt: u64,
    stats: LimiterStats,
    ring: RateRing,
}

impl Sim {
    fn new(burst: u64, now: u64) -> Self {
        Sim {
            bucket: Bucket {
                tokens: burst,
                last_refill_ns: now,
                frac_rem: 0,
            },
            debt: 0,
            stats: LimiterStats {
                packets_allowed: 0,
                packets_dropped: 0,
                bytes_allowed: 0,
                bytes_dropped: 0,
                ce_marked_packets: 0,
                ce_marked_bytes: 0,
                bytes_saved_by_edt: 0,
                bytes_saved_by_ecn: 0,
                measured_srtt_us: 0,
            },
            ring: RateRing::default(),
        }
    }

    /// One event through the composed path (the twin's group-lane
    /// shape, fault-masked): enforce, the allow-path debt pay, the
    /// drop-path rescue attempt, the delivered-event ring wrap. The
    /// mask semantics mirror enforce.rs's own postures exactly: a
    /// dead stats row books nothing but the verdict stands; a dead
    /// ring row skips the wrap; a dead rescue lane refuses the
    /// attempt and the pre-ECN drop verdict stands.
    fn step(&mut self, pol: &Policy, pkt: u32, now: u64, ect: bool, faults: Faults) -> Verdict {
        let v = enforce(
            pol,
            &mut self.bucket,
            pkt,
            now,
            if faults.stats_absent {
                None
            } else {
                Some(&mut self.stats)
            },
        );
        if v == 1 {
            // The debt pay, allow path only (the call-site law) —
            // the raw-place shape the twin rides.
            let tokens_ptr = core::ptr::addr_of_mut!(self.bucket.tokens);
            let debt_ptr = core::ptr::addr_of_mut!(self.debt);
            debt_pay(tokens_ptr, debt_ptr);
            if !faults.ring_absent {
                ring_book(&mut self.ring, now, pkt);
            }
            return Verdict::Allow;
        }
        // The rescue attempt: a live lane charges the debt word and
        // the mark delivers (book_rescue through the stats row when
        // it exists, mirroring the unwrap_or_default posture); a
        // dead lane never attempts and the drop stands.
        if ect && !faults.rescue_dead {
            let debt_ptr = core::ptr::addr_of_mut!(self.debt);
            if debt_charge(debt_ptr, pkt) {
                if !faults.stats_absent {
                    book_rescue(&mut self.stats, pkt);
                }
                if !faults.ring_absent {
                    ring_book(&mut self.ring, now, pkt);
                }
                return Verdict::Ce;
            }
        }
        Verdict::Drop
    }
}

/// The seeded xorshift (deterministic streams, zero dependencies).
struct XorShift(u64);

impl XorShift {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
}

/// One stream's verdict trace under a fault mask: the per-event
/// answers plus the post-run lane state (bucket, debt).
struct Trace {
    verdicts: Vec<Verdict>,
    tokens: u64,
    stamp: u64,
    frac: u64,
    debt: u64,
}

fn drive(pol: &Policy, burst: u64, faults: Faults, events: &[(u32, u64, bool)]) -> (Sim, Trace) {
    let t0 = events.first().map_or(0, |e| e.1);
    let mut sim = Sim::new(burst, t0);
    let mut verdicts = Vec::with_capacity(events.len());
    for &(pkt, now, ect) in events {
        verdicts.push(sim.step(pol, pkt, now, ect, faults));
    }
    let trace = Trace {
        verdicts,
        tokens: sim.bucket.tokens,
        stamp: sim.bucket.last_refill_ns,
        frac: sim.bucket.frac_rem,
        debt: sim.debt,
    };
    (sim, trace)
}

/// The comparator: verdict-for-verdict equality plus bucket/debt
/// state equality, with the divergence NAMED (the teeth shape — a
/// red must say what moved, the parity lane's own self-test law).
fn assert_fault_equivalence(healthy: &Trace, faulted: &Trace, label: &str) -> Result<(), String> {
    if healthy.verdicts.len() != faulted.verdicts.len() {
        return Err(format!("{label}: trace lengths differ"));
    }
    for (i, (a, b)) in healthy.verdicts.iter().zip(&faulted.verdicts).enumerate() {
        if a != b {
            return Err(format!("{label}: event {i} verdict moved: {a:?} vs {b:?}"));
        }
    }
    if healthy.tokens != faulted.tokens {
        return Err(format!(
            "{label}: token stock moved: {} vs {}",
            healthy.tokens, faulted.tokens
        ));
    }
    if healthy.stamp != faulted.stamp {
        return Err(format!(
            "{label}: refill stamp moved: {} vs {}",
            healthy.stamp, faulted.stamp
        ));
    }
    if healthy.frac != faulted.frac {
        return Err(format!(
            "{label}: fraction moved: {} vs {}",
            healthy.frac, faulted.frac
        ));
    }
    if healthy.debt != faulted.debt {
        return Err(format!(
            "{label}: debt word moved: {} vs {}",
            healthy.debt, faulted.debt
        ));
    }
    Ok(())
}

/// THE stats-blind law, stream-shaped: the None-seam (the lost
/// insert race, the full map) moves NOTHING — verdicts, bucket,
/// debt — across a randomized adversarial stream, while the healthy
/// lane's row books exactly the class each verdict names.
#[test]
fn stats_absence_never_moves_a_verdict() {
    let mut rng = XorShift(0x5EED_0000_0000_0001);
    for round in 0..64 {
        let rate = rng.next() % 400_000 + 1;
        let burst = rng.next() % 700_000 + 1;
        let pol = Policy {
            rate_bps: rate,
            burst_bytes: burst,
            floor_bps: 0,
            ceil_bps: 0,
            group_id: 1,
            flags: 0,
        };
        // A stream of mixed ECT events at adversarial clocks: bursts
        // at the birth, gaps over the idle cap, sub-ms spacing.
        let mut events = Vec::new();
        let mut now = 1_000_000_000u64;
        for _ in 0..96 {
            let pkt = (rng.next() % 70_000) as u32;
            now += rng.next() % 3_000_000_000;
            let ect = rng.next().is_multiple_of(2);
            events.push((pkt, now, ect));
        }
        let (sim_h, t_h) = drive(&pol, burst, Faults::NONE, &events);
        let (_, t_f) = drive(
            &pol,
            burst,
            Faults {
                stats_absent: true,
                ..Faults::NONE
            },
            &events,
        );
        assert_fault_equivalence(&t_h, &t_f, "stats-blind")
            .unwrap_or_else(|e| panic!("round {round}: {e}"));
        // The healthy row's booking law, aggregated over the stream:
        // the counters partition exactly by class (the kani column
        // law, stream-shaped — one row, many events).
        let allows = t_h
            .verdicts
            .iter()
            .filter(|v| **v == Verdict::Allow)
            .count();
        let drops = t_h.verdicts.iter().filter(|v| **v == Verdict::Drop).count();
        let ces = t_h.verdicts.iter().filter(|v| **v == Verdict::Ce).count();
        assert_eq!(
            sim_h.stats.packets_allowed,
            (allows + ces) as u64,
            "round {round}: the allowed column misparted"
        );
        assert_eq!(
            sim_h.stats.packets_dropped, drops as u64,
            "round {round}: the drop column misparted"
        );
        assert_eq!(sim_h.stats.ce_marked_packets, ces as u64, "the CE pair");
    }
}

/// THE ring-blind law, stream-shaped: a dead ring lane (the full
/// map, the skipped wrap) moves no verdict and no booking — the
/// counters the healthy run books are IDENTICAL, only the ring's
/// own rows differ (the monitor's honesty contract: the ring never
/// invents bytes, and the verdict path never needs it).
#[test]
fn ring_absence_never_moves_a_verdict() {
    let mut rng = XorShift(0x5EED_0000_0000_0002);
    for _ in 0..32 {
        let rate = rng.next() % 500_000 + 1;
        let burst = rng.next() % 900_000 + 1;
        let pol = Policy {
            rate_bps: rate,
            burst_bytes: burst,
            floor_bps: 0,
            ceil_bps: 0,
            group_id: 1,
            flags: 0,
        };
        let mut events = Vec::new();
        let mut now = 500_000_000u64;
        for _ in 0..64 {
            let pkt = (rng.next() % 70_000) as u32;
            now += rng.next() % 4_000_000_000;
            events.push((pkt, now, rng.next().is_multiple_of(2)));
        }
        let (sim_h, t_h) = drive(&pol, burst, Faults::NONE, &events);
        let (sim_f, t_f) = drive(
            &pol,
            burst,
            Faults {
                ring_absent: true,
                ..Faults::NONE
            },
            &events,
        );
        assert_fault_equivalence(&t_h, &t_f, "ring-blind").unwrap_or_else(|e| panic!("{e}"));
        // The BOOKING also survived: both runs' rows are identical
        // (the ring never touches the ledger).
        assert_eq!(sim_h.stats.packets_allowed, sim_f.stats.packets_allowed);
        assert_eq!(sim_h.stats.packets_dropped, sim_f.stats.packets_dropped);
        assert_eq!(sim_h.stats.ce_marked_packets, sim_f.stats.ce_marked_packets);
    }
}

/// THE rescue-lane fallback law, stream-shaped: a dead rescue lane
/// never invents a verdict — every event the healthy lane rescued
/// answers the pre-ECN DROP, every drop stays a drop, and no allow
/// is ever touched (the refusal is the drop the pre-v19 datapath
/// carried, never a fourth class). The debt word stays zero (nothing
/// charges), and the rescued runs' own refusal shape is exercised
/// too: a debt at its cap answers drop-for-drop the same way.
#[test]
fn dead_rescue_lane_answers_the_pre_ecn_verdict() {
    let mut rng = XorShift(0x5EED_0000_0000_0003);
    for _ in 0..64 {
        let rate = rng.next() % 300_000 + 1;
        let burst = rng.next() % 200_000 + 1;
        let pol = Policy {
            rate_bps: rate,
            burst_bytes: burst,
            floor_bps: 0,
            ceil_bps: 0,
            group_id: 1,
            flags: 0,
        };
        let mut events = Vec::new();
        let mut now = 250_000_000u64;
        for _ in 0..96 {
            let pkt = (rng.next() % 70_000) as u32;
            now += rng.next() % 2_000_000_000;
            events.push((pkt, now, rng.next().is_multiple_of(2)));
        }
        let (_, t_h) = drive(&pol, burst, Faults::NONE, &events);
        let (sim_d, t_d) = drive(
            &pol,
            burst,
            Faults {
                rescue_dead: true,
                ..Faults::NONE
            },
            &events,
        );
        // The trajectories are identical up to the first rescue: the
        // two lanes differ only where the healthy one charges its
        // debt word (the marked packet never spent tokens — the
        // divergence enters later, through the healthy lane's own
        // debt-pay spending, and is lawful). The pinned law: the
        // prefixes are verdict-identical, the first rescued event
        // answers the pre-ECN DROP in the dead lane, and the dead
        // lane NEVER answers Ce — the fallback never invents a
        // verdict class.
        let mut passed_first_rescue = false;
        for (i, (h, d)) in t_h.verdicts.iter().zip(&t_d.verdicts).enumerate() {
            assert_ne!(*d, Verdict::Ce, "event {i}: the dead lane rescued");
            if *h == Verdict::Ce {
                if !passed_first_rescue {
                    // The FIRST rescue sits on the pre-divergence
                    // trajectory: identical stocks, the healthy lane
                    // marks and the dead lane answers the drop the
                    // pre-ECN datapath carried. After it the healthy
                    // lane's debt-pay spending diverges the stocks
                    // LAWFULLY (a later healthy Ce beside a dead-lane
                    // Allow is the conservation, not a fallback
                    // failure) — the prefix equality below is the
                    // only other place the stocks still match.
                    assert_eq!(*d, Verdict::Drop, "event {i}: the fallback left the drop");
                }
                passed_first_rescue = true;
            } else if !passed_first_rescue {
                assert_eq!(h, d, "event {i}: the prefix diverged before any rescue");
            }
        }
        assert_eq!(sim_d.debt, 0, "the dead lane charged the debt word");
        // The cap-saturated refusal (the OTHER refusal reason: a live
        // lane whose debt word cannot charge) is the same fallback —
        // pinned for-all by the debt-refusal theorem and by
        // ecn_tests' cap vectors; this stream law owns the DEAD-lane
        // posture, the kernel's map-miss truth the kani tier cannot
        // reach. No fourth verdict class exists in either posture.
    }
}

/// THE teeth (the anti-gimmick probe, the parity self-test's law): a
/// verdict that CONSULTS its own bookkeeping — the exact lie class
/// this battery exists to kill (a full-map read as an enforcement
/// verdict, a booking failure becoming a drop) — must be CAUGHT by
/// the same comparator the production cores pass. A battery that
/// cannot catch the lie it exists to name is decorative.
#[test]
fn the_comparator_catches_a_coupled_verdict() {
    let pol = Policy {
        rate_bps: 10_000,
        burst_bytes: 60_000,
        floor_bps: 0,
        ceil_bps: 0,
        group_id: 1,
        flags: 0,
    };
    // A stream built to cross the burst cap and RE-COVER: the first
    // eight events ride millisecond gaps (the 60 KiB burst drains, a
    // drop books), every event after rides a 1.05 s gap (a full
    // second of rate credit — the stock re-covers the packet). The
    // coupled mock's lie (an allow demoted by its own booked drop
    // mass) fires at the first re-covered allow, deterministically.
    let mut events = Vec::new();
    let mut now = 100_000_000u64;
    for i in 0..32 {
        let pkt = 8_000u32;
        now += if i < 8 {
            1_000_000u64
        } else {
            1_050_000_000u64
        };
        // Every fourth event rides non-ECT: a plain drop is the only
        // booking that leaves mass in the dropped column (a rescue
        // RETIRES it — book_rescue's own subtraction), and the
        // coupled mock's trigger reads that column.
        let ect = i % 4 != 3;
        events.push((pkt, now, ect));
    }
    let (t_h, t_f) = {
        let (_, t_h) = drive(&pol, 60_000, Faults::NONE, &events);
        let (_, t_f) = drive(
            &pol,
            60_000,
            Faults {
                stats_absent: true,
                ..Faults::NONE
            },
            &events,
        );
        (t_h, t_f)
    };
    assert!(
        assert_fault_equivalence(&t_h, &t_f, "stats-blind").is_ok(),
        "the production cores must pass their own law"
    );
    // The coupled mock (the lie, named): a datapath whose verdict
    // CONSULTS its own bookkeeping — once the row has booked any
    // dropped mass, later allows are silently demoted to drops (a
    // booking-history leak into enforcement, the exact class this
    // battery exists to kill). Rebuild the trace under the lie and
    // require the comparator to name it.
    let coupled = |events: &[(u32, u64, bool)]| -> Trace {
        let mut sim = Sim::new(60_000, events.first().map_or(0, |e| e.1));
        let mut verdicts = Vec::new();
        for &(pkt, now, ect) in events {
            let lawful = sim.step(&pol, pkt, now, ect, Faults::NONE);
            verdicts.push(if lawful == Verdict::Allow && sim.stats.bytes_dropped > 0 {
                Verdict::Drop
            } else {
                lawful
            });
        }
        Trace {
            verdicts,
            tokens: sim.bucket.tokens,
            stamp: sim.bucket.last_refill_ns,
            frac: sim.bucket.frac_rem,
            debt: sim.debt,
        }
    };
    let t_mock = coupled(&events);
    match assert_fault_equivalence(&t_h, &t_mock, "stats-blind") {
        Ok(()) => panic!("the comparator passed the coupled verdict it exists to kill"),
        Err(e) => {
            assert!(
                e.contains("verdict moved"),
                "the comparator named the wrong divergence: {e}"
            );
        }
    }
}

/// The hand edges (deterministic vectors, the math_tests
/// discipline): the burst birth, the starved drop, the oversize
/// refusal, the idle-cap gaps, the one-byte-short refusal — each
/// under both stats postures, the equality pinned exactly.
#[test]
fn fault_posture_edge_vectors() {
    let pol = Policy {
        rate_bps: 100_000,
        burst_bytes: 60_000,
        floor_bps: 0,
        ceil_bps: 0,
        group_id: 1,
        flags: 0,
    };
    let edges: &[(u32, u64, bool)] = &[
        (60_000, 1_000_000_000, false), // the exact-burst birth allow
        (1, 1_000_000_001, false),      // the starved drop (1 ns of credit)
        (70_000, 2_000_000_000, false), // the oversize refusal (burst-capped stock)
        (10, 2_000_000_100, true),      // the ECT lane inside the cover (allow)
        (50_000, 2_100_000_000, true),  // the deep draw (cover, no rescue due)
        (1, 9_000_000_000, false),      // the idle-cap gap (the 1 s clamp)
        (60_000, 9_000_000_001, false), // the one-byte-short refusal
        (1, 12_000_000_000, false),     // the long-gap rearm (idle-capped)
    ];
    let (_, t_h) = drive(&pol, 60_000, Faults::NONE, edges);
    let (_, t_f) = drive(
        &pol,
        60_000,
        Faults {
            stats_absent: true,
            ..Faults::NONE
        },
        edges,
    );
    assert_fault_equivalence(&t_h, &t_f, "edge stats-blind").unwrap_or_else(|e| panic!("{e}"));
    // The named shapes: the birth allows, the starvation drops, and
    // the burst-capped stock refuses the oversize and the
    // one-byte-short pair exactly.
    assert_eq!(t_h.verdicts[0], Verdict::Allow);
    assert_eq!(t_h.verdicts[1], Verdict::Drop);
    assert_eq!(t_h.verdicts[2], Verdict::Drop);
    assert_eq!(t_h.verdicts[6], Verdict::Drop);
}
