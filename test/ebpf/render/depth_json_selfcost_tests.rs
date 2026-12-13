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
        text.contains("\"self_cost\":null"),
        "the absent mirror block renders as null"
    );
    // The ride-last law, byte-pinned: the block is the document's
    // final key and the absent block is exactly the null form.
    assert!(
        text.ends_with(",\"self_cost\":null}"),
        "the mirror block rides last in the null form"
    );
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
}
