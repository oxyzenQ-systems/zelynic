#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zyntralium is a Linux eBPF tool; no other OS is supported.
# LOC_EXEMPT: one self-contained harness by design, the verifier-budget-test family precedent — the four legs carry their own schedules, the fork/join wire drivers, the interval builder, the comparator laws, and the self-test red team in one file so the lane's every law is readable in one sitting; splitting means a module package, not a script (tracked debt under NIGHT-lts-2, the split is its own NIGHT task)

"""verifier-parity-test.py — the twin-parity lane's gate (night-frontier-Z29, D29).

THE LANE: the shipped eBPF object and the userspace twin (the
parity_lane test target, #[path]-compiled from the same pure cores
the object builds) replay the SAME adversarial schedule and must
answer verdict-for-verdict identically — per event, on the
nanosecond intervals that bound each hook's ktime, on a real kernel
inside the supermassive micro-VM (both envelopes: the 6.6 LTS floor
and the resolved head).

THE CERTAINTY CONTRACT (the physics the comparison rides): a
loopback UDP datagram's hook time is bounded by construction —
egress inside the sender's [pre-sendto, post-sendto] clock pair,
ingress inside [pre-sendto, recvmsg-return]. The twin evaluates
every event at BOTH endpoints through crossed stamps (the sound
hull over every admissible timeline) and a verdict is CERTAIN only
when both endpoints agree; a straddling event is GRAY, excluded
from the per-event comparison and held against the ledger's gray
budget. The schedules are built with margins that dwarf the
measured interval widths, so gray stays near zero — and both
numbers are pinned per leg in the parity ledger.

THE LEGS (each a fresh cgroup pair and a fresh apply — fresh kernfs
inodes give fresh stats rows and a fresh group bucket, the
cumulative-ledger hygiene):
  * dl        — the ingress group-budget path at 100 kb/s (the
                receiver joined into the policed member);
  * ul        — the egress twin (the sender joined in);
  * ecn       — the ECT(0) leg: the CE rescue, the 64 KiB debt cap,
                the allow-path pay, all read from the wire (the
                receiver's IP_RECVTOS cmsg) and the CE ledger;
  * boundary  — the trickle arm at 1 kb/s: the 64 KiB burst floor
                and the exact-burst birth event (skb == burst).

THE LAWS (each enforced live, validated rootlessly by --self-test):
  * the per-event law — every CERTAIN event's kernel truth (arrival,
    CE marking) equals the twin's verdict; a single mismatch fails
    the leg (armed at landing, census mode included — parity is the
    lane's whole point, not a budgeted number);
  * the counter law — the status row's six counters sit exactly
    inside the certain aggregates plus the gray hull (exact
    equality at gray == 0);
  * the ring law — the status row's rate-ring series matches the
    twin's per-second delivered series wherever the 8-slot window
    alignment is knowable (every covered second stamps; gaps make
    positions unknowable and are skipped, never guessed);
  * the gray law — measured gray <= the ledger's budget (deferred
    while armed:false, a MASS-PARITY-CENSUS row prints the number);
  * the interval law — measured max interval width <= the ledger's
    budget (same deferral);
  * the certain law — measured certain events >= the ledger's floor
    (same deferral);
  * the hygiene law — the idle member's row books zero, and the
    leg's verdict mixture is non-vacuous (allows AND drops present).

Usage:
  sudo python3 scripts/supermassive/verifier-parity-test.py \
      --binary /opt/zyntralium/zyntralium --twin /opt/zyntralium/parity-twin
  python3 scripts/supermassive/verifier-parity-test.py --self-test

Root/eBPF IS required for the live legs; --self-test needs none of
it (the ledger audit and the comparator's red-team battery).
"""

import argparse
import json
import os
import select
import signal
import socket
import struct
import subprocess
import sys
import time
from pathlib import Path

SCRIPT_DIR = Path(__file__).resolve().parent
LEDGER_PATH = SCRIPT_DIR / "verifier-parity-ledger.json"
CG_ROOT = Path("/sys/fs/cgroup")
RING_SLOTS = 8
# The loopback IPv4/UDP header overhead the hook's skb->len carries
# above the payload (the twin's own law; the gate needs it only to
# keep datagrams unfragmented: payload + 28 <= 65536).
SKB_OVERHEAD = 28
# The rcvbuf the receivers drain with (eager drain + a deep buffer:
# a receiver-side drop would fake a policer drop — the counter law
# catches the lie, the buffer keeps it from happening).
RCVBUF = 8 * 1024 * 1024
LEG_NAMES = ("dl", "ul", "ecn", "boundary")
CE_MASK = 0x3
CE_MARKED = 0x3
ECT0 = 0x2

# ── the schedules (deterministic, hand-margined) ──────────────────────────
# Every event is (offset_ms, payload_bytes, ect). The margins are
# milliseconds of rate-time away from every verdict boundary — the
# head shapes pin the exact law families (the burst birth, the
# boundary pair, the idle cap, the debt cycle), the tails keep every
# second of the leg's span covered with allows (the ring law's
# alignment) while the margins grow without bound.


def _tail_allow(spacing_ms, count, payload, start_ms):
    """A steady allow tail: one deliverable event per spacing."""
    return [(start_ms + i * spacing_ms, payload, False) for i in range(count)]


def schedule_dl():
    """The ingress head at 100 kb/s (burst 100,000):
    birth allow (skb 60,000), boundary drop (46,000 vs ~45,000),
    boundary allow (54,500 vs ~55,000), shallow allow, deep drop,
    small allows, an over-burst drop, the 1.05 s idle (credit capped
    at 1 s, stock capped at burst), then the capped-burst allow and
    a steady tail."""
    head = [
        (0, 59_972, False),  # allow: the birth, skb == 60,000
        (50, 45_972, False),  # drop: tokens ~45,000 vs 46,000
        (150, 54_472, False),  # allow: tokens ~55,000 vs 54,500
        (200, 4_472, False),  # allow: tokens ~5,500 vs 4,500
        (250, 6_572, False),  # drop: tokens ~6,000 vs 6,600
        (300, 1_500, False),  # allow
        (350, 3_000, False),  # allow
        (400, 59_972, False),  # drop: tokens ~16,000 vs 60,000
    ]
    # The idle cap: 1.05 s of silence, then the stock is at burst.
    cap = [
        (1_450, 59_972, False),  # allow: stock 100,000 vs 60,000
        (1_500, 39_972, False),  # allow: stock ~45,000 vs 40,000
        (1_550, 5_972, False),  # drop: stock ~5,500 vs 6,000
        (1_600, 1_000, False),  # allow
    ]
    return head + cap + _tail_allow(250, 14, 1_000, 1_800)


def schedule_ul():
    """The egress twin rides the ingress schedule verbatim — the two
    directions' maps are separate, the law is the same."""
    return schedule_dl()


def schedule_ecn():
    """The ECT(0) leg at 100 kb/s: the rescue under the 64 KiB cap,
    the cap-full drop, the allow-path pay, and a non-ECT tail for
    the ring coverage (mirrors the law vector C with live margins)."""
    head = [
        (0, 59_972, False),  # allow: the birth
        (100, 60_000, True),  # CE: tokens ~50,000 vs 60,028, debt 60,028
        (120, 60_000, True),  # drop: charge 120,056 > 65,536 (cap-full)
        (300, 60_000, True),  # allow: tokens ~70,000; pay ~10,000
        (400, 60_000, True),  # drop: tokens ~20,000
        (500, 60_000, True),  # drop: tokens ~30,000
        (1_000, 60_000, True),  # allow: tokens ~80,000; pay ~20,000
    ]
    return head + _tail_allow(250, 12, 1_000, 1_200)


def schedule_boundary():
    """The trickle arm at 1 kb/s (burst = the 64 KiB floor): a
    comfortable-margin birth (the wire's payload cap is 65,507 - the
    IPv4 total-length field minus the headers - so the MTU-exact
    skb == burst birth lives in the LAW vectors only), the capped
    refill, and wide-margin trickle verdicts (the drift at 1 kb/s is
    a fifth of a byte per 200 µs - margins of 100+ bytes are
    epochs)."""
    # The token trail, hand-summed (burst 65,536, refill 1,000/s):
    #   ev1  @0.0s: skb 60,028 -> allow -> 5,508
    #   ev2  @0.2s: +200 -> 5,708; skb 5,028 -> allow -> 680
    #   ev3  @1.3s: +1,100 -> 1,780; skb 2,028 -> DROP (margin 248)
    #   ev4  @1.7s: +400 -> 2,180; skb 528 -> allow -> 1,652
    #   ev5  @2.6s: +900 -> 2,552; skb 3,028 -> DROP (margin 476)
    #   ev6  @2.9s: +300 -> 2,852; skb 528 -> allow -> 2,324
    #   ev7  @3.8s: +900 -> 3,224; skb 528 -> allow -> 2,696
    #   ev8  @4.8s: +1,000 -> 3,696; skb 1,028 -> allow -> 2,668
    #   ev9  @5.8s: +1,000 -> 3,668; skb 528 -> allow -> 3,140
    #   ev10 @6.8s: +1,000 -> 4,140; skb 528 -> allow -> 3,612
    # Two drops and eight allows; every second of the span carries an
    # allow (the ring law's alignment) and every margin is >= 248
    # bytes (epochs at this rate).
    head = [
        (0, 60_000, False),
        (200, 5_000, False),
        (1_300, 2_000, False),
        (1_700, 500, False),
        (2_600, 3_000, False),
        (2_900, 500, False),
        (3_800, 500, False),
        (4_800, 1_000, False),
        (5_800, 500, False),
        (6_800, 500, False),
    ]
    return head


LEG_SPECS = {
    "dl": {"rate": "100kb", "sched": schedule_dl, "ingress": True},
    "ul": {"rate": "100kb", "sched": schedule_ul, "ingress": False},
    "ecn": {"rate": "100kb", "sched": schedule_ecn, "ingress": True},
    "boundary": {"rate": "1kb", "sched": schedule_boundary, "ingress": True},
}


def fail(msg: str) -> None:
    print(f"FAIL: {msg}")
    print(f"::error::{msg}")


def info(msg: str) -> None:
    print(f"Z29: {msg}")


def mono_ns() -> int:
    return time.clock_gettime_ns(time.CLOCK_MONOTONIC)


# ── the ledger ─────────────────────────────────────────────────────────────


def validate_ledger(ledger: dict) -> list:
    """The rootless audit — every law the file itself must hold."""
    errors = []
    if ledger.get("schema") != 1:
        errors.append(f"schema must be 1, got {ledger.get('schema')!r}")
    if not isinstance(ledger.get("armed"), bool):
        errors.append(f"armed must be a bool, got {ledger.get('armed')!r}")
    legs = ledger.get("legs")
    if not isinstance(legs, dict) or set(legs) != set(LEG_NAMES):
        errors.append(f"legs must be exactly {list(LEG_NAMES)}, got {legs!r}")
        return errors
    for name, row in legs.items():
        if not isinstance(row, dict):
            errors.append(f"legs.{name}: row must be an object")
            continue
        for field in ("gray_budget", "interval_ns_budget", "certain_events_min"):
            value = row.get(field)
            if value is not None and (
                isinstance(value, bool) or not isinstance(value, int) or value < 0
            ):
                errors.append(
                    f"legs.{name}.{field} must be null or a non-negative int, got {value!r}"
                )
        history = row.get("history")
        if not isinstance(history, list):
            errors.append(f"legs.{name}: history must be a list")
            continue
        for i, entry in enumerate(history):
            tag = f"legs.{name}.history[{i}]"
            if not isinstance(entry, dict) or entry.get("kind") not in ("pin", "raise", "lower"):
                errors.append(f"{tag}: kind must be pin/raise/lower")
            elif not isinstance(entry.get("source"), str) or not entry.get("source"):
                errors.append(f"{tag}: source is required")
            elif not isinstance(entry.get("reason"), str) or not entry.get("reason"):
                errors.append(f"{tag}: reason is required")
        if history and isinstance(history[0], dict) and history[0].get("kind") != "pin":
            errors.append(f"legs.{name}: history must open with a pin")
    if ledger.get("armed") is True:
        for name, row in legs.items():
            if not isinstance(row, dict):
                continue
            for field in ("gray_budget", "interval_ns_budget", "certain_events_min"):
                if row.get(field) is None:
                    errors.append(
                        f"legs.{name}.{field}: armed true with a null budget is a "
                        "half-armed ledger — pin the number first"
                    )
            if isinstance(row.get("history"), list) and not row["history"]:
                errors.append(f"legs.{name}: an armed row without a pin entry is untraceable")
    return errors


def load_ledger(path: Path) -> dict:
    try:
        raw = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as e:
        fail(f"the parity ledger at {path} cannot be read or parsed: {e}")
        sys.exit(2)
    if not isinstance(raw, dict):
        fail(f"the parity ledger at {path} is not a JSON object")
        sys.exit(2)
    return raw


# ── the wire truth ─────────────────────────────────────────────────────────


def seq_of(payload: bytes) -> int:
    return struct.unpack_from("<Q", payload, 0)[0]


def make_datagram(seq: int, size: int) -> bytes:
    return struct.pack("<Q", seq) + b"z" * (size - 8)


class WireLog:
    """The sender/receiver observations for one leg: per seq, the
    send clocks (egress interval), the recv clock and TOS (arrival
    truth + ingress interval), and the measured interval width."""

    def __init__(self):
        self.send_pre = {}
        self.send_post = {}
        self.recv_ns = {}
        self.recv_tos = {}


def _recv_tos_from_cmsg(cmsgs):
    for level, ctype, data in cmsgs:
        if level == socket.SOL_IP and ctype == socket.IP_TOS:
            return data[0]
    return None


def receiver_loop(sock, deadline_ns, log: WireLog):
    """Drain eagerly until the deadline; every arrival books its seq,
    clock, and TOS (the IP_RECVTOS cmsg — the CE witness)."""
    sock.setblocking(False)
    while True:
        remaining = (deadline_ns - mono_ns()) / 1e9
        if remaining <= 0:
            return
        try:
            ready, _, _ = select.select([sock], [], [], remaining)
        except InterruptedError:
            continue
        if not ready:
            return
        try:
            payload, cmsgs, _flags, _addr = sock.recvmsg(70_000, 1024)
        except BlockingIOError:
            continue
        now = mono_ns()
        seq = seq_of(payload)
        log.recv_ns[seq] = now
        log.recv_tos[seq] = _recv_tos_from_cmsg(cmsgs)


def sender_child(cgroup_procs: str, port: int, events, log_path: str, t0_pipe_r: int):
    """The egress leg's sender: join the cgroup, create the socket
    (sk_cgroup pins at creation — the join comes first), read T0,
    spin to it, then send each event on its absolute offset."""
    try:
        with open(cgroup_procs, "w") as f:
            f.write(str(os.getpid()))
        sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        t0 = struct.unpack("<Q", os.read(t0_pipe_r, 8))[0]
        os.close(t0_pipe_r)
        rows = []
        dest = ("127.0.0.1", port)
        for seq, offset_ns, payload, ect in events:
            target = t0 + offset_ns
            while mono_ns() < target - 300_000:
                time.sleep((target - 300_000 - mono_ns()) / 1e9)
            while mono_ns() < target:
                pass
            if ect:
                sock.setsockopt(socket.IPPROTO_IP, socket.IP_TOS, ECT0)
            else:
                sock.setsockopt(socket.IPPROTO_IP, socket.IP_TOS, 0)
            pre = mono_ns()
            try:
                sock.sendto(make_datagram(seq, payload), dest)
            except PermissionError:
                # The kernel's own word for an egress-dropped local
                # send: cgroup_skb/egress verdict 0 propagates to
                # sendto as EPERM (ip_output's BPF_CGROUP_RUN_PROG
                # return) - the sender FEELS the drop, the hook still
                # booked it, and the twin predicted it. The send
                # clocks stand: the hook ran inside this pair either
                # way.
                pass
            post = mono_ns()
            rows.append([seq, pre, post])
        with open(log_path, "w") as f:
            json.dump(rows, f)
        sock.close()
        os._exit(0)
    except BaseException:
        import traceback

        traceback.print_exc()
        os._exit(3)


# ── the leg driver ─────────────────────────────────────────────────────────


def run_zyn(binary: str, argv, timeout: int = 60):
    return subprocess.run([binary, *argv], capture_output=True, text=True, timeout=timeout)


def status_limits(binary: str):
    proc = run_zyn(binary, ["status", "--print-json"])
    if proc.returncode != 0:
        raise RuntimeError(f"status --print-json failed: {proc.stderr.strip()[:200]}")
    try:
        doc = json.loads(proc.stdout)
    except ValueError as e:
        raise RuntimeError(f"status document is not JSON: {e}") from e
    limits = doc.get("limits")
    if not isinstance(limits, list):
        raise RuntimeError("status document carries no limits array")
    return limits


def row_for(limits, cgroup_id: int):
    for row in limits:
        if row.get("cgroup_id") == cgroup_id:
            return row
    return None


def drive_leg(leg: str, spec: dict, binary: str, workdir: Path):
    """One leg: fleet, apply, drive, read, teardown. Returns the
    assembled twin input dict plus the kernel truth (the receiver
    log and the status rows)."""
    tag_a = f"zyntralium-parity-{leg}-a"
    tag_b = f"zyntralium-parity-{leg}-b"
    dir_a = CG_ROOT / tag_a
    dir_b = CG_ROOT / tag_b
    dir_a.mkdir()
    dir_b.mkdir()
    id_a = os.stat(dir_a).st_ino
    id_b = os.stat(dir_b).st_ino
    target = f"cg:{id_a}::{id_b}"
    log = WireLog()
    child_log = workdir / f"{leg}-sender.json"
    children = []
    try:
        proc = run_zyn(binary, ["s", target, spec["rate"], "--no-test"])
        if proc.returncode != 0:
            raise RuntimeError(f"apply {target} {spec['rate']} failed: {proc.stderr.strip()[:200]}")
        sched = spec["sched"]()
        events = [
            (i + 1, int(off) * 1_000_000, payload, ect)
            for i, (off, payload, ect) in enumerate(sched)
        ]
        last_offset = events[-1][1]
        port = 41000 + (hash(leg) % 1000)
        if spec["ingress"]:
            # The receiver joins member A FIRST and creates its own
            # socket inside it (sk_cgroup pins at creation - the
            # ecn-probe join law: a socket born outside the policed
            # cgroup never gets policed, the exact vacuous-pass shape
            # the counter law caught on the first live run). The
            # child binds an OS-assigned port, hands it to the parent
            # through one pipe, and reads T0 back through the other;
            # its receive deadline is T0-anchored (the first run's
            # deadline mixed units and the receiver exited before the
            # first datagram - the per-event law caught that too).
            port_r, port_w = os.pipe()
            t0_r, t0_w = os.pipe()
            recv_pid = os.fork()
            if recv_pid == 0:
                os.close(port_r)
                os.close(t0_w)
                try:
                    with open(str(dir_a / "cgroup.procs"), "w") as f:
                        f.write(str(os.getpid()))
                    rsock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
                    rsock.setsockopt(socket.SOL_SOCKET, socket.SO_RCVBUF, RCVBUF)
                    rsock.setsockopt(socket.SOL_IP, socket.IP_RECVTOS, 1)
                    rsock.bind(("127.0.0.1", 0))
                    os.write(port_w, str(rsock.getsockname()[1]).encode())
                    os.close(port_w)
                    t0 = struct.unpack("<Q", os.read(t0_r, 8))[0]
                    os.close(t0_r)
                    r = WireLog()
                    receiver_loop(rsock, t0 + last_offset + 3_000_000_000, r)
                    with open(child_log, "w") as f:
                        json.dump(
                            {
                                "recv_ns": {str(k): v for k, v in r.recv_ns.items()},
                                "recv_tos": {str(k): v for k, v in r.recv_tos.items()},
                            },
                            f,
                        )
                    os._exit(0)
                except BaseException:
                    import traceback

                    traceback.print_exc()
                    os._exit(3)
            children.append(recv_pid)
            os.close(port_w)
            os.close(t0_r)
            port = int(os.read(port_r, 16).decode())
            os.close(port_r)
            t0 = mono_ns() + 300_000_000
            os.write(t0_w, struct.pack("<Q", t0))
            os.close(t0_w)
            ssock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
            for seq, offset_ns, payload, ect in events:
                target_ns = t0 + offset_ns
                while mono_ns() < target_ns - 300_000:
                    time.sleep((target_ns - 300_000 - mono_ns()) / 1e9)
                while mono_ns() < target_ns:
                    pass
                if ect:
                    ssock.setsockopt(socket.IPPROTO_IP, socket.IP_TOS, ECT0)
                else:
                    ssock.setsockopt(socket.IPPROTO_IP, socket.IP_TOS, 0)
                pre = mono_ns()
                ssock.sendto(make_datagram(seq, payload), ("127.0.0.1", port))
                post = mono_ns()
                log.send_pre[seq] = pre
                log.send_post[seq] = post
            ssock.close()
            _, status = os.waitpid(recv_pid, 0)
            children.remove(recv_pid)
            if status != 0:
                raise RuntimeError(f"the {leg} receiver child exited {status}")
            with open(child_log) as f:
                child = json.load(f)
            log.recv_ns = {int(k): v for k, v in child["recv_ns"].items()}
            log.recv_tos = {int(k): v for k, v in child["recv_tos"].items()}
        else:
            # The egress leg: the sender joins member A; the gate
            # (unpoliced) receives.
            rsock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
            rsock.setsockopt(socket.SOL_SOCKET, socket.SO_RCVBUF, RCVBUF)
            rsock.setsockopt(socket.SOL_IP, socket.IP_RECVTOS, 1)
            rsock.bind(("127.0.0.1", port))
            pipe_r, pipe_w = os.pipe()
            t0 = mono_ns() + 300_000_000
            send_pid = os.fork()
            if send_pid == 0:
                rsock.close()
                os.close(pipe_w)
                sender_child(str(dir_a / "cgroup.procs"), port, events, str(child_log), pipe_r)
            os.close(pipe_r)
            os.write(pipe_w, struct.pack("<Q", t0))
            os.close(pipe_w)
            children.append(send_pid)
            receiver_loop(rsock, t0 + last_offset + 3_000_000_000, log)
            _, status = os.waitpid(send_pid, 0)
            children.remove(send_pid)
            if status != 0:
                raise RuntimeError(f"the {leg} sender child exited {status}")
            with open(child_log) as f:
                rows = json.load(f)
            for seq, pre, post in rows:
                log.send_pre[seq] = pre
                log.send_post[seq] = post
            rsock.close()
        limits = status_limits(binary)
        row_a = row_for(limits, id_a)
        row_b = row_for(limits, id_b)
        if row_a is None:
            raise RuntimeError(f"the status document carries no row for member A (cg:{id_a})")
    finally:
        # The teardown never masks the leg's own verdict: a child
        # still mid-schedule (the first live run's crash class) is
        # killed and reaped FIRST, the policy rows go second, and
        # the directories last with a short retry — an ephemeral-VM
        # leftover is a loud warning, never a silent pass.
        for pid in list(children):
            try:
                os.kill(pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
        for pid in list(children):
            try:
                os.waitpid(pid, 0)
            except ChildProcessError:
                pass
            children.remove(pid)
        run_zyn(binary, ["u", target])
        for d in (dir_a, dir_b):
            for _attempt in range(3):
                try:
                    d.rmdir()
                    break
                except OSError:
                    time.sleep(0.1)
            else:
                print(
                    f"Z29: WARNING - {d} could not be removed (a member "
                    "still lives); the VM is ephemeral, the verdict stands"
                )
    return events, log, row_a, row_b


def build_twin_input(leg: str, spec: dict, events, log: WireLog):
    """Assemble the twin's input document from the observed clocks.

    The interval law per direction: egress is bounded by the
    sender's own [pre, post] clock pair; ingress by [pre-send,
    recvmsg-return] for arrived events and [pre-send, post-send +
    the measured latency allowance] for dropped ones (a dropped
    datagram books no recv clock — the allowance doubles the widest
    observed arrival latency, floored at 2 ms).
    """
    latencies = [
        log.recv_ns[seq] - log.send_pre[seq] for seq, _, _, _ in events if seq in log.recv_ns
    ]
    allowance = max((max(latencies) * 2) if latencies else 0, 2_000_000)
    twin_events = []
    for seq, _, payload, ect in events:
        pre = log.send_pre[seq]
        post = log.send_post[seq]
        if spec["ingress"]:
            hi = log.recv_ns.get(seq, post + allowance)
        else:
            hi = post
        twin_events.append(
            {"seq": seq, "payload_bytes": payload, "ect": ect, "lo_ns": pre, "hi_ns": max(pre, hi)}
        )
    rate_bytes = {"100kb": 100_000, "1kb": 1_000}[spec["rate"]]
    return {"rate_bytes_per_sec": rate_bytes, "events": twin_events}


def run_twin(twin: str, doc: dict, workdir: Path, leg: str):
    in_path = workdir / f"{leg}-input.json"
    out_path = workdir / f"{leg}-output.json"
    in_path.write_text(json.dumps(doc), encoding="utf-8")
    env = dict(os.environ)
    env["ZYNTRALIUM_PARITY_INPUT"] = str(in_path)
    env["ZYNTRALIUM_PARITY_OUTPUT"] = str(out_path)
    proc = subprocess.run(
        [twin, "replay::parity_lane_replay", "--exact", "--test-threads=1", "-q"],
        capture_output=True,
        text=True,
        timeout=120,
        env=env,
    )
    if proc.returncode != 0:
        raise RuntimeError(f"the twin replay failed for leg {leg}: {proc.stderr.strip()[:300]}")
    return json.loads(out_path.read_text(encoding="utf-8"))


# ── the comparator ─────────────────────────────────────────────────────────


def kernel_truth(seq: int, log: WireLog):
    """(arrived, ce) — the wire's own words."""
    if seq not in log.recv_ns:
        return (False, False)
    tos = log.recv_tos.get(seq)
    return (True, tos is not None and (tos & CE_MASK) == CE_MARKED)


def compare_events(leg: str, events, log: WireLog, twin_out: dict):
    """The per-event law: every CERTAIN event's kernel truth equals
    the twin's verdict. Returns (mismatches, certain, gray)."""
    mismatches = []
    certain = gray = 0
    by_seq = {e["seq"]: e for e in twin_out["events"]}
    for seq, _, _, _ in events:
        pred = by_seq.get(seq)
        if pred is None:
            mismatches.append(f"seq {seq}: the twin document carries no prediction")
            continue
        if not pred["certain"]:
            gray += 1
            continue
        certain += 1
        arrived, ce = kernel_truth(seq, log)
        verdict = pred["verdict"]
        if verdict == "allow" and not (arrived and not ce):
            mismatches.append(
                f"seq {seq}: predicted allow, the wire says {'ce' if ce else 'absent'}"
            )
        elif verdict == "ce" and not (arrived and ce):
            mismatches.append(
                f"seq {seq}: predicted ce, the wire says {'plain' if arrived else 'absent'}"
            )
        elif verdict == "drop" and arrived:
            mismatches.append(f"seq {seq}: predicted drop, the wire says delivered")
    return mismatches, certain, gray


def compare_counters(leg: str, row: dict, twin_out: dict):
    """The counter law: the six ledger words inside the certain
    aggregates plus the gray hull (exact at gray == 0)."""
    c = twin_out["certain"]
    gray = twin_out["gray_count"]
    gray_bytes = twin_out.get("gray_delivered_bytes_hi", 0)
    problems = []
    # The hull's units: packet counters widen by the gray EVENT count
    # (each gray event lands in exactly one packet column), byte
    # counters by the gray BYTES hull (each gray event's skb volume
    # is the widest it can move).
    for field, lo, width in (
        ("packets_allowed", c["allowed_packets"], gray),
        ("bytes_allowed", c["allowed_bytes"], gray_bytes),
        ("packets_dropped", c["dropped_packets"], gray),
        ("bytes_dropped", c["dropped_bytes"], gray_bytes),
        ("ce_marked_packets", c["ce_packets"], gray),
        ("ce_marked_bytes", c["ce_bytes"], gray_bytes),
    ):
        measured = row.get(field)
        if not isinstance(measured, int):
            problems.append(f"{field}: the status row carries no int ({measured!r})")
            continue
        if not (lo <= measured <= lo + width):
            problems.append(f"{field}: measured {measured} outside the hull [{lo}, {lo + width}]")
    return problems


def compare_ring(leg: str, row: dict, twin_out: dict, read_ns: int):
    """The ring law: wherever the 8-slot alignment is knowable (the
    seconds from the twin's series through the read second were all
    stamped by the schedule's design), the series bytes equal the
    twin's per-second delivered series; peak_bytes sits inside the
    completed windows' hull."""
    direction = "upload" if leg == "ul" else "download"
    ring = row.get("rate_ring")
    if not isinstance(ring, dict):
        return ["rate_ring: the status row carries no ring"]
    side = ring.get(direction)
    if not isinstance(side, dict):
        return [f"rate_ring.{direction}: the status row carries no series"]
    series = side.get("bytes")
    if not isinstance(series, list) or len(series) != RING_SLOTS:
        return [f"rate_ring.{direction}.bytes: expected {RING_SLOTS} slots"]
    problems = []
    lo_map = {second: bytes_ for second, bytes_ in twin_out["windows_lo"]}
    hi_map = {second: bytes_ for second, bytes_ in twin_out["windows_hi"]}
    if not lo_map:
        return problems
    read_sec = read_ns // 1_000_000_000
    first_sec = min(lo_map)
    last_sec = max(lo_map)
    # Knowable alignment: every second from the twin's first window
    # through the read second was stamped (the schedule's tail
    # guarantees it inside the leg; the read rides the same second
    # the last event did, within the driver's teardown latency).
    span = [s for s in range(first_sec, last_sec + 1) if s in lo_map]
    if len(span) != last_sec - first_sec + 1:
        # A coverage gap: compare only the knowable tail run.
        run_start = last_sec
        while run_start - 1 in lo_map:
            run_start -= 1
        first_sec = run_start
        span = [s for s in range(first_sec, last_sec + 1)]
    comparable = 0
    for second in span:
        pos = RING_SLOTS - 1 - (read_sec - second)
        if not 0 <= pos < RING_SLOTS:
            continue
        lo, hi = lo_map[second], hi_map[second]
        if not lo <= series[pos] <= hi:
            problems.append(
                f"rate_ring.{direction} slot {pos} (second {second}): "
                f"measured {series[pos]} outside the hull [{lo}, {hi}]"
            )
        comparable += 1
    if comparable < 2:
        problems.append(
            f"rate_ring.{direction}: only {comparable} second(s) comparable — "
            "the leg's coverage law is broken"
        )
    peak = side.get("peak_bytes")
    if isinstance(peak, int) and lo_map:
        completed_lo = [lo_map[s] for s in span if s < read_sec]
        completed_hi = [hi_map[s] for s in span if s < read_sec]
        if completed_lo:
            if not (min(completed_lo) <= peak <= max(completed_hi)):
                problems.append(
                    f"rate_ring.{direction}.peak_bytes: measured {peak} outside "
                    f"the completed hull [{min(completed_lo)}, {max(completed_hi)}]"
                )
    return problems


# ── the leg verdict ────────────────────────────────────────────────────────


def run_leg(leg: str, binary: str, twin: str, workdir: Path):
    spec = LEG_SPECS[leg]
    events, log, row_a, row_b = drive_leg(leg, spec, binary, workdir)
    read_ns = mono_ns()
    twin_out = run_twin(twin, build_twin_input(leg, spec, events, log), workdir, leg)
    mismatches, certain, gray = compare_events(leg, events, log, twin_out)
    problems = list(mismatches)
    problems += compare_counters(leg, row_a, twin_out)
    problems += compare_ring(leg, row_a, twin_out, read_ns)
    # The hygiene law: the idle member books zero.
    for field in ("packets_allowed", "packets_dropped", "ce_marked_packets"):
        if isinstance(row_b, dict) and row_b.get(field, 0) != 0:
            problems.append(f"hygiene: the idle member B booked {field}={row_b[field]}")
    # The mixture law: the leg proves both verdict classes.
    c = twin_out["certain"]
    if c["allowed_packets"] < 3:
        problems.append(f"mixture: only {c['allowed_packets']} certain allows — vacuous")
    if c["dropped_packets"] < 2:
        problems.append(f"mixture: only {c['dropped_packets']} certain drops — vacuous")
    if leg == "ecn" and c["ce_packets"] < 1:
        problems.append("mixture: the ECN leg proved no delivered CE mark")
    interval_max = max(
        (e["hi_ns"] - e["lo_ns"]) for e in build_twin_input(leg, spec, events, log)["events"]
    )
    total = len(events)
    return {
        "leg": leg,
        "problems": problems,
        "certain": certain,
        "gray": gray,
        "total": total,
        "interval_ns": interval_max,
        "twin": twin_out,
    }


def budget_verdicts(ledger: dict, result: dict):
    """The gray/interval/certain budget laws — deferred (census
    rows) while the ledger is unarmed, enforced once armed."""
    row = ledger["legs"][result["leg"]]
    rows = []
    if row["gray_budget"] is None:
        rows.append(
            f"MASS-PARITY-CENSUS: {result['leg']} gray={result['gray']} "
            f"interval_ns={result['interval_ns']} certain={result['certain']}/{result['total']}"
        )
    else:
        if result["gray"] > row["gray_budget"]:
            result["problems"].append(
                f"gray law: measured {result['gray']} > budget {row['gray_budget']}"
            )
        if result["interval_ns"] > row["interval_ns_budget"]:
            result["problems"].append(
                f"interval law: measured {result['interval_ns']} > budget {row['interval_ns_budget']}"
            )
        if result["certain"] < row["certain_events_min"]:
            result["problems"].append(
                f"certain law: measured {result['certain']} < floor {row['certain_events_min']}"
            )
    return rows


# ── self-test (rootless) ───────────────────────────────────────────────────


def self_test() -> int:
    """The instrument's own teeth, counted: the ledger audit's
    negative probes and the comparator's red team."""
    failures = []
    checks = 0

    def check(name, ok):
        nonlocal checks
        checks += 1
        if not ok:
            failures.append(name)

    base = {
        "schema": 1,
        "armed": False,
        "legs": {
            name: {
                "gray_budget": None,
                "interval_ns_budget": None,
                "certain_events_min": None,
                "history": [],
            }
            for name in LEG_NAMES
        },
    }
    check("the committed ledger holds", not validate_ledger(load_ledger(LEDGER_PATH)))
    check("schema drift fails", bool(validate_ledger({**base, "schema": 2})))
    armed_legs = {}
    for name in LEG_NAMES:
        if name == "dl":
            armed_legs[name] = base["legs"][name]
        else:
            armed_legs[name] = {
                "gray_budget": 0,
                "interval_ns_budget": 0,
                "certain_events_min": 1,
                "history": [{"kind": "pin", "source": "t", "reason": "t"}],
            }
    check(
        "armed with null budgets fails",
        bool(validate_ledger({**base, "armed": True, "legs": armed_legs})),
    )
    check(
        "a missing leg fails",
        bool(
            validate_ledger(
                {
                    **base,
                    "legs": {k: v for k, v in base["legs"].items() if k != "ul"},
                }
            )
        ),
    )
    check(
        "a bad budget type fails",
        bool(
            validate_ledger(
                {
                    **base,
                    "legs": {**base["legs"], "dl": {**base["legs"]["dl"], "gray_budget": "0"}},
                }
            )
        ),
    )
    check(
        "history without a pin opening fails",
        bool(
            validate_ledger(
                {
                    **base,
                    "legs": {
                        **base["legs"],
                        "dl": {
                            **base["legs"]["dl"],
                            "history": [{"kind": "raise", "source": "t", "reason": "t"}],
                        },
                    },
                }
            )
        ),
    )

    # The comparator red team: a healthy pair passes, each seeded
    # fault goes red.
    class L(WireLog):
        pass

    healthy_log = L()
    healthy_log.recv_ns = {1: 1_000, 2: 2_000}
    healthy_log.recv_tos = {1: 0, 2: 0}
    events = [(1, 0, 100, False), (2, 0, 100, False), (3, 0, 100, False)]
    healthy_twin = {
        "events": [
            {"seq": 1, "verdict": "allow", "certain": True, "lo": "allow", "hi": "allow"},
            {"seq": 2, "verdict": "allow", "certain": True, "lo": "allow", "hi": "allow"},
            {"seq": 3, "verdict": "drop", "certain": True, "lo": "drop", "hi": "drop"},
        ],
        "certain": {
            "allowed_packets": 2,
            "allowed_bytes": 256,
            "dropped_packets": 1,
            "dropped_bytes": 128,
            "ce_packets": 0,
            "ce_bytes": 0,
        },
        "gray_count": 0,
        "gray_delivered_bytes_hi": 0,
        "windows_lo": [[10, 384], [11, 384]],
        "windows_hi": [[10, 384], [11, 384]],
    }
    m, c_, g = compare_events("dl", events, healthy_log, healthy_twin)
    check("the healthy pair passes", not m and c_ == 3 and g == 0)
    flipped = json.loads(json.dumps(healthy_twin))
    flipped["events"][2]["verdict"] = "allow"
    m, _, _ = compare_events("dl", events, healthy_log, flipped)
    check("a flipped verdict goes red", bool(m))
    missing = json.loads(json.dumps(healthy_twin))
    del missing["events"][1]
    m, _, _ = compare_events("dl", events, healthy_log, missing)
    check("a missing prediction goes red", bool(m))
    gray_out = json.loads(json.dumps(healthy_twin))
    gray_out["events"][2]["certain"] = False
    gray_out["gray_count"] = 1
    gray_out["certain"]["dropped_packets"] = 0
    gray_out["certain"]["dropped_bytes"] = 0
    gray_out["gray_delivered_bytes_hi"] = 128
    gray_out["windows_lo"] = [[10, 256]]
    gray_out["windows_hi"] = [[10, 384]]
    m, c_, g = compare_events("dl", events, healthy_log, gray_out)
    check("a gray event is excluded and counted", not m and g == 1 and c_ == 2)

    healthy_row = {
        "packets_allowed": 2,
        "bytes_allowed": 256,
        "packets_dropped": 1,
        "bytes_dropped": 128,
        "ce_marked_packets": 0,
        "ce_marked_bytes": 0,
    }
    check("the healthy counters pass", not compare_counters("dl", healthy_row, healthy_twin))
    drifted = dict(healthy_row, packets_allowed=3)
    check("counter drift goes red", bool(compare_counters("dl", drifted, healthy_twin)))
    hull_row = dict(healthy_row, packets_allowed=3, packets_dropped=0)
    check("the gray hull admits the in-between", not compare_counters("dl", hull_row, gray_out))

    healthy_ring_row = {
        "rate_ring": {
            "download": {
                "bytes": [0, 0, 0, 0, 0, 0, 384, 384],
                "live_samples": 2,
                "peak_bytes": 384,
            }
        },
    }
    read_ns = (11 + 1) * 1_000_000_000 - 1
    check(
        "the healthy ring passes", not compare_ring("dl", healthy_ring_row, healthy_twin, read_ns)
    )
    bad_ring = json.loads(json.dumps(healthy_ring_row))
    bad_ring["rate_ring"]["download"]["bytes"][6] = 999
    check("a drifted ring slot goes red", bool(compare_ring("dl", bad_ring, healthy_twin, read_ns)))

    # The wire-loop unit: a real loopback datagram through
    # receiver_loop (the first live run's crash class - the recvmsg
    # return order - pinned rootlessly so it can never ride again:
    # a socket pair, an ECT-marked send, the loop drains it and the
    # seq and TOS must both book).
    wa = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    wa.setsockopt(socket.SOL_IP, socket.IP_RECVTOS, 1)
    wa.bind(("127.0.0.1", 0))
    wport = wa.getsockname()[1]
    wb = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    wb.setsockopt(socket.IPPROTO_IP, socket.IP_TOS, ECT0)
    wb.sendto(make_datagram(7, 100), ("127.0.0.1", wport))
    wlog = WireLog()
    receiver_loop(wa, mono_ns() + 300_000_000, wlog)
    check(
        "the loopback wire unit books seq and TOS",
        7 in wlog.recv_ns and wlog.recv_tos.get(7) == ECT0,
    )
    wa.close()
    wb.close()

    # The interval builder: egress tight, ingress arrived/dropped.
    spec = {"ingress": True, "rate": "100kb"}
    log2 = L()
    log2.send_pre = {1: 5_000, 2: 9_000}
    log2.send_post = {1: 5_100, 2: 9_100}
    log2.recv_ns = {1: 5_400}
    ev2 = [(1, 0, 100, False), (2, 0, 100, False)]
    doc = build_twin_input("dl", spec, ev2, log2)
    check(
        "the arrived ingress interval spans send-to-recv",
        doc["events"][0]["lo_ns"] == 5_000 and doc["events"][0]["hi_ns"] == 5_400,
    )
    check(
        "the dropped ingress interval carries the allowance",
        doc["events"][1]["hi_ns"] >= 9_100 + 2_000_000,
    )
    doc_e = build_twin_input("ul", {"ingress": False, "rate": "100kb"}, ev2, log2)
    check(
        "the egress interval is the send clock pair",
        doc_e["events"][0]["lo_ns"] == 5_000 and doc_e["events"][0]["hi_ns"] == 5_100,
    )

    for name in failures:
        print(f"SELF-TEST FAIL: {name}")
    print(f"self-test: {checks - len(failures)}/{checks} checks green")
    return 1 if failures else 0


# ── main ───────────────────────────────────────────────────────────────────


def main() -> int:
    parser = argparse.ArgumentParser(description="the twin-parity lane's gate (night-frontier-Z29)")
    parser.add_argument("--binary", default="/opt/zyntralium/zyntralium")
    parser.add_argument("--twin", default="/opt/zyntralium/parity-twin")
    parser.add_argument("--ledger", default=str(LEDGER_PATH))
    parser.add_argument("--leg", choices=[*LEG_NAMES, "all"], default="all")
    parser.add_argument("--self-test", action="store_true", help="rootless audit, no kernel")
    args = parser.parse_args()

    if args.self_test:
        return self_test()

    ledger = load_ledger(Path(args.ledger))
    errors = validate_ledger(ledger)
    if errors:
        for e in errors:
            fail(f"the ledger does not hold: {e}")
        return 2
    if os.geteuid() != 0:
        fail("the live legs need root (cgroup writes, eBPF pins)")
        return 2
    if not os.access(args.twin, os.X_OK):
        fail(f"the twin binary is missing or not executable: {args.twin}")
        return 2

    legs = LEG_NAMES if args.leg == "all" else (args.leg,)
    import tempfile

    ok = True
    with tempfile.TemporaryDirectory(prefix="z29-") as tmp:
        workdir = Path(tmp)
        for leg in legs:
            try:
                result = run_leg(leg, args.binary, args.twin, workdir)
            except (RuntimeError, OSError) as e:
                fail(f"leg {leg}: {e}")
                ok = False
                continue
            for row in budget_verdicts(ledger, result):
                print(row)
            if result["problems"]:
                ok = False
                for p in result["problems"]:
                    fail(f"leg {leg}: {p}")
            else:
                info(
                    f"leg {leg}: parity holds — {result['total']} events, "
                    f"{result['certain']} certain, {result['gray']} gray, "
                    f"counters inside the hull"
                )
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
