<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# night-depth-cleanup-Z-3 — the depth-cleanup re-verification sweep (2026-12-19)

The owner's ask: verify the claimed precision is real and not
gimmick — every Z-2 claim re-established against the tree, not
remembered — then the end-to-end master depth cleaning pass over
the docs and the commented code, source code as the truth, every
fact told once, archive excluded, zero stale residual, skip
whatever is already peak. This record is the re-verification's
verdict, the one real find it surfaced, and the honest triage of
everything else the instruments flagged.

## 1. The instruments (what was swept, and how)

- **Workflow truth table**: every `.github/workflows/*.yml` (23
  lanes) parsed with a real YAML reader, not a regex — each lane's
  `on:` block read for events, branch filters, and tag filters, so
  the push/schedule/tag/PR classification is the tree's own truth.
- **Inventory cross-check**: the 23 filenames on disk against every
  lane name MAINTENANCE.md mentions.
- **The standing index gates re-run live**:
  check-audits-index and the docs-tree twin.
- **Marker sweep**: TODO / TBD / FIXME / XXX across the
  forward-facing surface (README.md, CONTRIBUTING.md, QA.md,
  docs/*.md top level).
- **Stale-path sweep**: every tree path the forward docs mention,
  extracted and checked against `git ls-files`, every miss read in
  context.
- **Commented-out code sweep**: the `// let|fn|if|use|impl|pub` and
  `# echo|if|for` shapes across the Rust and shell trees.
- **Count-claim sweep**: number-plus-lane/workflow claims in the
  forward docs, each checked against the truth table's counts.

## 2. The re-verification: Z-2's claims are real, with one blind spot

Every load-bearing Z-2 claim re-checked against the tree, live:

- **Inventory completeness holds and has grown correctly**:
  23/23 lanes named in MAINTENANCE.md (Z-2's 22 was its own day's
  truth — lane-janitor.yml, the night-master-infra-1 port of
  2026-12-18, is the 23rd, landed the day after; a dated record
  keeping its day's count is the archive's living sibling, not
  staleness). `self-heal.yml` is named only as a retirement — the
  retired-history class, intentional.
- **The index gates are green and count dynamically**: 139/139
  audit docs, 187/187 docs-tree pages (Z-2's 128/176 were its day's
  counts; the gates walk the tree, so the counts grow with it and
  cannot rot by construction).
- **Marker sweep: zero real hits.** The one regex hit is the Z-2
  index row's own phrase "the TODO/TBD/FIXME marker hunt" — a
  record describing its instrument, the known self-describing class.
- **Stale paths and commented code: zero real residuals** (the
  triage in §4).
- **The one claim that does not hold: "the count-claims in the
  forward docs are absent."** One forward count claim existed on
  Z-2's own day and was already stale — the finding in §3. Z-2's
  count instrument read workflow-count claims; it did not extract
  the floor-set completeness claim. The sweep was real work with a
  blind spot, not a gimmick; this sweep's instrument closes it.

## 3. The one real residual, healed: the floor-set completeness claim

MAINTENANCE.md's ship-lane paragraph claimed: "The floor set names
all fourteen push-triggered lanes below, so one lucky lane never
stands in for the battery."

The tree's truth, measured every way it can be measured:

- The truth table counts **fifteen** push-triggered battery lanes
  (the fourteen the floor names, plus `dualbuilder.yml`;
  release.yml and crates-io.yml are `v*`-tag publish lanes,
  reproducible.yml the tag-plus-weekly drift-watch arm whose clock
  is told at its home in VERIFY_RELEASE.md §6, pr-ship.yml the
  night-* ship vehicle itself, cla-dco.yml pull-request-only, and
  maintenance/pr-expiry/lane-janitor the clock lanes).
- The floor set itself — pr-ship.yml's two verbatim lane lists
  (the wait loop and the re-verify loop) — names fourteen lanes,
  and `dualbuilder.yml` is the one push lane absent from both.
- `dualbuilder.yml` is fail-closed on every push by its own header
  law ("The verdict job then requires TWO things, per push,
  fail-closed") — it is a binding witness, not an advisory lane.
- The exclusion is undocumented as deliberate: the Z28 research
  record contains no floor-set, pr-ship, or merge discussion
  (grep-verified), and `git log -S dualbuilder` over pr-ship.yml's
  history is empty — the lane was never considered for the floor.
- The provenance: the claim was TRUE at birth (fourteen push lanes
  existed then), went stale on 2026-12-16 when night-frontier-Z28
  landed the fifteenth, and survived Z-2's 2026-12-17 sweep through
  the count-instrument blind spot named in §2.

The heal is docs-only, as a cleanup's scope demands: the sentence
now names fourteen of the fifteen, names `dualbuilder.yml` as the
lane outside the merge floor with its home pointer, and names the
open call. **Whether the D28 witness should also gate ships is the
owner's decision, reported here and not executed** — extending the
ship lane's wait loop is a behavior change to the merge door, not a
doc fix, and the house discipline is report-don't-execute for
decisions that price runner minutes against merge latency.

## 4. The triage: every instrument hit read in context, zero further residuals

The stale-path sweep flagged 12 path-like tokens; the read-in-
context triage found every one intentional, each class already
known to the house:

- five regex artifacts (a directory path against a file list —
  `.github/actions/harden-dns` exists and five workflows consume
  it; `test/README.md` a substring of the audit-3 row's
  "legacy-for-test/README.md that never existed", a record of a
  healed find; the `.github/workflows/` directory mention; the two
  `~/.cargo/...` home paths, outside the repo by design);
- four retired/history notes (CONTRIBUTING's install.sh retirement,
  the architecture doc's stress-test retirement, RULES.md's
  term_reset.rs → term_reset/mod.rs move record, SAFETY_ANALYSIS's
  verify-bpf-refill.c harness named as outside-the-repo);
- one other-repo reference by design (QA.md's engine-family answer
  names cosmostrix's docs/THREE_DRAGON_ENGINES.md as that repo's);
- one untracked-by-design class example (the `__pycache__` incident
  record's own .pyc path);
- one upstream Rust path (the rustc spec module in prose).

The commented-out-code sweep's 31 shape hits are prose law
comments, spot-checked open: theme.rs's "// match (129/85" narrates
the color contract's computed values, strict_all.rs's "let" is the
English verb inside a bug narrative — this codebase's comment style
narrates invariants; it parks no dead code. The remaining
count-claim hits are the engine physics lanes (a different concept
with its own homes), the "seven workflows" of the FORMER glob
spelling (historical by its own word), and AXP1-ZnQ's "the first
port landed all six seats over three workflows" (era narration,
named as the AXP1 era's inventory).

## 5. The verdict

**Peak, with the one completeness claim healed.** The estate's
forward docs carry no dead markers, no stale tree paths, no
dangling script references, no duplicated fact homes, and — after
this pass — no false completeness claim over the CI battery. The
residual class that remains outside the sweep's reach is exactly
the class the house already documents: dated records keep their
day's language by law, and the one open call the sweep surfaced
(the D28 witness's seat in the merge floor) is the owner's, named
in §3 and reported in the session summary.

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
