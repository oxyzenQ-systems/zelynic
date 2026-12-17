#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zyntralium is a Linux eBPF tool; no other OS is supported.
#
# NIGHT-hunt-35 (the owner's approved CI-budget call, the hunt-33 open
# item): the three root rig suites — reload-test.sh, crash-recovery-
# test.sh, race-condition-test.sh — join the battery on every leg.
# hunt-33 made every bash harness speak the engines' binary contract;
# this closes the other half of that integration: the rigs the owner
# runs with sudo on nightpc now prove the same things inside the
# guest, on the floor kernel (Alpine LTS 6.6) and the archive's latest, per
# leg, per libc. The one VM detail that shape needs: everything in this guest
# is a child of PID 1, which sits in the cgroupfs ROOT — and the
# resolver rightly refuses a root-catch-all target — so each rig
# moves itself into a dedicated zyntralium-rig-suite child cgroup first
# (the engines' own worker-move shape, verbatim), which is also
# exactly the sibling-cgroup contract those suites were designed
# around (NIGHT-hunt-32's loopback blob-server heal).
#
# The supermassive init (NIGHT-improve-31, the CI half; the kernel
# span + dynamic envelopes are NIGHT-improve-33): PID 1 inside the
# micro-VM booted by .github/workflows/supermassive.yml — the
# consolidation of the whole E2E estate. The retired pair — e2e.yml
# (the hosted-runner pipeline whose images no longer boot a 5.x
# kernel) and e2e-kernel-floor.yml (the probe-only micro-VM) — both
# live on here: the bring-up half of the pipeline runs on the runner
# (scripts/setup.sh --skip-heavy --musl, the exact owner-facing
# phase one, outside the VM because a low-specs guest cannot
# host a Rust toolchain build), and THIS script is the other half —
# the stresstest, from the lean prelude to the supermassive v1
# limiter matrix and the v2 survival battery, inside the resource
# envelope the job's profile DERIVES from the runner at boot time
# (NIGHT-improve-33, the owner's "cpu core, ram, etc don't set fixed
# let dynamic"; the minimum name itself is retired — NIGHT-blade-3
# renames the small envelope low): low specs = a quarter of the
# cores floored at 1 + an eighth of the RAM floored at 1024 MB;
# best specs = every core + three quarters of the RAM — the two
# ends of the machines zyntralium promises to run on, scaling
# with the runner era instead of pinning one). The kernel is the
# pair's other variable: the low leg boots the documented floor
# (Alpine linux-lts 6.6, the floor since night-before-newyear-1 retired
# impish 5.13 lane — docs/KERNEL_COMPATIBILITY.md), the best leg
# boots the archive's latest (resolved dynamically at run time),
# and the same userland (the ubuntu:22.04 container) serves both.
#
# NIGHT-blade-12: the envelope pair once crossed with the payload's
# libc ({low, best} x {gnu, musl}); night-dragon-maintenance-6
# collapsed the dimension to musl (the gnu packaging retired), so
# this init runs once per leg with the static payload at
# /opt/zyntralium/zyntralium. The rootfs assembly still writes
# /opt/zyntralium/PAYLOAD-FLAVOR ("musl") beside the binary, and the
# probe rows below name it, so the serial log always says which
# libc it proved (the frozen ubuntu:22.04 userland). A missing
# marker is a rootfs assembly bug and shows as "unknown" — visible
# in the verdict lines, never silent.
#
# Contract: one MASS-RESULT line per probe plus a final
# MASS-VERDICT line, all on the serial console (the workflow's
# Verdict step greps these sentinels; the VM cannot relay exit
# codes through qemu, the sentinel lines ARE the relay — the
# kernel-floor contract, kept verbatim). The battery inventory is
# canonical invocations only (the e2e house rule): the binary's -V
# + doctor, the engine self-test, then the full engines with
# --binary pinned — never a bespoke assertion that could drift
# from the harness the owner runs locally. NIGHT-hunt-35 adds the
# three root rig suites (reload, crash recovery, race condition)
# under the same rule — the local sudo battery and the CI battery
# are one battery now. Since NIGHT-approved-1 the micro-VM carries
# REAL EGRESS (qemu user-mode networking — the owner's
# architectural call), so v1's realnet lane RUNS: its own
# reachability probe and its honest SKIPs own the endpoint-down
# days, and the loopback matrix keeps carrying the limiter proof
# on the floor kernel beside it.
#
# PID-1 rules (the kernel-floor lessons, kept): no systemd here —
# this script owns every mount; it must NEVER exit without ending
# the VM, and the exit rides qemu's isa-debug-exit port device
# (reboot(2) poweroff silently no-ops in a direct-boot guest) —
# see guest_exit.
#
# The battery selector (night-T-1): the workflow builds ONE initramfs
# per kernel envelope and every CI shard boots it, naming its battery
# set on the kernel cmdline (zyntralium-batteries=engine|legacy|
# survival|rigs|desktop|verifier) — the wall clock of the lane belongs to the
# slowest SINGLE battery, never to the sum. The prelude below (kernel
# floor, surfaces, egress, payload probes) runs on EVERY boot, selector
# or not: every shard still proves the floor. No cmdline parameter =
# every battery, the canonical order, the pre-split behavior. Depth is
# never cut: the v1 desktop matrix runs WHOLE (it is one stateful
# sequence — baseline, policies, realnet lane, quota pair — by
# design), whole on its own shard (the nightly clock retired by the
# night-fly-1 law — the shard rides every push now).

set -u
export PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin

# Root-owned __pycache__ wall (night-cafe-1): this init runs as the
# guest's root and drives the python harnesses directly, so the export
# keeps every interpreter it spawns from writing repo-local bytecode
# (docs/MAINTENANCE.md, the pycache class). The in-file guard blocks
# stay the authoritative wall for the sudo-stripped env lanes.
export PYTHONDONTWRITEBYTECODE=1

FAILURES=0

note() {
        echo "MASS-RESULT: $1 — $2"
        if [ "$2" != "PASS" ]; then
                FAILURES=$((FAILURES + 1))
        fi
}

guest_exit() {
        # The serial drain (the 2026-10-28 e2e best-specs seat lesson,
        # the class fix): the final sentinel row's only drain window
        # is the gap between its echo and this exit — isa-debug-exit
        # ends the VM the instant the port write lands, and the
        # emulated 16550's TX shift is not guaranteed done by then
        # (the e2e seat lost the race with every leg green: vm.log
        # carried a verdict cut mid-word). Two seconds of quiet
        # before the port write buys the drain for the MASS- verdict
        # the same way.
        sleep 2
        # The deterministic VM exit (the kernel-floor run-4 lesson):
        # qemu's isa-debug-exit device ends the VM the moment one
        # byte lands on port 0xf4; /dev/port is the root-writable
        # port-I/O window (seek = the port number), and the written
        # value 0 makes qemu exit with status 1 — the rc the
        # workflow's boot step accepts as the guest's deliberate
        # exit, the MASS-* sentinel lines being the verdict.
        printf '\x00' | dd of=/dev/port bs=1 seek=244 count=1 2>/dev/null || true
        # Belts, in order: the raw poweroff syscall (if this guest
        # ever grows an ACPI S5 path), then the sleep loop (never
        # spin the runner's budget — the outer timeout owns the
        # last resort).
        python3 -c 'import os; os.sync(); os.reboot(os.LINUX_REBOOT_CMD_POWER_OFF)' 2>/dev/null || true
        while true; do sleep 60; done
}

Z=/opt/zyntralium
if ! cd "$Z"; then
        # A PID 1 must never plain-exit (the guest would panic-wedge):
        # exit through the port device with the verdict already naming
        # the failure.
        echo "MASS-VERDICT: FAIL (cannot cd $Z — rootfs assembly bug)"
        guest_exit
fi

# ── the kernel surfaces, before anything that needs them ──────────────
mount -t proc proc /proc
mount -t sysfs sysfs /sys
mount -t devtmpfs dev /dev
exec >/dev/console 2>&1
echo "MASS: init on $(uname -r)"

# The floor itself — the whole reason this VM exists. Numeric since
# NIGHT-improve-33: the low leg boots the documented floor (Alpine's
# linux-lts 6.6 LTS line since night-before-newyear-1, which retired
# the jammy 5.15 line), and the best leg boots the archive's latest
# (whatever the dynamic resolver found), so one check serves both
# ends of the span: uname -r's major.minor must sit at or above 6.6,
# the verified matrix's floor (docs/KERNEL_COMPATIBILITY.md).
kver=$(uname -r)
major=${kver%%.*}
minor=$(echo "$kver" | cut -d. -f2 | grep -oE '^[0-9]+' || echo 0)
if [ "${major:-0}" -gt 6 ] || { [ "${major:-0}" -eq 6 ] && [ "${minor:-0}" -ge 6 ]; }; then
        note "kernel $kver (the 6.6+ verified floor)" PASS
else
        note "kernel (uname -r = $kver, wanted >= 6.6)" FAIL
fi

# Everything the batteries need (PID 1 owns them all): tmpfs scratch
# (the engines' work dirs AND the /run/zyntralium lock), cgroup v2 (the
# limiter's cgroup mkdirs need no controllers), bpffs (the pin
# surface), devpts (the v2 pty batteries), loopback (the v1 loopback
# traffic lane — the realnet lane rides the egress block below).
if mount -t tmpfs tmp /tmp &&
        mount -t tmpfs run /run &&
        mkdir -p /sys/fs/cgroup /sys/fs/bpf /dev/pts &&
        mount -t cgroup2 none /sys/fs/cgroup &&
        mount -t bpf bpf /sys/fs/bpf &&
        mount -t devpts devpts /dev/pts &&
        ip link set lo up; then
        note "kernel surfaces (proc, sysfs, devtmpfs, cgroup2, bpffs, devpts, loopback)" PASS
else
        note "kernel surfaces" FAIL
fi

# ── the realnet lane's egress (NIGHT-approved-1, the owner's ──────
# architectural call) ────────────────────────────────────────────
# qemu's user-mode networking (SLIRP) attaches a virtio-net NIC
# with a deterministic static shape: guest 10.0.2.15/24, gateway
# 10.0.2.2, DNS 10.0.2.3 — no DHCP, no bridge, the runner's own
# egress NAT'd behind it. The bus layer (virtio, virtio_pci) is
# built into every kernel this guest boots — FALSE since the floor
# moved to Alpine's linux-lts 6.6 (night-before-newyear-1): Alpine
# builds the whole virtio stack as MODULES (the transport pair too,
# the kernel-matrix legs' lesson), so the chain must walk the
# dependency order e2e-init.sh proved on the same kernel: the
# transport (virtio_ring, virtio, the virtio_pci halves, virtio_pci)
# before the driver trio (failover.ko under net/core owns the very
# symbols net_failover.ko imports — run 37520041688's lesson), and
# tolerate the built-in heads, where no files exist and eth0 is born
# attached. The bring-up is outcome-judged: eth0 exists, is up,
# carries the default route, and the resolver points at SLIRP's DNS
# — everything past this row (the endpoint chain, the bands, the
# honest SKIPs) belongs to v1's own reachability probe, which
# waited for exactly this day.
KVER=$(uname -r)
KMOD="/lib/modules/$KVER/kernel"
for mod in drivers/virtio/virtio_ring drivers/virtio/virtio \
        drivers/virtio/virtio_pci_legacy_dev drivers/virtio/virtio_pci_modern_dev \
        drivers/virtio/virtio_pci net/core/failover drivers/net/net_failover \
        drivers/net/virtio_net; do
        f="$KMOD/$mod.ko"
        [ -f "$f" ] || continue
        insmod "$f" 2>/dev/null || true
done
if [ -e /sys/class/net/eth0 ] &&
        ip link set eth0 up &&
        ip addr add 10.0.2.15/24 dev eth0 &&
        ip route add default via 10.0.2.2 &&
        printf 'nameserver 10.0.2.3\n' >/etc/resolv.conf; then
        note "egress (SLIRP user-net, virtio-net 10.0.2.15 via 10.0.2.2)" PASS
else
        note "egress (virtio-net eth0 bring-up)" FAIL
fi

# ── the lean prelude: the binary runs, the bpf syscall answers ───────
# The payload flavor names itself in the probe rows (NIGHT-blade-12):
# the rootfs assembly wrote /opt/zyntralium/PAYLOAD-FLAVOR beside the
# binary this init is about to exercise. "unknown" means the marker
# never landed — a rootfs assembly bug, visible in the log, never
# silent; the probe's PASS/FAIL verdict rides the binary, not the
# marker.
FLAVOR="unknown"
if [ -r "$Z/PAYLOAD-FLAVOR" ]; then
        FLAVOR=$(tr -d '[:space:]' <"$Z/PAYLOAD-FLAVOR")
fi
echo "MASS: payload flavor: $FLAVOR"
if ./zyntralium -V >/dev/null 2>&1; then
        note "zyntralium -V ($FLAVOR payload + CPU match)" PASS
else
        note "zyntralium -V ($FLAVOR payload + CPU match)" FAIL
fi
if ./zyntralium doctor; then
        note "doctor (bpf syscall on the floor)" PASS
else
        note "doctor (bpf syscall on the floor)" FAIL
fi

# ── the battery selector (night-T-1's shard relay) ───────────────────
# The workflow's stage job builds ONE initramfs per kernel envelope;
# each CI shard boots the SAME initrd and names its battery set on
# the kernel cmdline (zyntralium-batteries=), read here from
# /proc/cmdline — the selector rides the boot, never the image. No
# parameter (the local /init shape) means every battery, the
# canonical order, byte-for-byte the pre-split behavior. An unknown
# value fails LOUDLY (a red row) and falls back to all — a selector
# typo can never silently shallow a leg.
BATTERIES="all"
# /proc/cmdline is ONE newline-less line: read it whole, then split
# it here (the e2e init's run-42889381702 lessons: a bare `while
# read` drops the newline-less final line, and even rescued it puts
# the WHOLE line into a single variable - the case never matches).
# The unquoted expansion is the word split; SC2086 is the intent.
CMDLINE=$(cat /proc/cmdline)
# shellcheck disable=SC2086
for word in $CMDLINE; do
        case "$word" in
        zyntralium-batteries=*) BATTERIES=${word#zyntralium-batteries=} ;;
        esac
done
case "$BATTERIES" in
engine | legacy | survival | rigs | desktop | verifier | all) ;;
*)
        note "battery selector '$BATTERIES' (wanted engine|legacy|survival|rigs|desktop|verifier|all)" FAIL
        BATTERIES="all"
        ;;
esac
echo "MASS: battery selector: $BATTERIES"

# The engine smoke (rootless, canonical) — the harness itself is
# sound inside this userland before either full battery runs.
case "$BATTERIES" in
engine | all)
        if python3 scripts/supermassive/supermassive-test.py --self-test; then
                note "supermassive engine self-test" PASS
        else
                note "supermassive engine self-test" FAIL
        fi

        # v3's engine smoke (NIGHT-improve-34): the container depth harness is
        # sound — v1 importable, the shared lib surface present, v3's grammar
        # tables populated. Runs before the full container depth battery.
        if python3 scripts/supermassive/supermassive-test-v3.py --self-test; then
                note "supermassive v3 engine self-test" PASS
        else
                note "supermassive v3 engine self-test" FAIL
        fi

        # v4's engine smoke (NIGHT-improve-35): the CLI depth harness is sound
        # — v1 importable, the shared lib surface present, v4's case tables
        # populated. Runs before the full CLI depth battery.
        if python3 scripts/supermassive/supermassive-test-v4.py --self-test; then
                note "supermassive v4 engine self-test" PASS
        else
                note "supermassive v4 engine self-test" FAIL
        fi

        # The emergency rescue smoke (NIGHT-improve-31's terminal half): the
        # rescue runs clean on the floor kernel and exits 0 — as PID 1 there
        # is no interposer and no parent, so this proves the classic path's
        # exit shape, not the sudo lane (whose proof is the pin family plus
        # the live harness, recorded in SAFETY_ANALYSIS).
        if ./zyntralium --reset-terminal; then
                note "zyntralium --reset-terminal (exit 0 on the floor)" PASS
        else
                note "zyntralium --reset-terminal (exit 0 on the floor)" FAIL
        fi
        ;;
esac

# ── the stresstest: BOTH full engines, canonical invocations ─────────
# v1, the limiter matrix (the e2e pipeline's phase two): the
# NIGHT-blade-4 server phase FIRST (headless report surfaces under
# PATH + TERM=dumb, the dense 64-cgroup fleet censused and policed
# by one strict write, daemonized traffic, concurrent report
# readers) gating the desktop matrix — every policy shape on the
# loopback lane (the realnet lane rides the egress block above,
# honest SKIPs on the endpoint-down days), the rate ladder, reload,
# sustain — attach, policy writes, MEASURED
# rates, accounting. A green row here is the "holds everywhere it
# claims" verdict, server shape included, on the leg's kernel,
# inside the profile's derived resource envelope.
# night-T-1: the harness's own --server-only / --desktop-only phase
# flags are the shard boundary — the per-push engine shard rides the
# server depth phase, the desktop shard rides the desktop matrix on
# every push (the nightly clock retired, night-fly-1), and "all"
# keeps the full server-first matrix (the local
# shape). run_heavy is ONE stateful sequence (baseline threaded
# through every stage, the realnet lane's own teardown) — the
# desktop half is never sharded inside.
case "$BATTERIES" in
engine)
        if python3 scripts/supermassive/supermassive-test.py \
                --binary /opt/zyntralium/zyntralium --server-only; then
                note "supermassive v1 - server depth phase (full, server-first)" PASS
        else
                note "supermassive v1 - server depth phase (full, server-first)" FAIL
        fi
        ;;
desktop)
        if python3 scripts/supermassive/supermassive-test.py \
                --binary /opt/zyntralium/zyntralium --desktop-only; then
                note "supermassive v1 - desktop matrix (full, loopback + realnet)" PASS
        else
                note "supermassive v1 - desktop matrix (full, loopback + realnet)" FAIL
        fi
        ;;
all)
        if python3 scripts/supermassive/supermassive-test.py \
                --binary /opt/zyntralium/zyntralium; then
                note "supermassive v1 - limiter matrix (full, server-first)" PASS
        else
                note "supermassive v1 - limiter matrix (full, server-first)" FAIL
        fi
        ;;
esac

# ── the MMSPA-vs-legacy DELTA (NIGHT-perf-1, the owner's ask: "verify
# and proof the MMSPA works 99% or not"): the identical subtree battery
# against THIS build and the pre-MMSPA v11.0.0 stable the rootfs
# assembly staged at /opt/zyntralium/legacy — seven child leaves (a depth
# chain, siblings, a late-born child), a pre-poisoned memo, the shared
# budget, and the nested root, per side, with the >= 99% child-coverage
# DELTA as the verdict. The counterfactual — what the same machine,
# same fleet, same traffic leaked on the old stable — is the one thing
# only a two-binary run can prove, measured live on this leg's kernel
# inside this profile's derived envelope. The staged legacy binary is
# absent only when the assembly could not run (the manual/local shape);
# the CI rootfs step FAILS the leg instead, so a skip here never hides
# on the supermassive lanes.
case "$BATTERIES" in
legacy | all)
        if [ -x /opt/zyntralium/legacy/zelynic ]; then
                if python3 scripts/supermassive/mmspa-vs-legacy-test.py \
                        --binary /opt/zyntralium/zyntralium \
                        --legacy-binary /opt/zyntralium/legacy/zelynic; then
                        note "MMSPA vs legacy v11.0.0 - subtree coverage delta (>= 99%)" PASS
                else
                        note "MMSPA vs legacy v11.0.0 - subtree coverage delta (>= 99%)" FAIL
                fi
        else
                note "MMSPA vs legacy v11.0.0 - subtree coverage delta (>= 99%)" SKIP
        fi
        ;;
esac

# v2, the survival battery (the e2e pipeline's phase three, LAST per
# the qualification order): the NIGHT-blade-4 server phase FIRST
# (the guard family under the stripped headless environment — the
# exact stdio shape this PID-1 guest itself presents), then the
# 106-case CLI depth stresstest, the input guards, the SIGKILL
# batteries (live TUI mid-render on a pty, one-shot writers inside
# the attach/pin/write window), the post-kill regression re-proof,
# and the crash-family teardown (recover, cleanup, dmesg). A green
# row here is the "works under fire" verdict — the observer AND the
# violent-death guard on the leg's kernel (the floor or the latest
# head), the old kernel-floor probe's surface and more.
case "$BATTERIES" in
survival | all)
        if python3 scripts/supermassive/supermassive-test-v2.py \
                --binary /opt/zyntralium/zyntralium; then
                note "supermassive v2 - survival battery (full, server-first)" PASS
        else
                note "supermassive v2 - survival battery (full, server-first)" FAIL
        fi

        # v3, the container depth battery (NIGHT-improve-34, the e2e
        # pipeline's phase four): the docker:// and k8s:// target surface
        # end to end — the URI grammar depth (every malformed shape the
        # parse_container pure core rejects), the resolution error paths
        # (no docker socket, no /var/log/pods, no container named X), the
        # resolve-only contract (container targets ride the same strict-
        # single machinery), and the docker E2E lane (self-skips when no
        # daemon — the CI micro-VM ships no docker, the same shape v1's
        # realnet lane self-skips when every endpoint is down). A green row here is
        # the "names a workload by its container and enforces on the cgroup
        # the name resolves to, clean on every error path" verdict. The
        # rootless stages (help + privilege gate) run on every host; the
        # root stages (grammar + resolution) run on this leg's root (the
        # floor or the latest head). NIGHT-improve-49: this leg runs as
        # root (the init context), so the privilege-gate stage's refusal
        # rows re-execute through the real-user drop lane (setpriv to uid
        # 65534) instead of skipping — the gate refuses the dropped user
        # exactly as it refuses a real one, the refusal needle asserts for
        # real on every leg.
        if python3 scripts/supermassive/supermassive-test-v3.py \
                --binary /opt/zyntralium/zyntralium; then
                note "supermassive v3 - container depth battery (full, user rows via the real-user drop)" PASS
        else
                note "supermassive v3 - container depth battery (full, user rows via the real-user drop)" FAIL
        fi

        # v4, the CLI depth battery (NIGHT-improve-35, the e2e pipeline's phase
        # five): every CLI surface end to end — every command (canonical +
        # alias), every global flag, every color mode (zero to hero), every
        # near-miss typo's suggestion tip, every rate-explode shape's category
        # error, every removed/retired command's clean redirect, and every
        # hidden subcommand. Rootless by design (the CLI surface parses
        # before the root check), so v4 is the most CI-friendly supermassive
        # test — it runs on every host without sudo. A green row here is the
        # "the surface is COMPLETE" verdict — v4 proves coverage, v2 proves
        # hardness (the same surface from both ends). NIGHT-hunt-Z9 adds
        # stage 9, the hardening seat: hostile control-byte payloads against
        # every pre-root echo path (the render boundary's '?' contract), the
        # shadowed-positional ladder, and the hidden-vocabulary leak cases.
        # This leg runs the battery as root (the init context), so the
        # rootless-lane rows — the ones asserting the root-refusal message a
        # real user sees — re-execute through the real-user drop lane
        # (NIGHT-improve-49: setpriv to uid 65534) instead of skipping: the
        # gate refuses the dropped user exactly as it refuses a real one,
        # and a dropped uid cannot pass the root gate, so no v4 case ever
        # makes an enforcement attempt (only a host without setpriv keeps
        # the honest SKIP — this rootfs ships util-linux, so the drop runs).
        # The rootless Dragon Guard - CI leg still runs all rows on every
        # push that touches the Rust/scripts surface (ci.yml is
        # paths-filtered — NIGHT-hunt-32 corrected the unqualified "every
        # push").
        if python3 scripts/supermassive/supermassive-test-v4.py \
                --binary /opt/zyntralium/zyntralium; then
                note "supermassive v4 - CLI depth battery (full, user rows via the real-user drop)" PASS
        else
                note "supermassive v4 - CLI depth battery (full, user rows via the real-user drop)" FAIL
        fi
        ;;
esac

# ── the rig suites (NIGHT-hunt-35): the root bash rigs, canonical ────
# The three suites the owner runs with sudo on nightpc — reload
# (rate changes under live loopback traffic), crash recovery (pin
# death and the recover/auto-heal machinery), race condition (the
# file lock under concurrency) — each its own MASS-RESULT row,
# --binary pinned like every engine row. The lane: a rig's sleeps,
# curls, and blob server must be siblings in ONE policed cgroup
# (hunt-32's contract), and they must NOT sit in the cgroupfs root
# (the resolver's catch-all guard). The move below is the engines'
# own worker shape (`echo $$ > cgroup.procs; exec`, verbatim from
# supermassive-test.py): the wrapper bash lands in the child cgroup,
# exec replaces it with the rig, and every process the rig spawns
# inherits the lane — the same sibling shape a systemd session
# slice gives the owner's local runs.
RIG_MOVE='echo $$ > "/sys/fs/cgroup/zyntralium-rig-suite/cgroup.procs"; exec "$@"'
case "$BATTERIES" in
rigs | all)
        mkdir -p /sys/fs/cgroup/zyntralium-rig-suite
        if bash -c "$RIG_MOVE" rig \
                ./scripts/depth/reload-test.sh --binary /opt/zyntralium/zyntralium; then
                note "rig suite - reload (rate changes under live traffic)" PASS
        else
                note "rig suite - reload (rate changes under live traffic)" FAIL
        fi
        if bash -c "$RIG_MOVE" rig \
                ./scripts/depth/crash-recovery-test.sh --binary /opt/zyntralium/zyntralium; then
                note "rig suite - crash recovery (pin death, recover, auto-heal)" PASS
        else
                note "rig suite - crash recovery (pin death, recover, auto-heal)" FAIL
        fi
        if bash -c "$RIG_MOVE" rig \
                ./scripts/depth/race-condition-test.sh --binary /opt/zyntralium/zyntralium; then
                note "rig suite - race condition (the lock under concurrency)" PASS
        else
                note "rig suite - race condition (the lock under concurrency)" FAIL
        fi
        # The lane empties itself (each rig kills its own sleeps and curls in
        # cleanup; a straggler zombie can hold the directory a moment) — the
        # removal is best-effort hygiene, never a verdict.
        rmdir /sys/fs/cgroup/zyntralium-rig-suite 2>/dev/null || true
        ;;
esac

# ── the verifier budget ledger (night-frontier-Z9) ─────────────────────
# The enforcement estate's verifier cost, priced live on this leg's
# kernel: the battery loads BOTH objects (a real strict apply for the
# limiter's four programs, the eagle-eyes --depth one-shot for the
# observer's two), walks every loaded program through the kernel's own
# bpf() UAPI channels, and prices each with verified_insns (the program
# fd's fdinfo) against
# scripts/supermassive/verifier-budget-ledger.json — the growth law
# (measured above budget fails; a raise names its number), the ratchet
# law (lowering is free), and the completeness law (a loaded program
# without a row fails, census mode included). A null budget is census
# debt: the measured number prints MASS-CENSUS rows into the run log
# and the comparison arms when the pin lands (armed:false — no
# half-armed state exists).
case "$BATTERIES" in
verifier | all)
        if python3 scripts/supermassive/verifier-budget-test.py \
                --binary /opt/zyntralium/zyntralium; then
                note "verifier budget ledger - census + gate (verified_insns)" PASS
        else
                note "verifier budget ledger - census + gate (verified_insns)" FAIL
        fi
        # night-frontier-Z29: the twin-parity lane's live gate - the
        # shipped object's group-budget verdicts proven equal to the
        # userspace twin's, PER EVENT, on this leg's kernel (both
        # envelopes boot this same initrd). The twin binary rides
        # the rootfs beside the payload (the stage job's dormant
        # musl build of the parity_lane test target - the same
        # #[path] pure cores the object builds). Four legs (ingress,
        # egress, ECT rescue, the trickle floor), each a fresh
        # cgroup pair and apply; the per-event, counter, and ring
        # laws arm at landing; the gray/interval/certain budgets
        # ride the parity ledger's armed flag (MASS-PARITY-CENSUS
        # rows while false - the Z9 census posture).
        if python3 scripts/supermassive/verifier-parity-test.py \
                --binary /opt/zyntralium/zyntralium \
                --twin /opt/zyntralium/parity-twin; then
                note "twin parity lane - object vs twin, per event (night-frontier-Z29)" PASS
        else
                note "twin parity lane - object vs twin, per event (night-frontier-Z29)" FAIL
        fi
        # night-frontier-Z14: the subprogram shape gate - the callee
        # family the walk collapse rides (ring_verdict, ecn_rescue,
        # quic_flow_key beside hist_record) is pinned in
        # scripts/supermassive/verifier-subprogram-shape.json and
        # asserted against the SHIPPED objects the repo snapshot
        # carries: a re-inline (the #[inline(always)] regression) or
        # a silent family change fails the battery before the walk
        # budget can drift one commit at a time. Rootless by nature
        # (a raw ELF/BTF walk, no kernel), it rides the verifier
        # battery so the shape and the walk verdict share one lane.
        if python3 scripts/supermassive/verifier-subprogram-census.py \
                --assert; then
                note "subprogram shape - callee family pinned (night-frontier-Z14)" PASS
        else
                note "subprogram shape - callee family pinned (night-frontier-Z14)" FAIL
        fi
        # night-frontier-Z18: the atomicity-window shape gate - the
        # BPF_ATOMIC RMW population (fetch_add / cmpxchg / xchg / the
        # XADD-era add) the SHIPPED objects carry is pinned in
        # scripts/supermassive/verifier-atomic-shape.json and asserted
        # against the repo snapshot's prebuilt bytes: a re-inline that
        # lowers one CAS site to a plain load/store pair (the
        # boost-38 regression class, the race the interleaving
        # theorem's model would no longer match the shipped bytes) or
        # a silent population growth fails the battery before the drift
        # can ride a release out. Rootless by nature (a raw ELF walk,
        # no kernel, no disassembler - the 8-byte instruction record
        # is enumerated by hand), it rides the verifier battery so the
        # ISA shape and the walk verdict share one lane.
        if python3 scripts/supermassive/verifier-atomic-census.py \
                --assert; then
                note "atomic shape - RMW population pinned (night-frontier-Z18)" PASS
        else
                note "atomic shape - RMW population pinned (night-frontier-Z18)" FAIL
        fi
        # night-frontier-Z19: the ordering-tier shape gate - the
        # Ordering:: discipline every RMW call site in ebpf/src/
        # carries (the six AcqRel/Acquire CAS pairs that establish the
        # happens-before edges the protocol's correctness rides, the
        # Relaxed counters whose correctness is D17's model tier
        # arithmetic) plus the READ_ONCE/WRITE_ONCE volatile
        # population per file is pinned in
        # scripts/supermassive/verifier-ordering-shape.json and
        # asserted against the repo snapshot's source: a quietly
        # lowered window-ownership CAS (AcqRel -> Relaxed - the
        # exact one-copy-paste regression the object census cannot
        # see, a cmpxchg being a cmpxchg whatever ordering produced
        # it) or a volatile form demoted to a plain deref fails the
        # battery before the drift can ride a release out. The
        # reconciliation law then binds the source's method families
        # to the Z18 object pin (cmpxchg / atomic_add+fetch_add / xchg)
        # so the source tier and the object tier meet at a number and
        # neither can drift while the other holds. Rootless by nature
        # (a raw source walk, no kernel, no ELF), it rides the verifier
        # battery so the ordering premise and the walk verdict share
        # one lane.
        if python3 scripts/supermassive/verifier-ordering-census.py \
                --assert; then
                note "ordering shape - source discipline pinned (night-frontier-Z19)" PASS
        else
                note "ordering shape - source discipline pinned (night-frontier-Z19)" FAIL
        fi
        # night-frontier-Z20: the tightness theorem's ledger gate - the
        # committed scripts/supermassive/verifier-theorem-ledger.json
        # (the eleven-harness lower-bound record: the belt's one-word
        # lower bound, three exhibits plus the two-word control, and the
        # six-layer necessity census) is asserted against the tree in
        # lockstep: every ledger row names a harness that exists in
        # proofs/src/kani_tightness.rs, every harness in the file
        # carries a ledger row (a new witness is a review event, never a
        # silent pass), and every harness rides the proofs workflow (a
        # theorem not run is a theorem not held). A harness renamed, an
        # exhibit dropped, a layer row removed, or a workflow listing
        # deleted fails the battery before the theorem can drift out
        # from under its own record. Rootless by nature (a JSON/tree
        # cross-walk, no kernel, no solver), it rides the verifier
        # battery so the theorem statement and the walk verdict share
        # one lane - the solver verdicts themselves live in the proofs
        # lane (the Z20 harness rows the matrix carries).
        if python3 scripts/supermassive/verifier-theorem-gate.py \
                --assert; then
                note "theorem ledger - lockstep with the tree (night-frontier-Z20)" PASS
        else
                note "theorem ledger - lockstep with the tree (night-frontier-Z20)" FAIL
        fi
        # night-frontier-Z23: the sampler soundness theorem's ledger
        # gate - the committed scripts/supermassive/verifier-sampler-
        # ledger.json (the six-harness arithmetic/equivalence record:
        # the gate/tail equivalence over both sampler family members,
        # the one-cadence family law, the exact admission period, the
        # count law's write half, the bucket ladder's totality) is
        # asserted against the tree in lockstep: every ledger row names
        # a harness that exists in proofs/src/kani_sampler.rs, every
        # harness in the file carries a ledger row (a new witness is a
        # review event, never a silent pass), and every harness rides
        # the proofs workflow (a theorem not run is a theorem not
        # held). Rootless by nature (a JSON/tree cross-walk, no kernel,
        # no solver), it rides the verifier battery beside the Z20
        # gate so the two theorem statements and the walk verdict share
        # one lane - the solver verdicts themselves live in the proofs
        # lane (the Z23 harness rows the matrix carries).
        if python3 scripts/supermassive/verifier-sampler-gate.py \
                --assert; then
                note "sampler ledger - lockstep with the tree (night-frontier-Z23)" PASS
        else
                note "sampler ledger - lockstep with the tree (night-frontier-Z23)" FAIL
        fi
        # night-frontier-Z25: the engine theorem's ledger gate - the
        # committed scripts/supermassive/verifier-engine-ledger.json
        # (the eight-harness aggregate-bound record: the Tier 0 debt
        # pairing over the kernel's own debt_pay bytes, the Tier A
        # engine-order preservation over every segment family, the
        # Tier C composition lemmas in the Z12-decomposed linear form,
        # with the census's retired shapes and the sampled tier's four
        # carried families named) is asserted against the tree in
        # lockstep: every ledger row names a harness that exists in
        # proofs/src/kani_engine.rs, every harness in the file carries
        # a ledger row (a new witness is a review event, never a
        # silent pass), every harness rides the proofs workflow (a
        # theorem not run is a theorem not held), and the sampled
        # carrier's four families exist by name in
        # proofs/src/engine_laws.rs (the census's carried laws never
        # silently deleted). Rootless by nature (a JSON/tree
        # cross-walk, no kernel, no solver), it rides the verifier
        # battery beside the Z20/Z23 gates so the three theorem
        # statements and the walk verdict share one lane.
        if python3 scripts/supermassive/verifier-engine-gate.py \
                --assert; then
                note "engine ledger - lockstep with the tree (night-frontier-Z25)" PASS
        else
                note "engine ledger - lockstep with the tree (night-frontier-Z25)" FAIL
        fi
        # night-frontier-Z26: the clamp conservation theorem's ledger
        # gate - the committed scripts/supermassive/verifier-clamp-
        # ledger.json (the seven-harness cooperative-sender wire-volume
        # record: the Tier 0 clamp arithmetic over the kernel's own
        # recwn.rs bytes, the Tier A conservation account's
        # preservation over the model's three segment families, the
        # Tier C window-integral composition, with the census's
        # retired shapes and the sampled tier's four carried families
        # named) is asserted against the tree in lockstep: every
        # ledger row names a harness that exists in proofs/src/
        # kani_clamp.rs or its Tier C sibling kani_clamp_compose.rs,
        # every harness in the files carries a ledger row (a new
        # witness is a review event, never a silent pass), every
        # harness rides the proofs workflow (a theorem not run is a
        # theorem not held), and the sampled carrier's four families
        # exist by name in proofs/src/clamp_laws.rs (the census's
        # carried laws never silently deleted). Rootless by nature (a
        # JSON/tree cross-walk, no kernel, no solver), it rides the
        # verifier battery beside the Z20/Z23/Z25 gates so the four
        # theorem statements and the walk verdict share one lane.
        if python3 scripts/supermassive/verifier-clamp-gate.py \
                --assert; then
                note "clamp ledger - lockstep with the tree (night-frontier-Z26)" PASS
        else
                note "clamp ledger - lockstep with the tree (night-frontier-Z26)" FAIL
        fi
        # night-frontier-Z28: the dual-builder bit-identity witness's
        # ledger gate - the committed scripts/supermassive/
        # verifier-dualbuild-ledger.json (the canonical remap trio,
        # the builder pair, the digest twin, the witness teeth) is
        # asserted against the repo snapshot in lockstep: the three
        # canonical roots must be the constants build/flags.rs
        # defines, both dual-builder legs in dualbuilder.yml and
        # ci.yml's ebpf-host line must carry the trio (every builder
        # that matters, one law), the ledger's builder pair must match
        # the workflow's actual jobs, and the digest tool pin must
        # equal refresh-prebuilt.sh's B3SUM_VERSION. The LIVE witness
        # - two real builders in two environments producing
        # byte-identical objects tied to the committed lane's manifest
        # pins - runs as dualbuilder.yml's three jobs on every push,
        # per the night-fly-1 law; this row pins the law the witness
        # lane proves. Rootless by nature (a JSON/YAML/Rust text
        # cross-walk, no toolchain, no kernel), it rides the verifier
        # battery so the lockstep law and the witness verdict share
        # one lane. The harness-sensitivity census's L5 mutant kills
        # this gate's own vacuity (a canonical root renamed behind
        # the tree's back reddens it).
        if python3 scripts/supermassive/verifier-dualbuild-gate.py \
                --assert; then
                note "dual-build ledger - lockstep with the tree (night-frontier-Z28)" PASS
        else
                note "dual-build ledger - lockstep with the tree (night-frontier-Z28)" FAIL
        fi
        # night-frontier-Z21: the proof-carrying release's live probe -
        # the REAL binary this lane installed has its `zyntralium sig` D4
        # row re-verify the proof pack (the five census/budget/theorem
        # JSONs) against the seal its build stamped. Three phases, the
        # anti-gimmick shape: GREEN (the pristine pack re-verifies AND
        # the binary's sealed digest equals the probe's independent
        # recomputation over the pack on disk), TAMPER (one budget row
        # flipped on disk - the same binary must answer SIGNATURE:
        # TAMPERED, both digests named), RESTORE (green again, no
        # residue). A decorative stamp cannot tell an edited pack from
        # a pristine one; this probe proves the seal is real, live, on
        # the binary the VM runs - not just on the bench that built it.
        if python3 scripts/supermassive/verifier-proof-pack-test.py \
                --binary /opt/zyntralium/zyntralium; then
                note "proof pack - the release carries its evidence (night-frontier-Z21)" PASS
        else
                note "proof pack - the release carries its evidence (night-frontier-Z21)" FAIL
        fi
        # night-frontier-Z30: the fail-open observability-independence
        # family's lockstep gate (D30) - the committed scripts/supermassive/
        # verifier-failopen-ledger.json is asserted against the tree in
        # both directions: every ledger row names an instrument that
        # exists (the kani harnesses in proofs/src/kani_failopen.rs, the
        # rootless laws in test/ebpf/limiter/failopen_tests.rs, the live
        # legs in verifier-failopen-test.py), every instrument carries
        # its row (a new witness is a review event, never a silent
        # pass), and every lane that RUNS the family lists it (the
        # proofs workflow's one-harness matrix - a theorem not run is a
        # theorem not held). Rootless by nature (a JSON/tree cross-walk,
        # no kernel, no solver), it rides the verifier battery beside
        # the Z20/Z23/Z25/Z26 gates so the five theorem statements and
        # the walk verdict share one lane.
        if python3 scripts/supermassive/verifier-failopen-gate.py \
                --assert; then
                note "failopen ledger - lockstep with the tree (night-frontier-Z30)" PASS
        else
                note "failopen ledger - lockstep with the tree (night-frontier-Z30)" FAIL
        fi
        # night-frontier-Z30 (D30): the fail-open law's live legs - the
        # real-kernel tier of the observability-independence family. The
        # pinned maps at CAPACITY (cgroup_limiter_stats and both rate
        # rings, filled with bpftool junk rows until the kernel answers
        # E2BIG - the saturation is proven per run, never trusted), two
        # members: the saturated leg (apply with the probe on, the row
        # books, drive a paced 3 s UDP window at 1mb - the band holds
        # AND the row keeps booking past its probe baseline) and the
        # absent leg (apply --no-test - the tool's own probe refuses to
        # read counter evidence a full map cannot write, the honest
        # refusal - the band holds with the booking DEAD, the status row
        # present with counters at zero, nothing fabricated). The law:
        # no observability lane may move a verdict, proven here at the
        # one posture the kani and rootless tiers cannot reach.
        if python3 scripts/supermassive/verifier-failopen-test.py \
                --binary /opt/zyntralium/zyntralium; then
                note "fail-open legs - verdicts under saturated bookkeeping (night-frontier-Z30)" PASS
        else
                note "fail-open legs - verdicts under saturated bookkeeping (night-frontier-Z30)" FAIL
        fi
        # night-frontier-Z30 (D31): the verdict path's static instruction
        # census - the raw ELF walk over the two prebuilt objects (no
        # kernel, no disassembler: the frozen 8-byte BPF insn record
        # decoded in place, the b2b call targets resolved through the
        # relocations, the addend rule the first walk verified against
        # the shipped bytes). The mass law (per program: the exact static
        # count, exits, ja/cjmp/back-edge/atomic-DW/ldimm64 shapes), the
        # call law (the helper census by id, the b2b census by callee),
        # the callee law (the .text family's masses), the Z18
        # reconciliation (this census's atomic-DW counts equal the
        # committed atomic shape's populations - the two instruments
        # meet at a number), and the publication law (the Rust constants
        # the binary publishes equal the object walk - the three-way
        # lock: object, ledger, and the binary's own words). The WCET
        # refusal is recorded in the ledger with its reopen levers: the
        # verdict programs carry bounded retry loops whose bounds live in
        # the verifier's proof, not in the ELF, and the longest-path
        # bound is refused until a loop-free reshape or a kernel lane
        # that exposes them.
        if python3 scripts/supermassive/verifier-wcet-census.py \
                --assert; then
                note "static census - the shipped bytes' own inventory (night-frontier-Z30)" PASS
        else
                note "static census - the shipped bytes' own inventory (night-frontier-Z30)" FAIL
        fi
        # night-frontier-Z30 (D31): the publication check, LIVE - the
        # binary this leg installed must publish its own static mass on
        # the status surface, and the figures must equal the object walk
        # (the bytes the estate ships are the bytes the binary names; a
        # drifted constant or a missing block is the JSON-shaped lie the
        # row exists to catch).
        if python3 scripts/supermassive/verifier-wcet-census.py \
                --live --binary /opt/zyntralium/zyntralium; then
                note "verdict_bound publication - the binary names its own mass (night-frontier-Z30)" PASS
        else
                note "verdict_bound publication - the binary names its own mass (night-frontier-Z30)" FAIL
        fi
        ;;
esac

# ── the claims proof, LIVE on this leg's kernel (NIGHT-lts-6) ─────────
# The four-plus-one headline claims proven with root on the exact
# kernel this leg booted (canonical invocation, --quick windows):
# no-daemon, pure-eBPF, per-app, precision 0.00%, and the footprint
# claim — the CLI's own RAM/CPU/IO plus the attached programs'
# kernel run time. Every push's supermassive run is now also a
# live claims audit; the full owner-facing flow stays
# `sudo ./scripts/bench/proof-claims.sh` on the host.
# NIGHT-improve-48: the rootfs now ships nft and bpftool (the
# rootfs assembly's tools closure), so the pure-eBPF ruleset
# snapshot, the bpftool visibility row, and the footprint's
# kernel run-time numbers run for real on every leg — the three
# tool-absent SKIP rows the VM carried since lts-6 are closed,
# and the quick-mode verdict should read 29 passed, 0 skipped
# on this shape.
case "$BATTERIES" in
survival | all)
        if python3 scripts/bench/proof-claims.py \
                --quick --binary /opt/zyntralium/zyntralium; then
                note "claims proof (live, quick)" PASS
        else
                note "claims proof (live, quick)" FAIL
        fi
        ;;
esac

# ── the verdict ───────────────────────────────────────────────────────
if [ "$FAILURES" -eq 0 ]; then
        echo "MASS-VERDICT: PASS"
else
        echo "MASS-VERDICT: FAIL ($FAILURES probe(s) failed)"
fi
guest_exit
