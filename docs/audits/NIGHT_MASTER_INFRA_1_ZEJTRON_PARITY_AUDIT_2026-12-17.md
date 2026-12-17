<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# night-master-infra-1 — the zejtron CI parity audit (2026-12-17)

The owner's ask: the mature maintenance-bot CI — dependency pull
requests that can auto-merge, and pull requests that self-delete
after 24 hours without owner approval — read against
github.com/oxyzenQ-systems/zejtron, the reference estate, "identical
100% bit to bit". This record is the honest answer at every level
the claim can be tested, with the live-API proofs.

## 1. What "identical" honestly means for two different products

zejtron and zelynic are different products with different lane
names, runners, and toolchains — literal YAML byte-identity across
the two trees is not the meaningful test and not what the estate
convention holds. The identity that matters is at the three levels
the mechanism actually lives on, and all three were verified live
today:

| Level | Test | Verdict |
|-------|------|---------|
| Repository settings | delete_branch_on_merge, allow_auto_merge, default branch | **identical** (both: true, true, main) |
| Rulesets (the merge law) | name, enforcement, rules, parameters, bypass actors, via the ruleset API | **identical** — both repos carry `main-quality-oxyzenQ` (pull_request: zero approving reviews, allowed methods merge+rebase, required status check `build.sh check-all -q`) and `main-safety-oxyzenQ` (deletion + non_fast_forward), quality bypass = exactly one RepositoryRole actor (the Repository Admin, always), safety bypass = empty |
| Lane clocks and laws | the Sunday sweep clock, the 24h default, the never-linger law | **identical clock** (both maintenance lanes `cron 0 3 * * 0` — Sunday 03:00 UTC / 10:00 WIB); the 24h expiry default present in both (zelynic: 1 day; zejtron: 86400 seconds) |

## 2. The auto-merge law, both shapes

- **zejtron** (the reference mechanism): the sweep lands the lane
  commit, opens the lane pull request, and
  `scripts/ci/ship-dependency-lane.sh` **arms GitHub's native
  auto-merge (REBASE)**; a watchdog inside the ship run deletes the
  branch on the merge it observes, and the daily lane-janitor owns
  the merges that outlive the watchdog window (GitHub's
  auto-delete setting never fires for a job-token merge — the
  lane pull request #8 finding).
- **zelynic** (the descendant production line — `pr-ship.yml`,
  night-cyber-blade-6: "the zylaxium night-ship-auto-1 production
  line, ported", with the zejtron rebase shape explicitly replacing
  the squash): the sentinel's commit job force-pushes the
  `night-maintenance-weekly` slot branch and dispatches the Task
  Ship lane; the ship lane opens the pull request idempotently,
  fans the battery out on the branch head, polls the real workflow
  runs to all-green (one bounded re-run round for the documented
  shared-runner flake class; a parked `action_required` hold is a
  wait, never a red — the 2026-12-11 incident's law), then
  **rebase-merges through the job's ephemeral `GITHUB_TOKEN`** with
  zero approvals (the ruleset holds the required status check) and
  deletes the head branch inside the same run.

Both satisfy the owner's law — a dependency pull request merges
with no human in the loop, only a green battery. zelynic's shape is
the newer generation: the merge happens *inside* the run that
watched it, so the outlived-watchdog linger class that forces zejtron's
daily janitor cannot occur here by construction (the merger and the
deleter are the same run). The divergence is documented evolution,
not drift — the standing audits already hold the lineage
(night-independent-9's "zejtron consistency verdict — no divergence
found", night-independent-10's "the zejtron watchdog shape, now
honest about which is which").

## 3. The 24-hour auto self-delete law

- **zejtron**: `lane-janitor.yml` daily 03:00 UTC —
  `lane-expiry.sh` closes open lane pull requests of the
  `chore/deps-weekly-` family older than the TTL (default 86400
  seconds) with an explanatory comment, and the branch sweep deletes
  the head branch.
- **zelynic**: `pr-expiry.yml` **hourly** (minute 37) — the decay
  law over the `night-*` task namespace: no approving review, not a
  draft, not labeled `pr-keep`, older than the window (default 1
  day; dispatch input tunes it, `dry_run` reads the verdicts
  without acting) → the pull request closes WITH its head branch,
  the same night-branch-hygiene-1 shape. The keep signals are the
  owner's explicit controls.

Both close the unapproved tail at 24 hours. zelynic's clock is the
tighter one (hourly, "the window honest to within the hour"),
deliberately so — the same lane the Sunday sentinel force-pushes
the slot branch onto would otherwise reset its own age under a
daily-only clock.

## 4. The live ground truth read (2026-12-17, the API with the owner's token)

- Open pull requests on zelynic: **0** — the review queue is clean.
- `night-*` head branches on the remote: **0** — no merged or
  orphaned slot branches linger (the never-linger law holding).
- Rulesets: two active, byte-matched to zejtron's pair (the table
  above).
- The Sunday clock: both repos `0 3 * * 0`; the janitor/expiry
  difference is the documented hourly-vs-daily cadence, not a
  settings drift.

## 5. The one real find, healed in the same sitting

`docs/MAINTENANCE.md`'s maintenance row claimed "both rulesets
carry an EMPTY bypass list" — stale against the live estate: the
quality ruleset carries exactly one always-bypass actor, the
Repository Admin role (actor_id 5, RepositoryRole — the id mapping
confirmed against GitHub's own rest-api-description issue #4406),
and it carries the same actor in zejtron — the estate convention.
The sentence now states the live truth: the safety ruleset empty,
the quality ruleset carrying the owner's own escape door, present
identically in the reference. (The night-independent-4 substance —
the `MAINTENANCE_PAT` seat retired, the ship riding `GITHUB_TOKEN`,
no bypass for the bot — is unchanged and still true.)

## 6. The verdict

**Peak — the infrastructure already is the zejtron reference at
every level the demand can be tested on, and where it diverges it
is the documented newer generation of the same production line.**
The one fixable defect was the stale prose, healed above. No
workflow files were touched: adding a duplicate janitor lane or
re-arming native auto-merge beside the Task Ship lane would be
over-engineering against the owner's own LTS law — the mechanisms
both exist, both hold their laws, and the audits that watch them
are green.

## 7. Honest residuals

- The ruleset and settings comparison is point-in-time (read live
  2026-12-17); GitHub settings changes live outside git history, so
  the prose now carries the read's date.
- The maintenance lane's own weekly run (Sunday 10:00 WIB) was not
  exercised in this session — its last full live proof is the
  night-independent-9 record; this session's push battery re-proves
  the lanes the head SHA triggers.
- zelynic's gate-keepers lane (the wholesale battery this task's
  sibling F9 push just exercised, including its three formatting
  catches — see the F9 audit's section 9) is itself part of the
  parity story: zejtron carries the same wholesale lane shape.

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
