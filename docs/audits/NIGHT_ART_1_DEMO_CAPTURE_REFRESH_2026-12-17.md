<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# night-art-1 — the README demo captures refreshed, every evidence lane with them (2026-12-17)

The owner's ask: replace the two README demo assets (the eagle-eyes
pair) with fresh owner-host captures, and update the checksums and
everything related so nothing rides stale. This record is the swap,
the protocol that governs it, and the proof the evidence still holds.

## 1. The swap

The old pair dated to the 2026-11-02 pass (1076x720 and 1083x717
RGB captures); the new pair is the owner's capture session of
2026-12-17 — the v80.7.0-rc.1 era, 1100x736 RGBA, both PNG, both
under the alacritty recipe assets/tools.md holds (120 columns by
40 lines). The README renders both through the raw.githubusercontent
URLs, which serve the new bytes the moment main moves — no README
URL change was needed or made.

## 2. The protocol, executed verbatim

signature-assets.md's extend law governs a bytes change: regenerate
all three sidecars over the same set in the same commit, update the
table, and state the reason in the commit message. All three
regeneration commands ran word for word (the find over the
png/webp/jpg family plus the gpg anchors, sorted), and the
signature-assets.md table now carries the new byte counts and
BLAKE3 digests, with the history paragraph recording the refresh
and its date.

The delta discipline held: only the two intended rows moved. The
logo row and both GPG anchor rows are byte-identical to the
committed digests — a wholesale regeneration that silently moved an
unrelated row would have been its own finding.

## 3. The proof the evidence still holds

All three verification lanes re-run on the swapped tree, every
line OK, both tool lanes exiting zero:

- lane 1, `b3sum -c assets/signature.b3sum` — 5/5 OK, exit 0
  (b3sum 1.8.7, the pinned reference tool);
- lane 2, `sha512sum -c assets/signature.sha512sum` — 5/5 OK,
  exit 0;
- lane 3, the fixed-64-byte SHAKE256 loop — 5/5 OK;
- the wholesale gate (gate-keepers section 24,
  scripts/gates/check-signature-assets.sh) — all three lanes plus
  the set contract (three sidecars, one identical 5-path set, the
  extend inventory) and the magic-byte sweep, green whole.

## 4. What was read and deliberately not touched

- The detached logo signature (the fourth evidence lane) covers
  the master logo only — the demo captures never rode it, so no
  re-sign was needed (and no signing key exists on a work seat).
- The IP-EVIDENCE vault manifests are a disjoint set over
  IP-EVIDENCE/ only; the demo swap does not reach them.
- assets/tools.md — the capture recipe (the alacritty geometry) is
  the owner's own hand-run recipe, unchanged by the swap.
- No version or tag was bumped: the captures show v80.7.0-rc.1
  because the owner released that candidate this morning (commit
  2b18cbf); the record names the era, the release stays the
  owner's act.
- The README Demo comment — which had been waiting on "the next
  owner-host capture session" — now names this session and its
  date, and hands the same law to the next one.

## 5. Honest residuals

- The seat class (the disclosed one): no shellcheck, shfmt,
  actionlint, or markdownlint on this seat — the CI wholesale seat
  enforces them on the push.
- The raw.githubusercontent CDN may serve the previous bytes for a
  short window after the push — platform cache behavior, outside
  git's reach, self-clearing.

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
