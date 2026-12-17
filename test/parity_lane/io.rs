// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The parity lane's JSON I/O: the INPUT document the supermassive
//! gate writes (the leg's event log — every event's payload, ECT
//! flag, and the nanosecond interval that bounds the hook's ktime)
//! and the OUTPUT document the twin hands back (the per-event
//! predictions, the certain aggregates, the gray hull, the per-second
//! window series).
//!
//! The parser is the estate's own hand-written RFC 8259 tree
//! (`src/json/parse.rs`, `#[path]`-included — the same lens the
//! black-box integration harness rides, std-only by design); the
//! writer is the lane's own tiny emitter (the documents carry only
//! numbers, booleans, and fixed words — nothing to escape). The
//! wire shapes are the gate's contract and are pinned by the law
//! tests' round trip.

use crate::core::{EngineEvent, LegInput, Prediction, Verdict};

#[path = "../../src/json/parse.rs"]
pub mod json;

use json::Value;

/// Parse the gate's input document. Strict where the lane needs
/// strictness (required fields, hi >= lo, ordered events — the
/// kernel serves packets in arrival order and the twin replays in
/// log order), permissive where the gate may carry diagnostics
/// (unknown fields are ignored, never rejected).
pub fn parse_input(text: &str) -> Result<LegInput, String> {
    let doc = Value::parse_str(text).map_err(|e| format!("input is not JSON: {e}"))?;
    let rate = doc
        .get("rate_bytes_per_sec")
        .and_then(Value::as_u64)
        .ok_or("rate_bytes_per_sec (u64) is required")?;
    if rate == 0 {
        return Err("rate_bytes_per_sec must be positive (the block lane is out of scope)".into());
    }
    let events_arr = doc
        .get("events")
        .and_then(Value::as_array)
        .ok_or("events (array) is required")?;
    if events_arr.is_empty() {
        return Err("events must not be empty".into());
    }
    let mut events: Vec<EngineEvent> = Vec::with_capacity(events_arr.len());
    for (i, ev) in events_arr.iter().enumerate() {
        let seq = ev
            .get("seq")
            .and_then(Value::as_u64)
            .ok_or_else(|| format!("events[{i}].seq (u64) is required"))?;
        let payload_bytes = ev
            .get("payload_bytes")
            .and_then(Value::as_u64)
            .ok_or_else(|| format!("events[{i}].payload_bytes (u64) is required"))?;
        if payload_bytes == 0 || payload_bytes > 65_507 {
            return Err(format!(
                "events[{i}].payload_bytes must be in 1..=65007 (the wire's cap: the IPv4 total-length field tops at 65,535, minus the 20+8 header — one byte past this EMSGSIZEs, and a fragmented datagram would put fragments, not the datagram, through the hook)"
            ));
        }
        let ect = ev
            .get("ect")
            .and_then(Value::as_bool)
            .ok_or_else(|| format!("events[{i}].ect (bool) is required"))?;
        let lo_ns = ev
            .get("lo_ns")
            .and_then(Value::as_u64)
            .ok_or_else(|| format!("events[{i}].lo_ns (u64) is required"))?;
        let hi_ns = ev
            .get("hi_ns")
            .and_then(Value::as_u64)
            .ok_or_else(|| format!("events[{i}].hi_ns (u64) is required"))?;
        if hi_ns < lo_ns {
            return Err(format!(
                "events[{i}].hi_ns must be >= lo_ns (the interval bounds the hook)"
            ));
        }
        if let Some(prev) = events.last()
            && lo_ns < prev.lo_ns
        {
            return Err(format!(
                "events[{i}].lo_ns must not go backwards (arrival order is the replay order)"
            ));
        }
        events.push(EngineEvent {
            seq,
            payload_bytes: payload_bytes as u32,
            ect,
            lo_ns,
            hi_ns,
        });
    }
    Ok(LegInput {
        rate_bytes_per_sec: rate,
        events,
    })
}

/// Render the twin's prediction document. Field order is the
/// declaration order (the estate's writer law); every number is an
/// integer (the tree never rounds what it did not have to).
pub fn write_output(pred: &Prediction) -> String {
    let mut out = String::with_capacity(64 + pred.events.len() * 96);
    out.push_str("{\"burst_bytes\":");
    out.push_str(&pred.burst_bytes.to_string());
    out.push_str(",\"skb_overhead_bytes\":");
    out.push_str(&crate::core::SKB_OVERHEAD_BYTES.to_string());
    out.push_str(",\"events\":[");
    for (i, ev) in pred.events.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str("{\"seq\":");
        out.push_str(&ev.seq.to_string());
        out.push_str(",\"verdict\":\"");
        out.push_str(verdict_word(ev));
        out.push_str("\",\"certain\":");
        out.push_str(if ev.certain { "true" } else { "false" });
        out.push_str(",\"lo\":\"");
        out.push_str(word(ev.lo));
        out.push_str("\",\"hi\":\"");
        out.push_str(word(ev.hi));
        out.push_str("\"}");
    }
    out.push_str("],\"certain\":{");
    let a = &pred.aggregates;
    out.push_str("\"allowed_packets\":");
    out.push_str(&a.allowed_packets.to_string());
    out.push_str(",\"allowed_bytes\":");
    out.push_str(&a.allowed_bytes.to_string());
    out.push_str(",\"dropped_packets\":");
    out.push_str(&a.dropped_packets.to_string());
    out.push_str(",\"dropped_bytes\":");
    out.push_str(&a.dropped_bytes.to_string());
    out.push_str(",\"ce_packets\":");
    out.push_str(&a.ce_packets.to_string());
    out.push_str(",\"ce_bytes\":");
    out.push_str(&a.ce_bytes.to_string());
    out.push_str("},\"gray_count\":");
    out.push_str(&a.gray_count.to_string());
    out.push_str(",\"gray_delivered_bytes_hi\":");
    out.push_str(&a.gray_delivered_bytes_hi.to_string());
    out.push_str(",\"windows_lo\":");
    write_windows(&mut out, &pred.windows_lo);
    out.push_str(",\"windows_hi\":");
    write_windows(&mut out, &pred.windows_hi);
    out.push('}');
    out
}

fn write_windows(out: &mut String, windows: &[(u64, u64)]) {
    out.push('[');
    for (i, (second, bytes)) in windows.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push('[');
        out.push_str(&second.to_string());
        out.push(',');
        out.push_str(&bytes.to_string());
        out.push(']');
    }
    out.push(']');
}

fn word(v: Verdict) -> &'static str {
    match v {
        Verdict::Allow => "allow",
        Verdict::Drop => "drop",
        Verdict::Ce => "ce",
    }
}

fn verdict_word(ev: &crate::core::EventPrediction) -> &'static str {
    if ev.certain { word(ev.lo) } else { "gray" }
}
