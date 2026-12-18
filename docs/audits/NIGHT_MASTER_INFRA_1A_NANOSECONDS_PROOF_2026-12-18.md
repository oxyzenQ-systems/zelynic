<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# night-master-infra-1a — the nanosecond-precision verification (2026-12-18)

The owner's ask: verify the nanosecond precision completely — does
it genuinely work, or is it a gimmick? Proof demanded, 100 percent,
before any peak claim. This record is the honest answer at every
level the claim can be tested from a rootless seat, with the live
machine evidence.

## 1. The claim, split into its three testable levels

The nanosecond surface is one chain with three links, and a gimmick
can hide at any of them:

1. **The machine link** — does the Linux clock the code reads
   actually tick at nanosecond granularity, or is it a
   microsecond clock wearing nanosecond clothes?
2. **The code link** — does the conversion and its consumers
   preserve that granularity exactly (no truncation, no overflow,
   no invented precision)?
3. **The evidence link** — do the repo's committed proof layers
   and CI lanes actually bind the nanosecond semantics, or do they
   only decorate them?

## 2. The machine link — proven live, not a gimmick

The harness mirrored `src/ebpf/limiter/format.rs`'s
`monotonic_ns()` byte-for-byte at the C level — the identical
`clock_gettime(CLOCK_MONOTONIC)` vDSO path and the identical
`tv_sec * 1_000_000_000 + tv_nsec` u64 arithmetic — and took
2,000,000 successive reads on this seat:

| Metric | Measured |
|--------|----------|
| `clock_getres(CLOCK_MONOTONIC)` | 1 ns (0.000000001 s) |
| zero deltas (clock repeated) | 0 of 1,999,999 |
| minimum successive delta | **21 ns** |
| delta mode (histogram) | **23–24 ns** |
| sub-microsecond deltas NOT divisible by 1000 | **1,999,762 = 99.9881% of nonzero deltas** |
| mean read cost | 29.0 ns/read (vDSO) |

The decisive row is the last metric: a microsecond-quantized clock
makes every nonzero successive delta a multiple of 1000 — the
fraction of sub-microsecond non-multiples would be exactly 0
percent. Measured: 99.9881 percent, with deltas spread continuously
from 21 ns upward. The clock is genuinely nanosecond-granular.
Environment of record: TSC clocksource (available: tsc, kvm-clock),
Intel Xeon, kernel 5.10.134, KVM guest.

The eBPF side rides `bpf_ktime_get_ns` — the same kernel ktime in
nanoseconds, guaranteed by the helper's ABI on every kernel the
estate supports, and censused as a present rung in
`src/ebpf/helper_ladder.rs` (the attach floor's own verdict).

## 3. The code link — the arithmetic preserves the granularity

- **The conversion is exact.** The u64 product `(tv_sec as u64).saturating_mul(1_000_000_000) + (tv_nsec as u64)` is exact: tv_nsec is always < 1,000,000,000 by the syscall contract, and the u64 seconds-to-nanos product carries no overflow until tv_sec 18,446,744,073 — roughly 584 years of continuous uptime (the harness computed the bound) — and CLOCK_MONOTONIC counts from boot, not from the epoch, so the realistic margin is that whole span. `saturating_mul` is a guard that can never fire here, not a rounding step.
- **The failure sentinel is the fail-open direction.** A failed
  `clock_gettime` returns 0; every consumer treats 0 conservatively
  — the stamp protocol's ring census reads all windows as stale,
  the during-window math reports the window not started, the
  display surfaces read honest zeros — the same
  observability-independence posture the Z30 theorem layer proves
  for-all (the verdict never depends on the clock read succeeding).
- **The consumers use the granularity, not just the field width.**
  The splitmix64 group-id mixer hashes the full nanosecond word
  (the old `pid*1000 + nanos%1000` banding that collided same-pid
  groups is documented gone in `policy.rs`/`types.rs`); the zombie
  stamp protocol orders on monotonic nanoseconds; the rate ring's
  one-second windows compare raw ns; the parity lane replays
  OBSERVED nanosecond intervals through crossed stamps — a
  microsecond clock would make all four consumers measurably
  coarser, so the machine link's verdict propagates to them.

## 4. The evidence link — the committed proof layers bind it

- **night-frontier-Z30** (the certified nanosecond verdict):
  `scripts/supermassive/verifier-wcet-ledger.json` pinned today's
  numbers against the prose — enforce_dl **3094**, enforce_ul
  **3051** static instructions, the byte-exact census the docs
  claim. The fail-open theorem tier (D30), the static census and
  the WCET refusal (D31), and the ISA third seat (D32) ride the
  proofs crate and the supermassive lanes.
- **night-frontier-Z23/Z24**: the sampler-soundness theorems and
  the self-weight correction laws are proven over the same law
  bytes the kernel objects build — the nanosecond bookkeeping is
  machine-checked, not prose-checked.
- **The twin-parity lane**: the userspace twin replays the
  datapath's observed nanosecond intervals per event on both kernel
  envelopes (armed: 81/81 events certain, gray 0).
- **Today's push battery** (HEAD, 2026-12-18 06:25 UTC, read live
  from the Actions API): Proofs, Supermassive Verify, Dual-Builder
  Bit-Identity Witness, Miri, CI, Gate-keepers — all green on the
  exact tree this record audits.

## 5. The verdict and the honest boundary

**The nanosecond precision is real, at every level tested: the
clock is nanosecond-granular on the record seat, the arithmetic
preserves it exactly, the consumers depend on it, and the committed
proof layers bind the semantics.** Not a gimmick.

The boundaries the claim honestly carries:

- This was a rootless seat: the privileged eBPF runtime legs (the
  saturated-map fail-open battery, the policed-traffic A/B) were
  not re-run here — they are CI-proven on this exact tree (the
  supermassive lanes green today) and field-record-proven; a
  root seat reruns them via the documented battery scripts.
- `CLOCK_MONOTONIC` does not advance across suspend — the pinned
  residue PERFORMANCE.md already documents; wall-clock
  reconstruction is the display layer's separate, documented math.
- The clock's last-digit honesty is clocksource-dependent (TSC
  here); the measured granularity, not the field width, is the
  claim — and that is what was measured.

## Independent re-verification (2026-12-18, second session)

The machine link was re-established from scratch — a fresh C
harness written without reading this record's method first, 5,000,000
successive `clock_gettime` reads per clock, plus a second independent
observer (Python `time.monotonic_ns`, 200,000 deltas). Verdicts,
reproduced on the same KVM guest:

- `clock_getres(CLOCK_MONOTONIC)` = 1 ns; 0 backward steps in
  5,000,000 reads; min nonzero delta 21 ns, mean 29.6 ns; nonzero
  deltas divisible by 1000: 3 of 4,999,999 (0.0001%) — the
  microsecond-quantized discriminator scores ~100% on a gimmick
  clock, 0.0001% here.
- `clock_getres(CLOCK_REALTIME)` = 1 ns; 0 backward steps; min
  delta 21 ns; divisible-by-1000 share 0.0000%; 99.9926% of
  nonzero deltas sub-microsecond.
- Cross-clock agreement over a 50 ms sleep: 50,096,472 ns
  (monotonic) vs 50,096,417 ns (realtime) — 55 ns apart, confirming
  the two clocks measure the same elapsed time.
- Python observer: min delta 236 ns (slower read loop, same
  shape), divisible-by-1000 share 0.0000%, 99.02% sub-microsecond.
- Code link re-read directly: `src/ebpf/limiter/format.rs`
  `monotonic_ns()` is `clock_gettime(CLOCK_MONOTONIC)` with the
  exact `tv_sec * 1_000_000_000 + tv_nsec` u64 conversion — no
  quantization step exists to hide resolution;
  `src/ebpf/limiter/during.rs` `wall_now_ns()` rides
  `SystemTime::as_nanos()` (CLOCK_REALTIME, real ns fields on
  Linux).

The verdict stands unchanged and now double-seated: the nanosecond
precision is real kernel-provided resolution, not a padded
microsecond counter. The honest boundary is unchanged too — the
privileged BPF-side legs stay CI-proven (a rootless seat cannot
attach the probes).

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
