// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-frontier-Z22: the status surface's self_cost pins, split
//! beside display_json_tests.rs at the 600-line LOC law (the
//! sibling-split lineage). The parent's fixture fn shapes ride
//! through the super::* glob exactly like the other siblings.

use super::*;

/// The mirror's block rides the status document's tail
/// (night-frontier-Z22, schema v36): absent is exactly the null form
/// — the honest absence, never a fabricated empty object — and the
/// key's presence answers "this binary publishes the block" even
/// while nothing has sampled (a pre-v36 binary never carries the
/// key, the additive law's own distinction).
#[test]
fn json_self_cost_block_rides_null_while_absent() {
    let json = status_json(
        &[],
        &[],
        &[],
        &IdentityMap::new(),
        Some(0),
        &RingReads::absent(),
        &[],
        &inert_recwn(),
        None,
        0,
        0,
    );
    let text = json.to_json();
    // The inert lane carries no recwn block (planted false — the
    // additive-field rule), and the mirror's null still rides LAST.
    assert!(
        !text.contains("\"recwn_limits\""),
        "the inert fixture's lane stays absent (the pin's own sanity)"
    );
    assert!(
        text.ends_with(",\"self_cost\":null,\"verdict_bound\":{\"enforce_dl\":{\"insns\":3094,\"exits\":1,\"back_edges\":53,\"atomic_dw\":109,\"helper_calls\":81,\"b2b_calls\":15},\"enforce_ul\":{\"insns\":3051,\"exits\":1,\"back_edges\":48,\"atomic_dw\":109,\"helper_calls\":81,\"b2b_calls\":15}}}"),
        "the mirror block rides before the static census, the bound last"
    );
}

/// night-frontier-Z30 (D31): the status surface's static census pins —
/// the verdict_bound block the binary always carries (a property of
/// the bytes it embeds, never of a session), its figures exactly the
/// census walk pins, the ledger holds, and the verifier battery
/// asserts against the shipped object (the three-way lock's
/// test-tree side).
#[test]
fn json_verdict_bound_block_carries_the_static_census() {
    let json = status_json(
        &[],
        &[],
        &[],
        &IdentityMap::new(),
        Some(0),
        &RingReads::absent(),
        &[],
        &inert_recwn(),
        None,
        0,
        0,
    );
    let text = json.to_json();
    let doc = crate::json::Value::parse_str(&text).expect("the document parses");
    let block = &doc["verdict_bound"];
    for (prog, insns, backs) in [
        ("enforce_dl", 3094u64, 53u64),
        ("enforce_ul", 3051u64, 48u64),
    ] {
        assert_eq!(
            block[prog]["insns"].as_u64(),
            Some(insns),
            "the static mass"
        );
        assert_eq!(block[prog]["exits"].as_u64(), Some(1), "the merged exit");
        assert_eq!(
            block[prog]["back_edges"].as_u64(),
            Some(backs),
            "the loop census"
        );
        assert_eq!(block[prog]["atomic_dw"].as_u64(), Some(109), "the Z18 tie");
        assert_eq!(
            block[prog]["helper_calls"].as_u64(),
            Some(81),
            "the helper census"
        );
        assert_eq!(
            block[prog]["b2b_calls"].as_u64(),
            Some(15),
            "the callee census"
        );
    }
}

/// The sampled block shares the depth doc's exact wire law (one
/// block, two documents, one writer): the fold's own numbers ride
/// through the parse lens.
#[test]
fn json_self_cost_block_carries_the_sampled_shape() {
    let mut row = crate::ebpf::limiter::selfcost::SelfCostRowRaw::default();
    row.buckets[4] = 7;
    row.sum_ns = 700;
    let section = crate::ebpf::render::SelfCostSection {
        upload: Some(row),
        download: None,
        sw_upload: None,
        sw_download: None,
    };
    let json = status_json(
        &[],
        &[],
        &[],
        &IdentityMap::new(),
        Some(0),
        &RingReads::absent(),
        &[],
        &inert_recwn(),
        Some(section),
        0,
        0,
    );
    let doc = crate::json::Value::parse_str(&json.to_json()).unwrap();
    let block = &doc["self_cost"];
    assert_eq!(block["sample_shift"].as_u64(), Some(10));
    assert!(block["download"].is_null(), "the absent half rides null");
    assert_eq!(block["upload"]["samples"].as_u64(), Some(7));
    assert_eq!(block["upload"]["sum_ns"].as_u64(), Some(700));
    assert_eq!(block["upload"]["mean_ns"].as_u64(), Some(100));
    assert_eq!(block["upload"]["min_ns"].as_u64(), Some(1 << 4));
    assert_eq!(block["upload"]["max_ns"].as_u64(), Some((1 << 5) - 1));
    // The unpaired half's Z24 additive tail: null, the honest absence.
    assert!(block["upload"]["self_weight"].is_null());
    assert!(block["upload"]["corrected_sum_ns"].is_null());
    assert!(block["upload"]["corrected_mean_ns"].is_null());
}

/// night-frontier-Z24: the status surface carries the paired half's
/// self_weight and corrected pair — the SAME writer the depth doc
/// rides (one block, two documents, one wire law), the corrected
/// figures the corrected_mean law's own subtraction and division.
#[test]
fn json_self_weight_pair_rides_the_status_surface() {
    let mut raw = crate::ebpf::limiter::selfcost::SelfCostRowRaw::default();
    raw.buckets[4] = 7;
    raw.sum_ns = 700;
    let mut sw = crate::ebpf::limiter::selfcost::SelfCostRowRaw::default();
    sw.buckets[3] = 7;
    sw.sum_ns = 91;
    let section = crate::ebpf::render::SelfCostSection {
        upload: Some(raw),
        download: None,
        sw_upload: Some(sw),
        sw_download: None,
    };
    let json = status_json(
        &[],
        &[],
        &[],
        &IdentityMap::new(),
        Some(0),
        &RingReads::absent(),
        &[],
        &inert_recwn(),
        Some(section),
        0,
        0,
    );
    let doc = crate::json::Value::parse_str(&json.to_json()).unwrap();
    let half = &doc["self_cost"]["upload"];
    assert_eq!(half["self_weight"]["samples"].as_u64(), Some(7));
    assert_eq!(half["self_weight"]["sum_ns"].as_u64(), Some(91));
    assert_eq!(half["self_weight"]["mean_ns"].as_u64(), Some(13));
    assert_eq!(half["corrected_sum_ns"].as_u64(), Some(609));
    // 609 / 7 = 87 exactly.
    assert_eq!(half["corrected_mean_ns"].as_u64(), Some(87));
}
