// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The twin engine's rootless laws: hand-computed vectors that pin
//! the mirrored group-lane composition call-for-call against the
//! REAL pure cores (the same `#[path]` files the bpfel object
//! builds). Every vector's arithmetic is written out in its comment
//! — the reader can verify the expected verdicts with a pencil,
//! the same discipline math_tests.rs holds for the core itself.
//!
//! Every skb in every vector stays at or under the loopback MTU
//! (65,536 bytes): a larger datagram fragments on the wire and the
//! cgroup hooks would see per-fragment skbs, not the datagram the
//! sender wrote — the lane's physics contract starts here.
//!
//! Interval discipline in the vectors: a WIDTH-bearing interval
//! (the law's canonical 100-200 µs) exercises the crossed-stamp
//! bounds (each endpoint's credit is measured from the OTHER
//! endpoint's previous stamp — the sound hull), so every margin is
//! budgeted against the ACCUMULATED hull width, not the per-event
//! drift; the ZERO-WIDTH vectors pin the exact-boundary semantics
//! (try_consume's `observed >= want`) with no interval ambiguity.
//!
//! The census's tenth mutant anchors this file (harness-sensitivity
//! census, D27's nine plus the parity lane's own): the skb-overhead
//! law below is the kill — a one-byte shift in the constant must
//! turn these laws red, proving the instrument has teeth exactly
//! where the kernel's skb->len physics lives.

use crate::core::{
    SKB_OVERHEAD_BYTES, TWIN_BURST_FLOOR_BYTES, TWIN_ECN_DEBT_CAP, Verdict, predict,
    predict_with_delta, twin_default_burst,
};
use crate::io::{parse_input, write_output};

/// 100 kb/s in bytes, the legs' canonical rate.
const RATE: u64 = 100_000;
/// 60 kb/s in bytes — below the 64 KiB burst floor, so the burst
/// IS the floor (the clamp law's trickle arm, the boundary leg's
/// own shape on a real kernel).
const RATE_60: u64 = 60_000;
/// The 200 µs interval width for the width-bearing vectors.
const W: u64 = 200_000;
/// The 100 µs interval width for vector A (the hull accumulates
/// rate x width per event; the margins below are budgeted for it).
const W_A: u64 = 100_000;
/// A comfortable base time (10,000 s past boot — well past any real
/// uptime's window-0) so per-second window keys are distinct.
const T0: u64 = 10_000_000_000_000;

fn ev_w(seq: u64, payload: u32, at_ns: u64, w: u64) -> String {
    format!(
        "{{\"seq\":{seq},\"payload_bytes\":{payload},\"ect\":false,\"lo_ns\":{at_ns},\"hi_ns\":{}}}",
        at_ns + w
    )
}

fn ev(seq: u64, payload: u32, at_ns: u64) -> String {
    ev_w(seq, payload, at_ns, W)
}

/// The zero-width event: lo == hi, a fully determined timeline (the
/// exact-boundary vectors ride it).
fn ev0(seq: u64, payload: u32, at_ns: u64) -> String {
    ev_w(seq, payload, at_ns, 0)
}

fn ev_ect(seq: u64, payload: u32, at_ns: u64) -> String {
    format!(
        "{{\"seq\":{seq},\"payload_bytes\":{payload},\"ect\":true,\"lo_ns\":{at_ns},\"hi_ns\":{}}}",
        at_ns + W
    )
}

fn leg(rate: u64, events: &[String]) -> String {
    format!(
        "{{\"rate_bytes_per_sec\":{rate},\"events\":[{}]}}",
        events.join(",")
    )
}

/// The skb-overhead law: the hook books the full datagram, 20 bytes
/// of IPv4 header + 8 of UDP header above the payload. THE CENSUS
/// ANCHOR — a fault that shifts this constant one byte must fail
/// this law (and with it the boundary vectors below, whose skb
/// lengths are hand-summed with 28).
#[test]
fn skb_overhead_is_the_loopback_datagram_header() {
    assert_eq!(
        SKB_OVERHEAD_BYTES, 28,
        "IPv4 (20) + UDP (8); loopback carries no L2 header"
    );
}

/// The burst law: one second of traffic clamped to [64 KiB, 100 MB]
/// — the floor dominates at trickle rates (the boundary leg rides
/// this pin on a real kernel).
#[test]
fn burst_law_is_one_second_clamped() {
    assert_eq!(
        twin_default_burst(RATE),
        100_000,
        "100 kb/s: the rate itself"
    );
    assert_eq!(
        twin_default_burst(RATE_60),
        TWIN_BURST_FLOOR_BYTES,
        "60 kb/s: the 64 KiB floor"
    );
    assert_eq!(
        twin_default_burst(1_000),
        TWIN_BURST_FLOOR_BYTES,
        "1 kb/s: the floor"
    );
    assert_eq!(
        twin_default_burst(500_000_000),
        100_000_000,
        "500 MB/s: the 100 MB ceiling"
    );
}

/// Vector A — the width-bearing trajectory (100 µs intervals, the
/// crossed-stamp hull accumulating ~10 bytes per event at 100 kb/s):
///
///   ev1 @ T0:        skb 60,000 -> allow, tokens 40,000 (the
///                    bucket is born at this packet: no refill)
///   ev2 @ T0+50ms:   credit ~5,000 -> tokens ~45,000; skb 46,000
///                    -> DROP (margin ~1,000 over the hull)
///   ev3 @ T0+150ms:  credit ~10,000 -> tokens ~55,000; skb 54,500
///                    -> allow -> tokens ~500
///   ev4 @ T0+200ms:  credit ~5,000 -> tokens ~5,500; skb 4,500 ->
///                    allow -> tokens ~1,000
///   ev5 @ T0+250ms:  credit ~5,000 -> tokens ~6,000; skb 6,200 ->
///                    DROP (the hull spans [5,960, 6,040]; the skb
///                    sits 160 bytes above its top)
#[test]
fn vector_a_width_bearing_trajectory() {
    let input = leg(
        RATE,
        &[
            ev_w(1, 59_972, T0, W_A),
            ev_w(2, 45_972, T0 + 50_000_000, W_A),
            ev_w(3, 54_472, T0 + 150_000_000, W_A),
            ev_w(4, 4_472, T0 + 200_000_000, W_A),
            ev_w(5, 6_172, T0 + 250_000_000, W_A),
        ],
    );
    let parsed = parse_input(&input).expect("vector A parses");
    let pred = predict(&parsed);
    let verdicts: Vec<(bool, Verdict)> = pred
        .events
        .iter()
        .map(|e| (e.certain, if e.certain { e.lo } else { Verdict::Allow }))
        .collect();
    assert_eq!(
        verdicts,
        vec![
            (true, Verdict::Allow),
            (true, Verdict::Drop),
            (true, Verdict::Allow),
            (true, Verdict::Allow),
            (true, Verdict::Drop),
        ],
        "the hand-summed trajectory (see the vector comment)"
    );
    // The certain aggregates: 3 allowed (60,000 + 54,500 + 4,500
    // skb bytes), 2 dropped (46,000 + 6,200).
    assert_eq!(pred.aggregates.allowed_packets, 3);
    assert_eq!(pred.aggregates.allowed_bytes, 119_000);
    assert_eq!(pred.aggregates.dropped_packets, 2);
    assert_eq!(pred.aggregates.dropped_bytes, 52_200);
    assert_eq!(pred.aggregates.gray_count, 0);
}

/// Vector A2 — the zero-width exact boundaries (a fully determined
/// timeline, no interval ambiguity): try_consume's `observed >=
/// want` allows AT the boundary and drops one byte over.
///
///   ev1 @ T0:        skb 60,000 -> allow, tokens 40,000
///   ev2 @ T0+50ms:   credit 5,000 -> tokens 45,000; skb 45,000 ->
///                    allow AT THE EXACT BOUNDARY -> tokens 0
///   ev3 @ T0+100ms:  credit 5,000 -> tokens 5,000; skb 5,001 ->
///                    DROP (one byte over)
///   ev4 @ T0+150ms:  credit 5,000 -> tokens 10,000; skb 10,000 ->
///                    allow AT THE EXACT BOUNDARY -> tokens 0
#[test]
fn vector_a2_zero_width_exact_boundaries() {
    let input = leg(
        RATE,
        &[
            ev0(1, 59_972, T0),
            ev0(2, 44_972, T0 + 50_000_000),
            ev0(3, 4_973, T0 + 100_000_000),
            ev0(4, 9_972, T0 + 150_000_000),
        ],
    );
    let pred = predict(&parse_input(&input).expect("vector A2 parses"));
    let v: Vec<Verdict> = pred.events.iter().map(|e| e.lo).collect();
    assert_eq!(
        v,
        vec![
            Verdict::Allow,
            Verdict::Allow,
            Verdict::Drop,
            Verdict::Allow
        ]
    );
    assert!(pred.events.iter().all(|e| e.certain));
}

/// Vector B — the idle cap and the burst cap in one shape: elapsed
/// clamps at one second, and the accumulated stock clamps at burst.
///
///   ev1 @ T1:        skb 60,000 -> allow, tokens 40,000
///   ev2 @ T1+1.2s:   credit capped at 1s = 100,000 -> 140,000
///                    pre-cap, clamped to burst 100,000 (THE CAP
///                    LAW — the crossed stamps agree because the 1s
///                    cap absorbs the interval width); skb 60,000
///                    -> allow -> tokens 40,000
///   ev3 @ T1+1.26s:  credit ~6,000 -> tokens ~46,000; skb 46,500
///                    -> DROP (margin ~480 over the hull)
#[test]
fn vector_b_idle_cap() {
    let input = leg(
        RATE,
        &[
            ev(1, 59_972, T0 + 2_000_000_000),
            ev(2, 59_972, T0 + 3_200_000_000),
            ev(3, 46_472, T0 + 3_260_000_000),
        ],
    );
    let pred = predict(&parse_input(&input).expect("vector B parses"));
    let v: Vec<Verdict> = pred.events.iter().map(|e| e.lo).collect();
    assert_eq!(v, vec![Verdict::Allow, Verdict::Allow, Verdict::Drop]);
    assert!(pred.events.iter().all(|e| e.certain));
}

/// Vector C — the ECN debt pair: charge under the 64 KiB cap, the
/// charge that finds the cap full (the CE-marked packet DROPS), and
/// the allow-path pay that buys debt back with real tokens.
///
///   ev1  @ +0:      skb 60,000 -> allow, tokens 40,000
///   ev2  @ +100ms:  credit ~10,000 -> tokens ~50,000; ECT skb
///                   60,028 -> drop (margin ~10,000) -> charge
///                   60,028 <= 65,536 -> CE (debt 60,028)
///   ev3  @ +120ms:  credit ~2,000 -> tokens ~52,000; ECT skb
///                   60,028 -> drop -> charge 60,028+60,028 > 65,536
///                   -> the marked packet DROPS (debt stays 60,028)
///   ev4  @ +300ms:  credit ~18,000 -> tokens ~70,000 >= 60,028 ->
///                   allow -> tokens ~10,000; debt_pay ~10,000 ->
///                   debt ~50,000
///   ev5  @ +400ms:  credit ~10,000 -> tokens ~20,000 -> drop ->
///                   charge over cap -> DROP
///   ev6  @ +500ms:  credit ~10,000 -> tokens ~30,000 -> DROP
///   ev7  @ +1s:     credit ~50,000 -> tokens ~80,000 >= 60,028 ->
///                   allow -> tokens ~20,000; pay ~20,000 -> debt
///                   ~30,000
#[test]
fn vector_c_ecn_debt_pair() {
    assert_eq!(TWIN_ECN_DEBT_CAP, 65_536);
    let input = leg(
        RATE,
        &[
            ev(1, 59_972, T0 + 4_000_000_000),
            ev_ect(2, 60_000, T0 + 4_100_000_000),
            ev_ect(3, 60_000, T0 + 4_120_000_000),
            ev_ect(4, 60_000, T0 + 4_300_000_000),
            ev_ect(5, 60_000, T0 + 4_400_000_000),
            ev_ect(6, 60_000, T0 + 4_500_000_000),
            ev_ect(7, 60_000, T0 + 5_000_000_000),
        ],
    );
    let pred = predict(&parse_input(&input).expect("vector C parses"));
    let v: Vec<Verdict> = pred.events.iter().map(|e| e.lo).collect();
    assert_eq!(
        v,
        vec![
            Verdict::Allow,
            Verdict::Ce,
            Verdict::Drop,
            Verdict::Allow,
            Verdict::Drop,
            Verdict::Drop,
            Verdict::Allow,
        ]
    );
    assert!(pred.events.iter().all(|e| e.certain));
    // The ledger the status surface would read: allowed books the
    // rescue (3 allows + 1 CE), dropped 3, ce_marked exactly the
    // one delivered mark.
    assert_eq!(pred.aggregates.allowed_packets, 4);
    assert_eq!(pred.aggregates.allowed_bytes, 60_000 + 3 * 60_028);
    assert_eq!(pred.aggregates.dropped_packets, 3);
    assert_eq!(pred.aggregates.dropped_bytes, 3 * 60_028);
    assert_eq!(pred.aggregates.ce_packets, 1);
    assert_eq!(pred.aggregates.ce_bytes, 60_028);
}

/// Vector D — the trickle floor: at 1 kb/s the burst is the 64 KiB
/// floor (an MTU-exact first event: skb 65,536 == burst) and the
/// refill is 1,000 B/s.
///
///   ev1 @ T2:        skb 65,536 == burst -> allow, tokens 0 (the
///                    birth event is interval-immune)
///   ev2 @ T2+1.2s:   credit capped at 1s = 1,000 -> tokens 1,000
///                    (the cap absorbs the interval width); skb
///                    1,528 -> DROP (margin 528 bytes)
#[test]
fn vector_d_trickle_floor() {
    let input = leg(
        1_000,
        &[
            ev(1, 65_508, T0 + 6_000_000_000),
            ev(2, 1_500, T0 + 7_200_000_000),
        ],
    );
    let pred = predict(&parse_input(&input).expect("vector D parses"));
    let v: Vec<Verdict> = pred.events.iter().map(|e| e.lo).collect();
    assert_eq!(v, vec![Verdict::Allow, Verdict::Drop]);
    assert!(pred.events.iter().all(|e| e.certain));
    assert_eq!(pred.burst_bytes, TWIN_BURST_FLOOR_BYTES);
}

/// Vector E — the gray law: an interval that straddles a verdict
/// boundary against the CROSSED stamps is GRAY, excluded from the
/// certain aggregates, and its widest delivered volume rides the
/// hull.
///
///   ev1 @ T3:        skb 60,000 -> allow, tokens 40,000
///   ev2 @ T3+[50ms, 60ms]: the lo sim crosses from ev1's hi
///                    (credit 4,980 -> tokens 44,980 < 46,000 ->
///                    drop); the hi sim crosses from ev1's lo
///                    (credit 6,000 -> tokens 46,000 == skb ->
///                    allow AT the boundary): GRAY
#[test]
fn vector_e_gray_straddle() {
    let events = format!(
        "{{\"seq\":1,\"payload_bytes\":59972,\"ect\":false,\"lo_ns\":{},\"hi_ns\":{}}},{{\"seq\":2,\"payload_bytes\":45972,\"ect\":false,\"lo_ns\":{},\"hi_ns\":{}}}",
        T0 + 8_000_000_000,
        T0 + 8_000_000_200,
        T0 + 8_050_000_000,
        T0 + 8_060_000_000
    );
    let input = format!("{{\"rate_bytes_per_sec\":{RATE},\"events\":[{events}]}}");
    let pred = predict(&parse_input(&input).expect("vector E parses"));
    assert!(pred.events[0].certain);
    assert!(!pred.events[1].certain, "the straddling interval is gray");
    assert_eq!(pred.aggregates.gray_count, 1);
    assert_eq!(
        pred.aggregates.allowed_packets, 1,
        "the gray event is excluded"
    );
    // The hull: the gray event's widest delivered volume (46,000).
    assert_eq!(pred.aggregates.gray_delivered_bytes_hi, 46_000);
}

/// The teeth, first pin: a one-byte shift in the skb-length law
/// (the census mutant's exact fault, injected through the fault
/// hook) must flip the zero-width exact-boundary verdict — an
/// instrument that cannot go red is a wall ornament.
#[test]
fn teeth_a_one_byte_shift_flips_the_boundary() {
    let input = leg(RATE, &[ev0(1, 59_972, T0), ev0(2, 44_972, T0 + 50_000_000)]);
    let parsed = parse_input(&input).expect("teeth vector parses");
    let healthy = predict_with_delta(&parsed, 0);
    let mutant = predict_with_delta(&parsed, 1);
    assert_eq!(
        healthy.events[1].lo,
        Verdict::Allow,
        "skb 45,000 == tokens 45,000"
    );
    assert_eq!(
        mutant.events[1].lo,
        Verdict::Drop,
        "the shifted law: tokens 45,000 < skb 45,001 — the verdict must flip"
    );
}

/// The teeth, second pin: the MTU-exact birth event (skb 65,536 ==
/// the floor burst) flips too — the boundary leg's first event
/// rides this shape on a real kernel.
#[test]
fn teeth_the_exact_burst_first_event_flips_too() {
    let input = leg(RATE_60, &[ev(1, 65_508, T0)]);
    let parsed = parse_input(&input).expect("exact-burst vector parses");
    assert_eq!(predict_with_delta(&parsed, 0).events[0].lo, Verdict::Allow);
    assert_eq!(predict_with_delta(&parsed, 1).events[0].lo, Verdict::Drop);
}

/// The ring series: delivered bytes (allow + CE) keyed by the
/// hook-time second, exactly the booking law the status surface
/// reads back.
///
///   ev1 @ T0 (second S):      skb 65,536 == burst (the floor) ->
///                             allow, tokens 0
///   ev2 @ T0+1.05s (S+1):     credit capped at 1s = 60,000 (the
///                             cap absorbs the width); skb 30,028
///                             -> allow -> 29,972
///   ev3 @ T0+1.10s (S+1):     credit ~3,000 -> tokens ~32,970;
///                             skb 60,028 -> DROP (margin ~27,000)
#[test]
fn ring_series_is_delivered_bytes_per_second() {
    let input = leg(
        RATE_60,
        &[
            ev(1, 65_508, T0),
            ev(2, 30_000, T0 + 1_050_000_000),
            ev(3, 60_000, T0 + 1_100_000_000),
        ],
    );
    let pred = predict(&parse_input(&input).expect("ring vector parses"));
    let s = T0 / 1_000_000_000;
    assert_eq!(pred.windows_lo, vec![(s, 65_536), (s + 1, 30_028)]);
    assert_eq!(pred.windows_hi, vec![(s, 65_536), (s + 1, 30_028)]);
}

/// Determinism: the same document predicts the same bytes, twice —
/// the replay lane's comparison is only honest because the twin is
/// a function of its input.
#[test]
fn prediction_is_deterministic() {
    let input = leg(
        RATE,
        &[
            ev(1, 59_972, T0),
            ev_ect(2, 45_972, T0 + 50_000_000),
            ev(3, 1_500, T0 + 120_000_000),
        ],
    );
    let parsed = parse_input(&input).expect("determinism vector parses");
    assert_eq!(
        write_output(&predict(&parsed)),
        write_output(&predict(&parsed))
    );
}

/// The wire round trip: the output document parses back with the
/// estate's own parser and carries the prediction's figures.
#[test]
fn output_document_round_trips() {
    let input = leg(RATE, &[ev(1, 59_972, T0), ev(2, 45_972, T0 + 50_000_000)]);
    let parsed = parse_input(&input).expect("round-trip vector parses");
    let text = write_output(&predict(&parsed));
    let doc = crate::io::json::Value::parse_str(&text).expect("the output is JSON");
    assert_eq!(
        doc.get("burst_bytes")
            .and_then(crate::io::json::Value::as_u64),
        Some(100_000)
    );
    let events = doc
        .get("events")
        .and_then(crate::io::json::Value::as_array)
        .expect("events array");
    assert_eq!(events.len(), 2);
    assert_eq!(
        events[0]
            .get("verdict")
            .and_then(crate::io::json::Value::as_str),
        Some("allow")
    );
    assert_eq!(
        events[1]
            .get("verdict")
            .and_then(crate::io::json::Value::as_str),
        Some("drop")
    );
    let certain = doc.get("certain").expect("certain block");
    assert_eq!(
        certain
            .get("allowed_packets")
            .and_then(crate::io::json::Value::as_u64),
        Some(1)
    );
    assert_eq!(
        certain
            .get("dropped_bytes")
            .and_then(crate::io::json::Value::as_u64),
        Some(46_000)
    );
}

/// The input lens refuses what the lane cannot replay honestly:
/// an empty event list, a payload above the loopback MTU headroom,
/// and an inverted [lo, hi] pair.
#[test]
fn input_lens_refuses_the_unreplayable() {
    assert!(parse_input("{\"rate_bytes_per_sec\":100000,\"events\":[]}").is_err());
    let oversized = leg(RATE, &[ev(1, 65_509, T0)]);
    assert!(parse_input(&oversized).is_err());
    let inverted = format!(
        "{{\"rate_bytes_per_sec\":{RATE},\"events\":[{{\"seq\":1,\"payload_bytes\":100,\"ect\":false,\"lo_ns\":{},\"hi_ns\":{}}}]}}",
        T0 + 1_000,
        T0
    );
    assert!(parse_input(&inverted).is_err());
}
