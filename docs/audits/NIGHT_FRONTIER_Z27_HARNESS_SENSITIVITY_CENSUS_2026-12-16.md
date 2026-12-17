<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# night-frontier-Z27 — the harness-sensitivity census landing (D27): the battery's own teeth, counted

Date: 2026-12-16. Session scope: land Rung A of the owner's
approved frontier ladder — the harness-sensitivity census, the
one instrument whose green verdict means the other instruments
can be red — wired into the supermassive family, documented
across the estate, and proven honestly: what the seat could
prove live is printed as live proof, and what only CI can prove
is named as CI's to prove.

## The ask (the owner's words, answered)

The owner's finding: "the whole trust estate rests on
instruments — unit pins, kani theorems, probes, A/B harness.
Vacuous verification is a class of failure even the academic
world fears: a harness that is ALWAYS green because it was never
tested whether it can go red. No eBPF project in the world
proves its own verification battery non-vacuous." The ask:
inject controlled faults one by one into the law files, REQUIRE
the battery to go red per fault, census the kill-count per
instrument, and publish the pinned record — rootless form
per-push legal. This landing is exactly that, nothing bolted on:
no engine semantics moved, no CLI surface moved, no version bump
(the D24 discipline one tier up, pure deepening).

## What landed (the tree delta)

- `scripts/supermassive/harness-sensitivity-census.py` — the
  census engine: the pinned catalog of eight seeded faults
  (four in the proof layer's committed records, four in the
  engine law files), the six fail-closed laws (the five the
  landing carried plus the kill-attribution law follow-up 3
  added), the `--self-test` firmware matrix (six rows), and
  the verdict line that prints every kill's own red line.
- `supermassive.yml` — the new rootless `sensitivity-census`
  job (cap 15, the ci.yml musl lane's toolchain recipe,
  pyelftools 0.33 pinned, the musl cache restored via
  restore-keys, both tiers per push).
- `ci.yml` — the check job's new self-test row beside the
  v1..v4 harness engine self-tests (the firmware matrix,
  rootless, seconds).
- The docs set: the INNOVATIONS.md Z27/D27 section, the census
  record (docs/research/NIGHT_Z27_HARNESS_SENSITIVITY_CENSUS.md),
  this audit, the docs/README.md index rows (research + audits),
  the CLAIMS_VERIFICATION.md seat row, the README proof-layer
  line, and the CONTRIBUTING tree rows.

## The census record (the honest split)

What the seat proved LIVE, 2026-12-16 (this tree, these bytes):

- Firmware matrix 5/5: kill, survivor-detected (a passed fault
  fails the census — the vacuity detector arms), anchor-unique
  (a drifted tree aborts, never guesses), baseline-first (a red
  baseline skips its mutants), timeout-red (a wedged instrument
  is a red row).
- Ledger tier 4/4 LIVE on the real tree: all four instruments
  green at baseline, then four real mutations — L1 a clamp
  ledger harness row renamed (killed by the clamp gate's own
  lockstep red: "ledger row … names no harness in the family's
  files"), L2 a verdict layer dropped from the theorem census
  (killed by the schema census: "part_b.layers must carry
  exactly 6 rows … got 5"), L3 a pinned BPF_ATOMIC population
  drifted +1 (killed by the atomic census: "atomic_add sites
  13 != pinned 14"), L4 a pinned b2b call-site count drifted +1
  (killed by the subprogram census: "b2b call sites 15 != pinned
  16") — and every touched file restored byte-identical,
  re-verified by sha256 against the startup snapshot.
- All four ledger-tier kills printed the killer's own first red
  line, the evidence law working on real gates.

What only CI can prove (the battery tier, named as CI's):

- The battery tier's four kills (the clz bucket edge shifted one
  bit, the quantile edge off-by-one, the footer dl|ul pair
  swapped, the sanitize bidi guard arm narrowed) mutate .rs law
  files and run the musl-shaped cargo battery — this seat has
  no Rust toolchain (the honest seat-class residual every
  landing audit carries), so their kills are the
  `sensitivity-census` job's own green runs on the pushed head.
  The anchors and killers were verified by direct read of the
  law files and their pins; the runs are CI's verdict.

## The survivor the census caught on its own battery (CI run 49832301936)

The first full-tier CI outing (follow-up 1's head) answered 7 of 8:
R2's seeded `>=` -> `>` walked straight through
`quantile_read_is_exact_at_the_boundary` — a SURVIVOR, the job red,
the vacuity finding real. The pin's data could never produce the
equality edge it was named for: with total 950 the scaled compare
runs `cum * 1000` (950000) against `total * permille` (902500), a
strict inequality both operators answer the same way. Follow-up 2
re-arms the tooth on the same law: total 1000 makes the products
collide exactly at bucket 11 (`950 * 1000 == 1000 * 950`), the `>`
mutant reads bucket 20 one past the completing edge, and the pin
dies on the difference. The census proved itself the hard way —
it found a vacuous pin in its own battery on day one, refused to
call the run green, and named the pin.

## The kill-attribution law (the follow-up the record owed)

The landing-day engine accepted any non-zero exit as a KILL. That
is honest for the eight catalogued faults — each was verified to
compile and to die at its instrument — but it left a gimmick
vector in the engine itself: a future mutant that breaks the
build would be counted as a kill the compiler scored, not the
instrument, and a non-compiling catalog could print a full count
no instrument earned. Follow-up 3 closes the vector with a sixth
fail-closed law, kill attribution: a red exit is a KILL only when
the instrument went red; a build failure (`could not compile`,
the `error[E...]` compiler form) is classified UNVIABLE with the
compiler's own line in the record, counted as an error, never as
a kill, and the census goes red. The firmware matrix carries the
proof as its sixth row (fw6-unviable-not-a-kill: a synthetic
instrument green on the pristine law and answering cargo's own
build-failure shape under the fault — the census reports
UNVIABLE, killed stays 0, the run is red). Re-verified in-seat
after the change: firmware 6/6, ledger tier 4/4 on the real
tree, every touched file restored byte-identical.

## The verify path (anyone's machine)

- Rootless, no toolchain: `python3
  scripts/supermassive/harness-sensitivity-census.py --self-test`
  (the engine's own laws), then `--tier ledgers` (the proof
  layer's live census — needs only python3 and pyelftools).
- Full census, the CI shape: `--tier all` under
  `cargo test --locked --target x86_64-unknown-linux-musl`
  (the supermassive job's exact invocation).
- CI: supermassive.yml's `sensitivity-census` job on every
  push; ci.yml's check job carries the self-test row.

## The residuals (honest)

- The kani solver tier's sensitivity is carried by the ledger
  gates (L1/L2 hold the theorem statements to the tree and the
  workflow), not by in-harness solver mutants — priced, named,
  and left as the open lane with its reopen lever in the census
  doc.
- The census's firmware tier is the engine's own laws, proven on
  a synthetic law file; it does not substitute for the live
  tiers, and the doc says so.
- Mutation coverage is not code coverage: the census names eight
  fault classes across eight instruments, both tiers of the
  verification estate; it makes no for-all claim over every
  possible fault. What it claims is sharp: none of these eight
  instruments is vacuous today, and the day one goes toothless,
  the lane goes red by name.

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
