<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# night-depth-cleanup-Z-2 — the end-to-end depth cleanup sweep (2026-12-17)

The owner's ask: end-to-end master depth cleaning over the whole
estate — source code as the truth, every fact told once — focused on
the docs and the commented code, archive excluded, aiming at zero
stale residual. This record is the sweep's instruments, its one
real find, and the honest verdict on everything else it read.

## 1. The instruments (what was swept, and how)

- **Workflow-inventory completeness**: every
  `.github/workflows/*.yml` (22 lanes) checked against
  docs/MAINTENANCE.md's inventory — the section that names the
  posture lane by lane.
- **Marker sweep**: TODO / TBD / FIXME / XXX across the
  forward-facing surface (README.md, CONTRIBUTING.md, QA.md,
  docs/*.md top level).
- **Stale-path sweep**: every tree path mentioned by the
  forward-facing docs (`scripts/…`, `docs/…`, `.github/…`,
  `src/…`, `test/…`, `ebpf/…`, `assets/…`, `build/…`,
  `proofs/…`, `fuzz/…`) extracted and checked for existence in
  the tree, then every miss triaged by reading its line in
  context.
- **Commented-out code sweep**: the `// let|fn|if|use|impl|pub`
  and `# echo|if|for` shapes across the Rust and shell trees.
- **Count-claim sweep**: workflow/lane-count claims in the
  forward-facing docs (dated audit records are exempt history by
  the house law).
- **The standing index gates**: check-audits-index (128/128 audit
  docs indexed), docs-index (176/176 pages), re-run as part of the
  pass.

## 2. The one real residual, healed: the inventory's five unnamed lanes

The workflow inventory named 16 of the 22 lanes plus the retired
history; five live lanes were named nowhere in MAINTENANCE.md —
not by file, not by role:

- `supermassive-e2e.yml` — the boot-and-measure e2e battery (its
  one prior mention in the file was the concurrency-supersede
  note, a different question);
- `supermassive-server.yml` — the cross-distribution server lane;
- `resource-contract.yml` — the realtime resource contract test;
- `reproducible.yml` — the release-time arm of the prebuilt-parity
  enforcement;
- `dualbuilder.yml` — the D28 bit-identity witness (the newest
  lane, Z28, 2026-12-16);
- and `netrunner-night-c77.yml` — the per-push forensic critical
  simulation stage, which doubles as the repos-for-ci latest-head
  seat.

The inventory paragraph now names all six with one home pointer
each (tell-once: the row names the lane and its record's home —
CROSS_DISTRO_RESULTS.md, PERFORMANCE.md, VERIFY_RELEASE.md, the Z28
research record, AXP1-ZnQ.md — never a second copy of any fact).
With the cla-dco.yml row landed by hardening-1 F9 the same day, the
inventory now covers all 22 lanes exactly once each.

## 3. The triage: sixteen sweep hits, zero real stale paths

The stale-path sweep flagged 17 path-like tokens; the read-in-
context triage found every one of them intentional:

- retired-script history notes (CONTRIBUTING's install.sh
  retirement, the architecture doc's stress-test retirement, the
  outside-the-repo harness named as such in SAFETY_ANALYSIS);
- a historical move record (RULES.md's term_reset.rs →
  term_reset/mod.rs, the policy's own origin story);
- prose shapes a path regex eats ("the relevant test/check",
  "README/docs/src/scripts", `__pycache__` as a class name);
- other-repo references by design (QA.md's engine-family answer
  points at the cosmostrix repo's tree and its
  THREE_DRAGON_ENGINES.md, not this tree);
- upstream Rust paths (the rustc spec module, correct).

Zero stale in-tree path references. The marker sweep read zero
TODO/TBD/FIXME/XXX on the forward-facing surface; the
commented-out code sweep found only prose law comments (this
codebase's comment style narrates invariants; it does not park
dead code); the count-claims in the forward docs are absent (the
17-workflow figures live only inside dated audit rows, exempt
history).

## 4. The verdict

**Peak, with the one inventory hole closed.** The estate's docs
carry no dead markers, no stale tree paths, no dangling script
references, no duplicated fact homes, and now no unnamed live
lane. The "zero residual" bar is met on every instrument this
sweep can run rootless; what remains outside it is exactly the
residual class the house already documents (dated records keep
their era's language by law — they are the archive's living
sibling, not staleness).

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
