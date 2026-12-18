<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-art-2 — the demo pair's second capture refresh, the whole evidence estate riding along (2026-12-18)

Task: the owner supplied a fresh eagle-eyes demo pair
(`eagle-eyes.png`, `eagle-eyes-depth.png`) and ordered the tracked
assets overridden, the checksums updated, and every reference synced.

## The delta discipline held

The same rule the art-1 refresh set, applied again: only the two
intended assets move, everything else in the signed set stays
byte-identical. Proven live before the override: `b3sum -c
assets/signature.b3sum` ran green on the OLD bytes first (5/5 OK —
the baseline the new sidecars must differ from in exactly two rows),
then the two uploads replaced the tracked pair, then all three lanes
regenerated over the identical five-path set: b3sum 1.8.7 (the same
pinned reference tool the registry names), GNU sha512sum, and the
Python SHAKE256 lane (`hashlib.shake_256(...).hexdigest(64)`, the
fixed-output form VERIFY_RELEASE.md standardizes). Re-run after the
regeneration: 5/5 OK per lane, fifteen OKs total. The logo row and
both GPG anchor rows did not move — their digests recomputed to the
same values, the delta discipline's own proof.

## The captures themselves

Both uploads validate as PNG, 1100x736 RGBA — the same geometry the
art-1 pair carried, so the alacritty recipe `assets/tools.md` holds
is unchanged and no layout row needed a rewrite. Both are live
captures of the current era: the monitor frame's footer stamps
`v80.8.0-rc.2 (d84bf18)` — a commit this clone does not carry, named
here exactly as the capture declares it (the owner-host build state,
the same way the art-1 record named its own era) — and the depth
frame shows the `ee unbound --depth --focus 30s` one-shot report:
the histogram percentiles, the per-socket RTT rows, the suggested
actions, the self-cost panel, the bypass audit. No visual retouch,
no re-encode: the bytes that shipped are the bytes the owner
captured, and the digests above are theirs.

## What was updated

- `assets/eagle-eyes.png`, `assets/eagle-eyes-depth.png` — overridden
  (149,220 and 124,010 bytes; the old pair was 150,705 and 122,567).
- `assets/signature.b3sum`, `assets/signature.sha512sum`,
  `assets/signature.shake256` — regenerated over the identical
  five-path set, same canonical path order, `digest  path` format.
- `assets/signature-assets.md` — the two table rows and the history
  paragraph's night-art-2 clause.
- `README.md` — the Demo comment's capture-session sentence.
- This record, the audit index row, the CHANGELOG entry.

## What was deliberately NOT touched

The logo and its detached `.asc` (an OpenPGP signature over bytes
that did not change — the rename rule from the rebrand applies in
reverse: no re-encode, no re-sign), both GPG trust anchors, the
IP-EVIDENCE vault (a disjoint set), `assets/tools.md` (the recipe
the captures followed, unchanged), and no version was bumped — the
rc.2 era is recorded, the release stays the owner's act.

## The wholesale gate's own eyes

`scripts/gates/check-signature-assets.sh` (gate-keepers section 24)
re-run over the refreshed tree: the set contract holds (three
sidecars, one identical path set, the extend inventory), the magic
byte sweep passes, and the three verification lanes print OK on
every row. Any consumer can re-verify with the registry's own
commands — the whole protocol is three lines, no trust required.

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
