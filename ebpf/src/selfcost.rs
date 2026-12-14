// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The mirror's law file, kernel-half resident (night-frontier-Z22) —
//! the write-side laws of the test-tree asset the Z6 landing
//! preserved whole (selfcost_core.rs + selfcost_core_tests.rs,
//! rootless-pinned), wired to production now that every reopen
//! condition measured satisfied: the walk room exists (the Z14
//! callee rung's 141893/133020 against the armed budgets), the b2b
//! shape + shipped func_info exist (the Z13/D11 census), and the
//! owner's call landed (night-frontier-Z22). The laws are
//! BYTE-IDENTICAL to the preserved file's — only the header's
//! provenance moved — and the pins (selfcost_core_tests.rs) now
//! #[path] THIS copy plus the userspace mirror
//! (src/ebpf/limiter/selfcost.rs): one inclusion per test binary,
//! the duplicate-mod law.
//!
//! no_std discipline unchanged: zero aya dependencies, core-only,
//! standalone in any tree. The read-side fold/bounds/format laws
//! live in the userspace mirror (they need alloc; the kernel never
//! renders).
//!
//! Same discipline as the law files it mirrors (math.rs, hist.rs):
//! the row shape IS the map value, and the schema sync pin holds the
//! twin sizes.
//!
//! night-frontier-Z24 (the mirror's mirror): the law file grows the
//! instrument's own arithmetic — the nested window's delta, the
//! correction mass, and the corrected mean. The nested probe rides
//! the SAME row shape and the SAME record law (one shape prices both
//! quantities — the reuse is the law). The correction fns are pinned
//! at the for-all tier by the proofs crate (kani_selfweight.rs, the
//! Z24 sibling) over THESE bytes, and the userspace runtime carries
//! its read-side twins (src/ebpf/limiter/selfcost.rs, the
//! schema-const twin shape — one law, twin homes, the sync pin holds
//! them; the test-tree discipline forbids production #[path] bridges
//! in src/, so no include runs between the trees here).

/// Bucket count for the cost distribution. log2 scale: bucket b
/// covers [2^b, 2^(b+1)) nanoseconds. 32 buckets reach 2^31 ns
/// (~2.1 seconds) -- far past any single verdict path -- so bucket 31
/// is the honest clamp, never a live reading.
pub const SELF_COST_BUCKETS: usize = 32;

/// The mirror's sampling cadence: record every 2^SHIFT-th packet, per
/// CPU -- the same 1-in-1024 law the estate's samplers carry. The
/// live lane's tick rides the per-CPU scratch map (bin/limiter.rs
/// selfcost_scratch): one increment per enforcement packet, the
/// sampled packet does the map work. (The allow is the preserved
/// file's own posture: the USERSPACE test tree compiles this twin
/// for the row laws, where the tick stays the live lane's reader —
/// the ebpf crate consumes both constants.)
#[allow(dead_code)]
pub const SELF_COST_SAMPLE_SHIFT: u32 = 10;

/// The tick mask pairing with SELF_COST_SAMPLE_SHIFT: a tick
/// qualifies for recording when `tick & MASK == 0`. (Same posture as
/// SHIFT: the live lane is the reader.)
#[allow(dead_code)]
pub const SELF_COST_SAMPLE_MASK: u64 = (1 << SELF_COST_SAMPLE_SHIFT) - 1;

/// One sampled verdict's cost row, the per-CPU map value the live
/// lane writes (264 bytes, all-u64): the 32 log2 buckets plus the
/// exact mass the bucket bounds can never say. The COUNT rides no
/// word -- sum(buckets) IS the count, the Z1 probe's structural
/// lesson: a second count source can disagree with the buckets it
/// summarizes, and "never a wrong count" is structural, not a hope.
/// The min/max words the first sketch carried are gone -- the live
/// forensic leg measured their replace pairs multiplying the
/// verifier's explored states past the 1M insn walk budget at the
/// wrapper's position -- and the bounds ride the buckets themselves,
/// the mirror's `bucket_bounded_bounds` read. night-frontier-Z24
/// reuses this shape WHOLE for the instrument's own weight (the
/// nested probe's per-CPU rows): one distribution shape, one record
/// law, one fold -- a second row type would be a second law to keep
/// in lockstep for nothing.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SelfCostRow {
    /// Verdict-path cost distribution, log2 of nanoseconds (bucket b
    /// covers [2^b, 2^(b+1)) ns).
    pub buckets: [u64; SELF_COST_BUCKETS],
    /// The sampled set's exact mass, nanoseconds.
    pub sum_ns: u64,
}

// The block wrap keeps the assert! invocation in statement position
// (the semicolon-in-expression future-incompat lint under the kani
// toolchain, rust-lang/rust#79813 — the same wrap hist.rs carries;
// surfaced the night the proofs crate's Z23 wiring #[path]-included
// this file and the proofs lane's -D warnings promoted the lint to
// a hard error). Identical contract, no generated code change.
const _: () = {
    assert!(core::mem::size_of::<SelfCostRow>() == 264);
};

/// The sampler's per-CPU scratch (night-frontier-Z22): the tick the
/// gate increments every packet, and the clock capture the sampled
/// arm writes. Sixteen bytes, all-u64. MAP MEMORY carries the
/// verdict path's start time -- a register would live across the
/// verdict lattice's thirteen exits and multiply the verifier's
/// compared state (the Z6-era wall the 1M-walk refusal named); a
/// per-CPU slot rides outside the state lattice, and this CPU runs
/// invocations serially (cgroup_skb hooks never nest), so the slot
/// the entry wrote is the slot the exit reads.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SelfCostScratch {
    /// The per-CPU sample tick: +1 every enforcement packet.
    pub tick: u64,
    /// The sampled packet's verdict-path start time (bpf_ktime_get_ns
    /// at the wrapper's entry, written only on the sampled arm).
    pub t0_ns: u64,
}

// The block wrap keeps the assert! invocation in statement position
// (the semicolon-in-expression future-incompat lint under the kani
// toolchain, rust-lang/rust#79813 — the row's own wrap, same lesson).
const _: () = {
    assert!(core::mem::size_of::<SelfCostScratch>() == 16);
};

/// The log2 bucket of a cost sample in NANOSECONDS -- the clz law
/// (night-frontier-Z6, the verifier-budget fix the C77 lane found):
/// `floor(log2(ns | 1))` clamped at 31 -- four instructions where the
/// hist.rs ladder spends thirty-two branches. The ladder shape is the
/// RIGHT one for the histogram's row load (the 5.15 lesson: the hooks
/// hand a u32 skb length, so LLVM proves the caps dead and deletes
/// them, and the verifier -- which cannot see LLVM's reasoning --
/// rejected the unbounded index); the mirror's u64 clock delta
/// inverts the story (log2 reaches 63, the clamp CANNOT be proven
/// dead, it stays an instruction the verifier models natively).
/// `| 1` makes zero a legal input (a zero-delta sample is still a
/// sample; it shares bucket 0 with 1 -- a count there beats a clz
/// panic on 0).
#[inline(always)]
pub fn cost_bucket(ns: u64) -> usize {
    let log2 = 63usize - (ns | 1).leading_zeros() as usize;
    if log2 > 31 { 31 } else { log2 }
}

/// The record law, minimal by the verifier's own budget: one bucket
/// add, one exact-mass add -- NO branches (the C77 leg measured the
/// replace pairs multiplying the explored states past the walk budget
/// at this position; the bounds the min/max words approximated ride
/// the buckets themselves, the read-side fold's own read). Plain RMW
/// through the per-CPU map memory, NO atomics owed -- this CPU is the
/// row's only writer between program invocations (the sampler tick's
/// own plain-deref discipline). The bucket index rides an AND mask,
/// not the clamp alone: the 5.15 verifier lesson hist_record's
/// comment carries. Semantically a no-op -- cost_bucket already
/// answers 0..=31.
///
/// SAFETY: the caller hands the per-CPU array's own row pointer
/// (get_ptr_mut on the CPU-local slot) -- stable kernel memory for
/// this invocation, 8-aligned repr(C) fields, this CPU the slot's
/// only writer between invocations. Plain RMW derefs, never aliased
/// with a &mut, never copied out of the map.
#[inline(always)]
pub fn cost_record(row: *mut SelfCostRow, delta_ns: u64) {
    let b = cost_bucket(delta_ns) & (SELF_COST_BUCKETS - 1);
    // SAFETY: the caller hands the per-CPU array's own row pointer
    // (get_ptr_mut on the CPU-local slot) -- stable kernel memory for
    // this invocation, 8-aligned repr(C) fields, this CPU the slot's
    // only writer between invocations. Plain RMW derefs, never aliased
    // with a &mut, never copied out of the map.
    unsafe {
        let bp = core::ptr::addr_of_mut!((*row).buckets[b]);
        *bp = (*bp).wrapping_add(1);
        let sp = core::ptr::addr_of_mut!((*row).sum_ns);
        *sp = (*sp).wrapping_add(delta_ns);
    }
}

/// The nested window's delta law (night-frontier-Z24): ONE subtraction
/// prices BOTH windows the tail publishes. The outer window ends at
/// the t1 clock read; the nested self-weight window -- the tail's own
/// in-window machinery between the nested capture (sw0, read inside
/// the sampled arm, before the t0 word) and that SAME t1 -- ends there
/// too. The reuse is the shape's law: the nested probe pays ONE extra
/// clock read per sampled packet, never two (the second read would
/// measure its own tail past the point that matters and multiply the
/// verifier's compared state for nothing). Wrapping on the u64 ns
/// scale is the boot-clock absurdity class the outer delta already
/// carries -- a dropped-shape sample, never a panic.
///
/// The containment law this fn makes provable (the proofs crate pins
/// it, kani_selfweight family): the clock is monotonic and sw0 is
/// sampled AFTER t0 (the gate's capture precedes the callee by program
/// order), so for every reachable triple t0 <= sw0 <= t1 the nested
/// delta never exceeds the outer delta -- the correction can never
/// underflow the row it subtracts from.
#[inline(always)]
#[must_use]
pub fn self_weight_delta(t1_ns: u64, start_ns: u64) -> u64 {
    t1_ns.wrapping_sub(start_ns)
}

/// The correction mass (night-frontier-Z24): the sampled mass with the
/// instrument's own measured weight removed. Total by wrapping -- the
/// pairing guard at the publication site is what makes the subtraction
/// meaningful (the guard lives in [`corrected_mean`], the one place
/// the corrected figure is born), and the containment law above says
/// the wrap is unreachable whenever the two rows' sample counts pair.
#[inline(always)]
#[must_use]
// The kernel object never calls the correction fns — the publication
// is read-side (the userspace mirror's twins + the sync pin; the
// proofs crate pins THESE bytes at the for-all tier; the allow keeps
// the eBPF build's dead-code lint honest about that split).
#[allow(dead_code)]
pub fn corrected_mass(raw_sum_ns: u64, self_weight_sum_ns: u64) -> u64 {
    raw_sum_ns.wrapping_sub(self_weight_sum_ns)
}

/// The corrected mean (night-frontier-Z24): the verdict-path mean with
/// the nested probe's measured weight removed -- the corrected mass's
/// own division by the paired sample count (the Z22 mean law's shape:
/// a mean IS its mass over its count, never a second figure). The
/// guards are the publication's honesty in one place:
///
/// - `paired_samples == 0`: nothing sampled -- the honest absence,
///   never a zero dressed as a measurement (the section
///   constructor's own law, one tier down);
/// - `self_weight_sum_ns > raw_sum_ns`: the containment law violated
///   -- the instrument outweighed the thing it measures. The
///   for-all tier says this is unreachable while the rows pair; if a
///   live read ever answers it, the honest answer is None -- never a
///   wrapped fiction, never a "corrected" figure that subtracted
///   more than existed.
///
/// Every Some is the exact identity: the mass the verdict path
/// carried minus the weight the nested window measured, over the
/// count both rows share.
#[must_use]
// The kernel object never calls the correction fns — the publication
// is read-side (see corrected_mass's note).
#[allow(dead_code)]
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
