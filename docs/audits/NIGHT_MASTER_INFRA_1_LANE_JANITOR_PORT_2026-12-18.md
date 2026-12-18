<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# night-master-infra-1 — the lane janitor port (2026-12-18)

The owner's live test: the maintenance deps bot's lane branch did
not self-delete. The ask: port the zylaxium reference's mature
never-linger machinery — the deps pull request that merges itself,
the pull request that self-deletes after 24 hours without owner
approval, and the branch sweep that owns the residue — identical at
every level the mechanism lives on. This record is the honest
answer, with the live-API evidence read today.

## 1. The owner's find, explained structurally

The 2026-12-17 parity audit's verdict — "the linger class cannot
occur here by construction (the merger and the deleter are the same
run)" — is true for exactly one path: the Task Ship lane's own
in-run merge. Every other ending had no seat:

1. **The job-token merge gap.** GitHub's
   `delete_branch_on_merge` setting never fires for a merge the
   job token performs (the zejtron lane pull request #8 finding).
   Live evidence read 2026-12-18: pull request #38 (the Sunday
   deps lane, `night-maintenance-weekly`) merged at
   2026-12-17T04:11:35Z with `merged_by: github-actions[bot]` —
   the exact class the setting skips. The branch's deletion
   depended entirely on the ship run's own delete step surviving
   to observe the merge. A ship run that timed out in its wait
   window, a delete step that was refused (the lane's own
   `::warning::` shape), or a resumed merge door that fired after
   the watching run ended leaves the branch standing with no
   workflow left alive to clean it.
2. **The orphaned slot push.** The commit job force-pushes
   `night-maintenance-weekly` and dispatches the Task Ship lane; a
   dispatch that never lands (the platform's own schedule-drop
   class, observed eight times across 2026-12-12..16 on the expiry
   lane) leaves the branch with no pull request and no seat.
3. **The approved-but-never-resumed lane.** An APPROVED review is
   a keep class on the hourly task expiry lane (pr-expiry.yml), by
   design; a parked lane the owner approved whose ship never
   resumed therefore lingered with no clock on it.

The owner's test hit one of these shapes. The residue was gone by
the time this port read the API (the branch list carries no
`night-maintenance-weekly` entry today) — cleaned by whichever
seat got there first — but the gap itself was real, and a law that
holds only when a cleanup seat happens to be alive is not a law.

## 2. The port (the zylaxium reference, the estate's own laws)

- `scripts/ci/lane-expiry.sh` — the expiry pass: an open lane pull
  request of the maintenance ship's lane family older than
  `LANE_EXPIRY_SEC` (default 86400, one day) closes with an
  explanatory comment; the draft guard and the fail-closed
  creation-clock guard ride unchanged from the reference.
- `scripts/ci/lane-janitor.sh` — the branch sweep: every lane
  branch no open pull request claims is deleted (the git refs
  endpoint, the nested-name law), behind the open-pull guard and
  the 90-minute tip-age guard.
- `.github/workflows/lane-janitor.yml` — the daily 03:30 UTC seat
  (half an hour past the Sunday 03:00 UTC maintenance anchor, the
  zylaxium estate's exact clock shape) plus the owner's
  workflow-dispatch instant-cleanup lever with the `expiry_sec`
  override.
- `maintenance.yml` — the `queue-reset` second seat: the same two
  passes on every Sunday run, so the law holds on a
  scheduler-silent day (the zylaxium reference missed its own first
  daily anchor after landing — a schedule GitHub has not yet
  registered cannot be the only one).

The one deliberate delta from the zylaxium bytes: the lane family
regex judges `night-maintenance-weekly` (the slot branch this
estate's ship opens) instead of zylaxium's dated
`chore/(rust-)?deps-YYYY-MM-DD` families — the same one-definition
law, spelled for the tree it lands in. The estate's own conventions
ride where the reference's did not exist here: the harden-dns
action on both new seats, the quoted `FORCE_JAVASCRIPT_ACTIONS_
TO_NODE24` env form, the 10-minute cap floor (the zylaxium 5-minute
caps sit below this estate's sanctioned floor — caught by
`scripts/gates/check-timeout-caps.py`, healed before landing), and
the janitor's entry in that gate's exempt set beside pr-expiry.yml.

## 3. What was deliberately NOT ported, and why

- **Server-side auto-merge arming** (zylaxium's `gh pr merge
  --auto`): zyntralium's Task Ship lane merges in-run on its own
  green verdict — the merge door exists and the 2026-12-17 audit
  verified the ruleset behind it live. Re-arming a second merge
  path beside it would be the duplicate-mechanism shape the estate
  refuses.
- **The lane watchdog** (zylaxium's `lane-watchdog.sh` fallback):
  its shapes are already owned here — the queue-hygiene gate
  (night-independent-4b) closes a red that survives its re-run and
  deletes the branch, and the hourly task expiry sweep owns the
  open-PR tail. The janitor adds the one missing seat (the branch
  sweep over unclaimed lane branches), not a second copy of the
  seats that exist.

## 4. The live ground truth read (2026-12-18, the API with the owner's token)

- Branches on zyntralium: `depthtest`, `legacy`, `main`,
  `pure-rust-prototype` — no lane branch lingers at read time.
- Pull requests: #35 (closed unmerged), #37 and #38 (merged, the
  slot branch), all closed; the queue carries no open lane.
- Repo settings: `delete_branch_on_merge: true`,
  `allow_auto_merge: true`, default branch `main`.
- The zylaxium reference's "zylaxium Guard - Lane Janitor" fired on
  its schedule the same morning (2026-12-18T09:57:16Z, success) —
  the daily seat the port adds is the one machinery line the
  reference runs that this estate did not.

## 5. The verdict

The never-linger law now holds on its own clock: three endings
(merged, closed, orphaned) one sweep owns daily, a second seat on
the Sunday run, the hourly task expiry lane unchanged above it, and
the timeout-caps gate proving the estate's floor. The law no longer
depends on any cleanup seat happening to be alive.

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
