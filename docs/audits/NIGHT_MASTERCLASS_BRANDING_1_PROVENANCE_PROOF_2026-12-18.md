<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# night-masterclass-branding-1 — the provenance chain proof (2026-12-18)

The owner's ask: verify the brand-origin provenance chain completely
— real or gimmick, proof demanded — and keep every doc reference
current. This record is the honest answer: every link verified live
from this rootless seat, with the one owner action that remains.

## 1. The chain, link by link, all verified

| Link | Evidence | Verdict |
|------|----------|---------|
| The declaration exists | `BRAND_ORIGIN.md` — creator rezky_nightky (oxyzenQ), first documented adoption 2026-12-17, the zelynic lineage, the evidence pointers | present and complete |
| The bytes are pinned | `sha256sum -c BRAND_ORIGIN.md.sha256sum` → `10e59f83469b81fd613aa6db2fdffe66f3845c60d1bd1755b88d4d6b2d99abba` — matches, and the same digest is recorded in the anchoring commit's message | **verified** |
| The receipt carries the Bitcoin attestation | the client's own deserializer walks the ops tree: four calendar `PendingAttestation` nodes (finney, bob, alice, catallaxy) beside one `BitcoinBlockHeaderAttestation` at height **980558**, reached by replaying the full append/prepend/sha256 op chain from the file digest | **verified** (the upgrade landed; this is not a pending-only receipt) |
| The attested digest is the block header's own | the raw 80-byte header of block 980558 (public, fetched by height): header merkleroot `7e6462b9c850ae8daf5f525f43dfabcb70e75ed4948bf6614b12edb804700834` equals the attested digest byte-for-byte — the identity python-opentimestamps' own contract states ("The commitment digest will be the merkleroot of the blockheader") | **verified** |
| The header is the block everyone publishes | sha256d of the same header bytes, byte-reversed, equals the published block hash `00000000000000000000b42a5caed9ba9a5755844c9ef88f133b387f09a49a88` | **verified** |
| The time bound | block timestamp 1797520456 = 2026-12-17T15:14:16Z | **the declaration provably existed by 2026-12-17** |
| The visual identity is signed | `gpg --verify assets/zyntralium-original-logo-2026.png.asc` against the committed `assets/gpg/maintainer-9877FF11433117A3.asc`: **Good signature**; the imported key's primary fingerprint `42A3798A67CAA831A6B3A9269877FF11433117A3` equals the in-repo pin `assets/gpg/pinned-maintainer-fpr.txt` | **verified** |
| The identity surfaces | README.md carries the copyright line (© 2026 rezky_nightky (oxyzenQ)) and the maintainer identity; TRADEMARK.md links the origin record twice; `signature-assets.md` pins the three-lane digests of every asset including the key file itself | **verified** |
| The hygiene rule | `.gitignore` carries `*.bak` (line 19) plus the explicit `BRAND_ORIGIN.md.ots.bak` (line 73) — an upgraded-receipt working copy can never be committed over the anchored one | **verified** |

The verification ran without a local Bitcoin node: the block header
came from a public explorer by height, and every other step is the
client's own cryptography. The chain has no trusted intermediary
except the header bytes themselves, which any full node (or a second
explorer) reproduces.

## 2. The one stale sentence, and why it was NOT edited in place

`BRAND_ORIGIN.md` still says a cryptographic timestamp "remains [an]
owner action by design" — true when it was committed, half-stale
since the receipt landed and was upgraded. The file was NOT edited:
the Bitcoin anchor makes the anchored bytes immutable by design —
any edit orphans the anchor this whole record just verified. The
editable surfaces carry the truth instead: `docs/BRANDING.md`
section 4.4 now states the anchor (the block, the hash, the pinned
digest, the immutability law, and the signature/timestamp division
of proof), and this record holds the live verification.

## 3. The one owner action that remains

The GPG-signed tag `zyntralium-origin-2026-12-17` does not exist on
the remote (121 tags read live; none matches). Creating it requires
the owner's signing subkey — a working session carries no secret
key, and the provenance design is correct to demand it. The command
sequence stays the documented one: `git tag -s
zyntralium-origin-2026-12-17 -m "zyntralium brand origin declaration"
&& git push origin zyntralium-origin-2026-12-17`. Until then, the
origin record's time-binding rests on the Bitcoin anchor above,
which is verified and does not depend on the tag.

## 4. The verdict

**Real, end to end.** The declaration's bytes are pinned, the
receipt is the upgraded form, the attested digest is the block
header's own merkleroot, the header hashes to the published block
hash, the block dates 2026-12-17 — the chain seals with no gap a
gimmick could hide in. The logo signature verifies against the
pinned key. The signed tag is the one deliberate owner action left,
by the chain's own design.

## 5. Independent re-verification (2026-12-18, second session)

Every link was re-established from scratch, without reusing this
record's tooling:

- `sha256sum -c BRAND_ORIGIN.md.sha256sum` — green, same digest
  (`10e59f83...d99abba`).
- The receipt deserialized with python-opentimestamps 0.8.x and the
  op chain replayed op-by-op (`op(msg)` over every branch): 5 tips,
  1 bitcoin-attested — BitcoinBlockHeaderAttestation at height
  980558, commitment `7e6462b9...0834`.
- The block header re-fetched from a second source
  (blockchain.info raw block hex, first 80 bytes): merkleroot ==
  attested commitment, byte-for-byte; sha256d(header) byte-reversed
  == published block hash
  `00000000000000000000b42a5caed9ba...f09a49a88`; header timestamp
  1797520456 = 2026-12-17T15:14:16Z. (blockstream.info and
  mempool.space rawheader endpoints were flaky from this seat — the
  third explorer answered; the cryptographic checks are the proof,
  the explorer is only the byte source.)
- The anchor commit `8c10da33` ("provenance: anchor BRAND_ORIGIN.md
  to Bitcoin block 980558") read from the GitHub API:
  `verification.verified = true`, reason `valid` — GitHub's own GPG
  verification against the maintainer key.
- The logo detached signature re-verified locally (`gpg --verify` on
  the imported `assets/gpg/maintainer-9877FF11433117A3.asc`): Good
  signature; the fingerprint matches the README pin.
- `.gitignore` re-read: `*.bak` (line 19) and the explicit
  `BRAND_ORIGIN.md.ots.bak` rule (line 73) both present.
- The honest residual is unchanged and re-confirmed live: no
  `zyntralium-origin-2026-12-17` tag on the remote (`git ls-remote
  --tags` — absent); the signing subkey stays the owner's action.

Verdict stands, now double-seated: the provenance chain is real.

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
