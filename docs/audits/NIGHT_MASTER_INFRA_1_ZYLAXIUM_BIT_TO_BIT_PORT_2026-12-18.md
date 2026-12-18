<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# night-master-infra-1 — the zylaxium bit-to-bit ship port (2026-12-18)

The owner's verdict on the same live test the 2026-12-18 janitor
port answered: the deps-bot mechanism must be **identical bit-to-bit
to the zylaxium reference** — the auto-merge, the self-delete, the
24-hour decay — not an adaptation with "deliberate deltas". That
prior audit's closing decision ("Deliberately NOT ported:
server-side auto-merge arming and the lane watchdog — the in-run
merge door and the queue-hygiene gate already own those shapes") is
superseded here by the owner's explicit mandate. This record states
what was ported, what was kept, and the live-API evidence read
today.

## 1. Why the adaptation could still linger a branch

The janitor port gave the estate a daily sweep, but the ship path
itself kept two structural gaps the reference does not have:

1. **The single-run merge door.** The Task Ship lane merged inside
   its own run after polling the branch head. A wait window that
   expired (the estate's Sunday battery is the widest in the fleet),
   a runner death, or a dispatch that never landed left the pull
   request parked with no seat watching it — the merge could land
   hours later, after every workflow on the tree had ended, and the
   branch deletion (which lived inside the ended run) never fired.
2. **No server-side arming.** Nothing asked GitHub to merge the lane
   by its own ruleset evaluation, so every ending depended on some
   live workflow surviving long enough to act. The reference's law
   is the inverse: the platform owns the green ending, the watchdog
   owns both fallback seats.

## 2. What was ported (bit-to-bit, with the two estate deltas named)

- `scripts/ci/lane-watchdog.sh` — copied byte-for-byte from the
  zylaxium reference (verified with `cmp`; the script is fully
  env-driven — `REPO`, `PR_NUMBER`, `PR_BRANCH` — and its default
  required check, `build.sh check-all -q`, is already this estate's
  required check name, so zero functional edits were needed). It
  watches both endings: on MERGED it deletes the lane branch by its
  own hand and dispatches `ci.yml` onto main when the merge commit
  carries no check runs; on a red required check it closes the pull
  request and deletes the branch; on a window timeout it exits green
  only when auto-merge still stands armed; a lane neither armed nor
  ended fails visibly (the zero-parked-PR law). TWO ESTATE DELTAS,
  both non-semantic, both required by this repo's own gates: the
  `# OS: Linux only` header line the estate's check-headers gate
  mandates on every .sh script, and the pinned-v3.10.0 shfmt
  canonical formatting (the reference copy was canonical under a
  newer shfmt; zyntralium's gate pins v3.10.0 — `shfmt -w` under the
  pin, whitespace only).
- The dated lane branch: the commit job pushes
  `chore/deps-$(date -u +%F)` (a same-day supersede deletes and
  re-pushes), replacing the eternal `night-maintenance-weekly` slot.
  One branch per week: a superseded run never force-pushes over a
  live review, and the branch list mirrors the ship history.
- The ship step: `gh pr create` (with the reference's
  arming-refusal and create-refusal error paths), the `ci.yml`
  dispatch onto the branch head, and the GraphQL
  `enablePullRequestAutoMerge` arming (REBASE) — the reference's
  exact call shape.
- The `post-ship-witness` job: the reference's job shape (needs the
  commit job's `pr_number`/`pr_branch` outputs, `always()`-gated on
  a minted pull request, 20-minute wall), riding this estate's
  harden-dns step. The wall is estate-sized in round 3 (below).
- The lane family: `lane-expiry.sh` and `lane-janitor.sh` judge
  `chore/(rust-)?deps-[0-9]{4}-[0-9]{2}-[0-9]{2}` — the reference's
  own regex, held bit-to-bit. The optional `rust-` arm matches
  nothing today (this estate ships one lane); it stays so the two
  estates carry one definition and a future second lane ports for
  free.

## 3. What was kept (this estate's own bytes)

- The sweep itself: the AXP1-ZnQ refresher, the supply-chain
  verdict, the validated-dependency-lane artifact, the staging wall,
  the diff ceiling (Cargo.lock, `ebpf-prebuilt/`, `repos-for-ci/`)
  — zylaxium's deno.lock lane is a different tree; the ship
  mechanism was ported, not the sweep.
- The estate conventions: harden-dns on the witness, the
  `NIGHT-hunt-20` action pins, `persist-credentials` law, the
  10-minute timeout floor the estate's check-timeout gate enforces.
- `pr-ship.yml` stays whole: it is the task lanes' ship
  (every push to a `night-*` branch), which the reference keeps too.

## 4. Repository settings read live (2026-12-18)

- `allow_auto_merge: true`, `delete_branch_on_merge: true` on this
  repo — the arming path is live, and the platform-side delete gap
  is exactly why the watchdog deletes by its own hand.
- The zylaxium reference's branch list today: zero `chore/deps-*`
  residue after pull request #96 merged at 2026-12-18T08:49Z — the
  mechanism's own evidence that the dated-branch + watchdog shape
  leaves nothing behind.

## 5. Residual honesty

The watchdog's red seat deletes the branch and fails the job; the
direct-merge fallback merges only after three consecutive green
polls of the required check. The one shape no in-run seat can reach
— a merge landing after the witness's own window — is owned by the
daily janitor (the 2026-12-18 janitor port), whose one-day TTL and
tip-age guard now judge the same dated family. Every ending of the
deps lane now has exactly one seat that names itself in the logs:
the arming (GitHub), the witness (fallback merge, close-on-red,
merged-branch delete), or the janitor (the residue).

## 6. Round 3 — the owner's live test, the wall estate-sized (2026-12-18)

The owner dispatched the sentinel the same day (pull request #39,
`chore/deps-2026-12-18`). The mechanism worked at every seat the
port owns: the dated branch, the PR body, the arming
(`enabled auto-merge (rebase)`), the armed merge
(`merged commit 322c75c`). One seat failed, and its job log names
the shape:

- The witness ran 14:44:00-15:02:02 - exactly the script's default
  1050 s window - and exited green on the window timeout with
  auto-merge standing armed (the reference's own timeout law).
- The armed merge landed 15:09:50, ~8 minutes after the witness
  ended. No live seat observed the green ending: the merged-lane
  branch delete never fired (the residue the owner reported), and
  the post-merge gate dispatch onto main never fired either (zero
  workflow runs read live on 322c75c).

The root difference is a parameter, not a mechanism: the reference's
required check concludes inside the default 1050 s wall; this
estate's required check needs ~26 minutes (14:44 open to 15:09
merge). The fix sizes the wall to the estate - `WITNESS_WINDOW=2700`
under a 55-minute job cap, the reference's timeout law (the janitor
owns whatever outlives even the sized wall) unchanged. The default
1050 s stays in the shared script: it is zylaxium's correct wall,
and the engine stays bit-to-bit.

## 7. Round 4 — the drifted lane, seated and healed (2026-12-18)

The same live test exposed a second, deeper defect riding the merged
bytes: the shipped lane did not match what the pins produce.

- The Dual-Builder Bit-Identity Witness failed on every push after
  the merge: two independent distro builders (Ubuntu 26.04, Debian
  trixie) produced byte-identical objects to each other, and their
  blake3 digests equal the PRE-merge lane's (limiter
  `656125e17e...`, observer `68224c77...`) - while the lane PR #39
  shipped (limiter `805b30f5...`, observer `6f1a87c6...`) matches
  neither.
- A third seat reproduced it: this session's workspace-scoped build
  through the exact pinned pair (nightly-2026-09-18 + rust-src, the
  prebuilt static-musl bpf-linker 0.11.1, `cargo build --release
  --locked --features ebpf` via the one-writer) produced the OLD
  digests exactly. Three independent seats vs one: the maintenance
  validate job's rebuild was the outlier - a non-hermetic rebuild
  shipped to main.
- The certification seats on the drifted bytes all PASS (static
  census, twin parity, fail-open legs, verdict_bound - the +49 KB
  and +14 KB size deltas are non-.text growth, the census is
  unchanged), and the two reds seen on the deps head
  (`proof pack` restore on both verifier-budget shards, one measured
  E2E depth row) did NOT reproduce on the second sample on the same
  bytes (Supermassive E2E + Supermassive Verify green on the next
  push) - the estate's documented shared-runner contention flake
  class.
- The heal: the one-writer re-run through the canonical host path
  restored the lane to the pins' output (this commit's
  ebpf-prebuilt/ bytes; the tree pin `198271f3...` unchanged, the
  `built_by` field records this session's identity). The estate's
  own error text named this remedy: "refresh the lane through the
  one writer".

Open finding (CALL OWNER, not fixed here): WHY the validate job's
rebuild diverged. The job uses the same dated nightly pin and the
same install-bpf-linker.sh prebuilt path, and the one-writer builds
`--locked` - the degrees of freedom left are the job's cargo caches
(the registry cache includes ebpf/target, NIGHT-improve-11: a cache
entry populated by a drifted environment would seed the rebuild) or
an environment element not pinned by the four-lane installer. The
systemic seam the port exposed: the deps merge gate is now the
required check alone (the zylaxium law), so the bit-identity seat -
a non-required lane - no longer blocks a drifted shipment. Whether
bit-identity should join the required check is the owner's ruleset
decision.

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
