<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# zyntralium Brand Origin Record

This document is the signed-name origin record for the **zyntralium**
brand: who created it, when it was first adopted, and where the
provenance evidence lives. It was written as part of the
night-masterclass-rebrand-1 whole-tree migration (2026-12-17), the
session that renamed the project from its former name **zelynic** to
zyntralium across the entire repository — crates, manifests, source,
tests, workflows, scripts, and documentation.

## The record

- **Brand:** zyntralium (lowercase in every context, the
  [BRANDING.md](docs/BRANDING.md) 3.1 law)
- **Repository:** [oxyzenQ-systems/zyntralium](https://github.com/oxyzenQ-systems/zyntralium)
  (renamed on the platform from the former repository name; GitHub
  keeps the clone, fetch, push, issues, and stars redirects of the old
  URL, so no link into this history is lost)
- **Creator and maintainer:** rezky_nightky (oxyzenQ)
  <130107241+oxyzenQ@users.noreply.github.com>
- **First documented adoption:** 2026-12-17 — the rebrand commit that
  carries this file is the first tree state where the name zyntralium
  identifies the project
- **Former name:** zelynic — the same project, the same owner, the
  same lineage; every release, published crate, and artifact
  predating the rebrand carries the former name, and its trademark
  treatment is recorded in [TRADEMARK.md](TRADEMARK.md) policy
  version 1.2

## Origin statement

I declare that I created, selected, and adopted the name zyntralium
as the identity of my software ecosystem, continuing the project
formerly known as zelynic without interruption. This document records
authorship provenance and the first documented adoption under my
control. It is a declaration of origin and use — it is not a trademark
registration, and it does not assert any registration that has not
been filed.

## Where the evidence lives

- The **commit** carrying this file binds the declaration to a dated,
  reviewable tree state; the repository's DCO lane
  ([CLA.md](CLA.md)) requires the Signed-off-by trailer on it.
- The **logo and visual identity** carry over unchanged from the
  zelynic era; the design provenance (twelve committed artwork
  states, the selection decisions, the human contributions, and the
  dated timeline) is preserved in the [IP-EVIDENCE](IP-EVIDENCE/README.md)
  vault, whose three-lane digests (BLAKE3, SHA-512, SHAKE256) pin
  every historical state.
- The **current assets** (the master logo and the maintainer GPG
  anchors) carry their own three-lane evidence set in
  [assets/signature-assets.md](assets/signature-assets.md), and the
  master logo carries a detached OpenPGP signature by the owner's
  local signing subkey.
- The **session record** of the migration itself — the census, the
  frozen-evidence classes, and the verification lanes — is the dated
  audit [docs/audits/NIGHT_MASTERCLASS_REBRAND_1_TOTAL_BRAND_MIGRATION_2026-12-17.md](docs/audits/NIGHT_MASTERCLASS_REBRAND_1_TOTAL_BRAND_MIGRATION_2026-12-17.md).

A cryptographic timestamp of this file (for example an OpenTimestamps
receipt) and a GPG-signed tag over the declaration remain owner
actions by design: this record is committed unsigned by the working
session, and the owner's signature is the act that binds it to the
maintainer key.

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
