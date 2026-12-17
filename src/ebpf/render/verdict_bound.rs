// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-frontier-Z30 (D31): the verdict path's static instruction
//! census — the SHIPPED BYTES' own inventory, published on the two
//! machine-scope JSON surfaces beside the mirror's measured
//! distribution (the `self_cost` block's runtime half; this is the
//! static half of the same story). One writer, two documents, one
//! wire law (the selfcost family's own discipline): `status
//! --print-json` and `ee <target> --depth --print-json` both carry
//! the `verdict_bound` block, additive at the document tail,
//! numeric-only (the HistJson discipline: numbers, never formatted
//! strings), always present — the block is a property of the binary
//! itself, never of a session, a kernel state, or a sample.
//!
//! The published figures derive mechanically from the two embedded
//! objects (the census: scripts/supermassive/verifier-wcet-
//! census.py, a raw ELF walk) and are pinned in
//! scripts/supermassive/verifier-wcet-ledger.json — the three-way
//! lock: the OBJECT the census walks, the LEDGER the battery gates,
//! and THESE CONSTANTS the binary publishes all name the same
//! numbers, and the verifier battery's census row asserts all three
//! against each other on every push (a drift in any one reddens the
//! battery before it can ride a release out).
//!
//! THE WCET REFUSAL, carried here because the surface is where a
//! license evaluator reads it: the obvious prize — a certified
//! per-path worst-case instruction bound — is REFUSED for these
//! bytes, and the refusal is a finding, not an apology: the verdict
//! programs carry bounded retry loops (the init-race re-lookup
//! family: 53 back edges on the download program, 48 on the upload
//! program — the merged-epilogue gotos and the get-or-create
//! reloops whose bounds live in the VERIFIER's proof, not in the
//! ELF) and a single merged exit (the verdict register arrives by
//! dataflow, never a folded constant), so a longest-path "bound"
//! would either ignore loop iterations it cannot count or invent a
//! number the bytes do not state. The runtime envelope stays the
//! mirror's measured distribution; the static mass stays what this
//! block publishes; the walk multiplier (the verifier's own price
//! over this mass — 46x / 44x against the D7 head pins at the
//! landing) stays a ledger fact the census recomputes. The reopen
//! levers, named: a loop-free reshape of the object, or a kernel
//! lane that exposes the verifier's proven loop bounds.
//!
//! Schema: NO BUMP. The block is display-only (no map byte moves,
//! no kernel-state meaning changes — the additive JSON contract the
//! endpoint-rate and self_cost additions rode: a display-side
//! addition is a minor-version surface, never a forced reload).

use crate::json::write::write_number;

// The static census of the two enforcement programs, as the shipped
// limiter object carries them (the byte-identical-by-construction
// lane the dual-builder witness ties to the manifest pins; the same
// numbers for every ISA seat the witness covers). Every constant is
// asserted against the census walk per push — the three-way lock
// above; none is a hope.
pub const ENFORCE_DL_INSNS: u64 = 3094;
pub const ENFORCE_DL_EXITS: u64 = 1;
pub const ENFORCE_DL_BACK_EDGES: u64 = 53;
pub const ENFORCE_DL_ATOMIC_DW: u64 = 109;
pub const ENFORCE_DL_HELPER_CALLS: u64 = 81;
pub const ENFORCE_DL_B2B_CALLS: u64 = 15;

pub const ENFORCE_UL_INSNS: u64 = 3051;
pub const ENFORCE_UL_EXITS: u64 = 1;
pub const ENFORCE_UL_BACK_EDGES: u64 = 48;
pub const ENFORCE_UL_ATOMIC_DW: u64 = 109;
pub const ENFORCE_UL_HELPER_CALLS: u64 = 81;
pub const ENFORCE_UL_B2B_CALLS: u64 = 15;

/// The wire contract (the S1 law: field order = declaration order,
/// one compact line, numeric-only): one row per enforcement
/// program, the fields the census pins — `insns` (the exact static
/// instruction mass), `exits` (the merged single exit the shipped
/// bytes carry), `back_edges` (the bounded retry loops and epilogue
/// gotos, counted — the WCET refusal's own exhibit), `atomic_dw`
/// (the BPF_ATOMIC RMW population, reconciled with the Z18 census),
/// `helper_calls` (the kernel helper invocations), and `b2b_calls`
/// (the bpf2bpf call sites — the Z14 callee family plus the
/// compiler builtins).
pub(crate) fn write_verdict_bound_json(out: &mut String) {
    out.push_str("{\"enforce_dl\":{\"insns\":");
    write_number(out, ENFORCE_DL_INSNS);
    out.push_str(",\"exits\":");
    write_number(out, ENFORCE_DL_EXITS);
    out.push_str(",\"back_edges\":");
    write_number(out, ENFORCE_DL_BACK_EDGES);
    out.push_str(",\"atomic_dw\":");
    write_number(out, ENFORCE_DL_ATOMIC_DW);
    out.push_str(",\"helper_calls\":");
    write_number(out, ENFORCE_DL_HELPER_CALLS);
    out.push_str(",\"b2b_calls\":");
    write_number(out, ENFORCE_DL_B2B_CALLS);
    out.push_str("},\"enforce_ul\":{\"insns\":");
    write_number(out, ENFORCE_UL_INSNS);
    out.push_str(",\"exits\":");
    write_number(out, ENFORCE_UL_EXITS);
    out.push_str(",\"back_edges\":");
    write_number(out, ENFORCE_UL_BACK_EDGES);
    out.push_str(",\"atomic_dw\":");
    write_number(out, ENFORCE_UL_ATOMIC_DW);
    out.push_str(",\"helper_calls\":");
    write_number(out, ENFORCE_UL_HELPER_CALLS);
    out.push_str(",\"b2b_calls\":");
    write_number(out, ENFORCE_UL_B2B_CALLS);
    out.push_str("}}");
}
