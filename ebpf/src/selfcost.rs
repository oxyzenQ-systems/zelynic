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
/// the mirror's `bucket_bounded_bounds` read.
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
    // only writer between invocations. Plain RMW derefs, never
    // aliased with a &mut, never copied out of the map.
    unsafe {
        let bp = core::ptr::addr_of_mut!((*row).buckets[b]);
        *bp = (*bp).wrapping_add(1);
        let sp = core::ptr::addr_of_mut!((*row).sum_ns);
        *sp = (*sp).wrapping_add(delta_ns);
    }
}
