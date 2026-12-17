# night-frontier-Z26 — the clamp conservation theorem (D26): the wire-volume bound, machine-checked

SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

The ingress twin of Z25. The engine theorem composed the EGRESS
bound (rate x t + burst + 64 KiB for every adversarial shape);
this rung composes the INGRESS claim the quota saver has
carried in prose since schema v25 — the README's own words:
"cooperative TCP senders hold their in-flight bytes down
BEFORE the bytes cross the link." Before this rung that claim
was the lane's live evidence (the recwn-probe rows, the A/B
harness's wire verdict) plus the law's exact-value pins
(test/ebpf/limiter/recwn_tests.rs's twin discipline). The
claim's own SHAPE — every cooperative schedule, one window per
round-trip, the wire never ahead of the acknowledged stream
plus one clamped window — lived in prose. This record holds the
theorem, the census that priced its walls, the calibration
that refuted its controls, and the boundary the premises
state.

## 1. The gap (the audit, not the opinion)

The estate's proof layer held the RECWN lane's pieces but not
its claim:

- The LAW's arithmetic (ebpf/src/recwn.rs: the
  bandwidth-delay product under the [2 x MSS, 1 MiB] band, the
  200 ms cadence floor, the measured-srtt retune, the sanitize
  cap that makes the plain u64 multiply overflow-impossible)
  was pinned by exact-value unit twins — sampled spots, never
  a for-all verdict.
- The CLAIM (what a cooperative sender cannot push past the
  advertised window) was a TCP fact the docs asserted, the
  probes witnessed live, and no instrument held for every
  schedule.
- The COMPOSITION (window + conservation + the round-trip
  premise => the wire-volume bound) was implicit in the
  lane's design prose, never assembled into one machine-checked
  form.

The gap is the Z25 gap one lane over: per-piece evidence, the
composition in prose.

## 2. The theorem's shape (three tiers plus the census)

### Tier 0 — the clamp's own arithmetic (the kernel's own bytes)

Two kani harnesses over the `#[path]`-included law itself
(`proofs/src/kani_clamp.rs` includes ebpf/src/recwn.rs as
`recwn_core` — the same bytes the kernel object builds and
recwn_flow.rs derives the advertised window from):

- **The totality and band theorem**
  (`the_target_window_is_total_and_banded_for_all_inputs`):
  for EVERY (u64 rate, u32 rtt) — the full hostile domain, no
  sanitize premise — the target window answers inside the
  [2 x MSS, 1 MiB] band. kani's own overflow discipline
  carries the second half: the law's PLAIN u64 multiply (the
  BPF ISA's no-widening-multiply constraint that forbids the
  checked form — the prebuilt-parity gate's own find) is
  proven overflow-impossible for every input. Measured:
  SUCCESSFUL, 0.071s.
- **The BDP ceiling, product form**
  (`the_window_never_exceeds_its_bdp_plus_the_band_floor_for_all_inputs`):
  for EVERY (rate, rtt), the window never exceeds one
  bandwidth-delay product plus the band floor's margin —
  window x 1,000,000 <= rate_capped x rtt + 2,920 x 1,000,000
  in u128 exact arithmetic, the quotient pinned by the
  multiply-and-compare discipline (the Z24 discipline, never a
  division circuit). This is Tier C's stated premise: the
  clamp's window is one pipe's worth of bytes. Measured:
  SUCCESSFUL, 35.6s.

### Tier A — the conservation account (the interleaved tier)

The cooperative-sender model (`proofs/src/clamp_model.rs`, the
Z17 segment shape): four u128 columns (sent, acked, in_flight,
retx), two laws (P1 the byte-conservation ledger
sent == acked + in_flight; P2 the in-flight bound
in_flight <= window — the RFC 9293 sender-side obligation,
abstracted to byte arithmetic), and three segment families:

- the SEND family — the cooperative admit guard
  (`in_flight + bytes <= window` or the send waits; a real
  sender's split-into-fits sequence is a sequence of these
  segments);
- the ACK family — the drain's outstanding-only guard (an
  acknowledgment retires only bytes actually in flight);
- the PLUMBING family — the retransmit verb (booked into its
  OWN named residue column, bounded by NO window law — the
  lossy-link physics the ECN lane owns) and the idle verb.

Three single-step preservation harnesses
(`every_send_segment...`, `every_ack_segment...`,
`every_plumbing_segment_preserves_the_conservation_account_for_all_states`):
for EVERY (P1 + P2) state, every segment preserves the
account — and by the Z17 induction ("a violation is a first
law-failing segment") every cooperative interleaving of every
length preserves it. THE WIRE NEVER CARRIES MORE THAN THE
ACKNOWLEDGED STREAM PLUS ONE CLAMPED WINDOW — the README's
schema-v25 claim, a verdict. Measured: SUCCESSFUL, 0.36s /
0.23s / 0.09s.

### Tier C — the window-integral composition (the sibling file)

`proofs/src/kani_clamp_compose.rs` (the 600-line cap's pure
move, the Z24/Z25 precedent; one family, two files, one
ledger):

- **The one-round recurrence**
  (`the_one_round_recurrence_composes_for_all_states`): from
  P1 + P2 at one state and the STATED round-trip lag premise
  (every byte acknowledged at now was sent at least one round
  earlier — the world's propagation promise, assumed never
  proven, the ktime-premise precedent), sent_now <= sent_lag +
  window. The window-integral's induction step — the Z17
  shape: a violation at any depth is a FIRST round failing
  this law. Measured: SUCCESSFUL, 0.11s.
- **The three-round chained witness**
  (`the_three_round_chain_witnesses_the_accumulation_for_all_states`):
  four lawful states chained by the lag premise at every
  round compose sent_3 <= sent_0 + 3 x window — the
  telescoping accumulation verified as pure substitution, the
  wiring a single round cannot see. Depth three is the
  witnessed shape; deeper chains ride the same induction plus
  the sampled driver (the boundary stated, the D25
  assembled-driver precedent). Measured: SUCCESSFUL, 11.2s.
- **The in-band quota conversion** — the ingress twin of D25's
  headline: when the window is a true in-band BDP (Tier 0's
  product form with the span's round-trip floor matching the
  window's own RTT term), sent-delta x 1e6 <= rate x span +
  window x 1e6 — the wire volume over any span is the
  policy's own byte budget for that span plus ONE window of
  convergence slack. RETIRED BY CENSUS (section 3); the
  sampled driver carries the row.

## 3. The census (the honest walls, measured)

Every retired shape was built and measured before retiring —
the Z12/Z25 discipline; the records live in kani_clamp.rs's
header, kani_clamp_compose.rs's retirement record, and the
ledger's census block.

**The two-call comparison family (three shapes).** The
extend-never-shrink law (measured_window >= layer1_window),
the sub-floor byte-exactness contract (measured_window ==
layer1_window below the cadence floor), and the srtt
monotonicity (the pipe only extends). Each compares two
independent executions of the law's const-division circuit —
and CBMC does not common-subexpress even IDENTICAL calls:
every shape measured grinding past the local ceilings at
~14,692 variables / 72,319 clauses, SAT checks deep, undecided
past 240-280 seconds. The same division-inversion circuit
class the Z12 census named and retired with.

**The in-band quota conversion (the assembled clean row).**
Five u128 multiplies — the 95-bit rate-times-span product, the
sent-delta-times-million, the rounds-times-window, the
rounds-times-rtt, the window-times-million — measured at
201,254 variables / 1,131,601 clauses, undecided past 400
seconds: deeper than every shape the Z25 census recorded. Every
decomposition route was examined and each passes through the
multiply-monotonicity class the Z12 census retired: the
k-scaling lemma (scale the BDP premise by the round count —
a monotone multiply), the product-domain split, the quotient
restate. The same wall, honestly priced.

### The carriers (the sampled tier, `clamp_laws.rs`)

Four families at 4096 shrinkable cases per run:

- **The reference equality** — the kernel's law bytes against
  an independent u128 widened twin (the twin discipline's
  proof-side shape): the u64 datapath arithmetic loses
  nothing, for every sampled (rate, srtt).
- **The order laws** — the two-call family's carrier: the
  extend-never-shrink law, the srtt monotonicity (min/max
  generation, never a rejection filter), and the sub-floor
  byte-exactness contract.
- **The band boundary vectors** — the law's own edges at
  exact values: the zero-rate floor read, the layer1 boundary
  rate (14,600 B/s x 200 ms = 2,920 B), the band ceiling's
  edge (5,242,880 B/s), the sanitize cap's invisibility above
  the band, the cadence-floor branch point, the satellite
  extension (50,000 x 300 ms = 15,000 B).
- **The cooperative driver** — random sender schedules through
  the model's own segments, the round-trip lag discipline
  enforced BY CONSTRUCTION (an acknowledgment pops only
  pending sends one full round old — the Tier C lag premise
  made mechanical, never assumed), the FULL account asserted
  after every event, the general row (one window per
  round-trip) and the in-band quota row asserted at the end
  — the retired conversion's carrier.

### The reopen levers (named)

A solver generation that common-subexpresses the duplicated
law call or the chained multiplies, or a
multiply-monotonicity comparator lemma the solver accepts as a
rewrite — the same doors the Z12/Z25 records hold.

## 4. The calibration (2026-12-16, kani 0.68.0 / CBMC 6.11.0)

Three negative controls, each a sed flip/revert pass over the
committed bytes, each refuted with a concrete counterexample:

- **The cooperative guard relaxed by ONE byte**
  (`in_flight + bytes <= window + 1`): the send preservation
  harness FAILED in 0.099s — a sender a single byte past the
  window breaks P2. The guard is load-bearing, never
  decorative.
- **The drain's outstanding guard dropped** (the subtraction
  saturating): the ack preservation harness FAILED in 0.068s
  — an acknowledgment minting bytes the ledger cannot cover
  breaks P1.
- **The lag premise dropped** from the one-round recurrence:
  FAILED in 0.043s — a sender running more than one window
  ahead in the sub-round world the premise excludes. The
  premise is load-bearing, stated never hidden.

The committed tree carries only the green theorem harnesses;
the ledger holds the controls' record.

## 5. The lockstep gate and the live witness

**The lockstep gate** (`verifier-clamp-gate.py` + the committed
`verifier-clamp-ledger.json`): every ledger row names a
harness that exists in the clamp family's files, every
`#[kani::proof]` harness carries a row (a new witness is a
review event, never a silent pass), every harness rides the
proofs workflow (a theorem not run is a theorem not held), and
the sampled tier's four carried families exist by name. The
gate rides the verifier battery beside the Z20/Z23/Z25 gates
(supermassive-init.sh), rootless; self-test mode validates the
ledger's own schema.

**The live witness**
(`stage_server_clamp_conservation`, supermassive-test.py's
server phase): a fresh socket actively connecting from INSIDE a
policed 500kb cgroup, read back from the kernel's own surface —
the socket's SO_RCVBUF equals the law's window through the
kernel's documented doubling (the layer1 derivation 500kb x
200 ms = 100,000 B, doubled to 200,000, floored at
SOCK_MIN_RCVBUF, the expectation computed from the machine's
own rmem_max, never assumed); an UNPOLICED control socket
connecting to the same server reads the OS default, not the
clamp (the lane's cgroup scoping proven live — the
every-socket bug class recwn.rs's own header warns about);
and the conservation row asserts the window-integral's own
arithmetic on the leg's measured numbers (received <= window x
(rounds + 1), the span and the connect round measured).

## 6. The boundary (stated)

The kani tier proves the structural laws for every state and
every schedule CONDITIONAL on the stated round-trip lag
premise (the world's propagation promise — the ktime-premise
precedent, assumed never proven). The two-call comparison laws
and the in-band quota conversion ride the sampled tier (4096
shrinkable cases per run over the kernel's own bytes) — the
census record prices the kani walls honestly.

The clean quota conversion (sent-delta x 1e6 <= rate x span +
window x 1e6) rides the in-band premises: the raw BDP inside
the [2 x MSS, 1 MiB] band, and the span's round-trip floor
equal to the window's own RTT term. On the band's floor edge
(a tiny rate whose window the two-segment floor lifts) the
window exceeds one BDP by the floor's margin; on a short link
(a round-trip below the 200 ms cadence floor) the window
admits rate x 200 ms of pipe while the rounds cycle faster —
the honest multiple the recwn header itself names ("on a
genuinely 50 ms link the window now admits 4x that link's
BDP"). In both positions the GENERAL row holds (one window per
round-trip, every schedule); the conversion's slack terms are
what the premises price.

Retransmission volume is OUTSIDE the new-data bound: the
model books it into its own named column, bounded by no
window law (a lossy link can retransmit one window many times
— the README's own asymmetry, and the ECN lane's one-for-one
physics). A non-cooperative sender is OUTSIDE the model
entirely (the README's remaining-drops honesty — the policer
still owns that class). The theorem's span premise is a fixed
advertised window (the socket's establishment clamp; the
per-RTT re-derive re-lands the same law while the rate stands)
— a rate change mid-span ends the span, the honest scoping
the README's "rate changes mid-window" limitation already
owns.

The statistical half — a delivered-vs-bound confidence theorem
over field traffic shapes, and the short-link multiple's live
calibration — is open by named verdict (the ledger's
open_lane; the FIELD_EVIDENCE.md discipline).

## 7. The files (the truth's homes)

- `proofs/src/kani_clamp.rs` — the kani tier's Tier 0 and
  Tier A harnesses, the census records, the retirement blocks.
- `proofs/src/kani_clamp_compose.rs` — the Tier C sibling (the
  one-round recurrence, the chained witness, the retired
  conversion's record).
- `proofs/src/clamp_model.rs` — the cooperative-sender
  conservation account (the model both instruments drive).
- `proofs/src/clamp_laws.rs` — the sampled tier's four carrier
  families.
- `proofs/src/lib.rs` — the module wirings (the recwn_core
  include beside the ecn_core precedent).
- `.github/workflows/proofs.yml` — the seven kani seats plus
  the property lane's 35 laws.
- `scripts/supermassive/verifier-clamp-ledger.json` +
  `verifier-clamp-gate.py` + `supermassive-init.sh` — the
  lockstep gate.
- `scripts/supermassive/supermassive-test.py` — the live
  clamped-window witness (`stage_server_clamp_conservation`).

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
