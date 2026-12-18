<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-masterclass-elegance-1 — the status-surface elegance audit, the pin-privacy fact, and the nanosecond precision's third sample (2026-12-18)

Task: (a) verify, honestly, that the nanosecond precision is real and
not a gimmick — again; (b) take the owner's zylaxion `status --verbose`
output (and the analysis riding it) as the reference for what a
masterclass status surface should carry, apply what FITS this estate,
and refuse what does not — the mandate is masterclass LTS simple, no
over-engineering.

## 1. The nanosecond precision: third sample, same verdict

The two prior seats (the 2026-12-18 harness census and its independent
re-verification, both on record in
`NIGHT_MASTER_INFRA_1A_NANOSECONDS_PROOF_2026-12-18.md`) are joined by
a fresh sample from the same persisted harness on this session's
sandbox (kernel 5.10.134, KVM guest):

- `CLOCK_MONOTONIC` (the `monotonic_ns()` clock): 5,000,000 reads,
  0 back-steps, minimum delta 21 ns, 99.9905 percent of nonzero deltas
  sub-microsecond, and 0.0000 percent of nonzero deltas divisible by
  1000 — where a microsecond-quantized clock scores exactly 100
  percent on that last probe.
- `CLOCK_REALTIME` (the `wall_now_ns()` clock): 5,000,000 reads,
  0 back-steps, minimum 21 ns, 99.9952 percent sub-microsecond,
  0.0000 percent us-divisible.
- Cross-clock agreement over a 50 ms sleep: |diff| 41 ns — AGREE.

Three samples across three sessions, same harness, same verdict: the
clocks are nanosecond-granular, not microsecond-quantized wrappers.
The code link (u64 conversion, the zero sentinel, the consumers that
depend on the granularity) was proven in the 1a record and is
unchanged — no code edit this task touches it, because none is
needed. This is the peak the mandate asks for: re-proven, not
re-built.

## 2. The zylaxion lessons, mapped seat by seat

The zylaxion reference output carries six teachable properties. Each
one judged against what this estate already does — the honest
outcome: four are already covered (some exceed the reference), one is
refuted by kernel construction, one is refused on cost.

1. **Kernel verified-supported.** Covered: `doctor` answers the bpf
   syscall pair per machine, the dependency/distro matrix lives once
   in docs/KERNEL_COMPATIBILITY.md, and the CI battery boots the
   Alpine LTS 6.6 verified floor on every push.
2. **Pin inventory, per-pin, not just a count.** Covered at the
   estate level: the CI battery's census seat enumerates the pinned
   set verbatim (`PIN-DIR /sys/fs/bpf/zyntralium holds [...]` — all
   52 names, live in the run logs), the verifier ledgers name every
   map the bytes own, and `recover` owns the orphan-lane hygiene.
   Porting a per-pin listing into the `status` render would churn the
   byte-stable output contract (the JSON census, the wording
   watchlist, the display tests) to re-print names the estate already
   publishes — refused on cost, the mandate's own call.
3. **Pin permissions — the telemetry side-channel.** REFUTED BY THE
   KERNEL: bpffs creates every pinned object owner-only. The kernel's
   own pin path (kernel/bpf/inode.c, `bpf_obj_pin_user`) computes
   `mode = S_IFREG | ((S_IRUSR | S_IWUSR) & ~current_umask())` — a
   pinned map is `root:root 0600`, its contents readable by root
   alone, and `bpftool map dump pinned ...` from any other account
   fails with EACCES. The umask can only narrow, never widen. The CLI
   matches at its own layer (`ensure_root()` gates every
   map-touching command). The estate's docs did NOT state this fact
   anywhere — the zylaxion analysis's one live gift — so
   docs/USAGE.md section 3 now carries it, including the honest
   boundary (the pin directory is listable at the apply's default
   0755; the names are public knowledge; the telemetry inside is the
   private part).
4. **"100 = the compiled default" self-naming.** Exceeded: the
   estate's binary names its own verifier mass (the Z30
   `verdict_bound` publication — the binary prints the shipped bytes'
   census), which is the same idea at a deeper layer.
5. **Telemetry window ("since when")**. Partially covered, honestly
   refused for the rest: `status` rows are cumulative for the
   lifetime of the LIMIT (docs/USAGE.md rule 9 documents the
   semantics), and a `--during` row carries its lifetime line. A
   since-when anchor for plain rows would need a new kernel map field
   — a schema bump (v31) with its census, ledger, and test estate —
   for a fact the row semantics already bound. Refused on cost; the
   semantics are documented, which is the simple-LTS answer.
6. **Formatted introspection (a --dump-control lane).** Exceeded:
   `--print-json` already gives the machine-readable document (the
   USAGE sample carries the full shape), `eagle-eyes --depth` gives
   the one-shot human report, and the introspection hint pattern the
   zylaxion analysis praised is already the estate's own contract.

## 3. What changed

- docs/USAGE.md section 3: the pin-privacy fact (the kernel's owner-
  only pin creation, the CLI's root gate, the listable-names
  boundary). Docs-only; no byte that ships changes.
- This record + the audit index row.

No source, no schema, no workflow bytes changed — the surface audit
found the estate already peak on four of six seats, one seat refuted
by the kernel itself, and one seat refused on the maintenance-cost
mandate. The CI re-proves the tree unchanged in behavior.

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
