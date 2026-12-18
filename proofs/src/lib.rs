// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-frontier-Z6 (D1, the proven datapath): the proof-harness
//! package's root. The pure cores compile here from their own files
//! (#[path] wirings — the fuzz harnesses' include law), and the two
//! instruments attach as cfg-gated modules:
//!
//!  * `property_tests` — #[cfg(test)]: proptest exhaustion of the
//!    cores' laws on stable (the standing lane: `cargo test`).
//!  * `kani_cores` — #[cfg(kani)]: the totality theorems, for all
//!    inputs within each harness's domain (`cargo kani --lib`).
//!
//! The loom instrument was examined and returned a signed census NO
//! (no location-backed atomics — the manifest comment carries the
//! record); the manifest and the Z6 audit hold the verdict.
//!
//! The cores are law libraries: each instrument uses the slice of
//! each core its theorem names, so dead-code silence is the honest
//! crate posture here (every unused fn is pinned by another tree).
#![allow(dead_code)]

// ── The included law files (the SAME bytes the kernel object
// builds — ebpf/src's core-only discipline, wired the fuzz-harness
// way). One inclusion per file per binary; the harness modules
// consume these, never their own copies.

#[path = "../../ebpf/src/math.rs"]
mod math_core;

#[path = "../../ebpf/src/drr.rs"]
mod drr_core;

#[path = "../../ebpf/src/mmspa.rs"]
mod mmspa_core;

#[path = "../../ebpf/src/rate_ring.rs"]
mod rate_ring_core;

#[path = "../../ebpf/src/during.rs"]
mod during_core;

#[path = "../../ebpf/src/hist.rs"]
mod hist_core;

#[path = "../../ebpf/src/quic.rs"]
mod quic_core;

// night-frontier-Z17 (the interleaving theorem): the ECN debt core
// joins the included law files — the debt pair is one of the five
// interleaving verbs the two-CPU segment model drives, and the same
// #[path] include law holds (the bytes the kernel object builds).
#[path = "../../ebpf/src/ecn.rs"]
mod ecn_core;

// night-frontier-Z26 (the clamp conservation theorem): the
// receive-window law joins the included law files the same way
// (pure core, zero aya — the discipline recwn.rs's own header
// carries; the bytes the kernel object builds, the same bytes
// recwn_flow.rs derives the advertised window from).
#[path = "../../ebpf/src/recwn.rs"]
mod recwn_core;

// The two-CPU segment model over the dual-compiled primitives —
// three files, one implementation, both instruments below it (the
// vt_model precedent: the model is a law library, pinned by
// conformance). The state layer (the World, the invariant laws,
// the access twins), the segment layer (the five verbs' atomicity
// units), and the actor layer (the micro-step coroutine
// controllers — the honest scheduler's execution shape). The kani
// tier proves the single-step preservation theorems (the induction
// that carries every schedule length) plus the fidelity pins; the
// property tier hammers the same fidelity per-push and samples
// full coroutine-shaped schedules against the invariant.
#[path = "interleave_actors.rs"]
mod interleave_actors;
mod interleave_debt_actors;
#[path = "interleave_model.rs"]
mod interleave_model;
#[path = "interleave_segments.rs"]
mod interleave_segments;
mod interleave_sock;

#[cfg(kani)]
#[path = "kani_interleave.rs"]
mod kani_interleave;
#[cfg(kani)]
mod kani_sock;

// night-frontier-Z24 (the mirror's mirror): the correction laws'
// family — the sampler theorem's SIBLING file (the 600-line law's
// pure move; one family, two files, one ledger — the sampler gate
// counts both).
#[cfg(kani)]
#[path = "kani_selfweight.rs"]
mod kani_selfweight;

// night-frontier-Z25 (the engine theorem, D25): the aggregate
// bound's own tier — the per-window lemmas (the kernel bytes'
// credit mass and debt pairing), the interleaved engine account's
// single-step preservation (the time tier over the SAME World the
// Z17 theorems drive), the composition lemmas (conservation +
// account + genesis contracts => the delivered bound, conservative
// and tight), and the capstone verdict-path driver. The ledger
// gate (verifier-engine-gate.py) holds the family's rows against
// the proofs workflow.
#[cfg(kani)]
#[path = "kani_engine.rs"]
mod kani_engine;

// night-frontier-Z25's Tier C sibling (the 600-line cap's pure
// move): the composition lemmas — kani_engine.rs's header carries
// the family's record; one family, two files, one ledger.
#[cfg(kani)]
#[path = "kani_compose.rs"]
mod kani_compose;

// night-frontier-Z26 (the clamp conservation theorem, D26): the
// cooperative sender's wire-volume bound — the clamp's own
// arithmetic over the kernel bytes (Tier 0: totality and band,
// the BDP ceiling in product form, the retune's extend-never-
// shrink law, the sub-floor byte-exactness contract, the srtt
// monotonicity), the conservation account's single-step
// preservation over the model's three segment families (Tier
// A: P1 the byte-conservation ledger, P2 the in-flight bound —
// by the Z17 induction every cooperative schedule of every
// length preserves them), and the window-integral composition
// (the Tier C sibling file: the one-round recurrence, the
// three-round chained witness, and the in-band quota
// conversion — the ingress twin of D25's aggregate bound). The
// ledger gate (verifier-clamp-gate.py) holds the family's rows
// against the proofs workflow.
#[cfg(kani)]
#[path = "kani_clamp.rs"]
mod kani_clamp;

// night-frontier-Z26's Tier C sibling (the 600-line cap's pure
// move, the Z24/Z25 precedent): the window-integral composition
// lemmas — kani_clamp.rs's header carries the family's record;
// one family, two files, one ledger (the clamp gate counts
// both).
#[cfg(kani)]
#[path = "kani_clamp_compose.rs"]
mod kani_clamp_compose;

// The cooperative-sender conservation account (the clamp
// theorem's model tier, the Z17 shape): the World-equivalent
// segment model both Z26 instruments drive — the kani tier
// proves the single-step preservation, the property tier
// drives long random schedules with the lag discipline
// enforced by construction. A law library in the vt_model
// precedent's sense: one implementation, both instruments
// below it, pinned by conformance.
#[path = "clamp_model.rs"]
mod clamp_model;

// night-frontier-Z20 (the tightness theorem): the adversary/
// lower-bound family — the belt's one-word lower bound (three
// exhibits plus the two-word control) and the six-layer necessity
// census, over the same segment machines the Z17 theorems ride.
#[cfg(kani)]
#[path = "kani_tightness.rs"]
mod kani_tightness;

// night-frontier-Z23 (the sampler soundness theorem): the
// arithmetic-law tier for the two production samplers the
// datapath ships — the histogram's (hist.rs) and the mirror's
// (selfcost.rs) — over the same #[path]-included law files the
// kernel objects build. The gate/tail equivalence (the sampled
// set the publication folds IS the set the gate sampled), the
// family's one-cadence law, the exact admission period, and the
// count law's write half (one record: exactly one sample, the
// delta's full mass) — for all ticks, all rows, all deltas.
#[cfg(kani)]
mod kani_sampler;

// The mirror's kernel half, the sampler family's second member:
// selfcost.rs is #[path]-wired the hist.rs way (the same bytes
// the kernel object builds; cost_bucket/cost_record/the constants
// are core-only, no aya — the no_std discipline the file's own
// header pins).
#[path = "../../ebpf/src/selfcost.rs"]
mod selfcost_core;

#[cfg(test)]
#[path = "interleave_laws.rs"]
mod interleave_laws;

#[cfg(test)]
#[path = "interleave_sampler.rs"]
mod interleave_sampler;

// night-frontier-Z25 (the engine theorem's sampled tier): the
// carried laws the kani census retired — the mass identity (the
// per-window credit's exact bound against the true product), the
// split-product equality (the account anchor's exactness), the
// monotonicity micro-law (the dt conversion's own arithmetic),
// and the driver family (random packet sequences through the
// verdict path's own program order, the FULL account — order,
// mass, and bank — asserted after every packet, the composed
// bounds at the end).
#[cfg(test)]
#[path = "engine_laws.rs"]
mod engine_laws;

// night-frontier-Z26 (the clamp theorem's sampled tier): the
// reference equality (the kernel's law bytes against an
// independent widened twin), the band boundary vectors (the
// law's own edges at exact values), and the cooperative driver
// (random sender schedules through the model's own segments,
// the round-trip lag discipline enforced by construction, the
// FULL account after every event, the composed window-integral
// bounds at the end).
#[cfg(test)]
#[path = "clamp_laws.rs"]
mod clamp_laws;

// night-frontier-Z30 (D30, the fail-open observability-independence
// theorem): the verdict path's independence from its own bookkeeping,
// machine-checked for all inputs — the stats-blind enforce (the
// verdict and the bucket identical whether the stats row is
// bookable or absent, the row moving exactly its class's columns),
// the debt lane's cap-refusal (a charge lands only inside the
// 64 KiB cap and a refusal leaves the word bit-identical — the
// rescue lane's fail-open), and the rescue booking's exact seven-
// column law over hostile pre-states. The tiered family's other
// halves: the rootless fault battery (test/ebpf/limiter/
// failopen_tests.rs) drives the composed path with the lanes at
// their failure postures, and the supermassive leg
// (scripts/supermassive/verifier-failopen-test.py) runs the law on
// a real kernel with the pinned maps at capacity.
#[cfg(kani)]
#[path = "kani_failopen.rs"]
mod kani_failopen;

// night-frontier-Z30 (D30, the fail-open theorem's sampled tier —
// the 600-line LOC law's pure move, the kani_selfweight sibling
// shape): the full stats-blind equivalence law's own file, the
// for-all tier's censused sibling (the doubled enforce circuit
// measured past the one-harness fifteen-minute ceiling; the record
// and its reopen levers ride kani_failopen.rs's header). One
// family, two files, one ledger.
#[cfg(test)]
#[path = "failopen_laws.rs"]
mod failopen_laws;

// ── The instruments (each cfg-gated; see the module docs).

#[cfg(test)]
#[path = "property_tests.rs"]
mod property_tests;

#[cfg(kani)]
#[path = "kani_cores.rs"]
mod kani_cores;

// ── night-frontier-Z10 rung 2 (D8, the no-corruption theorem): the
// emission law files ─────────────────────────────────────────────────
//
// PHILOSOPHY.md names terminal corruption the one bug class a
// monitoring tool cannot apologize its way out of. Z10's rung 2
// turns that fear's standing countermeasures (the layered reset
// contract, the byte-identical raw-frame capture) into a for-all
// law: for EVERY frame pair in the theorem's domain, applying the
// engine's emitted diff to the previous screen yields exactly the
// new frame.

// The probe seam the included engine's `use super::raw` resolves
// against — the piped-sink environment, byte-for-byte raw.rs's
// behavior on every piped run. The theorem harnesses drive the
// size-injectable cores directly and never touch either stub (the
// restatement rule the Z6 audit set, beside its SYSTEM_MAX_RATE
// precedent).
#[path = "raw_stub.rs"]
mod raw;

// The diff engine's own bytes — src/terminal/diff.rs included the
// fuzz-harness way: the SAME emission bytes the flagship binary
// runs, so a law these instruments verify is a law the renderer
// draws. The engine's #[cfg(test)] submodules (the diff pins, the
// guard pins, the ghost-cell soak) compile and run in this crate's
// cargo test lane too — the engine's standing evidence rides along.
#[path = "../../src/terminal/diff.rs"]
mod diff_core;

// The minimal VT state machine the emission law is checked against —
// one implementation, both instruments below (the standing soak
// model's semantics, restated as a law library).
#[path = "vt_model.rs"]
mod vt_model;

// The sampled tier: the pairwise emission conformance property over
// wide frames (up to 64 rows x 200 cols, SGR-bearing rows included,
// wild geometry churn across a three-frame session), plus the three
// structural laws in the same check: the absence of ESC[2J, the idle
// fast path's zero-byte verdict, and the one-batched-write-per-frame
// rule.
#[cfg(test)]
#[path = "terminal_laws.rs"]
mod terminal_laws;

// The for-all tier: the same conformance law over the bounded 4x16
// domain, machine-checked for EVERY frame pair in it (the small
// frames keep the solver's circuit inside its budget; the wide-frame
// domain is the sampled tier's, and the boundary both domains state
// is documented in vt_model.rs's scope note).
#[cfg(kani)]
#[path = "kani_terminal.rs"]
mod kani_terminal;
