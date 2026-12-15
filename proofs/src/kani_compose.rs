// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-frontier-Z25 (D25) — the engine theorem's Tier C: the
//! composition lemmas, the aggregate bound's own arithmetic (the
//! Z12-decomposed linear form over minimal banded shadow sets —
//! the monolithic eleven-variable shapes ground past the ceilings,
//! the census record in kani_engine.rs's header). Sibling file of
//! kani_engine.rs (the 600-line cap's pure move, one family, two
//! files, one ledger — the engine gate counts both).

use crate::ecn_core::ECN_DEBT_CAP;
use crate::kani_interleave::any_world;
use crate::math_core::NS_PER_SEC;

/// THE CONSERVATIVE BOUND, composed in the Z12 lemma-decomposed
/// form (the monolithic eleven-variable shape ground past the
/// sandbox ceiling — the census record prices it; three linear
/// lemmas of seven or fewer free shadows each decide in its
/// place, and the assembly is pure substitution):
///
///   spent + marked
///     <= burst + (products / NS) + windows + unpaired + 65,536
///
/// The products quotient is pinned by its DEFINING property (the
/// Z24 multiply-and-compare discipline: q x NS <= products, never
/// a division circuit), and the byte-form mass premise (the
/// credited bytes never exceed the quotient plus the carry
/// residues) is the sampled tier's carried law — the census
/// record prices the kani wall.
///
/// LEMMA ONE — the debt column: for EVERY banded state, the
/// exact debt ledger (PE4), the forgiveness pairing (PE5), and
/// the cap contract give the marked bytes their ceiling.
#[kani::proof]
fn the_debt_column_never_exceeds_its_paid_and_capped_form_for_all_states() {
    let marked: u128 = kani::any();
    let debt: u128 = kani::any();
    let forgiven: u128 = kani::any();
    let paid: u128 = kani::any();
    let unpaired: u128 = kani::any();
    let cap = u128::from(ECN_DEBT_CAP);
    kani::assume(marked < (1u128 << 90));
    kani::assume(forgiven < (1u128 << 90));
    kani::assume(paid < (1u128 << 90));
    kani::assume(unpaired < (1u128 << 90));
    kani::assume(debt <= cap);
    kani::assume(marked == debt + forgiven);
    kani::assume(forgiven <= paid + unpaired);
    assert!(
        marked <= cap + paid + unpaired,
        "the debt column exceeded its paid and capped form"
    );
}

/// LEMMA TWO — the stock column: for EVERY banded state, the
/// conservation ledger's spent-and-paid half (P1's inequality
/// side — the stock terms the equation also carries are
/// nonnegative), the genesis stock contract, and the byte-form
/// mass premise give the spends-and-pays their ceiling.
#[kani::proof]
fn the_stock_column_never_exceeds_its_mass_and_burst_form_for_all_states() {
    let stock0: u128 = kani::any();
    let burst: u128 = kani::any();
    let entered: u128 = kani::any();
    let spent: u128 = kani::any();
    let paid: u128 = kani::any();
    let windows: u128 = kani::any();
    let q: u128 = kani::any();
    kani::assume(stock0 < (1u128 << 90));
    kani::assume(burst < (1u128 << 90));
    kani::assume(entered < (1u128 << 90));
    kani::assume(spent < (1u128 << 90));
    kani::assume(paid < (1u128 << 90));
    kani::assume(windows < (1u128 << 90));
    kani::assume(q < (1u128 << 90));
    kani::assume(stock0 <= burst);
    kani::assume(entered <= q + windows);
    kani::assume(spent + paid <= stock0 + entered);
    assert!(
        spent + paid <= burst + q + windows,
        "the stock column exceeded its mass and burst form"
    );
}

/// LEMMA THREE — the assembly: for EVERY banded state, the debt
/// column's ceiling (lemma one) and the stock column's ceiling
/// (lemma two) compose into the CONSERVATIVE BOUND — the paid
/// term cancels, and the delivered volume (the spends plus the
/// marked bytes) never exceeds one burst of stock, the credited
/// mass's quotient, and the named residues: the interleaved
/// tier's own bound, assembled.
#[kani::proof]
fn the_conservative_columns_compose_the_engine_bound_for_all_states() {
    let spent: u128 = kani::any();
    let marked: u128 = kani::any();
    let paid: u128 = kani::any();
    let burst: u128 = kani::any();
    let q: u128 = kani::any();
    let windows: u128 = kani::any();
    let unpaired: u128 = kani::any();
    let cap = u128::from(ECN_DEBT_CAP);
    kani::assume(spent < (1u128 << 90));
    kani::assume(marked < (1u128 << 90));
    kani::assume(paid < (1u128 << 90));
    kani::assume(burst < (1u128 << 90));
    kani::assume(q < (1u128 << 90));
    kani::assume(windows < (1u128 << 90));
    kani::assume(unpaired < (1u128 << 90));
    // Lemma one's conclusion, stated (the debt column's ceiling).
    kani::assume(marked <= cap + paid + unpaired);
    // Lemma two's conclusion, stated (the stock column's ceiling).
    kani::assume(spent + paid <= burst + q + windows);
    let delivered = spent + marked;
    assert!(
        delivered <= burst + q + windows + unpaired + cap,
        "the conservative account does not compose the engine bound"
    );
}

/// THE TIGHT BOUND, composed: for EVERY banded account state
/// where the same structural laws hold with the TIGHT mass
/// premise (the fresh-read bank's byte form: the credited bytes
/// never exceed the quotient plus ONE — the genesis fraction's
/// sub-byte remainder, zero at the apply path's zero-bucket
/// genesis) and the call-site pairing (Tier 0's own lemma, summed
/// over the kernel's program order), the delivered volume
/// satisfies the DOCUMENTED bound's byte form:
///
///   spent + marked
///     <= burst + (products / NS) + 65,536 + 1
///
/// — the +1 is the genesis remainder's byte ceiling (the ns-form
/// carries it exactly as `healthy(pool_frac0) < NS`; the apply
/// path writes a zero bucket, and there the bound is the headline
/// byte-for-byte: burst + rate x dt + 64 KiB).
#[kani::proof]
fn the_tight_account_composes_the_engine_bound_for_all_states() {
    let stock0: u128 = kani::any();
    let burst: u128 = kani::any();
    let entered: u128 = kani::any();
    let spent: u128 = kani::any();
    let paid: u128 = kani::any();
    let marked: u128 = kani::any();
    let debt: u128 = kani::any();
    let forgiven: u128 = kani::any();
    let products: u128 = kani::any();
    let cap = u128::from(ECN_DEBT_CAP);
    let ns = u128::from(NS_PER_SEC);
    kani::assume(stock0 < (1u128 << 90));
    kani::assume(burst < (1u128 << 90));
    kani::assume(entered < (1u128 << 90));
    kani::assume(spent < (1u128 << 90));
    kani::assume(paid < (1u128 << 90));
    kani::assume(marked < (1u128 << 90));
    kani::assume(forgiven < (1u128 << 90));
    kani::assume(products < (1u128 << 90));
    // The genesis contracts: one burst of stock, the debt inside
    // its cap.
    kani::assume(stock0 <= burst);
    kani::assume(debt <= cap);
    // The mass quotient, pinned by its defining property (the
    // same band, the same defining-property discipline).
    let q: u128 = kani::any();
    kani::assume(q < (1u128 << 90));
    kani::assume(q * ns <= products);
    // The TIGHT mass premise, byte form (the sampled tier's
    // carried bank law): the credited bytes never exceed the
    // quotient plus the genesis remainder's single byte.
    kani::assume(entered <= q + 1);
    // P1's spent-plus-paid half.
    kani::assume(spent + paid <= stock0 + entered);
    // PE4, the exact debt ledger.
    kani::assume(marked == debt + forgiven);
    // The call-site pairing (Tier 0's lemma, summed over calls).
    kani::assume(forgiven <= paid);
    // THE TIGHT BOUND — the documented headline, machine-checked
    // in its byte form (the +1 the genesis remainder's ceiling,
    // zero at the apply path's zero bucket).
    let delivered = spent + marked;
    assert!(
        delivered <= burst + q + cap + 1,
        "the tight account does not compose the engine bound"
    );
}
