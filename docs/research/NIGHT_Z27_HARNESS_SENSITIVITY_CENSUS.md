# night-frontier-Z27 — the harness-sensitivity census (D27): the battery's own teeth, counted

SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

The hole this rung closes is the one failure class every
instrument in the estate is structurally blind to: itself. The
whole trust story — the rootless pin battery, the ledger and
shape gates, the kani theorems, the live probes — rests on
harnesses that answer green or red, and no instrument among them
can answer the question that matters most about a harness: CAN it
go red? The vacuous harness — always green because nothing ever
checked — is the failure mode the academic literature on
mutation testing exists for, and no eBPF project in the wild
ships a census that proves its own verification battery
non-vacuous. Z20 proved no one can build this engine cheaper; D24
made the instrument price its own weight; this rung is D24 raised
one tier: the instruments prove their own teeth.

The claim, stated plainly: **every seeded fault in the pinned
catalog below is caught — the battery answers red per fault, and
a fault that survives is a census failure, not a pass.** The
census is the one instrument whose green verdict means "the other
instruments can be red."

## The mechanism

`scripts/supermassive/harness-sensitivity-census.py` seeds one
controlled fault at a time into a REAL law file, runs the
instrument that owns that law, and requires it to go red. The
engine is deliberately boring: byte-exact anchors, exact
replacement text, subprocess verdicts, sha256 restoration proofs.
No AST rewriting, no fuzzing, no magic — every row of the catalog
is readable by hand, which is the point: a census nobody can read
is a census nobody can trust.

Six fail-closed laws, each one testable in the firmware matrix
(`--self-test`, six rows, rootless, no repo file touched):

1. **Baseline-first.** Every distinct instrument runs once CLEAN
   before any fault is seeded and must answer green. A red
   baseline skips that instrument's mutants — kills against a
   red battery prove nothing — and the census verdict is red.
2. **Anchor-uniqueness.** Every mutant names an exact byte anchor
   that must appear exactly once in the target file. Zero matches
   (the tree drifted) aborts loudly; two matches (the anchor
   rotted) aborts loudly. The census never guesses, never
   patches the anchor, never skips quietly.
3. **Byte-identical restoration.** Original bytes are held in
   memory, restored after every mutant, and re-read: the sha256
   must match. A belt-over-suspenders loop puts every file back
   even on abort paths, and the post-run integrity walk re-proves
   every touched file against the startup snapshot.
4. **Kill-with-evidence.** A kill is not an exit code alone: the
   census prints the killer's own first red line — the gate's FAIL
   text, the pin's panic, the census's mismatch row — so the
   record shows the teeth.
5. **Timeout discipline.** Every instrument runs under its own
   timeout (the wedge-guard law, one tier over): a wedged run is
   a red TIMEOUT row, never a silent hang, never the job's cap
   kill.
6. **Kill attribution.** A red exit code is only a KILL when the
   instrument went red. A mutant that breaks the build never
   reaches its instrument — the compiler killed it — and the
   census classifies it UNVIABLE with the compiler's own line in
   the record, counts it as an error, never as a kill, and goes
   red. Without this law a non-compiling catalog could print a
   full count no instrument earned, which is the exact gimmick
   the census exists to refuse.

The SURVIVOR verdict is the census's whole reason to exist: a
fault the battery still passes is reported by name and fails the
run. That verdict is a real finding about the battery, and the
lane goes red on it deliberately — the census cannot be green
while the estate is vacuous. (Proven on day one, on the census's
own battery: the first full-tier CI outing returned 7 of 8 — R2's
boundary pin passed the seeded off-by-one because its data never
reached the equality edge (total 950 scales the compare
strictly), the lane went red by name, and the follow-up re-armed
the pin with total 1000, where the > mutant reads one bucket past
the completing edge.)

## The pinned catalog (nine seeded faults, two tiers)

Eight rows landed with the census (night-frontier-Z27); the ninth
(L5, the dual-build ledger gate's own tooth) joined with
night-frontier-Z28 — the growth law's first exercise: a mutant
added is a review event that ships with the docs in the same
commit. The Z27 landing's records below keep their eight-count
shape (the historical verdicts); the live census record from Z28 on
is `9 of 9`.

### Tier ledgers — the proof layer's own instruments (rootless, pure Python + pyelftools)

| ID | Seeded fault | Target | Caught by |
|----|--------------|--------|-----------|
| L1-clamp-ledger-row-renamed | a theorem harness row renamed behind the tree's back | `verifier-clamp-ledger.json` | `verifier-clamp-gate.py --assert` — the lockstep law (D26): "ledger row '…' names no harness in the family's files" |
| L2-theorem-census-row-dropped | one of the six verdict layers deleted from the census (valid JSON, five rows) | `verifier-theorem-ledger.json` | `verifier-theorem-gate.py --assert` — the schema census (D20): "part_b.layers must carry exactly 6 rows … got 5" |
| L3-atomic-population-drifted | a pinned BPF_ATOMIC population bumped by one site | `verifier-atomic-shape.json` | `verifier-atomic-census.py --assert` — the ratchet (D18): "atomic_add sites 13 != pinned 14" |
| L4-subprogram-sites-drifted | a pinned b2b call-site count bumped by one site | `verifier-subprogram-shape.json` | `verifier-subprogram-census.py --assert` — the callee ratchet (D11): "b2b call sites 15 != pinned 16" |
| L5-canonical-root-drifted (the Z28 row) | a canonical remap root renamed behind the tree's back | `verifier-dualbuild-ledger.json` | `verifier-dualbuild-gate.py --assert` — the D28 lockstep: "FAIL: dual-build gate: remap-home — CANONICAL_CARGO_HOME does not define the ledger's \"/zyntralium/registry\"" |

### Tier battery — the engine law layer (cargo, the musl lane's own battery shape)

| ID | Seeded fault | Target | Caught by |
|----|--------------|--------|-----------|
| R1-clz-bucket-edge-shifted | the histogram ladder's rung-10 boundary shifted one bit (`1 << 10` → `1 << 11`) | `ebpf/src/hist.rs` | the `size_bucket_is_ilog2` pin — a 1500-byte packet lands one bucket low |
| R2-quantile-bound-off-by-one | the quantile read's completing-edge `>=` weakened to `>` | `src/ebpf/limiter/hist.rs` | the `quantile_read_is_exact_at_the_boundary` pin — the 950/1000 edge reads one bucket high |
| R3-footer-peak-columns-swapped | the footer's `dl \| ul` peak pair swapped | `src/ebpf/render/footer_grip.rs` | the `rate_columns_divide_by_the_measured_span_not_the_cadence` pin — the ordered pair reads the figures backwards |
| R4-sanitize-bidi-guard-narrowed | the Trojan-Source guard arm narrowed (`0x202A..=0x202E` → `..=0x202D`) | `src/output/sanitize.rs` | the `test_sanitize_comm_replaces_every_bidi_format_char` pin — an RLO walks past the gate |

The two tiers answer the owner's four named fault classes with
real, behavioral mutants — a boundary shifted one bit, an
off-by-one at a pinned edge, a column pair swapped, a guard arm
narrowed — plus four fault classes in the proof layer's own
records. Every target is a REAL law file the estate ships; every
killer is the instrument CI actually runs.

## Where it runs (the night-fly-1 law: per-push, never scheduled)

- **The live census, both tiers:** supermassive.yml's
  `sensitivity-census` job — rootless on the hosted runner, the
  ci.yml musl lane's own toolchain recipe (the 1.98.1 pin, the
  dated eBPF nightly, the prebuilt bpf-linker, the musl target),
  one warm-up battery build, then per-mutant incremental
  rebuilds. The cache restores the musl lane's target dir first
  (restore-keys chain, same RUSTFLAGS), and the ledger tier
  needs only pyelftools over the shipped objects. Cap 15, the
  estate ceiling — a strict subset of the musl lane's own
  15-minute green plus the census loop.
- **The engine's own laws:** ci.yml's check job runs
  `--self-test` beside the v1..v4 harness self-tests — the
  firmware matrix (kill, survivor, anchor, baseline, timeout,
  kill attribution),
  rootless, seconds.
- **The ship lane:** the job rides `Dragon Guard - Supermassive`
  on every push to a `night-*` slot branch, so pr-ship's floor
  check waits for it like every other lane — a vacuous battery
  can never merge a red past the census again.

## The census record

The verdict line is the record: `CENSUS (ledgers+battery): the
battery catches 8 of 8 seeded faults`, printed with every kill's
own red line and the restoration proof, one per push in the
supermassive lane's log. A fault the battery passes is a SURVIVOR
and fails the lane; a fault that breaks the build is UNVIABLE and
fails the lane the same way — the kill count only ever counts
instruments that went red. The ledger tier's 4/4 was proven in-seat
on the landing day (2026-12-16) — the four instruments green at
baseline, four real mutations applied to the committed records,
four deterministic kills, every file restored byte-identical. The
battery tier's kills are the supermassive lane's own green runs;
the landing audit (2026-12-16) carries the seat/table with the
honest split.

## The growth law

The catalog is the pinned census, exactly like a kani ledger: a
mutant added, edited, or retired is a review event that ships
with this doc and the audit in the same commit. The catalog's
size is not a score — eight well-chosen faults with named
killers beat eighty mechanical ones — and the law for growing
it is the clamp ledger's own: a new mutant is a review event,
never a silent pass.

## The honest boundary (and the reopen levers)

- **The kani family's solver tier is covered indirectly.** The
  census mutates the theorem STATEMENTS' records (the ledgers,
  L1/L2) and holds the gates that pin them, but it does not seed
  faults inside kani harness bodies and re-run the solver — a
  solver round costs minutes per mutant, and the night-fly-1
  ceiling has no room for it per-push. Reopen lever: a
  solver-fast generation (the Z12 lemma-decomposition wave
  continuing), or a proofs-lane census tier the 15-minute
  ceiling admits.
- **The firmware tier is the engine's own laws, not the tree's.**
  `--self-test` proves the census ENGINE on a synthetic law file;
  the live tiers prove the tree. Both run per-push; neither
  substitutes for the other.
- **Mutation coverage is not code coverage.** The census names
  eight fault classes across eight instruments and both tiers of
  the verification estate; it makes no for-all claim over every
  possible fault. What it does claim is sharp: none of these
  eight instruments is vacuous today, and the day one goes
  toothless, the lane goes red.

## Why never-done

Because the instrument that verifies the instruments is the one
piece of meta no shipping project wants to pay for — it guards
no feature, closes no bug, and burns runner minutes on faults
nobody made. The estate pays it anyway because its entire IP
line is proof depth, and "our verification is itself verified"
is the only sentence that makes every other sentence in
INNOVATIONS.md worth a buyer's diligence time.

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
