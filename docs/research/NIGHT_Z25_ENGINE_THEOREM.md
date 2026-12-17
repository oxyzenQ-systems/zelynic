# night-frontier-Z25 — the engine theorem (D25): the aggregate bound, machine-checked

SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

The research record for the aggregate bound's own tier: what was
proven, what was measured, what retired by census, and where
every carrier rides. The map (the short form) lives in
INNOVATIONS.md's Z25 entry; this document is the record.

## 1. The gap (the audit, not the opinion)

The engine definition's headline — "the aggregate stays exactly
`rate × t + burst + 64 KiB` under every adversarial shape" — was
pinned before this rung by:

- **D17 / night-frontier-Z17**: the interleaving theorem — the
  conservation ledger P1 and the debt cap P2, for every
  two-CPU interleaving of the five verbs. No TIME: the ledger
  conserves tokens but never bounds the credit stream by the
  clock.
- **Z12**: the refill and enforce totality over every hostile
  state (no schedule dimension).
- **Z20**: the tightness theorem (the layers are load-bearing —
  a lower bound, not the aggregate).
- The sampled tier: the property lane's "the credited whole
  never exceeds the window's rate plus the burst cap" (the RANGE
  law, not the mass law).
- Live probes: the A/B harness and the battery's
  ledger-budget rows (measurements, not theorems).

The COMPOSITION — P1 + window ownership + credit mass + debt
pairing + cap ⇒ the delivered bound — lived in prose: ecn.rs's
invariant chain, PERFORMANCE.md's budget law, USAGE.md's honest
limitation #15. This rung turned the composition into verifier
verdicts, the Z17 shape one tier up: not a new law, the WHOLE
law.

## 2. The theorem's shape (three tiers plus the census)

### Tier 0 — the per-call pairing (the kernel's own bytes)

`debt_pay_never_forgives_more_than_it_pays_for_all_inputs`
(kani_engine.rs): for every (stock, debt) pair, one `debt_pay`
call deducts at least as many tokens as it forgives debt, and
never mints on either side. This is the call-site law's
arithmetic half — the load-bearing wall ecn.rs's own doc names
("the pay runs ONLY on the lane's allow path... a pay that ran
on every packet would drain the token stock") — proven over the
includeable kernel function itself (the same #[path] law the
fidelity lemmas ride). The tight tier's `forgiven <= paid` is
this lemma summed over calls.

### Tier A — the engine order account (the interleaved tier)

Five new proof-side shadows on the SAME `World` the Z17
theorems drive (`interleave_model.rs`):

- `t` — the monotone world clock (every time-carrying segment
  advances it under the ktime premise `now >= t`, stated as the
  harness domain).
- `pool_stamp0` — the window chain's genesis anchor.
- `owned_ns` / `windows` — the credited windows' elapsed mass
  and count.
- `marked` / `forgiven` / `unpaired` — the debt ledger's columns.
- `products` — the credited windows' rate-times-elapsed
  products, each booked with the kernel's own split-multiply
  shape (p1 x 2^32 + p2 over the one-second-capped elapsed),
  widened to u128 (exact even in the branch the u64 reassembly
  cannot form).

The laws (`engine_order_ok`, the structural half):

- **PE1 (the clock band)**: `pool_stamp0 <= stamp <= t` — the
  stamp only moves through window CASes; the heal's backward
  move is a branch the solver itself proves dead from every
  account state (the ktime premise + PE1 make the heal's firing
  condition unsatisfiable).
- **PE2 (the window chain)**: `owned_ns <= stamp − pool_stamp0`
  — the owned windows are disjoint by the ownership CAS (each
  window ends where the next begins; the preservation proof is
  the induction that carries the disjoint ownership through every
  interleaving).
- **PE4 (the exact debt ledger)**: `debt_word + forgiven ==
  marked` — CAS-guarded on both sides.
- **PE5 (the forgiveness pairing, conservative)**:
  `forgiven <= paid + unpaired` — the named residue prices the
  pairing a single split segment cannot see; Tier 0 pins it at
  zero for the kernel's program order, the gated-belt residual
  precedent one lane over.

Three preservation harnesses, one per segment family:

- `every_refill_segment_preserves_the_engine_order_for_all_states`
  (the five refill segments; the credit's window pairing stated
  as the domain — the Z17 draw-pairing precedent);
- `every_verdict_segment_preserves_the_engine_order_for_all_states`
  (the consume, the debt charge, the pay's deduction, the pay's
  forgiveness);
- `every_plumbing_segment_preserves_the_engine_order_for_all_states`
  (the draw's four, the belt's zeroing and both stamp forms, the
  mutation, the NOEXIST init — the induction's completeness:
  every segment carries the account, not only the ones that move
  it).

The induction is the Z17 argument verbatim: a violation is a
first order-law-failing segment from a law-satisfying state, so
machine-checking "every segment preserves the order from every
law-state" proves "every interleaving of every length preserves
it" — the conservative over-approximation included (the split
tier admits orders no verb's program order produces, so a green
theorem covers the real schedules a priori).

The mass law (PE3: `entered × NS <= products + windows × NS`)
and the fresh-read bank (PE6: the exact per-window equality
under fresh reads) are NOT carried at this tier — the census
(§3) prices the wall, and the SAMPLED tier carries them.

### Tier C — the composition (the Z12-decomposed linear form)

Four harnesses over minimal banded shadow sets (the byte-mass
band < 2^90 — every NS-scaled expression stays representable in
u128, and the band covers one terabit per second for ten
billion years, orders above every value a real schedule can
reach):

1. `the_debt_column_never_exceeds_its_paid_and_capped_form_for_all_states`
   — marked <= cap + paid + unpaired (PE4 + PE5 + the cap
   contract).
2. `the_stock_column_never_exceeds_its_mass_and_burst_form_for_all_states`
   — spent + paid <= burst + q + windows (P1's inequality half +
   the genesis stock contract + the byte-form mass premise).
3. `the_conservative_columns_compose_the_engine_bound_for_all_states`
   — the assembly: the paid term CANCELS, and the delivered
   volume (the spends plus the marked bytes) never exceeds
   `burst + products/NS + windows + unpaired + 65,536` — the
   interleaved tier's own bound, every schedule.
4. `the_tight_account_composes_the_engine_bound_for_all_states`
   — the TIGHT row: with the bank's byte-form premise
   (`entered <= q + 1`) and the call-site pairing
   (`forgiven <= paid`), the delivered volume never exceeds
   `burst + products/NS + 65,536 + 1` — the documented headline
   bound's byte form; the +1 is the genesis remainder's
   ceiling, ZERO at the apply path's zero-bucket genesis.

The products quotient is pinned by its DEFINING property (q ×
NS <= products — the Z24 multiply-and-compare discipline; never
a division circuit).

## 3. The census (the honest walls, measured)

Every retired shape, with its record:

| Shape | Variables measured | Verdict |
|---|---|---|
| The mass identity, raw product form (`whole×NS <= rate×elapsed + NS`, u128) | ~40,084 | undecided past 400 s (the first probe) |
| The mass identity, u64 form | (harness overflow found by the probe — its own lesson: the burst contract's ceiling admits a product near u64::MAX where the u64 assert wraps) | the probe's bug, caught and fixed |
| The mass identity, u128-widened split-mirror form | ~36,445 | undecided past 420 s |
| The credit segment's full-account preservation (minimal, credit-only) | ~63,401 | undecided past 300 s |
| The assembled per-packet driver (full-world pre-state) | ~76,929 (77k) | undecided past 500 s |
| The assembled per-packet driver (minimal engine state) | — | undecided past 280 s (nine SAT checks deep) |
| The monolithic conservative composition (11 free shadows, linear) | — | undecided past 200 s |

The circuit classes are the ones the Z12 census itself named —
the division-inversion and multiply-monotonicity families — plus
one this census adds: long 128-bit linear chains over eleven or
more free shadows (the monolithic composition), which the Z12
lemma decomposition (seven or fewer free shadows per harness)
decides in seconds.

### The carriers (the sampled tier, `engine_laws.rs`)

- `refill_credit_mass_identity_holds` — the mass identity over
  the kernel's own `refill_credits` bytes, against the TRUE u128
  product computed independently: 4096 shrinkable cases per run.
- `split_product_reassembly_equals_the_true_product` — the
  account's products anchor (the kernel's split-multiply
  reassembly, the segment's own increment shape) equals the true
  product: the anchor is exact.
- `nonnegative_multiplication_is_monotone_over_the_window_chain`
  — the dt conversion's own arithmetic (rate × owned <=
  rate × span for owned <= span), sampled in exact integer
  form.
- `verdict_path_driver_preserves_the_full_engine_account` —
  random packet sequences through the verdict path's own
  program order (the refill's direct driver, the fresh-read
  consume, the ECN lane's kernel-order debt pair: the allow-path
  pay, the over-budget charge), asserting the FULL account
  after every packet — the order laws, the mass law, and the
  fresh-read bank — plus the composed conservative and tight
  bounds at the end, from the apply path's own zero-bucket
  genesis. This is the capstone driver's own content, the
  shape the assembled kani pipeline could not carry; it is the
  forward-clock refill fidelity precedent's carrier exactly
  (the retired kani shape, the sampled equivalence that holds
  it per-push).

### The reopen levers (named)

1. A solver generation that common-subexpresses the
   split-multiply against the division's own product (the mass
   identity's wall).
2. A domain-sliced decomposition of the mass identity (the
   lo-only and hi-carrying rate halves — each half one u64
   multiplier).
3. A per-packet lemma decomposition for the assembled driver
   (the Z12 ring-law precedent: the index lemma plus the
   protocol law).
4. The comparator-lemma door for the multiplication
   monotonicity (the Z12 margin-erosion precedent).

## 4. The calibration (2026-12-16, kani 0.68.0 / CBMC 6.11.0)

Three negative controls, refuted with concrete counterexamples
(the sed flip/revert passes over the committed bytes — the
controls are run-by-run instruments, never committed harnesses):

1. The pairing inverted (`paid < forgiven`): REFUTED — the
   pairing harness binds to states where the kernel bytes can
   over-forgive under the flipped claim.
2. The tight bound with the 64 KiB cap term DROPPED
   (`delivered <= burst + q`): REFUTED — the cap is
   load-bearing; the marked deliveries are real bytes.
3. The window chain inverted at the refill family
   (`!engine_window_ok` after the segments): REFUTED — the
   preservation harness binds to states where the chain
   genuinely holds.

## 5. The lockstep gate and the live witness

- `scripts/supermassive/verifier-engine-gate.py` +
  `verifier-engine-ledger.json`: the dropped-row-is-a-dropped-
  theorem law, the Z20/Z23 gate shape — every ledger row names a
  live harness, every harness carries a row, every harness rides
  the proofs workflow, and the sampled tier's four families
  exist by name. Invoked from `supermassive-init.sh`'s verifier
  battery (rootless, beside the Z20/Z23 gates).
- `stage_server_engine_bound` (supermassive-test.py): the live
  anti-gimmick row — an ECT(0) UDP hammer (the CE-ignoring
  adversarial class) blasting an over-budget cgroup, with the
  kernel ledger's own allowed column asserted inside
  `rate × span + burst + 64 KiB` for the MEASURED span, and the
  CE ledger naming the lane's engagement (ce_marked_bytes > 0).

## 6. The boundary (stated)

The kani tier proves the structural laws for every state and
every schedule CONDITIONAL on the byte-form mass premise, whose
carrier is the sampled tier (4096 shrinkable cases per run over
the kernel's own refill_credits bytes). The mass premise's
kani wall is priced by this census; the reopen levers are named.
The statistical tier — what the bound implies at confidence over
real traffic distributions — is open by named verdict (the
FIELD_EVIDENCE.md discipline; the ledger's open_lane).

The genesis contracts (the apply path's reachable class, the
Z12 domain precedent): the opening stock never exceeds one burst
(the seed clamp's ceiling), the debt word never opens above its
cap, and the fraction bank opens at the apply path's zero
bucket. The stale-fraction carry (one byte per contended refill
window, math.rs's own documented sub-byte window) is PRICED by
the conservative account's windows term, never hidden — and
the fresh-read discipline (the single-refill shape the kernel's
program order runs) carries the exact bank at the tight tier
and the sampled driver family.

## 7. The files (the truth's homes)

- `proofs/src/kani_engine.rs` — the eight kani harnesses, the
  census records, the Tier D retirement block.
- `proofs/src/engine_laws.rs` — the sampled tier's four carrier
  families.
- `proofs/src/interleave_model.rs` — the engine account's
  shadows and laws (PE1-PE6), genesis's engine contract.
- `proofs/src/interleave_segments.rs` — the segments' engine
  bookkeeping (the clock, the products increment, the debt
  ledger's columns).
- `.github/workflows/proofs.yml` — the eight kani seats plus
  the property lane's 31 laws.
- `scripts/supermassive/verifier-engine-ledger.json` +
  `verifier-engine-gate.py` + `supermassive-init.sh` — the
  lockstep gate.
- `scripts/supermassive/supermassive-test.py` — the live ECT
  witness (`stage_server_engine_bound`).

<!-- ZYNTRALIUM-DISCLAIMER -->
<!--
  Documentation Disclaimer — read before relying on any data point.

  This document may contain stale data, hardcoded counts, or outdated
  file paths and symbol names. Maintainers update source code but may
  forget to sync every doc — perfect sync across every .md file is a
  known maintenance burden with diminishing returns.

  Source code (`src/**/*.rs`, `ebpf/src/**/*.rs`) is the single source of
  truth. Always cross-check against the actual source files before
  relying on any specific number (target count, LOC, rate bound),
  file path, function name, or config key.

  If you find a discrepancy, please open a PR — the doc is wrong, not
  the source.
-->
