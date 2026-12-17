# night-frontier-Z28 landing audit — the dual-builder bit-identity witness (D28)

<!-- SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ) -->
<!-- SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial -->

Date: 2026-12-16 (the landing seat's day; UTC timestamps in the runs
below). Rung: the owner's approved frontier ladder, Rung E — the
dual-builder bit-identity witness, the stored trigger fired early by
the owner's approval to deepen the project's quality.

## The ask (the owner's words, in English translation, answered)

"The D4 reproducible lane runs on tags — but with one builder. The
residual: two independent build environments (a different base
distro, a different host) producing byte-identical objects,
witnessed and archived per release. Closing the single-builder
trust hole." — Answered whole: the two builders, the different
base distro, the byte-identity verdict, the per-run archive, and
the trust hole closed with a rootless gate that pins the law to
the tree — plus the prerequisite the ask could not have known it
needed: the build was PATH-DEPENDENT (the shipped objects' DWARF
carried the writer's desktop comp_dir), and the landing made path
independence a law before the witness could mean anything.

## What landed (the tree delta)

- `build/flags.rs` — the path-independence law: the canonical remap
  trio (workspace, cargo home, nightly sysroot, resolved live
  through rustup), the forced set extended onto BOTH rustflags
  routes (the no-channel route now composes the full set explicitly
  on the 0x1F channel), plus the leak-shape unit tests that pin the
  law.
- `build.rs` — the nested invocation composes the roots and hands
  them to the forced merge.
- `ebpf-prebuilt/` — the refreshed lane (the one-writer flow, the
  validated pipeline, on the landing seat with the pinned toolchain
  installed ad hoc): the two objects and the manifest's object pins
  re-written. The tree pin is UNCHANGED (no ebpf/ source was touched)
  — the same tree now produces canonical objects.
- `.github/workflows/dualbuilder.yml` — the witness lane: builder A
  (the estate runner image) and builder B (debian:trixie container on
  a separate VM), each running the VALIDATED PIPELINE (the one-writer
  invocation at the repo root, no env rustflags — see the follow-up
  section), the verdict job (cross-builder cmp + the manifest
  blake3 tie + the archived witness record), per push.
- `.github/workflows/ci.yml` — the ebpf-host direct build carries
  the full flag set + the remap trio (the third builder in the
  lockstep; also closes the latent no-BTF flag-shape drift), and the
  check job carries the build-script unit tests row (the dead tier,
  executed).
- `scripts/supermassive/verifier-dualbuild-ledger.json` +
  `verifier-dualbuild-gate.py` — the pinned law and its rootless
  gate (assert + a seven-row self-test firmware matrix).
- `scripts/ci/supermassive-init.sh` — the gate rides the verifier
  battery beside the Z18/Z20/Z23/Z25/Z26 gates.
- `scripts/supermassive/harness-sensitivity-census.py` — the catalog
  grows to nine (L5: a canonical root renamed behind the tree's
  back, killed by the dualbuild gate's own red line) — the Z27
  growth law's first exercise.
- The docs set: this audit, the research record
  (docs/research/NIGHT_Z28_DUAL_BUILDER_BIT_IDENTITY.md), the
  INNOVATIONS.md section, the census doc's catalog row, the
  claims seat, the README rows, docs/README.md's index rows, the
  changelog row.

## The census record (the honest split)

What the seat proved LIVE on landing day (the toolchain pins
installed ad hoc: rustup 1.98.1 + nightly-2026-09-18 + rust-src,
bpf-linker 0.11.1, b3sum 1.8.7):

- The validated pipeline (`cargo build --release --locked --features
  ebpf`) ran clean with the remap law live, on the no-channel route.
- The refreshed objects' comp_dirs are the canonical twins — all
  five DW_AT_comp_dir values across both objects (the crate, the two
  aya registry roots, core, compiler-builtins); a strings scan for
  absolute-path leaks across both objects finds NONE.
- The section census old-lane vs new-lane: `.text` and every program
  section and every executable relocation byte-identical — the
  change touched exactly the path-carrying debug data and nothing
  executable.
- The shape censuses hold on the refreshed objects (Z14 subprogram,
  Z18 atomic — the .text shape is pinned and unchanged); the clamp,
  theorem, engine, sampler ledger gates green; the parity gate green
  on the refreshed manifest.
- The dualbuild gate: assert green on the tree; the firmware matrix
  7/7 (the clean fixture green, six drift classes red by name).
- The census (ledgers tier): 5/5 kills — L5's kill line is the
  dualbuild gate's own red line.
- The build-script unit tests: 37 tests, all green — compiled with
  `rustc --edition 2024 --test build.rs` and run explicitly, because
  the landing also PROVED cargo test never runs them.
- The unit battery: 1243 + 74 tests green under the debug profile.

What only CI can prove (named as CI's, the seat-class residual):

- The battery tier of the census (the four engine-law mutants) and
  the LIVE witness: builder A vs builder B in two environments, and
  both tied to the committed lane's manifest pins — the supermassive
  lane's own green runs are the proof, per push.
- The e2e boots on the three kernels loading the refreshed objects
  (the BTF parse path, proven live per push).

## The landing's own catches (the out-hunt, honest)

1. The shipped objects' DWARF carried the writer's desktop comp_dir —
   the build was path-dependent; the dual-builder claim was unprovable
   before this landing canonicalized the roots.
2. The build-script unit test tier was dead code — cargo test never
   runs it (probe-proven); the pins were honest code no lane executed.
   Now a ci.yml row runs all of them per push.
3. ci.yml's ebpf-host smoke build was a third flag shape (no
   debuginfo, no BTF — the env shadowed the config's full list). The
   line now carries the lane's full set: every builder in the tree is
   one law.

## The residuals (honest)

- The hosted-fleet boundary: image + distro + libc + filesystem + VM
  instance, not silicon — the owner's own hardware is the reopen
  lever (the realnet builder leg).
- D4's flagship-binary lane still proves two-host same-image
  identity; widening it to a different-distro leg is the priced
  follow-up lane.
- The remap trio covers the four KNOWN comp_dir classes; an
  unforeseen leak class would surface as a red witness verdict, not
  a silent pass.

## The first CI outing's catch (the lane tie, red and real)

The witness's first live outing answered one law green and one
red — the red being the witness's own teeth working. The
cross-builder cmp PASSED (Ubuntu 26.04.1 vs Debian GNU/Linux 13:
both objects byte-identical — the rung's core claim proven on the
very first run), but the committed-lane tie went RED: the CI
builders' inline flag compositions produced bytes that did not
equal the refreshed lane's. The seat reproduced and named the
mechanism: the validated pipeline's nested build inherits the
ROOT crate's effective rustflags through the build-script
environment (cargo exports CARGO_ENCODED_RUSTFLAGS to build.rs;
the root config's "-C codegen-units=1 -D warnings" rides through
the strip/force machinery into the nested build), so the lane's
bytes carry the root's codegen-units=1 — a flag no standalone
inline composition carries (the seat proved it empirically:
reproducing the inherited channel reproduces the lane's limiter
byte-for-byte). The fix is constructional, not a flag copy: the
witness legs now run THE VALIDATED PIPELINE ITSELF — the same
`cargo build --release --locked --features ebpf` at the repo root
with no env rustflags that the one-writer flow runs — so the lane
and the witness are the same construction and the tie is a
same-construction fact. The follow-up also carries the two
container-seat lessons (the missing sudo for the harden-dns
composite, the HOME=/root pin against rustup's euid guard, gcc
for the build scripts' cc probes) and the wholesale gate's own
catch of the tab-damage the landing's edit tool did to the
battery row.

## The verify path (anyone's machine)

- Rootless, no toolchain: `python3
  scripts/supermassive/verifier-dualbuild-gate.py --assert` (the
  law), `--self-test` (the gate's own firmware matrix), then
  `python3 scripts/supermassive/harness-sensitivity-census.py
  --tier ledgers` (the census's L5 mutant kills the gate's vacuity).
- The witness, live: the `dualbuilder.yml` run on any push — the
  D28 VERDICT line with both seats' provenance and every digest.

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
