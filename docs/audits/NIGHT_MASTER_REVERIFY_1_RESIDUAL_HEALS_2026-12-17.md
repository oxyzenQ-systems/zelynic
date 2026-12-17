<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# night-master-reverify-1 — the three tasks re-proven live, and the two residuals healed (2026-12-17)

The owner's ask: verify the three night-master tasks — hardening-1,
infra-1, cleanup-Z-2 — are complete works, not gimmicks, with proof,
and heal whatever the hunt still finds. This record is the fresh
seat's own verification trail: what was re-run, what was read live
from the API, the two residuals the hunt found, and the honest
residuals that stay.

## 1. What was re-proven, and how

Not from memory — every claim below was re-established on this seat:

- The CLA/DCO gate self-test re-run: 11 verdict cases green plus
  the live-mode dress rehearsal 2/2, exit 0 — the zylaxium fc1b8a0
  trap class stays caught (the rehearsal's pass lane asserts exit 0,
  its red lane exit exactly 1, both lanes assert a clean TMPDIR).
- The trap-scope sweep re-read independently (every
  `trap ... EXIT` under scripts/): the same verdicts as the F9
  record's table — the one live instance was the cla-dco gate (fixed
  in F9); check-actions-pins.sh's three in-function traps safe by
  exit-inside-the-owner construction; every other trap at script
  scope or calling script-scope cleanup functions.
- The infra evidence read live from the API: the auto-merge law
  proven by the merged bot pull requests (#20, #22, #23, #24, #34,
  #36, #37 — the weekly lane merging itself with no human in the
  loop), the red-close paths proven (#32, #35), the Task Ship run
  green on 2026-12-16 21:22, and the pr-expiry workflow's own run
  history read whole.
- The ruleset pair re-read through the ruleset API: zelynic and
  zejtron carry the same enforced pair — main-quality-oxyzenQ (zero
  approvals, merge+rebase only, the required build.sh check-all -q
  status check under the same integration id) and
  main-safety-oxyzenQ (deletion + non-fast-forward, empty bypass)
  — the parity audit's live read confirmed independently.

## 2. Find 1: the two license-phrasing outliers (healed)

Seven surfaces state the dual license — the README (twice), CLA.md,
CONTRIBUTING.md, COMMERCIAL_LICENSE.md, AI_AGENTS_READ_THIS.md, and
the Cargo.toml SPDX identifier — while the NOTICE's opening
sentence ("This software is licensed under AGPL-3.0-only.") and
TRADEMARK.md's intro ("the AGPL-3.0-only license that covers the
source code") named one door alone: the two files a downstream
recipient reads first, and the two the zejtron reference phrases as
"dual-licensed: AGPL-3.0-only OR Commercial". Both sentences now
carry the estate phrasing; NOTICE revision 1.1 and trademark
policy version 1.1 per their own versioning law; the NOTICE also
carries the logo's AI-assisted provenance line (the fact
TRADEMARK.md section 1 already held); CODE_OF_CONDUCT.md's
maintainer sentence reads "I deem" again (the grammar fix the
reference carries). No legal term changed — the offer was always
dual; the sentences now say so.

## 3. Find 2: the sweep-cadence claim vs the platform's reality (healed)

pr-expiry.yml is armed hourly (cron minute 37) and its header
claimed the window is "honest to within the hour". The live run
history says otherwise: eight scheduled firings across
2026-12-12..16 — one every 11-18 hours — while the same platform
behavior delays the Sunday sentinel 8-14 hours (the last three
Sunday sweeps fired 17:06, 11:28, 11:36 UTC) and scatters the
reference estate's daily lane-janitor across random hours. The claim
is now the truth: the armed clock plus the observed cadence, the
24-hour decay law's worst case stated as the window plus one missed
sweep (~1.7 days), the dispatch input named as the exact-clock
lever. No workflow behavior changed — the claim moves, not the
lane; the mechanism itself was proven live (the 2026-12-11 expiry
proof, pull request #30, closed and swept by the lane's own
dispatch).

## 4. Honest residuals

- The seat class: no shellcheck, shfmt, actionlint, or markdownlint
  on this seat (b3sum 1.8.7 was built from source and the commit
  gate ran whole — prebuilt parity in sync). The CI wholesale seat
  enforces the rest on the push.
- The commit-gate health probe spoke one advisory: softprops/
  action-gh-release v3.0.6 is one PATCH move behind upstream —
  advisory mode, the sweep lane owns the heal by design.
- The CLA/DCO lane still awaits its first real external pull
  request; the rehearsal remains the proof until then (the F9
  residual, unchanged).
- zylaxium still carries the 11-case-only self-test without the
  rehearsal (the F9 fleet note; that repo's next session owns it).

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
