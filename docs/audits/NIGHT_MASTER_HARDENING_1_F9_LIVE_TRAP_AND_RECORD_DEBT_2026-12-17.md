<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# night-master-hardening-1, F9 — the live-mode cleanup trap, the legal-stack audit, and the record debt (2026-12-17)

The owner's ask, in his words: a depth audit to tighten and harden
totally before the LTS lock — license, trademark, notice, commercial
license, everything that rides them — and a specific check: is
zelynic hit by the bug zylaxium carried at commit
fc1b8a0a4345444ccb495094a4fbd8f2bc5b6ce6? This record answers both,
with the proofs.

## 1. The zylaxium check answered: yes, zelynic was hit

zylaxium's fc1b8a0 fixed "the live temp cleanup trap" in its
CLA/DCO gate: `live()` kept a function-local work-dir path
(`local tmp` + `trap 'rm -rf "$tmp"' EXIT`). An EXIT trap fires at
script exit — *after* `live()` has returned — so the function-local
`tmp` is unbound at that moment; under `set -euo pipefail` the
`"$tmp"` expansion itself dies ("tmp: unbound variable") and bash
exits 1.

zelynic's gate (landed 1034d02, night-master-hardening-1 F1) was
ported *before* that fix and never back-ported it — the reference
repo carried the exact pre-fix shape at
`scripts/ci/cla-dco-gate.sh:189-197`:

- a DCO-**passing** pull request would exit 1 — the verdict's own
  exit code clobbered by the trap's unbound-variable abort;
- the work dir (pr.json, commits.json, comments.json) leaked in the
  runner — `rm -rf` never ran;
- the failure shape on the red lane was masked (exit 1 either way).

Dormant, not dead: the lane is pull_request-triggered and no
external pull request had opened it yet — the first one would have
been a false red on a healthy PR, at LTS-lock time, on the legal
acceptance lane of all lanes. The bug class is exactly "the
instrument says green, the shell says red" — a verification
integrity hole, the class this estate exists to close.

## 2. The fix, back-ported whole

The zylaxium fc1b8a0 shape, applied to zelynic's gate with
zelynic's own header lines intact:

- `CLA_DCO_TMP_DIR=""` hoisted to script scope with the same
  four-line law comment ("the live-mode EXIT trap runs after
  `live()` returns; keep its path at script scope");
- `live()` drops `local tmp`; the `mktemp -d` assignment, the EXIT
  trap, all five file references and `gate_verdict` ride
  `CLA_DCO_TMP_DIR`.

After the back-port the two repos' gate logic is bit-identical
again (the diff shows only the project-specific header lines and
zelynic's new rehearsal, which zylaxium does not carry — see
§8). The reference leads its own port.

## 3. The proof the class is caught for good: the live-mode dress rehearsal

The honest question after any gate fix: would anything ever catch
this class again? The matrix could not — the verdict function was
never broken; only live mode's cleanup was. So `--self-test` now
ends with a rehearsal that drives the *whole script* in live mode:

- a stubbed `gh` on a prepended PATH answers the three REST shapes
  (the PR, its commits, its comments) from fixtures — no network,
  no token use;
- the run happens under a controlled `TMPDIR`, so leakage is
  directly observable;
- the pass lane asserts exit 0 — the verdict's own code must
  survive the trap — and the red lane asserts exit exactly 1 — the
  verdict's own red, never the trap's;
- both lanes assert the controlled TMPDIR is empty afterwards.

**Pre-fix variant** (HEAD content + the rehearsal only — the
sensitivity run, exactly the census discipline of Z27 applied to a
real historical fault):

```text
  REHEARSAL-FAIL pass lane: exit was not 0 — the trap class
    (the verdict's own code clobbered)
  REHEARSAL-FAIL pass lane: the work dir leaked (tmp.D7V6cts4n4)
  rehearsal red lane: exit 1 — the verdict's own red, not the trap's
  REHEARSAL-FAIL red lane: the work dir leaked (tmp.D7V6cts4n4
    tmp.P02Lu1ePrG)
  rehearsal: 1 lane check(s) green, 3 failed
self-test: 11 passed, 1 failed (11 verdict cases + the live-mode
  dress rehearsal)  → exit 1
```

**Post-fix** (the committed shape):

```text
  rehearsal pass lane: exit 0 — the verdict's own code survived the trap
  rehearsal red lane: exit 1 — the verdict's own red, not the trap's
  rehearsal: 2 lane check(s) green, 0 failed
self-test: 11 passed, 0 failed (11 verdict cases + the live-mode
  dress rehearsal)  → exit 0
```

The instrument kills the real fault; green now means something.

## 4. The repo-wide trap-scope sweep

Every `trap ... EXIT` under scripts/ was read for the same class
(function-local path, trap firing after the owning function
returns):

| Site | Verdict |
|------|---------|
| `scripts/ci/cla-dco-gate.sh` live() | **the live bug — fixed + rehearsed (this task)** |
| `scripts/gates/check-actions-pins.sh` refresh_cache() + main() x2 | fragile-but-safe: every path exits *inside* the owning function (exit 0/1/2 at every tail), so `payload` is still bound when the trap fires; the self_test's RETURN trap is scope-correct by construction. Left to LTS law — no live defect, and the safe-by-exit-construction fact is now on record. |
| `scripts/gates/inject-disclaimer.sh` | safe: TMPDIR at script scope (top-level flow) |
| `scripts/sandbox/zelynic-sandbox.sh` | safe: PAYLOAD at script scope, trap explicitly reset with `trap - EXIT` |
| `scripts/dev/install-bpf-linker.sh` | safe: TMP_DIR at script scope |
| `scripts/labs-exp/*`, `scripts/depth/*`, `scripts/dev/bootstrap-ebpf.sh` | safe: traps call script-scope `cleanup` functions, or reference script-scope vars |

One class, one live instance, closed with its own regression lane.

## 5. The legal-stack audit verdict (what the LTS lock stands on today)

The whole hardening-1 series was re-verified in-tree this session,
not from memory:

- **SPDX one-identifier law (F3)**: check-headers.sh ran inside the
  local battery — the duplicate-identifier gate armed, the tree
  reads clean (747 files at the F3 landing; the same gate green in
  today's run).
- **README price one-home law (F4)**: check-readme-prices.sh ran
  green in today's battery; README carries story + pointers, zero
  tier figures.
- **Policy versioning (F8)**: TRADEMARK.md opens with Policy
  version 1.0 (2026-12-16), NOTICE carries Notice revision 1.0
  (2026-12-16), the closing lines state the version-in-force law,
  and the fork doors/enforcement ladder are intact.
- **Commercial story (F2)**: COMMERCIAL_LICENSE.md names the
  fourteen scales, the four-URI container grammar, the proof-layer
  value row; LICENSING_FAQ deliberately echoes no prices (the
  matrix's one-home law).
- **CLA/DCO gate (F1)**: the lane exists, is wired
  (cla-dco.yml, pull_request), the verdict matrix is 11/11 green,
  and — as of F9 — the live mode is both fixed and rehearsed.
- **CLA.md**: the gate paragraph and the three exemptions are in
  place; the Last-Updated stamp healed this session to 2026-12-16
  (the date the gate paragraph actually landed — it had been left
  at 2026-09-27 by the F1 commit).

The stack is LTS-lock grade: versioned, gated, single-homed, and
enforced. No legal terms were touched by F9 — only the gate's own
cleanup mechanics and record hygiene.

## 6. The record debt healed

The 12-16 hardening session shipped five commits and left the
formal record thin. Healed in this sitting:

- CHANGELOG.md: F1, F2, F3, F4, F8 rows backfilled strictly from
  the committed material (the commit messages themselves), placed
  newest-first before the Z26 row, each marked "(Row backfilled by
  F9, 2026-12-17 ...)" — the same discipline the Z27 follow-up 4
  applied to Z25/Z26/Z27; plus the F9 row itself.
- docs/MAINTENANCE.md: the workflow inventory table gained the
  `cla-dco.yml` row (cadence, what it watches, the on-failure
  runbook, the rehearsal note).
- CLA.md: Last-Updated stamp caught up.
- cla-dco.yml comment + CONTRIBUTING.md's scripts-tree row: both
  now name the rehearsal (the "11-case matrix" alone was stale the
  moment F9 landed).

## 7. Local verification (this seat, 2026-12-17)

- `scripts/build.sh check-all -q`: **green whole** — rustfmt OK,
  clippy `-D warnings` on the pinned musl target OK (after
  bootstrap-ebpf.sh installed bpf-linker 0.11.1 and PATH carried
  ~/.local/bin), 253 + 66 tests passed, policy checks, version
  anti-patterns, version family sync — all OK. The full battery
  tier proven locally for the first time in these night sessions
  (previous seats had no toolchain at all).
- `scripts/gate-keepers.sh`: all checks passed — safe to commit.
- `scripts/ci/cla-dco-gate.sh --self-test`: 11 verdict cases + the
  rehearsal 2/2, exit 0.
- b3sum 1.8.7 present: the commit gate's prebuilt parity check can
  run for real on this seat (no `--no-verify` hatch needed).
- A/B benchmark: skipped per the QCC rule — the diff touches a CI
  gate script and documentation; the benchmarked engine surface
  (ebpf/, src/) is byte-identical.

## 8. Honest residuals

- shellcheck, shfmt, actionlint, markdownlint-cli2 are not on this
  seat — the CI wholesale seat enforces them on every push (the
  disclosed seat class of every night session).
- cargo-audit/cargo-deny skipped locally (advisory tools; the
  weekly AXP1-ZnQ sentinel and CI own them).
- The fleet note: zylaxium carries the fc1b8a0 fix but *not* the
  rehearsal — its self-test still reads "11 cases". The reference
  now leads; zylaxium's next session should back-port the
  rehearsal (this task's scope is zelynic, the target repo).
- The live-mode lane itself still awaits its first real pull
  request; the rehearsal is the proof until then, and the census
  law of Z27 — an instrument's green must be killable — is the
  standing shape.

The CI watch on this push is the task's own tail: every check-run
green before the session closes, with the same rerun discipline for
the documented flake classes (Ubuntu mirror sync, the e2e overhead
host-noise row).

## 9. The wholesale lane's own catches (the same push, closed the same hour)

The F9 push's gate-keepers run went red on three catches — the
disclosed seat residual made real (no shfmt/markdownlint on the
seat), plus one process slip this record owns plainly: the audit
document was written *after* the local gate-keepers pass, so the
seats that could have caught it locally had already spoken. The
ordering law for every future session: the gates run after the last
file change, or the wholesale lane runs them for you.

- **shfmt (the canonical tab shape)**: the committed gate script
  carried space-indented old function bodies beside the
  tab-indented new rehearsal section — an editing-tool write had
  normalized the old sections' tabs to spaces. `shfmt -w` rewrote
  the file whole to the canonical tab shape (180 lines of pure
  re-indentation, zero logic movement; the self-test re-proven
  11 + 2/2 green after the rewrite).
- **the disclaimer block**: this audit document now carries the
  ZELYNIC-DISCLAIMER stale-data warning like every other .md in
  the tree (injected by the gate's own --fix lane; 196/196 docs
  covered after).
- **name-case**: one capital-led spelling of the project name in
  section 1 of this document — healed to the lowercase law
  (docs/BRANDING.md 3.1; the gate now reads 0 violations over 831
  files).

Every catch re-run green in this seat before the follow-up commit:
name-case 0 violations, disclaimers 196/196, shfmt -l clean over
scripts/, gate-keepers all sections green with permissions
normalized. The lesson lands as law: the census discipline applies
to the session's own output too — a green run before the change
it guards is worth nothing.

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
