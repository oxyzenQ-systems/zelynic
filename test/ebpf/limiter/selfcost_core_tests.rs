// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-frontier-Z6 → night-frontier-Z22: rootless pins for the
//! mirror's laws, now compiled from PRODUCTION (the preserved
//! test-tree law file's wiring moment — the kernel twin
//! ebpf/src/selfcost.rs and the userspace mirror
//! src/ebpf/limiter/selfcost.rs, both included here via #[path], one
//! inclusion per test binary, the duplicate-mod law). The
//! hist_tests.rs discipline: the ladder's bounds and exact
//! boundaries, the row's size law (BOTH twins, the schema-sync
//! discipline), the record law's four contracts, the fold's law, and
//! the text ladder.

// The kernel twin — the write-side laws the datapath's tail rides
// (the map value's own shape and the branch-free record). Since
// night-frontier-Z24 the mirror module carries the ONLY #[path]
// include of this file (the duplicate-mod law: the runtime
// publication consumes the kernel correction fns through the
// mirror's re-export), so the kernel items are imported through that
// module here — one inclusion per test binary, the law's own letter.
use crate::ebpf::limiter::selfcost::kernel_selfcost::{
    SELF_COST_BUCKETS, SelfCostRow, corrected_mass, corrected_mean, cost_bucket, cost_record,
    self_weight_delta,
};

// The userspace mirror — the read-side laws the publication rides —
// rides the PRODUCTION module path (crate::ebpf::limiter::selfcost),
// never a second #[path] inclusion of the same file: the
// duplicate-mod lint (clippy -D warnings) rejects two module
// definitions of one file, and the mirror is already a production
// module of this crate.
use crate::ebpf::limiter::selfcost::{
    SelfCostRowRaw, bucket_bounded_bounds, fold_self_cost, format_ns, self_cost_samples,
};

/// The row's layout law, BOTH twins: 32 buckets plus the exact-mass
/// word, all u64 — 264 bytes each, the shape the schema pin and the
/// map value both hold (the min/max words the first sketch carried
/// are gone — the C77 live leg measured their replace pairs past the
/// verifier's walk budget at the wrapper's position; the bounds ride
/// the buckets).
#[test]
fn row_size_is_pinned() {
    assert_eq!(core::mem::size_of::<SelfCostRow>(), 264);
    assert_eq!(core::mem::size_of::<SelfCostRowRaw>(), 264);
    assert_eq!(SELF_COST_BUCKETS, 32);
}

/// The ladder is total over the probe shapes the other ladders pin:
/// every power-of-two boundary lands exactly, and the extremes clamp.
#[test]
fn cost_bucket_boundaries_are_exact() {
    assert_eq!(cost_bucket(0), 0);
    assert_eq!(cost_bucket(1), 0);
    for k in 1u64..=31 {
        assert_eq!(cost_bucket(1u64 << k), k as usize, "boundary 2^{k}");
        assert_eq!(
            cost_bucket((1u64 << k) - 1),
            (k - 1) as usize,
            "pre-boundary 2^{k}-1"
        );
    }
    assert_eq!(cost_bucket(u64::MAX), 31, "the clamp is the last bucket");
}

/// The record law, driven on a real row (the kernel twin's struct,
/// the same single-writer reality the per-CPU slot gives the
/// datapath): N samples of known cost land in the ladder's buckets
/// (the buckets ARE the count), and the exact sum books every
/// nanosecond.
#[test]
fn cost_record_keeps_the_laws() {
    let mut row = SelfCostRow::default();
    // A fresh row answers zero everywhere: the honest absence.
    assert_eq!(row.buckets.iter().sum::<u64>(), 0);
    assert_eq!(row.sum_ns, 0);

    let samples: [u64; 5] = [100, 3, 4096, 3, 65_537];
    for &ns in &samples {
        cost_record(&mut row, ns);
    }

    // The buckets ARE the count (no second count source).
    let count: u64 = row.buckets.iter().sum();
    assert_eq!(count, samples.len() as u64);
    // Each sample's bucket: log2 of the value.
    for &ns in &samples {
        let b = cost_bucket(ns);
        assert!(row.buckets[b] >= 1, "bucket {b} empty for sample {ns}");
    }
    // The exact sum: every nanosecond booked once.
    let total: u64 = samples.iter().sum();
    assert_eq!(row.sum_ns, total);
}

/// The fold law: buckets and sums add across CPUs, the sample count
/// derives from the folded buckets (no second count source), and the
/// bucket-bounded bounds ride the folded buckets themselves — the
/// smallest sampled cost at least the first nonempty bucket's lower
/// bound, the largest below the last nonempty bucket's ceiling.
#[test]
fn fold_and_bounds_hold_their_laws() {
    let mut a = SelfCostRowRaw::default();
    a.buckets[5] = 3;
    a.buckets[12] = 1;
    a.sum_ns = 900;
    let mut b = SelfCostRowRaw::default();
    b.buckets[5] = 2;
    b.sum_ns = 1_100;
    let folded = fold_self_cost(&[a, b]);
    assert_eq!(folded.buckets[5], 5);
    assert_eq!(folded.buckets[12], 1);
    assert_eq!(folded.sum_ns, 2_000);
    assert_eq!(self_cost_samples(&folded), 6);
    let (lo, hi) = bucket_bounded_bounds(&folded).unwrap();
    assert_eq!(lo, 1 << 5, "the lower bound is the first bucket's floor");
    assert_eq!(
        hi,
        (1 << 13) - 1,
        "the upper bound is the last bucket's ceiling minus one"
    );
    // The honest absence: an empty fold answers None, never a zero
    // dressed as a measurement.
    assert_eq!(bucket_bounded_bounds(&SelfCostRowRaw::default()), None);
}

/// The text surface's nanosecond ladder: ms past a millisecond, us
/// past a microsecond, raw ns below — the three tiers the render
/// labels ride.
#[test]
fn format_ns_ladder_is_honest() {
    assert_eq!(format_ns(42), "42ns");
    assert_eq!(format_ns(1_000), "1.0us");
    assert_eq!(format_ns(1_000_000), "1.0ms");
    assert_eq!(format_ns(12_345_678), "12.3ms");
}

/// The AND-mask law's semantics: cost_bucket already answers
/// 0..=31, so the mask is a verifier-proof formality — the recorded
/// bucket is always the ladder's own answer.
#[test]
fn recorded_bucket_matches_the_ladder() {
    let mut row = SelfCostRow::default();
    // The clamp shape: a cost past 2^31 ns lands in bucket 31.
    cost_record(&mut row, u64::MAX);
    assert_eq!(row.buckets[31], 1, "the clamp sample left the last bucket");
    // The zero shape: a zero-delta sample is still a sample (bucket 0).
    cost_record(&mut row, 0);
    assert!(row.buckets[0] >= 1, "the zero sample vanished");
}

// ── night-frontier-Z24: the mirror's mirror — the correction laws' ──
// rootless pins (the for-all tier rides the proofs crate; these pins
// hold the sampled shapes the publication actually consumes).

/// The nested delta law: ONE subtraction prices both windows, and the
/// containment holds on every ordered triple the monotone clock can
/// produce (t0 <= sw0 <= t1) — the nested window never exceeds the
/// outer one, so the correction can never underflow its subject.
#[test]
fn self_weight_delta_stays_contained_for_all_ordered_clocks() {
    // The identity shape: the same clock read prices both windows.
    assert_eq!(self_weight_delta(4096, 4096), 0);
    assert_eq!(self_weight_delta(2_000_000, 1_999_900), 100);
    // The containment shape, at the boundaries: the nested start at
    // t0 gives the full outer delta; the nested start at t1 gives
    // zero; every point between stays inside.
    for k in [0u64, 1, 1_000, u64::MAX / 2] {
        let t0 = k;
        let t1 = k + 5_000;
        for step in [0u64, 1, 2_500, 5_000] {
            let sw0 = t0 + step;
            assert!(
                self_weight_delta(t1, sw0) <= self_weight_delta(t1, t0),
                "the nested window escapes the outer one at step {step}"
            );
        }
        assert_eq!(self_weight_delta(t1, t0), 5_000);
        assert_eq!(self_weight_delta(t1, t1), 0);
    }
    // The wrapping shape: the boot-clock absurdity stays a dropped
    // shape, never a panic (the same contract the outer delta rides).
    let _ = self_weight_delta(0, u64::MAX);
}

/// The correction laws' guards: the corrected pair is born ONLY from a
/// paired population (equal counts, nonzero) with the containment
/// holding (sw <= raw) — the anomaly classes answer None, never a
/// wrapped fiction; every Some is the exact removal.
#[test]
fn corrected_pair_is_born_only_from_a_paired_population() {
    // The exact removal: corrected mass = raw - sw, corrected mean =
    // the corrected mass's own division.
    assert_eq!(corrected_mass(700, 91), 609);
    assert_eq!(corrected_mean(700, 91, 7), Some(87));
    // The floored division: the sub-ns remainder stays in the mass.
    assert_eq!(corrected_mean(2_008_192, 300, 3), Some(669_297));
    // Guard: nothing sampled — the honest absence.
    assert_eq!(corrected_mean(700, 91, 0), None);
    // Guard: the containment violated — the instrument outweighed its
    // subject; the honest answer is None, never a wrapped figure.
    assert_eq!(corrected_mean(91, 700, 7), None);
    // Total by wrapping (the law fn itself): the guard is the
    // publication's, the fn's arithmetic stays total.
    assert_eq!(corrected_mass(0, 1), u64::MAX);
}
