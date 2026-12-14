// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The mirror's read-side half (night-frontier-Z22) — the userspace
//! twin of the kernel's SelfCostRow (ebpf/src/selfcost.rs, the
//! preserved Z6 law file wired): the row mirror (HistRowRaw's twin
//! discipline — repr(align(8)), all-u64, aya Pod, the size law), and
//! the read-side laws the publication rides: the cross-CPU fold, the
//! sample count that derives from the buckets (no second count
//! source), the bucket-bounded bounds, the nanosecond figure's
//! human form, and — night-frontier-Z24 — the correction laws' read-
//! side twins (the schema-const twin shape: the kernel law file
//! carries the for-all tier's bytes, this file carries the runtime
//! consumers', and the sync pin in selfcost_core_tests.rs holds the
//! one law across the two homes; the test-tree discipline forbids
//! production #[path] bridges in src/). The write-side laws live in
//! the kernel twin (the clz bucket law, the branch-free record law)
//! — the pins (selfcost_core_tests.rs) include the kernel half by
//! #[path] and this half by its production path, one inclusion of
//! each per test binary, the duplicate-mod law.

/// The bucket count the kernel twin pins; the mirror asserts the row
/// size against it.
pub const SELF_COST_BUCKETS: usize = 32;

/// The sampling cadence the publication names beside itself — the
/// kernel law's constant (ebpf/src/selfcost.rs
/// SELF_COST_SAMPLE_SHIFT), mirrored read-side so the JSON block and
/// the docs quote ONE source. One record per 2^shift enforcement
/// packets per CPU.
pub const SELF_COST_SAMPLE_SHIFT: u32 = 10;

/// One CPU's cost row as the userspace mirror carries it (the
/// read-side shape the fold and the bounds read over — the twin of
/// the kernel row, the HistRowRaw discipline). 264 bytes, all-u64.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
#[repr(align(8))]
pub struct SelfCostRowRaw {
    /// Verdict-path cost distribution, log2 of nanoseconds (bucket b
    /// covers [2^b, 2^(b+1)) ns) — this CPU's sampled set.
    pub buckets: [u64; SELF_COST_BUCKETS],
    /// The sampled set's exact mass, nanoseconds (this CPU's).
    pub sum_ns: u64,
}

const _: () = assert!(core::mem::size_of::<SelfCostRowRaw>() == 264);
// SAFETY: all-u64 #[repr(C)] arrays — every bit pattern is a valid
// value, the same class the PolicyRaw/RateRingRaw/HistRowRaw mirrors
// ride.
unsafe impl aya::Pod for SelfCostRowRaw {}

// ── night-frontier-Z24: the correction laws, read-side home ──────
// The kernel law file (ebpf/src/selfcost.rs) carries the same fns —
// the proofs crate pins THOSE bytes at the for-all tier — and this
// mirror carries the runtime consumers' copy as the schema-const
// twins do (SCHEMA_VERSION / SCHEMA_VERSION_EXPECTED): one law, twin
// homes, the sync pin holds them (selfcost_core_tests.rs asserts the
// twins agree on sampled inputs). The test-tree discipline forbids
// production #[path] wirings in src/ (the gate-keepers rule 13), so
// no include bridges the trees here — the twin + pin IS the estate's
// own shape for a law both trees need.

/// The nested window's delta law (night-frontier-Z24), the mirror's
/// twin of the kernel fn — carried for the sync pin and the pins'
/// symmetry; the runtime publication consumes the corrected pair
/// alone (the allow is the twin's own posture, the schema-const
/// shape's letter).
#[allow(dead_code)]
#[must_use]
pub fn self_weight_delta(t1_ns: u64, start_ns: u64) -> u64 {
    t1_ns.wrapping_sub(start_ns)
}

/// The correction mass (night-frontier-Z24), the mirror's twin: the
/// sampled mass with the instrument's own measured weight removed.
/// Total by wrapping — the pairing guard lives in
/// [`corrected_mean`], the one place the corrected figure is born.
#[must_use]
pub fn corrected_mass(raw_sum_ns: u64, self_weight_sum_ns: u64) -> u64 {
    raw_sum_ns.wrapping_sub(self_weight_sum_ns)
}

/// The corrected mean (night-frontier-Z24), the mirror's twin: the
/// verdict-path mean with the nested probe's measured weight removed
/// — the corrected mass's own division by the paired sample count.
/// The guards are the publication's honesty in one place:
///
/// - `paired_samples == 0`: nothing sampled — the honest absence,
///   never a zero dressed as a measurement;
/// - `self_weight_sum_ns > raw_sum_ns`: the containment law violated
///   — the instrument outweighed the thing it measures; the for-all
///   tier (the proofs crate's Z24 family, over the kernel twin's
///   bytes) says this is unreachable while the rows pair, and a live
///   read that ever answers it is the anomaly the publication names
///   as None — never a wrapped fiction.
///
/// Every Some is the exact identity: the mass the verdict path
/// carried minus the weight the nested window measured, over the
/// count both rows share.
#[must_use]
pub fn corrected_mean(
    raw_sum_ns: u64,
    self_weight_sum_ns: u64,
    paired_samples: u64,
) -> Option<u64> {
    if paired_samples == 0 || self_weight_sum_ns > raw_sum_ns {
        return None;
    }
    Some(corrected_mass(raw_sum_ns, self_weight_sum_ns) / paired_samples)
}

/// The cross-CPU fold law: buckets and sums ADD across CPUs — no
/// other word exists to fold (the bounds ride the folded buckets
/// themselves, [`bucket_bounded_bounds`]'s read — the same
/// bucket-bounded honesty every quantile in the estate carries).
#[must_use]
pub fn fold_self_cost(rows: &[SelfCostRowRaw]) -> SelfCostRowRaw {
    let mut folded = SelfCostRowRaw::default();
    for row in rows {
        for (dst, src) in folded.buckets.iter_mut().zip(row.buckets.iter()) {
            *dst = dst.wrapping_add(*src);
        }
        folded.sum_ns = folded.sum_ns.wrapping_add(row.sum_ns);
    }
    folded
}

/// Total recorded samples across the folded row — sum(buckets) IS
/// the count (the Z1 structural law; no second count source exists).
#[must_use]
pub fn self_cost_samples(folded: &SelfCostRowRaw) -> u64 {
    folded.buckets.iter().sum()
}

/// The bucket-bounded bounds read (the min/max words' honest
/// successor): the smallest sampled cost is AT LEAST the first
/// nonempty bucket's lower bound, the largest is BELOW the last
/// nonempty bucket's upper bound -- the log2 resolution's own shape,
/// the same lower-bound law the quantiles print. None on an empty
/// fold: the honest absence, never a zero dressed as a measurement.
#[must_use]
pub fn bucket_bounded_bounds(folded: &SelfCostRowRaw) -> Option<(u64, u64)> {
    let first = folded.buckets.iter().position(|&c| c > 0)?;
    let last = folded.buckets.iter().rposition(|&c| c > 0)?;
    Some((1u64 << first, (1u64 << (last + 1)) - 1))
}

/// The nanosecond figure's human form (the text surface's read): ms
/// past a millisecond, us past a microsecond, raw ns below -- the
/// three-tier ladder the render labels ride. Quantile bounds carry
/// the >= prefix at the call site (the bucket-bounded read's own
/// honesty); the mean is exact, so its form is a plain figure.
#[must_use]
pub fn format_ns(ns: u64) -> String {
    if ns >= 1_000_000 {
        format!("{:.1}ms", ns as f64 / 1_000_000.0)
    } else if ns >= 1_000 {
        format!("{:.1}us", ns as f64 / 1_000.0)
    } else {
        format!("{ns}ns")
    }
}
