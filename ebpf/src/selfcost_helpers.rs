// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-frontier-Z22: the mirror's sampler half, split beside
//! enforce_helpers.rs at the 600-line LOC law (the sibling-split
//! lineage the debt-pair sibling rides in the proofs crate). The
//! gate/due/tail family walks the wrapper's program order; the
//! laws live in crate::selfcost, the scratch and row maps in the
//! bin root, the publication surface in the pinned self_cost rows.

use aya_ebpf::helpers::bpf_ktime_get_ns;

use crate::selfcost;
use crate::selfcost_scratch;

// The verdict path publishing its own per-packet tax: the wrapper
// gates the per-CPU tick, the sampled packet's start time rides the
// per-CPU scratch (MAP MEMORY — never a register carried across the
// verdict lattice; the Z6-era 1M-walk refusal named that wall and the
// scratch shape dissolves it), and the sampled record is one b2b
// callee. The laws (row shape, clz bucket, branch-free record) live
// in crate::selfcost — the preserved Z6 law file wired; the
// publication surface is the pinned self_cost_dl/ul rows the depth
// doc and the status JSON fold.

/// The mirror's entry gate: one per-CPU tick RMW per enforcement
/// packet (the hist_sample_due shape — per-CPU isolation, no
/// atomics, the NIGHT-lts-2 cheapest-op rule), and the clock capture
/// ONLY on the sampled arm — a packet that does not sample pays one
/// map RMW, nothing else. The captured start time lands in the
/// scratch slot this invocation owns (this CPU runs invocations
/// serially; cgroup_skb hooks never nest), so the exit re-derives
/// the sample from the same slot without any value crossing the
/// verdict lattice.
#[inline(always)]
pub(crate) fn selfcost_gate() {
    if let Some(scratch) = selfcost_scratch.get_ptr_mut(0) {
        // SAFETY: the per-CPU array's own slot — per-CPU
        // isolation makes this CPU the slot's only writer, no
        // atomics owed. Plain RMW derefs, never aliased with a
        // &mut, never copied out of the map (the cost_record
        // discipline's letter).
        unsafe {
            (*scratch).tick = (*scratch).tick.wrapping_add(1);
            if (*scratch).tick & selfcost::SELF_COST_SAMPLE_MASK == 0 {
                // SAFETY: the plain ktime helper — a clock read,
                // no memory touch.
                (*scratch).t0_ns = bpf_ktime_get_ns();
            }
        }
    } // else: the honest miss — an unreadable slot drops the sample
}

/// The mirror's sampled record -- the b2b callee (the Z14 family law:
/// the tail is called from MORE THAN ONE site -- the dl and ul
/// wrappers -- so ONE walked copy, never a per-site inlined one, and
/// the callee's own frame keeps the sampled writes out of the
/// caller's compared state). Reads the gate's clock capture back
/// from the scratch, prices the whole verdict path as the exact
/// wall delta, and hands the row to the branch-free record law.
/// The two arguments are each a single machine word (the boundary
/// law: the map reference lowers to the map's pointer, the row
/// deref stays inside).
///
/// night-frontier-Z24: the MIRROR'S MIRROR -- the second row map is
/// the instrument's own weight, priced by a nested window that opens
/// on the sampled arm's own clock read and closes on the SAME t1
/// read that closes the outer window (one extra clock read per
/// sampled packet, never two -- the self_weight_delta law's own
/// shape). The unsampled arm never reaches the probe: the mask check
/// above returns first, so the NIGHT-lts-2 law holds untouched -- a
/// packet that does not sample pays one map RMW, nothing else. What
/// the nested window misses (the callee's entry, the scratch
/// pointer's resolution, the tick read, the mask check) stays the
/// NAMED STATIC RESIDUAL: the budget ledger's own instruction count
/// for the callee's walked head, never converted to nanoseconds --
/// the corrected figure errs HIGH by it, the tool does not flatter
/// itself.
#[inline(never)]
pub(crate) fn selfcost_tail(
    row_map: &aya_ebpf::maps::PerCpuArray<selfcost::SelfCostRow>,
    sw_row_map: &aya_ebpf::maps::PerCpuArray<selfcost::SelfCostRow>,
) {
    // The sampled verdict rides INSIDE the callee -- the scratch read,
    // the mask check, the exit clock: none of it spends the caller's
    // frame (the LLVM verdict that named the BPF stack limit: the
    // caller keeps every byte it owns for the verdict path). A fresh
    // slot (tick 0) reads not-sampled: 0 & MASK == 0 would be true,
    // so the law is `(tick & MASK) == 0` AND tick != 0 -- a slot the
    // gate never touched (map creation zero-fill) publishes nothing,
    // never a zero-delta sample dressed as a measurement.
    if let Some(scratch) = selfcost_scratch.get_ptr_mut(0) {
        // SAFETY: the per-CPU slot's own read -- the gate (this
        // same invocation) wrote the word.
        let tick = unsafe { (*scratch).tick };
        if tick == 0 || tick & selfcost::SELF_COST_SAMPLE_MASK != 0 {
            return;
        }
        // night-frontier-Z24: the nested window's start -- the
        // sampled arm's own clock read, BEFORE the t0 word so the
        // scratch read rides the measured window. The head before
        // this read stays the named static residual (see above).
        // SAFETY: the plain ktime helper -- a clock read, no
        // memory touch.
        let sw0 = unsafe { bpf_ktime_get_ns() };
        // SAFETY: the per-CPU slot's own read -- the gate (this same
        // invocation) wrote the word this invocation sampled under.
        let t0 = unsafe { (*scratch).t0_ns };
        // SAFETY: the plain ktime helper -- a clock read, no memory
        // touch. The monotonic clock; wrapping_sub keeps a wrap (a
        // boot-clock absurdity the u64 ns scale never reaches in
        // practice) a dropped-shape sample, never a panic. THIS read
        // prices BOTH windows: the outer delta's v36 meaning holds
        // byte for byte (the window is still t0's capture .. this
        // sample; the one addition the sw0 prologue rides inside it
        // is exactly what the sw row itself prices), and the nested
        // window closes on the same sample -- the reuse is the Z24
        // shape's own law.
        let t1 = unsafe { bpf_ktime_get_ns() };
        let delta_ns = selfcost::self_weight_delta(t1, t0);
        let sw_delta_ns = selfcost::self_weight_delta(t1, sw0);
        if let Some(row) = row_map.get_ptr_mut(0) {
            // SAFETY: the per-CPU row's own slot -- this CPU the only
            // writer between invocations; cost_record's plain RMW
            // derefs never alias a &mut and never copy out of the map.
            selfcost::cost_record(row, delta_ns);
        } // else: the honest miss -- an unreadable row drops the sample
        if let Some(sw_row) = sw_row_map.get_ptr_mut(0) {
            // SAFETY: the per-CPU row's own slot -- this CPU the only
            // writer between invocations; cost_record's plain RMW
            // derefs never alias a &mut and never copy out of the map.
            // The pairing is structural: the SAME sampled arm, the
            // SAME invocation, the SAME record law both rows ride --
            // one record here for every record above (the battery's
            // live row and the JSON's paired counts hold it).
            selfcost::cost_record(sw_row, sw_delta_ns);
        } // else: the honest miss -- an unreadable row drops the pair's half
    } // else: the honest miss, same class as the gate's -- an
      // unreadable slot drops the sample, and the fall-through IS the
      // miss (the function's end answers it; the needless-return lint
      // owns the shape)
}
