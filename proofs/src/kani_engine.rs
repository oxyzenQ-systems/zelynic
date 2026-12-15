// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-frontier-Z25 (D25) — the engine theorem: the aggregate
//! bound, machine-checked. The headline the cosmic dragon engine's
//! own definition carries — "the aggregate stays exactly
//! `rate × t + burst + 64 KiB` under every adversarial shape" —
//! was, before this rung, a chain of per-piece theorems: D17
//! interleaved the BUDGET CORE (the conservation ledger P1, the
//! debt cap P2 — every schedule, no time), Z12 proved the refill
//! and enforce totality (every hostile state, no schedule), and
//! the COMPOSITION — conservation + window ownership + credit
//! mass + debt pairing + cap ⇒ the delivered-bytes bound — lived
//! in prose (ecn.rs's invariant chain, PERFORMANCE.md's budget
//! law). This rung turns the composition itself into solver
//! verdicts, the Z17 shape one tier up: not a new law, the WHOLE
//! law.
//!
//! THE SHAPE, four tiers, every boundary stated:
//!
//! * **THE PER-WINDOW LEMMAS (Tier 0)** — the arithmetic walls
//!   the composition rides. The debt pairing (the call-site law's
//!   arithmetic half, the KERNEL's own debt_pay bytes: a call
//!   never forgives more than it deducts) is kani-decidable and
//!   rides this tier. The credit mass identity (one refill window
//!   credits at most its rate-times-elapsed product plus the
//!   fraction it carried: `whole × NS + new_frac <= product +
//!   healthy`) is RETIRED FROM KANI BY CENSUS — three shapes
//!   measured (the raw product form, the u64 identity form, the
//!   u128-widened identity form, each with the kernel's own
//!   split-multiply mirrored for the solver's common-subexpression
//!   economics), every one grinding past the sandbox's ceilings at
//!   36k-40k variables — the same circuit class the Z12 census
//!   named (the division-inversion and multiply-monotonicity
//!   families) and retired with. The mass identity rides the
//!   SAMPLED tier instead (the property lane's 4096 shrinkable
//!   cases per run plus the boundary vectors — the exact carrier
//!   the retired forward-clock refill fidelity precedent set), and
//!   the kani tier below states it as its DOMAIN wherever the
//!   composition needs it: a stated bridge the sampler carries,
//!   never a silent assumption. The reopen lever, named: a solver
//!   generation that common-subexpresses the split-multiply against
//!   the division's own product, or a domain-sliced decomposition
//!   (the lo-only and hi-carrying rate halves) that fits the
//!   ceiling — the same door the forward-clock fidelity's header
//!   holds.
//! * **THE INTERLEAVED ACCOUNT (Tier A)** — five new proof-side
//!   shadows on the SAME World the Z17 theorems drive (the world
//!   clock, the window chain, the credit mass, the debt ledger,
//!   the forgiveness pairing — interleave_model.rs's PE laws),
//!   and the single-step preservation theorems: EVERY segment of
//!   the five verbs preserves the account from EVERY account
//!   state, so by the Z17 induction every interleaving of every
//!   length preserves it. The account's honest residues are
//!   NAMED, never assumed away: the stale-fraction carry (one
//!   byte per credited window — math.rs's own documented sub-byte
//!   window, priced by the conservative mass law) and the
//!   split-forgive over-approximation (the pairing a single
//!   segment cannot see, priced by the unpaired shadow — the
//!   kernel's own program order pins it at zero, Tier 0).
//! * **THE COMPOSITION LEMMAS (Tier C)** — pure arithmetic over
//!   banded shadows: P1 + P2 + the account (conservative or
//!   tight) + the genesis contracts (the apply path's stock ≤
//!   burst, debt ≤ cap) ⇒ the delivered bound, in exact integer
//!   form (u128, no division):
//!
//!     (spent + marked) × NS_PER_SEC
//!       ≤ burst × NS_PER_SEC + rate × owned_ns
//!         + (windows + unpaired + 65,536) × NS_PER_SEC
//!
//!   — the conservative row, every interleaved schedule (the
//!   window chain PE2 carries owned_ns ≤ the stamp chain, and the
//!   stamp chain lives inside the clock band PE1: owned ≤ t −
//!   pool_stamp0, the addition-only half the kani tier proves;
//!   the final rate-multiplication's monotonicity — rate × owned
//!   ≤ rate × dt for every nonnegative rate — is the sampled
//!   tier's micro-law, the multiply-monotonicity circuit class
//!   the Z12 census retired with, the comparator-lemma door
//!   stated) — and, under the kernel's own program-order
//!   discipline (Tier 0: unpaired = 0) with the fresh-read bank
//!   (the identity-carried mass: windows-carry = 0), the TIGHT
//!   row the docs carry: burst + rate × dt + 64 KiB + the genesis
//!   fraction's healthy remainder (sub-byte, ZERO at the apply
//!   path's zero-bucket genesis).
//! * **THE CAPSTONE DRIVER (Tier D) — RETIRED BY CENSUS**, the
//!   record honest: the assembled per-packet driver was built and
//!   measured (three shapes, 77k variables at the worst), and no
//!   shape fit the estate ceiling — the file's Tier D section
//!   holds the record and the reopen lever. The capstone's content
//!   lives composed: every schedule by the Tier A induction, the
//!   debt pair's program order by Tier 0, the assembly by Tier C,
//!   and the driver's own fresh-read bank plus the mass identity
//!   by the SAMPLED tier's driver family (the property lane's
//!   random packet sequences, the forward-clock fidelity
//!   precedent's own carrier).
//!
//! THE FIDELITY CHAIN, stated (the Z17 boundary discipline): the
//! consume and debt-pair machines are pinned to the kernel bytes
//! for all inputs by the standing kani fidelity lemmas; the
//! refill driver's forward-clock half rides the sampled tier's
//! 4096-case equivalence (the kani forward-clock lemma stands
//! retired by census — two full division circuits, the record the
//! research doc carries); the debt pair here runs the KERNEL
//! BYTES directly. A theorem this file verifies is a theorem over
//! the model the fidelity chain pins to the bytes — the same
//! chain every Z17 theorem rides, never a restatement.
//!
//! THE CALIBRATION (the ledger's own law): the negative controls
//! — the window chain inverted, the mass law inverted, the
//! pairing inverted, the composed bound with a residue dropped —
//! are run-by-run instruments, refuted on the calibration run
//! and recorded in verifier-engine-ledger.json; the committed
//! tree carries only the green theorem harnesses.

use crate::ecn_core::ECN_DEBT_CAP;
use crate::interleave_model::{Target, World};
use crate::interleave_segments::{
    belt_stamp_gated_seg, belt_stamp_quiet_seg, belt_zero_seg, consume_seg, debt_charge_seg,
    debt_pay_forgive_seg, debt_pay_tokens_seg, draw_leaf_credit_seg, draw_pool_take_seg,
    draw_rollback_seg, draw_stamp_seg, init_seg, mutate_seg, refill_cap_clamp, refill_credit,
    refill_frac_write, refill_seed_clamp, refill_window_take, run_refill_direct,
};
use crate::kani_interleave::{SYSTEM_MAX_RATE, any_policy, any_world};
use crate::math_core::{Bucket, MAX_ENFORCABLE_BURST, NS_PER_SEC, tokens_read};

/// The genesis contracts the composition's Tier C states (the
/// apply path's own reachable class, the Z12 domain precedent):
/// the budget's opening stock never exceeds one burst (the seed
/// clamp's ceiling — a freshly attached bucket starts at most
/// full), and the debt word never opens above its cap (the charge
/// guard's own ceiling; the apply path writes zero).
/// The driver tier's own pre-state constructor: the engine-
/// relevant words symbolic (the pool bucket, the debt word, the
/// ledger and account shadows), the plumbing the driver never
/// touches carried at its coherent trivial values (a live born
/// leaf at zero, no generations, no sock row) — the driver's
/// induction quantifies over the words its own program order can
/// reach, never the full World's thirty free symbols (the census
/// economics: the full-world driver shape ground past the
/// ceiling at 77k variables).
fn any_engine_state() -> World {
    let tokens: u64 = kani::any();
    let last: u64 = kani::any();
    let frac: u64 = kani::any();
    let debt: u64 = kani::any();
    let pool0: u128 = kani::any();
    let entered: u128 = kani::any();
    let spent: u128 = kani::any();
    let paid: u128 = kani::any();
    let burned: u128 = kani::any();
    let t: u64 = kani::any();
    let stamp0: u64 = kani::any();
    let frac0: u64 = kani::any();
    let owned: u128 = kani::any();
    let products: u128 = kani::any();
    let windows: u128 = kani::any();
    let marked: u128 = kani::any();
    let forgiven: u128 = kani::any();
    kani::assume(entered < (1u128 << 90));
    kani::assume(spent < (1u128 << 90));
    kani::assume(paid < (1u128 << 90));
    kani::assume(burned < (1u128 << 90));
    kani::assume(owned < (1u128 << 90));
    kani::assume(products < (1u128 << 90));
    kani::assume(windows < (1u128 << 90));
    kani::assume(marked < (1u128 << 90));
    kani::assume(forgiven < (1u128 << 90));
    let mut w = World {
        pool: Bucket {
            tokens,
            last_refill_ns: last,
            frac_rem: frac,
        },
        leaf: Bucket {
            tokens: 0,
            last_refill_ns: 0,
            frac_rem: 0,
        },
        debt: Bucket {
            tokens: debt,
            last_refill_ns: 0,
            frac_rem: 0,
        },
        sock_rate: 0,
        sock_gen: 0,
        g_live: 0,
        born: true,
        dead: 0,
        live: 0,
        stamp0: 0,
        frac0: 0,
        debt0: debt,
        pool0,
        leaf0: 0,
        entered,
        burned,
        spent,
        paid,
        inflight: 0,
        t,
        pool_stamp0: stamp0,
        pool_frac0: frac0,
        owned_ns: owned,
        products,
        windows,
        marked,
        forgiven,
        unpaired: 0,
    };
    // The P-state's own coherence: the conservation ledger over
    // the words the driver reaches (the leaf and the draw lanes
    // ride their zero genesis, the stock terms the equation
    // carries assumed exact).
    let stock = u128::from(w.pool.tokens);
    let total = stock
        .checked_add(w.spent)
        .and_then(|v| v.checked_add(w.paid))
        .and_then(|v| v.checked_add(w.burned));
    kani::assume(total == Some(w.pool0 + w.entered));
    w
}

fn genesis_contracts(w: &World, burst: u64) -> bool {
    w.pool0 + w.leaf0 <= u128::from(burst) && w.debt0 <= ECN_DEBT_CAP
}

// ── Tier 0: the per-window lemmas ───────────────────────────────────

/// THE DEBT PAIRING LEMMA (the call-site law's arithmetic half,
/// the kernel's own debt_pay bytes): for EVERY stock and debt
/// word, one debt_pay call never forgives more debt than the
/// tokens it deducts — the deduction and the forgiveness are one
/// call's own program order, so the retired marked bytes are
/// always covered by real budget. The tight tier's `forgiven <=
/// paid` is this lemma summed over calls; the split tier's
/// unpaired residue is its over-approximation, priced and named.
#[kani::proof]
fn debt_pay_never_forgives_more_than_it_pays_for_all_inputs() {
    let stock: u64 = kani::any();
    let debt0: u64 = kani::any();
    let mut k_tokens = stock;
    let mut k_debt = debt0;
    let k_ptr_t = &mut k_tokens as *mut u64;
    let k_ptr_d = &mut k_debt as *mut u64;
    // SAFETY: the harness's own live, 8-aligned u64 locals — the
    // same shape the standing debt fidelity lemma rides.
    unsafe { crate::ecn_core::debt_pay(k_ptr_t, k_ptr_d) };
    let paid = stock - k_tokens;
    let forgiven = debt0 - k_debt;
    assert!(paid >= forgiven, "a debt_pay forgave more than it deducted");
    // The words only ever move down: no mint on either side.
    assert!(k_tokens <= stock, "debt_pay minted tokens");
    assert!(k_debt <= debt0, "debt_pay minted debt");
}

// ── Tier A: the interleaved account's preservation ─────────────────

/// The conservative account's shared pre-state: an arbitrary
/// hostile world (the Z17 band) with the account's induction
/// hypothesis stated over it — never hidden inside a constructor.
fn any_account_world() -> World {
    let mut w = any_world();
    // The full invariant the induction carries: the Z17 laws
    // (P1-P8, the conservation and taint floor the segments' own
    // arithmetic rides — the consume's taint split subtracts only
    // under P3) plus the engine order (the aggregate bound's
    /// structural half).
    kani::assume(w.laws_ok());
    kani::assume(w.engine_order_ok());
    w
}

/// THE REFILL FAMILY's preservation: for EVERY account state and
/// every refill segment (the seed clamp, the window-ownership
/// CAS, the credit, the cap clamp, the fraction write), the
/// account holds. The window segment rides the ktime premise
/// (`now >= t`, the clock's own promise — the premise that kills
/// the absurd-excursion heal from every account state: the stamp
/// never runs ahead of the clock, so a stamp a second past `now`
/// is unreachable, and the heal's backward move is a dead branch
/// the solver itself proves dead). The credit segment rides TWO
/// stated domains, both the Z17 pairing precedent (program
/// order, stated, never hidden): the elapsed a credit prices is
/// a window the stamp chain already claimed, and the credit's own
/// bytes satisfy the mass identity (the sampled tier's carried
/// bridge — the census retired the kani shape, the property
/// lane's 4096 cases and the boundary vectors hold it).
#[kani::proof]
fn every_refill_segment_preserves_the_engine_order_for_all_states() {
    let pol = any_policy();
    let mut w = any_account_world();
    let seeded_obs: u64 = kani::any();
    let last_obs: u64 = kani::any();
    let now: u64 = kani::any();
    let elapsed: u64 = kani::any();
    let frac_obs: u64 = kani::any();
    let over_obs: u64 = kani::any();
    // The ktime premise: the clock is monotone.
    kani::assume(now >= w.t);
    // The credit's window pairing, stated (program order: the
    // elapsed a credit prices is a window the stamp chain
    // already claimed into the account's owned column).
    kani::assume(
        w.owned_ns + u128::from(elapsed)
            <= u128::from(w.pool.last_refill_ns.saturating_sub(w.pool_stamp0)),
    );
    // The fraction write's program-order domain (the kernel writes
    // exactly the cap branch's 0 or the credit's new fraction).
    let frac_v: u64 = kani::any();
    kani::assume(frac_v == 0 || frac_v < NS_PER_SEC);
    // The mass law's own preservation rides the sampled tier —
    // the census record prices the kani wall (this file's header):
    // the bridge's division-inversion class ground past every
    // ceiling in every measured shape. This harness carries the
    // ORDER laws (clock, window, debt, forgive — addition-only)
    // through the segment's own bytes; the property tier's
    // engine family asserts the FULL account (order + mass) after
    // every micro-step of the same schedules.
    let seg: u8 = kani::any();
    match seg % 5 {
        0 => {
            refill_seed_clamp(&mut w, pol.burst_bytes, seeded_obs);
        }
        1 => {
            let _ = refill_window_take(&mut w, now, last_obs);
        }
        2 => {
            let _ = refill_credit(&mut w, &pol, elapsed, frac_obs);
        }
        3 => {
            refill_cap_clamp(&mut w, pol.burst_bytes, over_obs);
        }
        _ => {
            refill_frac_write(&mut w, frac_v);
        }
    }
    assert!(
        w.engine_order_ok(),
        "a refill segment broke the engine order"
    );
}

/// THE VERDICT FAMILY's preservation: for EVERY account state and
/// every verdict-path segment (the consume, the debt charge, the
/// pay's token deduction, the pay's forgiveness), the account
/// holds. The charge books its bytes into the marked column only
/// on the CAS that landed them; the forgiveness books its bytes
/// into the forgiven column and its armed pay into the unpaired
/// residue — the split tier's named over-approximation of the
/// pairing Tier 0 pins at the kernel's own program order.
#[kani::proof]
fn every_verdict_segment_preserves_the_engine_order_for_all_states() {
    let pol = any_policy();
    let mut w = any_account_world();
    let target = match kani::any() {
        false => Target::Pool,
        true => Target::Leaf,
    };
    let want: u32 = kani::any();
    let pkt_len: u32 = kani::any();
    let observed_obs: u64 = kani::any();
    let outstanding_obs: u64 = kani::any();
    let available_obs: u64 = kani::any();
    let pay: u64 = kani::any();
    let fresh_obs: u64 = kani::any();
    let seg: u8 = kani::any();
    match seg % 4 {
        0 => {
            let _ = consume_seg(&mut w, target, want, observed_obs);
        }
        1 => {
            let _ = debt_charge_seg(&mut w, pkt_len, observed_obs);
        }
        2 => {
            let _ = debt_pay_tokens_seg(&mut w, target, outstanding_obs, available_obs);
        }
        _ => {
            debt_pay_forgive_seg(&mut w, pay, fresh_obs);
        }
    }
    assert!(
        w.engine_order_ok(),
        "a verdict segment broke the engine order"
    );
}

/// THE PLUMBING FAMILY's preservation: for EVERY account state
/// and every plumbing segment (the draw's stamp lock, pool take,
/// leaf credit, rollback; the belt's zeroing and both stamp
/// forms; the generation mutation; the NOEXIST init), the
/// account holds — the plumbing never touches the pool's stamp
/// chain, the credit mass, or the debt ledger, and the clock only
/// moves forward. The induction's completeness demands every
/// segment carry the account, not only the ones that move it.
#[kani::proof]
fn every_plumbing_segment_preserves_the_engine_order_for_all_states() {
    let pol = any_policy();
    let mut w = any_account_world();
    let quantum: u64 = kani::any();
    let learned: u16 = kani::any();
    let allowance: u64 = kani::any();
    let room: u64 = kani::any();
    let observed_obs: u64 = kani::any();
    let stamp_obs: u64 = kani::any();
    let now: u64 = kani::any();
    let epoch_start: u64 = kani::any();
    let d: u64 = kani::any();
    let gen_obs: u64 = kani::any();
    let stale_obs: u64 = kani::any();
    let zeroed: bool = kani::any();
    let bump: u64 = kani::any();
    kani::assume(now >= w.t);
    kani::assume(w.inflight >= u128::from(d));
    kani::assume(w.leaf.tokens <= u64::MAX - d);
    kani::assume(gen_obs <= w.g_live);
    // The mutation's representability domain (the Z17 harness's
    // own: the bump is forward-only u32 and the live generation
    // keeps headroom for it).
    kani::assume(bump >= 1 && bump <= u32::MAX as u64);
    kani::assume(w.g_live <= u32::MAX as u64 - bump);
    let seg: u8 = kani::any();
    match seg % 8 {
        0 => {
            let _ = draw_stamp_seg(&mut w, now, stamp_obs);
        }
        1 => {
            let _ = draw_pool_take_seg(&mut w, quantum, learned, allowance, room, observed_obs);
        }
        2 => {
            draw_leaf_credit_seg(&mut w, d);
        }
        3 => {
            draw_rollback_seg(&mut w, now, epoch_start);
        }
        4 => {
            let _ = belt_zero_seg(&mut w, stale_obs);
        }
        5 => {
            belt_stamp_gated_seg(&mut w, gen_obs, zeroed);
        }
        6 => {
            belt_stamp_quiet_seg(&mut w, gen_obs, zeroed);
        }
        _ => {
            let init: bool = kani::any();
            if init {
                init_seg(&mut w);
            } else {
                mutate_seg(&mut w, bump);
            }
        }
    }
    assert!(
        w.engine_order_ok(),
        "a plumbing segment broke the engine order"
    );
}

// ── Tier C: the composition lemmas (pure arithmetic) ─────────────────

// ── Tier C — the composition lemmas live in kani_compose.rs (the
// Z24 sibling-split precedent: the 600-line cap's pure move, one
// family, two files, one ledger — the engine gate counts both).
// ── Tier D: the capstone driver — RETIRED BY CENSUS ─────────────────
//
// The assembled per-packet driver (the verdict path's own program
// order: the refill's direct driver, the fresh-read consume, the
// ECN lane's kernel-order debt pair) was built and measured in
// three shapes — the full-world pre-state (77k variables,
// undecided past every local ceiling), the minimal engine-state
// (still undecided past 280 seconds, nine SAT checks deep) — the
// same class the Z12 census named and retired with: the assembled
// pipeline carries the division circuit beside the debt pair and
// the world bookkeeping, and no measured shape fit the estate
// ceiling ("every kani shape decides in seconds on the 2-CPU
// sandbox").
//
// THE CAPSTONE'S CONTENT LIVES, COMPOSED, in the tiers above:
// every SCHEDULE of the segments is carried by the Tier A
// induction (a violation is a first order-law-failing segment —
// the Z17 induction shape, machine-checked per segment for every
// state); the debt pair's program order is Tier 0 (the kernel
// bytes, all inputs); the arithmetic assembly is Tier C (the
// three conservative lemmas plus the tight composition). The
// driver's OWN unique content — the fresh-read bank and the mass
// identity inside one assembled packet — rides the SAMPLED tier's
// driver family (the property lane's random packet sequences
// assert the FULL account, mass and bank included, 4096 shrinkable
// cases per run), the same carrier the retired forward-clock
// refill fidelity precedent set. The reopen lever, named: a
// solver generation that common-subexpresses the assembled
// pipeline, or the per-packet lemma decomposition the next census
// finds — the same door every retired shape holds.
