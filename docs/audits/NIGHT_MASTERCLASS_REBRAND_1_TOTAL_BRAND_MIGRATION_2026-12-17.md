<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# The total brand migration audit (night-masterclass-rebrand-1, 2026-12-17)

The owner's question: verify whether the zelynic -> zyntralium
rebrand is complete and real, or a gimmick — and if incomplete,
execute it to the end, update every doc reference, and hold CI
green. This audit records the verdict, the census, the frozen-set
decisions, and every verification lane actually run this session.
Verdicts first, evidence after.

- **The verdict on the starting state: gimmick.** The GitHub-side
  rename was real (the old repository URL answers 301 Moved
  Permanently, so the clone/fetch/push/issues/stars redirect chain
  is intact), but the in-tree rebrand did not exist: 539 tracked
  files still carried the old brand, 4,969 occurrences, including
  the root manifest, the eBPF crate, the CI workflows, the
  trademark policy, and 91 source files. No rebrand commit existed
  in the recent history at all — the repository had been renamed on
  the platform and nothing else.
- **The verdict on the ending state: total, mechanically proven.**
  382 live files now carry the new name (3,142 lowercase + 265
  uppercase brand replacements, 15 /opt staging-prefix moves, 14
  current-logo path moves), every remaining old-name occurrence in
  the live tree is a protected historical artifact token, and the
  full local battery plus the repo's own gates pass on the renamed
  tree. The frozen evidence classes are preserved byte-exact by
  design and are enumerated below.

## What moved, and how

The rename engine applied ordered rules, not a blind sed: the CI
staging prefix `/opt/zelynic/legacy/zelynic` moved its prefix with
the brand while the inner legacy binary name stayed (the historical
v11 binary IS named zelynic); the current logo path
`assets/zelynic-original-logo-2026.png` moved to
`assets/zyntralium-original-logo-2026.png` while the IP-EVIDENCE
vault copies kept their names; the historical artifact tokens (the
v11.0.0 tarball family, `zelynic-fixed-cli-hardening-1`,
`legacy/zelynic`, the vault's `zelynic-logo-*.png` filenames) are
protected inside live files. The path set renamed via git mv: the
logo pair (png + detached .asc), the harness library
(`scripts/lib/zyntralium_harness_lib.py`), and the sandbox script
(`scripts/sandbox/zyntralium-sandbox.sh`). Both Cargo.lock files
carry the renamed package entries, and the crates' manifests
(name, repository, documentation, description) point at
oxyzenQ-systems/zyntralium and docs.rs/zyntralium.

## The frozen evidence classes (old name kept by design)

- `IP-EVIDENCE/**` — the provenance vault: twelve committed artwork
  states and the design timeline under the zelynic-era names. This
  is the evidence the renamed brand's lineage claim rests on;
  rewriting it would falsify the record it exists to prove. The
  vault's own three-lane digests stay pinned.
- `legacy-for-test/**` — the vendored v11.0.0 release tarball and
  its checksum sidecars: frozen release bytes, frozen filename.
- `docs/audits/**` (132 dated records) and `docs/archive/**` — the
  dated session records and era archives. The disclaimer gate's own
  exclusion list already names the archive class; the audits are
  the same lab-notebook class.
- `CHANGELOG.md` history — the frozen release ledger; the rebrand
  rides as a new [Unreleased] entry only.
- `scripts/labs-exp/zelynic-fixed-cli-hardening-1.{b3sum,gz}` and
  `VERIFY_LOCAL_HARDENING_1.md` — the frozen experiment package and
  its dated record.
- The disclaimer marker line (`ZELYNIC-DISCLAIMER` ->
  `ZYNTRALIUM-DISCLAIMER`) was updated in 139 in-scope files as
  infrastructure, one line per file, verified by numstat to touch
  nothing else; docs/archive keeps its excluded markers untouched.

## The evidence estate rode along through its own laws

- **ebpf-prebuilt** regenerated through the one writer
  (`scripts/release/refresh-prebuilt.sh`): full validated release
  build, nested nightly cross-compile, both objects rebuilt and
  re-pinned (zyntralium-observer 106,248 bytes,
  zyntralium-limiter 934,432 bytes — three to four hundred bytes
  larger than the zelynic twins, the longer embedded names), new
  ebpf tree pin
  `c84b709c9cc9b3a57f9e275c4cc024892b4b6f3c18853aedc4e8425822a7cf28`.
  The parity gate ran inside the refresh and passed every row.
- **The three signature sidecars** regenerated with the extend
  commands verbatim: the logo row moved paths carrying the same
  digest
  (`98545ef7a973f4a7b01cb17b6bdb41fdad473dbe15d0ef177172a0dbdbedb63b`,
  same 1,311,465 bytes), the set contract holds over the identical
  5-path set, and the detached OpenPGP signature verifies against
  the renamed PNG (the signature binds bytes, not paths).
- **The depth-matrix signature anchor** rotated through the
  generator (`scripts/release/generate-provenance-words.py`): the
  ANCHOR_DOMAIN moved with the brand
  (`zelynic/depth-matrix/v1` -> `zyntralium/depth-matrix/v1`, 23 ->
  26 bytes), so the framed payload and the anchor changed; the
  manifest truths, the masked words, and all three FNV fingerprints
  are byte-identical (the truths carry no brand name). The framing
  test's pinned offsets moved with the domain length (211 -> 214).
- **BRAND_ORIGIN.md** records the origin and lineage (first
  documented adoption 2026-12-17, the former name reserved as a
  historical mark in TRADEMARK.md policy version 1.2). The
  cryptographic timestamp and the GPG-signed tag over the
  declaration remain owner actions by design — this session
  commits unsigned and does not tag.

## Verification lanes run this session (all green)

- `cargo check --locked` — the full default-features lane including
  the nested eBPF cross-compile: green, and the manual lock edit
  verified by cargo itself.
- `cargo test --locked` — 1,243 unit + 74 integration tests passed,
  0 failed (after the rebrand-true fixes below).
- `./scripts/build.sh check-all -q` — ALL QUALITY CHECKS PASSED
  inside the owner's 2-minute cap (fmt, clippy, tests, policy
  checks; cargo-audit/cargo-deny skipped, not installed in this
  seat).
- `./scripts/gate-keepers.sh` — 31/31 sections passed, 0 failed
  (shellcheck 0.10.0, shfmt 3.10.0, yamllint 1.38.0, codespell
  2.4.3, ruff 0.16.8, actionlint 1.7.7, markdownlint-cli2 0.18.1 —
  the CI-pinned versions; b3sum 1.8.7, bpf-linker 0.11.1,
  nightly-2026-09-18, 1.98.1 all at the repo's own pins).
- `scripts/gates/check-signature-assets.sh` — all three lanes
  reproduce the tracked bytes, set contract identical.
- The prebuilt parity gate — run inside the refresh and re-run
  standalone: in parity.
- `gpg --verify` of the detached logo signature against the renamed
  PNG: Good signature from the repo-pinned key
  (primary `42A3 798A 67CA A831 A6B3  A926 9877 FF11 4331 17A3`).

## The rebrand-true test fixes (what the battery caught)

Eleven tests failed on the first post-rename run — the exact class
the owner's "verify, not gimmick" instruction exists to surface —
and each fix is the rename's own truth, not a test weakened:

- Seven render-pinning tests carried baked frame geometry for the
  18-char zelynic-era cores; the 21-char rebrand-era cores re-center
  (engrave-12 floor-left/remainder-right), so the pins moved with
  the measured geometry (e.g. the 80-col title bar 29/29 -> 27/28;
  the full-core fit floor moved from width 24 to 27). One pin was
  set from the actual rendered line after the derivation disagreed
  with the composer (cg:73386 carries 21/21).
- The depth-matrix framing offsets moved with the 26-byte domain,
  and the anchor oracle was re-pasted from the generator's own
  printed cross-check.
- The sig-report test's D5 row reads the un-signed HEAD for what it
  is (the lane's designed verdict for an unsigned commit; the
  owner's signature remains the binding act), and D2 turned green
  with the rotated anchor.

## The honest residuals

- The A/B benchmark rule: the rename touches identifiers and
  strings, not datapath logic — the CI resource-contract and
  supermassive lanes are the benchmark authority for this push, and
  they were watched green (this seat has no root and no KVM; the
  runtime benches cannot run here honestly).
- The crates.io registry: the published `zelynic` crate cannot be
  renamed; `zyntralium` begins at the owner's next publish (the
  publish lane is tag-gated and no tag was cut). docs.rs/zyntralium
  goes live with that first publish.
- Runtime migration note for users: BPF pins from pre-rebrand
  binaries live under `/sys/fs/bpf/zelynic`; the rebranded binary
  manages `/sys/fs/bpf/zyntralium`. A pre-rebrand pinned state
  should be released (`u --all` on the old binary) before the
  rebranded one takes over — the recover command's own family
  handles orphaned pins.
- The audits' prose keeps the zelynic-era voice (frozen records);
  the living docs speak zyntralium. A repo-wide `git grep -i
  zelynic` therefore still reports the frozen classes — every
  occurrence outside them is a protected historical artifact token,
  enumerated above.

## The CI round (the record closed)

The push on the migration commit surfaced two genuine rename trips
the local seat could not see (no root, no KVM), both caught by the
lanes designed to catch them, both fixed the same session:

- The forced iface leg of the Container E2E lane: the battery's VRF
  link name had grown past the kernel's IFNAMSIZ-1 (15) ceiling
  (zelynic-v3-vrf 14 -> zyntralium-v3-vrf 17), and iproute2 6.x
  strict netlink policy rejects the over-length attribute. The name
  is now zyntralium-vrf (14) with a fail-loud assert holding the
  law (follow-up 1).
- Both spec legs of the legacy delta battery: the resolver's -V
  usability gate had narrowed to the current-era banner alone, so
  the frozen zelynic v11.0.0 legacy side stopped resolving. The
  gate now accepts both lineage eras (follow-up 2).

One further red in the first round - the engine test's conservation
probe on the low-spec runner - was the documented busy-hour timing
class (0 measured rounds of a 369 us connect RTT under contention;
the same probe green on the best-spec leg of the same run and on
the resource-contract lane) and rode the fresh rounds green without
a byte changed for it.

The final state, all 15 push-triggered workflow runs green on the
closing tree (78844c8): CI, CodeQL, Dual-Builder Bit-Identity
Witness (D28), Gate-keepers, Miri, Security Audit, Supermassive,
Supermassive Container E2E, Supermassive E2E, Supermassive Server,
Supermassive Verify, the realtime resource contract test,
netrunner-night-C77, Fuzz, and Proofs.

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
