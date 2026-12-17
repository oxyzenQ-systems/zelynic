# night-frontier-Z28 — the dual-builder bit-identity witness (D28)

<!-- SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ) -->
<!-- SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial -->

> The kernel bytes are a function of the tree and the pins alone.
> Two builders, two environments, one answer — and the shipped lane
> is that same answer.

## The hole

Every byte-level trust claim in the estate rode the single-builder
class. D4's reproducible lane proves the flagship BINARY rebuilds
byte-identically — but its two legs are two fresh VMs of the SAME
runner image: one builder, run twice. The prebuilt eBPF lane — the
kernel-resident bytes, the highest-stakes artifact the estate ships —
was written by one writer through one pipeline, and its parity gates
re-read the committed objects against the committed manifest: a
closed loop in which a compromised or drifted builder produces
internally-consistent bytes nothing in the tree can contradict. The
"modified build with no trace" class, one tier up — not a modified
binary, a modified BUILDER.

The concrete evidence the landing found first: the shipped objects'
DWARF still carried the writer's seat in `DW_AT_comp_dir` —
`/home/rezky/Desktop/labs-coding/freeze-lts/zyntralium/ebpf` for the
crate itself, `/home/rezky/.cargo/registry/...` for the aya
dependencies, `/home/rezky/.rustup/toolchains/...` for the build-std
core and compiler-builtins. Four leak classes, all absolute paths of
ONE machine. A build whose bytes depend on where it happened can
never be reproduced by a second builder at a second path — the
dual-builder claim was not merely unproven, it was UNPROVABLE until
the paths were canonicalized.

## The law: path independence (the space axis)

`build/flags.rs` now composes a canonical remap trio onto every
nested build of the validated pipeline — `--remap-path-prefix=<the
actual root>=<the canonical twin>` for the three leak roots:

| Root (actual, per builder) | Canonical twin (every builder) |
|---------------------------|--------------------------------|
| the workspace `ebpf/` dir | `/zyntralium/ebpf` |
| the cargo home (registry) | `/zyntralium/cargo-home` |
| the nightly rustc sysroot | `/zyntralium/rustc-sysroot` |

The sysroot is resolved live through rustup (`rustup run <pin> rustc
--print sysroot`), never guessed from a default — a relocated
RUSTUP_HOME would make a guessed prefix miss and the leak would
survive silently; the resolution hard-fails rather than guess. The
canonical twins are a fake root namespace no real path can collide
with, mutually non-prefixing, identical across every builder: the
space axis of reproducibility, the way SOURCE_DATE_EPOCH (D4's
lineage) is the time axis.

The trio rides BOTH rustflags delivery routes now. The env-shadow
route appends it to whatever survived the host-poison strip; the
no-channel route (the owner's bare root build) — which previously
fell through to `ebpf/.cargo/config.toml`'s static flags, which
cannot express a dynamic remap — now sets the full forced set (v3,
the BTF pair, the remap trio, `-Dwarnings`) explicitly on the 0x1F
channel. One law, every route: the nested build's emitted
`DW_AT_comp_dir` values are the canonical twins everywhere.

The flag CHANNEL, though, is the lane's own — and the first CI
outing caught the lesson the hard way: the validated pipeline's
nested build inherits the ROOT crate's effective rustflags through
the build-script environment (cargo exports `CARGO_ENCODED_
RUSTFLAGS` to build.rs, and the root config's `-C codegen-units=1
-D warnings` rides into the nested build through the strip/force
machinery), so the lane's bytes carry the root's codegen-units=1 —
and NO inline RUSTFLAGS composition (the natural shape for a
standalone builder) can ever equal it. The witness legs therefore
ride THE VALIDATED PIPELINE ITSELF — `cargo build --release
--locked --features ebpf` at the repo root with no env rustflags,
the one-writer invocation — so the lane and the witness are the
same construction, and the tie is a same-construction fact rather
than a flag-copying exercise. (The cross-environment half does not
need the pipeline to share: the first outing proved Ubuntu 26.04
and Debian trixie byte-identical on the inline composition too —
environment-independence held either way.)

The flag is the TOP-LEVEL `--remap-path-prefix` — not a `-C`
codegen option. The seat's first live run caught the compiler
rejecting the `-Cremap-path-prefix` spelling; the unit test pins the
correct form.

## The witness lane

`.github/workflows/dualbuilder.yml` — three jobs, every push (the
night-fly-1 law; no schedule), no shared cache (a cache would be a
third opinion about what "the inputs" are):

- **Builder A** — the estate's standard `ubuntu-26.04` runner
  image, running the validated pipeline (the one-writer invocation
  at the repo root).
- **Builder B** — a `debian:trixie` container on a separate runner
  VM: a different base distro, a different libc, a different
  filesystem layout, none of builder A's state — running the same
  one-writer invocation.
- **The verdict** — two fail-closed laws, per push:
  1. **Cross-builder identity**: `cmp` both objects leg A vs leg B,
     byte-for-byte. Two environments that never shared anything but
     the pins produced the same kernel bytes — the build is a pure
     function of the tree and the pins.
  2. **The committed-lane tie**: leg A's fresh objects' blake3
     (b3sum 1.8.7, the lane's own digest pin) must equal the
     committed `ebpf-prebuilt/manifest.toml` pins — the bytes the
     estate SHIPS are the bytes any builder with the pins produces.
     This kills the circularity of a parity gate that only ever
     re-reads its own committed objects.

  The verdict is archived per run: the witness record (both seats'
  provenance, every digest, the run and commit) uploads as the
  `dualbuild-witness` artifact — the per-release exhibit the rung
  asked for, carried per push.

## The gate (rootless, per-push, pinned)

`scripts/supermassive/verifier-dualbuild-gate.py --assert` asserts
the committed ledger (`scripts/supermassive/
verifier-dualbuild-ledger.json`) against the tree, fail-closed:

1. **The remap trio's home** — the ledger's three canonical roots
   must be exactly the constants `build/flags.rs` defines.
2. **The lockstep law** — both dual-builder legs' build lines AND
   ci.yml's ebpf-host direct-build line carry the trio: every
   builder that matters, one law.
3. **The witness's wiring** — the ledger's builder pair must match
   the workflow's actual jobs (A on the bare runner image, B in the
   Debian container).
4. **The witness's teeth** — the verdict job still carries the cmp,
   the manifest blake3 tie, and the witness archive upload, named on
   BOTH the ledger side and the workflow side.
5. **The twin-constant law** — the ledger's digest pin equals
   `refresh-prebuilt.sh`'s `B3SUM_VERSION`.
6. **The object set** — the ledger names exactly the two objects the
   lane ships.

`--self-test` is the firmware matrix: a synthetic tree under a temp
directory, seven rows — the clean fixture green, and six drift
classes each red by name (a canonical root renamed in flags.rs, a
witness leg losing the trio, the ebpf-host line losing the trio, the
builder pair drifting from the workflow, the digest pin drifting
between ledger and refresh script, the verdict losing its teeth).

The gate rides the verifier battery in `scripts/ci/
supermassive-init.sh` beside the Z18/Z20/Z23/Z25/Z26 gates, rootless.
The harness-sensitivity census's **L5 mutant** (`L5-canonical-root-
drifted`: a canonical root renamed in the ledger behind the tree's
back) kills it with its own red line — the Z27 growth law's first
exercise, and the census's guarantee that this gate is not vacuous.

## The landing's own catches (the out-hunt)

Two latent gaps the landing found and closed beyond the rung's ask:

1. **The build-script test tier was dead code.** `cargo test` never
   compiles or runs build script unit tests (proven with a probe
   crate on cargo 1.98.1 — no `unittests build.rs` binary ever
   appears), so the pins in `build.rs` and `build/flags.rs` — the
   host-poison leak shapes, the damaged-artifact self-heal, and now
   the canonical remap laws — were honest code no lane ever ran.
   ci.yml's check job now compiles `build.rs` with `rustc --edition
   2024 --test` and runs all 37 of them, rootless, per push.
2. **ci.yml's ebpf-host smoke build was a third flag shape.** Its
   inline `RUSTFLAGS="-D warnings -C target-cpu=v3"` shadowed
   `ebpf/.cargo/config.toml`'s full list, so that job's objects
   carried no debuginfo and no BTF — a flag shape nobody compared
   against the lane's. The line now carries the lane's full set plus
   the remap trio: every builder in the tree is one law.

## The refreshed lane (the honest one-writer record)

The remap changes the objects' bytes (the DWARF comp_dir strings and
everything derived from them), so the prebuilt lane was refreshed
through the validated pipeline — the one-writer flow, on the landing
seat, with the toolchain pins installed ad hoc. The section census
old-vs-new is the honesty proof of the change itself: `.text`, every
program section (`cgroup_skb/egress`, `cgroup_skb/ingress`,
`sockops`), `.maps`, `.symtab`, `.strtab`, `.debug_loc`,
`.debug_ranges`, `.debug_abbrev`, `.debug_frame`, and every
executable relocation are byte-identical — the change touched
exactly the path-carrying debug data (`.debug_str`, `.debug_line`,
`.BTF`) and nothing executable. The manifest's tree pin is
unchanged (no `ebpf/` source was touched): the SAME tree now
produces canonical objects, and the shape censuses (Z14 subprogram,
Z18 atomic) still hold on the refreshed bytes — the executable shape
is pinned and unchanged.

## The honest boundary

- Both builders ride GitHub's hosted runner fleet. The proven
  independence is image + distro + libc + filesystem + VM instance
  (and the whole software stack above them differs with the distro),
  not silicon or cloud-account diversity. The deeper tier — the
  owner's own hardware — is the named reopen lever: an on-prem
  builder leg joins this lane by the same contract when an
  enterprise diligence asks for it.
- The witness ties the two objects the lane ships today. The
  flagship binary's own cross-distro rebuild (the D4 lane, the full
  musl v3 build in two environments) is the open tier — D4 covers
  two-host same-image identity today; widening D4 to a
  different-distro leg is priced and named as the follow-up lane.
- The remap trio canonicalizes the three KNOWN leak roots (the
  census of the shipped objects found exactly four comp_dir shapes,
  all under those roots). An unforeseen leak class would surface as
  a red verdict, not a silent pass — the witness's teeth.
- BTF shrinks with canonical paths (the file tables carry the
  canonical strings; 33,539 -> 12,693 bytes on the limiter). The
  maps' BTF is still parsed (the e2e boots load the objects on
  three kernels per push; the shape censuses walk them) — the load
  path is proven live, not asserted.

## The verify path (anyone's machine)

- The law, rootless: `python3
  scripts/supermassive/verifier-dualbuild-gate.py --assert` (and
  `--self-test` for its firmware matrix).
- The whole battery, rootless: `python3
  scripts/supermassive/harness-sensitivity-census.py --tier ledgers`
  (the census's L5 mutant kills the gate's vacuity by name).
- The witness, live: the `dualbuilder.yml` run on any push — two
  builders, one verdict line: `D28 VERDICT: two independent builders,
  byte-identical objects, byte-identical to the shipped lane`.

## The census record

`CENSUS (ledgers+battery): the battery catches 9 of 9 seeded faults`
from this rung on (the catalog grew from eight to nine with L5 — the
Z27 growth law's first exercise: a mutant added is a review event
that ships with the docs in the same commit).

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
