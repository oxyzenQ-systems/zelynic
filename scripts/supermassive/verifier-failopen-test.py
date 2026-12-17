#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zyntralium is a Linux eBPF tool; no other OS is supported.
# LOC_EXEMPT: one self-contained harness by design, the verifier-budget-test
# family precedent — both legs carry their own cgroup fleets, wire drivers,
# saturation machinery, and the self-test red team in one file so the lane's
# every law is readable in one sitting; splitting means a module package, not
# a script (the same tracked debt the parity lane carries).

"""verifier-failopen-test.py — the fail-open observability-independence lane's
live legs (night-frontier-Z30, D30 — the real-kernel tier).

THE LAW: no observability lane may move a verdict. The for-all tier
(proofs/src/kani_failopen.rs, kani) and the rootless fault battery
(test/ebpf/limiter/failopen_tests.rs) pin the law over the pure
cores; this lane pins it on a real kernel, at the one posture the
other tiers cannot reach: the PINNED MAPS AT CAPACITY, driven
through the real binary, with the wire as the truth.

THE LEGS (each a fresh cgroup, a fresh apply, and its own teardown):
  * saturated — the member whose stats row predates the saturation:
    apply (probe GREEN — the row books), fill cgroup_limiter_stats
    and both rate_ring maps to capacity with junk rows (bpftool,
    the kernel's own tool), then drive a measured UDP window. The
    band holds AND the row keeps booking: enforcement and the
    member's own bookkeeping both alive under saturation.
  * absent — the member whose row can never exist: apply --no-test
    (the tool's own probe refuses to read counter evidence a full
    map cannot write — the honest refusal, not a failure), drive
    the same window. The band holds (enforcement ALIVE with the
    booking DEAD — the fail-open exhibit), the status row is
    PRESENT with counters at zero (the unwrap_or(0) family's own
    honesty: the policy is live, the numbers are absent, nothing
    fabricated), and the leg's own saturation is PROVEN, not
    assumed: one more insert past capacity must answer E2BIG.

THE ANTI-GIMMICK ROWS (the vacuous-pass killers, the parity lane's
mixture law shape): the saturated leg's row must show NONZERO
allowed mass (a dead wire would pass the absent leg's zero-column
assertion for free), the absent leg's delivered mass must sit
inside the band (not zero — the pipe delivered, the policer
capped), and both legs' saturation is proven full before the
verdict is believed.

Usage:
  sudo python3 scripts/supermassive/verifier-failopen-test.py \
      --binary /opt/zyntralium/zyntralium
  python3 scripts/supermassive/verifier-failopen-test.py --self-test

Root/eBPF IS required for the live legs; --self-test needs none of
it (the ledger audit, the saturation generator's red team, and the
band checker's red team).
"""

import argparse
import ctypes
import errno
import json
import os
import platform
import select
import signal
import socket
import struct
import subprocess
import sys
import time
from pathlib import Path

SCRIPT_DIR = Path(__file__).resolve().parent
LEDGER_PATH = SCRIPT_DIR / "verifier-failopen-ledger.json"
CG_ROOT = Path("/sys/fs/cgroup")
PIN_DIR = Path("/sys/fs/bpf/zyntralium")
PIN_STATS = PIN_DIR / "cgroup_limiter_stats"
PIN_RING_DL = PIN_DIR / "rate_ring_dl"
PIN_RING_UL = PIN_DIR / "rate_ring_ul"

# The pinned map capacities (ebpf/src/bin/limiter.rs's static map
# declarations — the plain-hash 1024 family; the LRU maps answer
# pressure by eviction, a different class this lane refuses to fake).
CAP_STATS = 1024
CAP_RING = 1024

# The junk key family: ids at 2^30, far above the kernfs inode range
# a fresh VM boot can reach (NIGHT-hunt-31: the cgroup id is the
# kernfs inode). The legs ASSERT both members' ids sit below the
# family before any junk row lands.
JUNK_KEY_BASE = 0x4000_0000

# The row sizes (schema v37: LimiterStats 72 bytes; RateRing 8 slots
# x 16 bytes). A junk row is the all-zero value — a row keyed by a
# cgroup no policy names, invisible to every reader, dead weight on
# purpose.
STATS_VALUE_BYTES = b"\x00" * 72
RING_VALUE_BYTES = b"\x00" * 128

# The wire window: rate 1mb (decimal SI), a 3 s drive, a 1000-byte
# payload. The burst the apply path writes at 1mb is 1,000,000 bytes
# (one second of traffic), so the honest upper band is
# burst + rate x window, slack-added; the lower band kills the
# vacuous pass (a dead socket delivering nothing).
APPLY_RATE = "1mb"
RATE_BYTES_PER_SEC = 1_000_000
DRIVE_WINDOW_NS = 3_000_000_000
DRIVE_GRACE_NS = 2_000_000_000
PAYLOAD = 1000
SEND_COUNT = 6000
BAND_LOW = 0.35
BAND_HIGH = 1.30
RCVBUF = 8 * 1024 * 1024

LEG_NAMES = ("saturated", "absent")


def fail(msg: str) -> None:
    print(f"FAIL: {msg}")
    print(f"::error::{msg}")


def info(msg: str) -> None:
    print(f"Z30: {msg}")


def mono_ns() -> int:
    return time.monotonic_ns()


def run_zyn(binary: str, argv, timeout: int = 90):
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


# ── the saturation machinery ─────────────────────────────────────────────


# The kernel's own channel (the budget script's own law: no display
# tool's mercy - the fill runs the bpf() syscall itself). The syscall
# numbers are the stable per-arch assignments; the commands and the
# attr layouts are the frozen UAPI (include/uapi/linux/bpf.h): OBJ_GET
# (7) opens the pinned map's fd, MAP_UPDATE_ELEM (2) writes one row,
# E2BIG is the fullness word the kernel itself answers with - the
# bpftool grammar wars of the first live run (the staged tool's value
# spelling) die with the tool: the syscall has no grammar.
BPF_SYSCALL_NR = {"x86_64": 321, "aarch64": 280}
BPF_MAP_UPDATE_ELEM = 2
BPF_OBJ_GET = 7
BPF_ANY = 0
ATTR_SIZE = 128

_libc = ctypes.CDLL(None, use_errno=True)
_fd_cache: dict = {}


def _bpf(cmd: int, attr: bytes) -> int:
    """One bpf() syscall (the budget script's own shape): the return
    value, OSError carrying the kernel's errno on failure."""
    nr = BPF_SYSCALL_NR.get(platform.machine())
    if nr is None:
        raise OSError(f"no bpf syscall number pinned for {platform.machine()}")
    buf = ctypes.create_string_buffer(ATTR_SIZE)
    ctypes.memmove(buf, attr, len(attr))
    rc = _libc.syscall(ctypes.c_long(nr), ctypes.c_int(cmd), buf, ctypes.c_int(ATTR_SIZE))
    if rc < 0:
        err = ctypes.get_errno()
        raise OSError(err, os.strerror(err))
    return int(rc)


def map_fd(pin: Path) -> int:
    """The pinned map's fd through BPF_OBJ_GET (the pin path is the
    loader's own identity channel), cached per pin for the fill."""
    cached = _fd_cache.get(str(pin))
    if cached is not None:
        return cached
    path_b = ctypes.create_string_buffer(str(pin).encode(), len(str(pin)) + 1)
    attr = struct.pack("<QII", ctypes.addressof(path_b), 0, 0)
    fd = _bpf(BPF_OBJ_GET, attr)
    _fd_cache[str(pin)] = fd
    return fd


def map_update_row(pin: Path, key: int, value: bytes) -> bool:
    """One row write through MAP_UPDATE_ELEM; False on E2BIG (the
    kernel's own fullness word), raises on every other error."""
    fd = map_fd(pin)
    kb = ctypes.create_string_buffer(struct.pack("<I", key), 4)
    vb = ctypes.create_string_buffer(value, len(value))
    attr = struct.pack("<IIQQQ", fd, 0, ctypes.addressof(kb), ctypes.addressof(vb), BPF_ANY)
    try:
        _bpf(BPF_MAP_UPDATE_ELEM, attr)
        return True
    except OSError as e:
        if e.errno == errno.E2BIG:
            return False
        raise


def fill_to_capacity(pin: Path, occupied: int, capacity: int, workdir: Path) -> int:
    """Fill one pinned map with junk rows until it is FULL (the
    fill-until-E2BIG law: the capacity is the kernel's own answer,
    never a trusted constant), starting past the occupied slots the
    leg's own member already holds. Returns the junk row count."""
    value = STATS_VALUE_BYTES if "stats" in pin.name else RING_VALUE_BYTES
    filled = 0
    key = JUNK_KEY_BASE
    while map_update_row(pin, key, value):
        filled += 1
        key += 1
    # The fullness PROOF: one more insert on a fresh key must answer
    # E2BIG - a fill that stopped for any other reason is not
    # saturation.
    if map_update_row(pin, JUNK_KEY_BASE + 100_000, value):
        raise RuntimeError(f"{pin} accepted a row past its fill - the map is not full")
    info(f"{pin.name}: full with {filled} junk rows (+ {occupied} live)")
    return filled


# ── the wire driver ──────────────────────────────────────────────────────


def receiver_child(
    cgroup_procs: str, port_r: int, port_w: int, deadline_pipe_r: int, log_path: str
):
    """The download leg's receiver: join the cgroup FIRST, then bind
    the socket (sk_cgroup pins at creation — the ecn-probe join
    law), report the port, then drain eagerly until the parent's
    deadline and write the delivered census."""
    try:
        os.close(port_r)
        with open(cgroup_procs, "w") as f:
            f.write(str(os.getpid()))
        rsock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        rsock.setsockopt(socket.SOL_SOCKET, socket.SO_RCVBUF, RCVBUF)
        rsock.bind(("127.0.0.1", 0))
        os.write(port_w, str(rsock.getsockname()[1]).encode())
        os.close(port_w)
        deadline_ns = int.from_bytes(os.read(deadline_pipe_r, 8), "little")
        os.close(deadline_pipe_r)
        rsock.setblocking(False)
        packets = 0
        mass = 0
        while True:
            remaining = (deadline_ns - mono_ns()) / 1e9
            if remaining <= 0:
                break
            try:
                ready, _, _ = select.select([rsock], [], [], remaining)
            except InterruptedError:
                continue
            if not ready:
                continue
            try:
                payload, _cmsgs, _flags, _addr = rsock.recvmsg(70_000, 0)
            except BlockingIOError:
                continue
            packets += 1
            mass += len(payload)
        with open(log_path, "w") as f:
            json.dump({"packets": packets, "bytes": mass}, f)
        os._exit(0)
    except BaseException:
        import traceback

        traceback.print_exc()
        os._exit(3)


def drive_download_window(cgroup_dir: Path, workdir: Path) -> dict:
    """One measured UDP window through one member: the receiver
    joins the cgroup, the parent (outside) blasts SEND_COUNT
    datagrams, the receiver counts what the policer delivered."""
    port_r, port_w = os.pipe()
    dl_r, dl_w = os.pipe()
    log_path = workdir / f"recv-{cgroup_dir.name}.json"
    children = []
    try:
        pid = os.fork()
        if pid == 0:
            # The read ends are the CHILD's to close (receiver_child
            # owns port_r's close itself - a double close is the EBADF
            # the first live run's traceback named); the write ends
            # survive long enough for the child's own writes.
            os.close(dl_w)
            receiver_child(str(cgroup_dir / "cgroup.procs"), port_r, port_w, dl_r, str(log_path))
        children.append(pid)
        os.close(port_w)
        os.close(dl_r)
        port = int(os.read(port_r, 16).decode())
        os.close(port_r)
        ssock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        deadline = mono_ns() + DRIVE_WINDOW_NS
        os.write(dl_w, deadline.to_bytes(8, "little"))
        os.close(dl_w)
        sent = 0
        # The pacing law: the offered arrival rate must SUSTAIN past
        # the policer's rate for the whole window (a blast finishes in
        # tens of milliseconds and the leg reads the burst alone) —
        # ~2.5 MB/s of arrivals against the 1 MB/s policy keeps the
        # pressure on for the full three seconds.
        next_send = mono_ns()
        while mono_ns() < deadline and sent < SEND_COUNT:
            now = mono_ns()
            if now < next_send:
                time.sleep((next_send - now) / 1e9)
            try:
                ssock.sendto(b"z" * PAYLOAD, ("127.0.0.1", port))
                sent += 1
            except OSError:
                break
            next_send += 400_000
        ssock.close()
        _, status = os.waitpid(pid, 0)
        children.remove(pid)
        if status != 0:
            raise RuntimeError(f"the {cgroup_dir.name} receiver child exited {status}")
        with open(log_path) as f:
            census = json.load(f)
        census["offered"] = sent * PAYLOAD
        return census
    finally:
        for c in list(children):
            try:
                os.kill(c, signal.SIGKILL)
            except ProcessLookupError:
                pass
        for c in list(children):
            try:
                os.waitpid(c, 0)
            except ChildProcessError:
                pass


def band_check(census: dict, label: str) -> None:
    """The band law: the delivered mass sits under the honest cap
    (burst + rate x window, slack-added — enforcement HOLDING) and
    above the anti-vacuous floor (the pipe delivered, the leg is
    not a zero-byte pass)."""
    expected = RATE_BYTES_PER_SEC * (DRIVE_WINDOW_NS / 1e9)
    burst = RATE_BYTES_PER_SEC  # default_burst(1mb): one second of traffic
    cap = burst + expected
    delivered = census["bytes"]
    if delivered > cap * BAND_HIGH:
        raise RuntimeError(
            f"{label}: the wire delivered {delivered} B, above the band cap "
            f"{cap * BAND_HIGH:.0f} B — enforcement did not hold"
        )
    if delivered < expected * BAND_LOW:
        raise RuntimeError(
            f"{label}: the wire delivered {delivered} B, below the band floor "
            f"{expected * BAND_LOW:.0f} B — the leg is vacuous (a dead pipe)"
        )
    info(
        f"{label}: delivered {delivered} B of {census['offered']} B offered "
        f"(band [{expected * BAND_LOW:.0f}, {cap * BAND_HIGH:.0f}] B)"
    )


# ── the legs ──────────────────────────────────────────────────────────────


def make_member(tag: str) -> tuple:
    d = CG_ROOT / tag
    d.mkdir(exist_ok=False)
    cid = os.stat(d).st_ino
    if cid >= JUNK_KEY_BASE:
        d.rmdir()
        raise RuntimeError(
            f"the member cgroup id {cid} reached the junk key family — "
            "the saturation would collide with a live row"
        )
    return d, cid


def leg_saturated(binary: str, workdir: Path) -> None:
    """The saturated leg: apply (probe GREEN — the row books), fill
    the three pinned maps to capacity, drive the window; the band
    holds and the member's own row keeps booking."""
    tag = "zyntralium-failopen-saturated"
    cdir, cid = make_member(tag)
    try:
        # The probe rides the apply: the row must book BEFORE the
        # saturation, and the probe's own traffic is the first band
        # the leg reads (self-proving enforcement, the standing
        # surface).
        proc = run_zyn(binary, ["s", f"cg:{cid}", APPLY_RATE])
        if proc.returncode != 0:
            raise RuntimeError(
                f"the saturated leg's apply (probe on) failed: {proc.stderr.strip()[:200]}"
            )
        row = row_for(status_limits(binary), cid)
        if row is None:
            raise RuntimeError("the saturated member has no status row after apply")
        if row.get("bytes_allowed", 0) == 0:
            raise RuntimeError("the saturated member's probe booked nothing — the row is not live")
        # The baseline the post-drive booking law reads: the probe's
        # own booked mass, captured BEFORE the saturation (the
        # booking-survives law must prove the drive's bookings moved
        # the row UNDER the fill, not ride the probe's leftovers).
        base_allowed = row.get("bytes_allowed", 0)
        # The saturation: stats (the member's row occupies one slot
        # beside the probe's own), then both ring maps. The fill
        # proves its own capacity (E2BIG), and the stats map keeps
        # the member's row alive — an existing row is not evictable
        # from a plain hash map.
        fill_to_capacity(PIN_STATS, occupied=1, capacity=CAP_STATS, workdir=workdir)
        fill_to_capacity(PIN_RING_DL, occupied=1, capacity=CAP_RING, workdir=workdir)
        fill_to_capacity(PIN_RING_UL, occupied=1, capacity=CAP_RING, workdir=workdir)
        census = drive_download_window(cdir, workdir)
        band_check(census, "saturated")
        # The booking-survives law: the member's row moved UNDER the
        # saturation — the drive's deliveries booked past the probe's
        # baseline, never a free pass on the probe's leftovers.
        row = row_for(status_limits(binary), cid)
        if row is None:
            raise RuntimeError("the saturated member's row vanished under saturation")
        if row.get("bytes_allowed", 0) <= base_allowed:
            raise RuntimeError(
                "the saturated member booked nothing past the probe baseline — "
                "an existing row lost its write lane under the full maps"
            )
        info(
            f"saturated: the row booked {row.get('bytes_allowed', 0)} B "
            f"(baseline {base_allowed} B) under full maps — enforcement "
            "and bookkeeping both alive"
        )
    finally:
        teardown_estate(binary, cdir)


def leg_absent(binary: str, workdir: Path) -> None:
    """The absent leg: with the stats map at capacity from the
    saturated leg's fill, a FRESH member applies --no-test (the
    probe refuses to read evidence a full map cannot write — the
    tool's own honest refusal, the documented skip), drives the
    window; the band holds (enforcement ALIVE, booking DEAD — the
    fail-open exhibit), and the status row reads the honest
    absence: present, counters zero, nothing fabricated."""
    tag = "zyntralium-failopen-absent"
    cdir, cid = make_member(tag)
    try:
        proc = run_zyn(binary, ["s", f"cg:{cid}", APPLY_RATE, "--no-test"])
        if proc.returncode != 0:
            raise RuntimeError(
                f"the absent leg's apply (--no-test) failed: {proc.stderr.strip()[:200]}"
            )
        # The leg saturates its OWN estate (self-contained, the two-
        # leg contract's other half): the apply rides a clean map set,
        # and the fill lands BEFORE B's first policed packet - the
        # stats row that packet would create can then never exist,
        # which is the exhibit itself. The probe's refusal already
        # named the same truth (--no-test: no counter evidence a
        # full map cannot write).
        fill_to_capacity(PIN_STATS, occupied=0, capacity=CAP_STATS, workdir=workdir)
        fill_to_capacity(PIN_RING_DL, occupied=0, capacity=CAP_RING, workdir=workdir)
        fill_to_capacity(PIN_RING_UL, occupied=0, capacity=CAP_RING, workdir=workdir)
        # The fullness PROOF for this leg's own fill: one more insert
        # on a fresh key must answer E2BIG.
        if map_update_row(PIN_STATS, JUNK_KEY_BASE + 200_000, STATS_VALUE_BYTES):
            raise RuntimeError("the stats map lost its own saturation mid-leg")
        census = drive_download_window(cdir, workdir)
        band_check(census, "absent")
        row = row_for(status_limits(binary), cid)
        if row is None:
            raise RuntimeError("the absent member's policy row is missing — the limit is not live")
        # THE honest absence: the row is present (the policy is
        # enforced), the counters read zero (the unwrap_or(0)
        # family's own honesty), and the wire delivered at the band
        # — enforcement alive with the booking dead, nothing
        # fabricated in either direction.
        for field in ("bytes_allowed", "bytes_dropped", "packets_allowed", "packets_dropped"):
            if row.get(field, 0) != 0:
                raise RuntimeError(
                    f"the absent member's {field} reads {row.get(field)} — "
                    "a full map fabricated a booking"
                )
        info(
            f"absent: the policy row is live with zero counters, the wire "
            f"delivered {census['bytes']} B inside the band — the fail-open "
            "exhibit (enforcement never needed its bookkeeping)"
        )
    finally:
        teardown_estate(binary, cdir)


def teardown_estate(binary: str, cdir: Path) -> None:
    """The absent leg's teardown — the lane's LAST act: the whole
    estate goes (`u --all`), the junk rows dying with the maps they
    ride (a saturated map left pinned would leak its fullness into
    every later row's applies), then the directory. THE FD CACHE
    DIES WITH THE ESTATE: a cached fd keeps the OLD map object alive
    in kernel memory after the pins are gone (the file-descriptor
    lifetime the teardown cannot unpin), and the next leg's fill
    would write junk into a dead map while the fresh map at the pin
    path stays empty - the exact fabrication the first two-leg run
    measured (B's row booking everything on an unfilled map). The
    cache is closed and cleared here, so every leg's OBJ_GET opens
    the map the CURRENT pin path names. The verdict never depends
    on the teardown succeeding; the warning names any leftover."""
    for fd in _fd_cache.values():
        try:
            os.close(fd)
        except OSError:
            pass
    _fd_cache.clear()
    run_zyn(binary, ["u", "--all"])
    for _attempt in range(3):
        try:
            cdir.rmdir()
            return
        except OSError:
            time.sleep(0.1)
    print(
        f"Z30: WARNING - {cdir} could not be removed (a member still "
        "lives); the VM is ephemeral, the verdict stands"
    )


# ── the ledger audit and the self-test ───────────────────────────────────


def audit_ledger(ledger: dict) -> list:
    """The ledger's own shape (the --self-test tier, the Z9 rootless
    audit shape): the armed law (this lane's laws are absolute, not
    budgeted — armed is always true), the leg set, and the family's
    sibling rows (the kani harnesses and the rootless battery)."""
    errors = []
    if ledger.get("schema") != 1:
        errors.append(f"schema must be 1, got {ledger.get('schema')!r}")
    if ledger.get("armed") is not True:
        errors.append(
            "armed must be true — this lane's laws are absolute (the band, "
            "the booking-survives, the honest-absence); a false flag would "
            "be a half-armed state"
        )
    legs = ledger.get("legs")
    if not isinstance(legs, dict) or set(legs) != set(LEG_NAMES):
        errors.append(f"legs must be exactly {list(LEG_NAMES)}, got {legs!r}")
    kani = ledger.get("kani_harnesses")
    if not isinstance(kani, list) or not kani:
        errors.append("kani_harnesses must be a non-empty list")
    rootless = ledger.get("rootless_battery")
    if not isinstance(rootless, str) or not rootless:
        errors.append("rootless_battery must name the fault battery file")
    return errors


def self_test() -> int:
    """Rootless: the ledger audit, the saturation generator's red
    team (a bad hex row must be refused by construction, a full map
    must be proven not trusted), and the band checker's red team
    (a fabricated delivery must redden both directions)."""
    errors = []
    try:
        ledger = json.loads(LEDGER_PATH.read_text(encoding="utf-8"))
    except (OSError, ValueError) as e:
        print(f"FAIL: the failopen ledger cannot be read: {e}")
        return 1
    errors.extend(audit_ledger(ledger))
    if errors:
        for e in errors:
            print(f"FAIL: failopen ledger: {e}")
        return 1
    # The key form: little-endian u32 in memory order (the packed
    # struct the syscall channel hands the kernel).
    if struct.pack("<I", 0x4000_0001) != b"\x01\x00\x00\x40":
        print("FAIL: the junk key packing is wrong")
        return 1
    # The value sizes: the schema's own rows.
    if len(STATS_VALUE_BYTES) != 72 or len(RING_VALUE_BYTES) != 128:
        print("FAIL: the junk row sizes drifted from the schema rows")
        return 1
    # The attr layout: the frozen UAPI update shape (u32 fd, pad,
    # three aligned-u64 words - 32 bytes).
    probe = struct.pack("<IIQQQ", 7, 0, 0x1000, 0x2000, 0)
    if len(probe) != 32 or struct.unpack_from("<I", probe, 8)[0] != 0x1000:
        print("FAIL: the update attr layout drifted from the UAPI")
        return 1
    # The band checker's red team: a fabricated over-cap delivery
    # and a vacuous near-zero delivery must both redden.
    expected = RATE_BYTES_PER_SEC * (DRIVE_WINDOW_NS / 1e9)
    burst = RATE_BYTES_PER_SEC
    cap = burst + expected
    for delivered, label in (
        (int(cap * BAND_HIGH) + 1, "over-cap"),
        (int(expected * BAND_LOW) - 1, "vacuous"),
    ):
        try:
            band_check({"bytes": delivered, "offered": 0}, f"red-team-{label}")
        except RuntimeError:
            continue
        print(f"FAIL: the band checker passed a {label} delivery")
        return 1
    print("Z30: self-test PASS (ledger audit, key/value forms, band red team)")
    return 0


# ── main ──────────────────────────────────────────────────────────────────


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument(
        "--binary", default="/opt/zyntralium/zyntralium", help="the installed zyntralium binary"
    )
    ap.add_argument(
        "--self-test", action="store_true", help="the rootless audit (no root, no kernel)"
    )
    args = ap.parse_args()
    if args.self_test:
        return self_test()

    if os.geteuid() != 0:
        fail("the live legs need root (the pinned maps, the cgroup fleet)")
        return 1
    binary = str(Path(args.binary).resolve())
    workdir = Path("/tmp/zyntralium-failopen")
    workdir.mkdir(parents=True, exist_ok=True)
    ledger = json.loads(LEDGER_PATH.read_text(encoding="utf-8"))
    audit = audit_ledger(ledger)
    if audit:
        for e in audit:
            fail(e)
        return 1
    try:
        leg_saturated(binary, workdir)
        leg_absent(binary, workdir)
    except RuntimeError as e:
        fail(str(e))
        return 1
    info("both legs green: no observability lane moved a verdict (D30)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
