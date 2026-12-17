<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
-->
<!-- SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial -->

# NIGHT-Z21: The Proof-Carrying Release — the record

The working record of night-frontier-Z21 (D21, the proof-carrying
release): what the rung claims, the chain it closes, the calibration
that makes the claim trustworthy, and the honest boundary it carries.
The ledger entry ([INNOVATIONS.md](../INNOVATIONS.md), D21) is the map;
this file is the record behind it. The build-time law lives in
[build/proof_pack.rs](../../build/proof_pack.rs); the runtime law in
[src/info/proof_pack.rs](../../src/info/proof_pack.rs); the battery
probe in
[verifier-proof-pack-test.py](../../scripts/supermassive/verifier-proof-pack-test.py).

## The hole this rung closes

The sig ladder (night-signature-advanced-1) already stamps build-time
digests of the eBPF objects (D4, night-depth-hardening-Z2). The
release, however, carried no PROOF: the census pins (Z13 subprogram,
Z18 atomicity), the ordering pins (Z19), the verifier budget ledger
(Z9), and the theorem ledger (Z20) lived only in the repo. A binary on
a user's machine carried no evidence, and a pack shipped beside it (if
it shipped at all) carried no seal — a pack edited after the build was
indistinguishable from the pack the build saw. "Open source bisa
dipelajari, license untuk jadi produk" becomes "bukti ikut kirim sama
binary" only when the binary itself answers for the pack.

The chain, closed end to end:

```
CI verifies the theorems (proofs lane + supermassive verifier battery)
  -> the certified pack is committed (scripts/supermassive/, 5 JSONs)
  -> the build seals the pack's bytes (ZYNTRALIUM_PROOF_PACK, blake3)
  -> the release tarball carries proof-pack/ (5 members + tripwires)
  -> AT RUNTIME `zyntralium sig` D4 re-verifies the pack against the seal
```

## The canonical digest law (one law, three homes)

Over the five pack members, in the fixed order (atomic, budget,
ordering, subprogram, theorem), for each member:

```
blake3( u16le name-length || name bytes || u64le content-length || content )
```

concatenated, one final blake3. The length framing makes the
concatenation unambiguous — no member's content can impersonate the
next member's header (the adversarial-content unit test pins this on
the lookalike input). The law lives in three trees, all recomputing
the same bytes:

- [build/proof_pack.rs](../../build/proof_pack.rs) — the stamp side
  (`ZYNTRALIUM_PROOF_PACK` via `cargo:rustc-env`, std-only blake3,
  `rerun-if-changed` on every member: a census row edit is a rebuild,
  never a stale stamp);
- [src/info/proof_pack.rs](../../src/info/proof_pack.rs) — the runtime
  side (the `sig` ladder's D4 row calls it); and
- [verifier-proof-pack-test.py](../../scripts/supermassive/verifier-proof-pack-test.py)
  — the battery probe's INDEPENDENT recomputation, so the probe checks
  the binary's claim against the pack on disk from the opposite side.

A member list that drifts between trees fails loudly (the absence
case), never silently — the mirror is guarded by the probe's member
walk and the release lane's member tripwire.

## The runtime resolution order (stated, no silent fallback)

1. the release layout — `proof-pack/` beside the executable (the
   tarball ships one);
2. the checkout layout — `scripts/supermassive/` under the directory
   that owns it, walking up at most four levels (a test tree's binary
   sits three target directories deep; a release install sits at its
   own root).

Every failure names the path it could not verify: a missing member
(`the release carries an incomplete pack`), a digest drift (`the
evidence beside this binary is not the evidence its build certified`,
both digests named), no pack at all (the two layouts listed). Missing
build stamp fails closed at the row (`no build-time proof-pack stamp —
fail-closed`), the estate's build-stamp convention. The pack is repo
evidence, not eBPF evidence: the row rides no feature gate, so a
dormant build carries the same proofs a source-built one does.

## The release lane (the tarball amendment)

The flat-3 tarball invariant (the 2026-09-22 owner directive: the
zyntralium binary, LICENSE, and README.md) is amended, deliberately, in
the same commit as the D4 row that verifies this directory: the
fourth entry is `proof-pack/`, the five members. The tripwire now records the full
sorted listing (verified against real `tar -tzf` output, the directory
entry included) plus a second member-list tripwire (exactly the five
members, no more no less — a member added to the repo without this
lane fails here). The checksum sidecars (SHA-512 + BLAKE3 + SHAKE256)
cover the tarball as a whole; the pack inside carries its own seal
from the build.

## The calibration (why the claim is trustworthy)

All three cases were proven LIVE against the real binary, not in
prose:

1. **GREEN**: pristine pack re-verified; the binary's sealed digest
   equals the probe's independent recomputation (`sealed == recomputed`).
2. **TAMPER**: one budget row flipped on disk (142818 → 142819, the +1
   census shape) — the SAME binary answers `SIGNATURE: TAMPERED`, the
   D4 row naming both digests. A decorative stamp cannot tell an
   edited pack from a pristine one; this one must, and does.
3. **RESTORE**: the row restored — green again, no residue (a phase-3
   failure would mean the probe corrupted the guest's pack: a red,
   never a pass).

The unit tier carries the same walk in-process: `one_flipped_pack_byte_fails_by_name`
(the pristine twin + the in-memory flip), the adversarial-content
framing test, the absence test, and the build-side determinism/order
tests. The battery probe runs the same three phases in the VM, against
the binary the lane installed, with `python3-blake3` in the guest
rootfs (the pyelftools law: apt installs it whole, no pip).

## The honest boundary

This seal proves the pack's BYTES are the ones the build sealed — it
does not re-run the theorems. The solver verdicts stay the CI lanes'
own (the proofs workflow's harness matrix, the supermassive verifier
budget battery); this is the release-side binding of "the evidence I
carry is the evidence those lanes certified". A pack the CI never ran
is outside the claim, and the report says so by naming the file it
cannot find. The digest law is blake3 (the estate's checksum lane);
the framing is specified once (the build module's header) and
recomputed identically by all three homes — a future member added to
the pack is a review event on all three trees plus the release
tripwire, never a silent drift.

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
