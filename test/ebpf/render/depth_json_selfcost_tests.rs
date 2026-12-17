// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-frontier-Z22: the depth document's self_cost pins, split
//! beside depth_json_tests.rs at the 600-line LOC law (the
//! sibling-split lineage). The sibling reaches the fixtures
//! through the parent's own tests module (private items are
//! visible across the parent's descendants).

use super::super::Enforcement;
use super::super::depth_json::depth_doc_json;
use super::tests::report_fixture;

use crate::ebpf::limiter::selfcost::SelfCostRowRaw;

/// The mirror's block rides LAST on the document (night-frontier-Z22,
/// the additive law): a doc with no section carries the key as null —
/// the honest absence (no packet has sampled, or a pre-v36 pin),
/// never a fabricated empty object, and scripts predating the field
/// ignore it.
#[test]
fn json_self_cost_block_is_null_while_absent() {
    let doc = depth_doc_json(&[report_fixture(Enforcement::Unlimited)], &[], None, None);
    let text = doc.to_json();
    assert!(
        text.contains("\"self_cost\":null,\"verdict_bound\":{"),
        "the absent mirror block renders as null, the static census follows"
    );
    // The ride-last law, byte-pinned: the static census is the
    // document's final key (night-frontier-Z30, the additive law —
    // the bound is a binary property, always present), and the
    // absent measured block is exactly the null form before it.
    assert!(
        text.ends_with(",\"self_cost\":null,\"verdict_bound\":{\"enforce_dl\":{\"insns\":3094,\"exits\":1,\"back_edges\":53,\"atomic_dw\":109,\"helper_calls\":81,\"b2b_calls\":15},\"enforce_ul\":{\"insns\":3051,\"exits\":1,\"back_edges\":48,\"atomic_dw\":109,\"helper_calls\":81,\"b2b_calls\":15}}}"),
        "the static census rides the depth doc's true tail"
    );
}

/// night-frontier-Z30 (D31): the depth document's static census pins —
/// the SAME writer the status surface rides (one block, two
/// documents, one wire law), the figures the census walk pins and
/// the ledger holds.
#[test]
fn json_verdict_bound_block_carries_the_static_census() {
    let doc = depth_doc_json(&[report_fixture(Enforcement::Unlimited)], &[], None, None);
    let text = doc.to_json();
    let parsed = crate::json::Value::parse_str(&text).expect("the document parses");
    let block = &parsed["verdict_bound"];
    assert_eq!(block["enforce_dl"]["insns"].as_u64(), Some(3094));
    assert_eq!(block["enforce_ul"]["insns"].as_u64(), Some(3051));
    assert_eq!(block["enforce_dl"]["back_edges"].as_u64(), Some(53));
    assert_eq!(block["enforce_ul"]["back_edges"].as_u64(), Some(48));
    assert_eq!(block["enforce_dl"]["atomic_dw"].as_u64(), Some(109));
    assert_eq!(block["enforce_ul"]["b2b_calls"].as_u64(), Some(15));
}

/// The sampled block's wire shape, byte-pinned through the parse
/// lens: the cadence word, the count that IS the buckets, the exact
/// mass, the floored mean, and the bucket-bounded bounds — the
/// laws' own numbers, not prose.
#[test]
fn json_self_cost_block_carries_the_sampled_shape() {
    let mut row = SelfCostRowRaw::default();
    // Three samples: 4096 ns (bucket 12), 4096 ns (bucket 12),
    // 2_000_000 ns (bucket 20 — 2^20=1048576 covers it... no: log2
    // of 2e6 is 20 (2^20=1048576 <= 2000000 < 2097152), bucket 20).
    row.buckets[12] = 2;
    row.buckets[20] = 1;
    row.sum_ns = 4096 + 4096 + 2_000_000;
    let section = crate::ebpf::render::SelfCostSection {
        download: Some(row),
        upload: None,
        sw_download: None,
        sw_upload: None,
    };
    let doc = depth_doc_json(
        &[report_fixture(Enforcement::Unlimited)],
        &[],
        None,
        Some(&section),
    );
    let text = doc.to_json();
    let parsed = crate::json::Value::parse_str(&text).expect("the document parses");
    let block = &parsed["self_cost"];
    assert_eq!(block["sample_shift"].as_u64(), Some(10));
    assert_eq!(block["download"]["samples"].as_u64(), Some(3));
    assert_eq!(block["download"]["sum_ns"].as_u64(), Some(2_008_192));
    assert_eq!(block["download"]["mean_ns"].as_u64(), Some(669_397));
    assert_eq!(block["download"]["min_ns"].as_u64(), Some(1 << 12));
    assert_eq!(block["download"]["max_ns"].as_u64(), Some((1 << 21) - 1));
    assert!(
        text.contains("\"upload\":null"),
        "the absent upload half rides null inside the present block"
    );
    // The buckets array rides whole: 32 counters, the two nonzero
    // ones in their seats.
    let buckets = match &block["download"]["buckets"] {
        crate::json::Value::Arr(items) => items.len(),
        other => panic!("buckets must ride as an array, got {other:?}"),
    };
    assert_eq!(buckets, 32);
    // The Z24 additive tail on the UNPAIRED half: the self_weight
    // half and the corrected pair ride NULL — the honest absence the
    // section's pairing law answered, never zero-as-fact.
    assert!(
        text.contains("\"self_weight\":null"),
        "the unpaired half's self_weight rides null"
    );
    assert!(
        text.contains("\"corrected_sum_ns\":null"),
        "the unpaired half's corrected_sum_ns rides null"
    );
    assert!(
        text.contains("\"corrected_mean_ns\":null"),
        "the unpaired half's corrected_mean_ns rides null"
    );
}

/// night-frontier-Z24: the paired half's wire shape — the
/// self_weight half rides the SAME shape as the outer half (its own
/// nested tail null), the corrected pair is the exact removal the
/// corrected_mean law computes, and the section's pairing law
/// refuses a count mismatch outright (the anomaly rides null, never
/// a corrected figure born from mismatched populations).
#[test]
fn json_self_weight_pair_rides_the_z24_shape() {
    let mut raw = SelfCostRowRaw::default();
    raw.buckets[12] = 2;
    raw.buckets[20] = 1;
    raw.sum_ns = 4096 + 4096 + 2_000_000; // 3 samples, 2_008_192 ns
    let mut sw = SelfCostRowRaw::default();
    sw.buckets[6] = 3; // 3 samples, the instrument's own ~100ns class
    sw.sum_ns = 300;
    // Paired: the corrected pair is born (2008192-300 = 2007892;
    // /3 = 669297 floored). The section is built through from_rows —
    // the pairing law's own home, never a literal that bypasses it.
    let section = crate::ebpf::render::SelfCostSection::from_rows(Some(raw), None, Some(sw), None)
        .expect("a live raw half builds a section");
    let doc = depth_doc_json(
        &[report_fixture(Enforcement::Unlimited)],
        &[],
        None,
        Some(&section),
    );
    let text = doc.to_json();
    let parsed = crate::json::Value::parse_str(&text).expect("the document parses");
    let half = &parsed["self_cost"]["download"];
    assert_eq!(half["self_weight"]["samples"].as_u64(), Some(3));
    assert_eq!(half["self_weight"]["sum_ns"].as_u64(), Some(300));
    assert_eq!(half["self_weight"]["mean_ns"].as_u64(), Some(100));
    assert!(
        half["self_weight"]["self_weight"].is_null(),
        "the nested probe's nested probe is a regress the shape refuses"
    );
    assert_eq!(half["corrected_sum_ns"].as_u64(), Some(2_007_892));
    assert_eq!(half["corrected_mean_ns"].as_u64(), Some(669_297));

    // Unpaired: a sw row whose count disagrees with its raw
    // counterpart is the anomaly the pairing law refuses — the
    // corrected pair rides null, never a mixed-population figure.
    // from_rows is the law's home: the refusal happens here.
    let mut sw_bad = SelfCostRowRaw::default();
    sw_bad.buckets[6] = 2;
    sw_bad.sum_ns = 200;
    let section =
        crate::ebpf::render::SelfCostSection::from_rows(Some(raw), None, Some(sw_bad), None)
            .expect("the raw half lives on — the sw refusal is per-direction");
    let doc = depth_doc_json(
        &[report_fixture(Enforcement::Unlimited)],
        &[],
        None,
        Some(&section),
    );
    let text = doc.to_json();
    let parsed = crate::json::Value::parse_str(&text).expect("the document parses");
    let half = &parsed["self_cost"]["download"];
    assert!(
        half["self_weight"].is_null(),
        "the mismatched sw half rides null (the pairing law)"
    );
    assert!(half["corrected_sum_ns"].is_null());
    assert!(half["corrected_mean_ns"].is_null());
    // The raw half is untouched by its sw partner's refusal — the
    // raw figures stay exactly the v36 wire's own numbers.
    assert_eq!(half["samples"].as_u64(), Some(3));
    assert_eq!(half["mean_ns"].as_u64(), Some(669_397));
}
