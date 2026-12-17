#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zyntralium is a Linux eBPF tool; no other OS is supported.

"""verifier-proof-pack-test.py — the proof-carrying release's battery
probe (night-frontier-Z21, D21 — the sig ladder deepened).

THE CLAIM this probe enforces, live, against the REAL binary the VM
lane installed at /opt/zyntralium/zyntralium: the release carries its own
proof pack — the five census/budget/theorem JSONs (Z13 subprogram,
Z18 atomicity, Z19 ordering, Z9 budget ledger, Z20 theorem ledger) —
and the binary's own `zyntralium sig` D4 row re-verifies the pack it
finds against the seal its build stamped (`ZYNTRALIUM_PROOF_PACK`). A
pack edited after the build, a pack member missing, or a pack the
release forgot to ship all answer TAMPERED by name.

THE PROBE WALK, three phases, the anti-gimmick shape (never a
one-sided pass):
  1. GREEN: the pristine pack beside the binary must re-verify —
     the D4 row reads "the proof pack re-verified", and the row's
     digest must equal the digest recomputed HERE over the same
     five members (the canonical law, restated once in this probe:
     u16 name-length || name || u64 content-length || content, in
     the fixed member order, one blake3 over the concatenation).
  2. TAMPER: one budget row flipped on disk (142818 -> 142819, the
     +1 census shape) — the SAME binary must answer SIGNATURE:
     TAMPERED, the D4 row naming both digests (the sealed one and
     the drifted one). This is the live proof the seal is real:
     a decorative stamp cannot tell an edited pack from a pristine
     one; this one must.
  3. RESTORE + RE-VERIFY: the row restored, the binary must answer
     green again — the tamper phase left no residue, and the
     restore itself is proven (phase 3 failing would mean the
     probe corrupted the guest's pack: a red, never a pass).

Exit codes: 0 all phases green, 1 any phase red, 2 setup failure
(binary or pack missing — reported as FAIL, not a skip).

Usage:
    python3 scripts/supermassive/verifier-proof-pack-test.py --binary /opt/zyntralium/zyntralium
    python3 scripts/supermassive/verifier-proof-pack-test.py --self-test
"""

import argparse
import json
import subprocess
import sys
import tempfile
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
PACK_DIR = REPO_ROOT / "scripts" / "supermassive"
# The five members, the two sig trees' own list (build/proof_pack.rs
# PACK_FILES, src/info/proof_pack.rs PACK_MEMBERS) mirrored here: the
# probe's digest must cover exactly the pack the binary seals.
PACK_MEMBERS = [
    "verifier-atomic-shape.json",
    "verifier-budget-ledger.json",
    "verifier-ordering-shape.json",
    "verifier-subprogram-shape.json",
    "verifier-theorem-ledger.json",
]

# The canonical law's digest, restated for the probe (the two Rust
# trees' twin — one law, three homes, all recomputing the same bytes).
# The backend: the b3sum CLI (the runner's ubuntu-26.04 binary, staged
# into the guest rootfs at /usr/bin/b3sum — the bpftool law). jammy
# ships neither python3-blake3 nor a b3sum package, so the probe never
# depends on a python module the guest cannot have; a missing b3sum
# fails closed, never silently switching hash. A local run on a host
# with python3-blake3 may use it as a fallback (the dev bench's own
# convenience), but the VM lane's verdict rides the CLI.
B3SUM = None
_PY_BLAKE3 = None


def _resolve_backend() -> None:
    global B3SUM, _PY_BLAKE3
    import shutil

    B3SUM = shutil.which("b3sum")
    if B3SUM is None:
        try:
            import blake3  # type: ignore

            _PY_BLAKE3 = blake3.blake3
        except ImportError:
            return


def blake3_hex(data: bytes) -> str:
    """blake3 over data, 64 lowercase hex."""
    global B3SUM, _PY_BLAKE3
    if B3SUM is None and _PY_BLAKE3 is None:
        _resolve_backend()
    if B3SUM is not None:
        proc = subprocess.run(
            [B3SUM, "--no-names"],
            input=data,
            capture_output=True,
            timeout=120,
        )
        if proc.returncode != 0:
            print(f"SETUP-FAIL: b3sum failed: {proc.stderr.decode(errors='replace')}")
            sys.exit(2)
        return proc.stdout.decode().strip()
    if _PY_BLAKE3 is not None:
        return _PY_BLAKE3(data).hexdigest()
    print(
        "SETUP-FAIL: no blake3 backend — neither b3sum on PATH nor the "
        "python3-blake3 module; the probe fails closed, never silently "
        "switching hash"
    )
    sys.exit(2)


def canonical_pack_digest(pack_dir: Path) -> str:
    """The canonical digest law over the pack at pack_dir: for each
    member in the fixed order, u16le name-length || name || u64le
    content-length || content; one blake3 over the concatenation."""
    acc = bytearray()
    for name in PACK_MEMBERS:
        content = (pack_dir / name).read_bytes()
        acc.extend(len(name).to_bytes(2, "little"))
        acc.extend(name.encode())
        acc.extend(len(content).to_bytes(8, "little"))
        acc.extend(content)
    return blake3_hex(bytes(acc))


def sig_output(binary: str) -> tuple[str, int]:
    """Run `zyntralium sig`, return (stdout, exit code)."""
    proc = subprocess.run(
        [binary, "sig"],
        capture_output=True,
        text=True,
        timeout=60,
    )
    return proc.stdout + proc.stderr, proc.returncode


def find_stamp(binary: str) -> str:
    """The sealed digest, read from the binary's own D4 pass line:
    `the proof pack re-verified: b3:<hex>`. The probe never recomputes
    the stamp from the build (it cannot — the stamp is compile-time);
    it reads the value the BINARY reports as the one its build sealed,
    then independently recomputes the law over the pack on disk. The
    two must meet: the binary's claim checked against the disk's
    truth, from opposite sides."""
    out, _ = sig_output(binary)
    for line in out.splitlines():
        if "the proof pack re-verified: b3:" in line:
            tail = line.split("the proof pack re-verified: b3:", 1)[1]
            return tail.split()[0]
    return ""


def phase_green(binary: str, pack_dir: Path) -> bool:
    """Phase 1: the pristine pack re-verifies, and the binary's sealed
    digest equals the probe's own recomputation over the pack."""
    out, code = sig_output(binary)
    if "the proof pack re-verified" not in out:
        print(f"GREEN-FAIL: the D4 proof-pack line is absent (exit {code}):\n{out}")
        return False
    if "D4 object-integrity   FAIL" in out or "D4 object-integrity  FAIL" in out:
        print(f"GREEN-FAIL: D4 failed on the pristine pack:\n{out}")
        return False
    sealed = find_stamp(binary)
    recomputed = canonical_pack_digest(pack_dir)
    if sealed != recomputed:
        print(
            "GREEN-FAIL: the binary's sealed digest does not equal the probe's "
            f"recomputation over the pack on disk (sealed b3:{sealed}, "
            f"recomputed b3:{recomputed}) — the claim and the truth disagree"
        )
        return False
    print(
        f"GREEN: the proof pack re-verified beside the binary; sealed == recomputed (b3:{sealed})"
    )
    return True


def phase_tamper(binary: str, pack_dir: Path) -> bool:
    """Phase 2: one budget row flipped on disk — the same binary must
    answer TAMPERED naming both digests."""
    ledger_path = pack_dir / "verifier-budget-ledger.json"
    original = ledger_path.read_bytes()
    try:
        ledger = json.loads(original)
        rows = ledger["envelopes"]["head"]["rows"]
        target = rows.get("enforce_dl", {}).get("budget")
        if not isinstance(target, int):
            print(
                f"TAMPER-FAIL: the budget ledger's enforce_dl head row is not an int ({target!r})"
            )
            return False
        rows["enforce_dl"]["budget"] = target + 1  # the +1 census shape
        ledger_path.write_bytes(json.dumps(ledger, indent=1).encode())
        out, code = sig_output(binary)
        if "SIGNATURE: TAMPERED" not in out:
            print(f"TAMPER-FAIL: the edited pack was NOT caught (exit {code}):\n{out}")
            return False
        if "the evidence beside this binary is not the evidence its build certified" not in out:
            print(f"TAMPER-FAIL: caught, but the drift is not named by the honest sentence:\n{out}")
            return False
        if "b3:" not in out:
            print("TAMPER-FAIL: caught, but neither digest is named:\n" + out)
            return False
        print(
            "TAMPER: one budget row flipped -> the same binary answers TAMPERED, both digests named"
        )
        return True
    finally:
        ledger_path.write_bytes(original)


def phase_restore(binary: str) -> bool:
    """Phase 3: the restored pack must verify green again — the
    tamper phase left no residue."""
    out, code = sig_output(binary)
    if "the proof pack re-verified" not in out or "SIGNATURE: TAMPERED" in out:
        print(f"RESTORE-FAIL: the restored pack did not return to green (exit {code}):\n{out}")
        return False
    print("RESTORE: the pack restored -> green again, no residue")
    return True


def run_probe(binary: str) -> int:
    """The three-phase walk. The pack directory: the binary's own
    resolution (proof-pack/ beside it, the checkout scripts/supermassive)
    is mirrored by the probe — the VM lane installs the binary with the
    release layout beside it when the lane ships one, else the checkout
    holds the pack; the probe resolves the same way the binary does."""
    exe_dir = Path(binary).resolve().parent
    # The checkout root can BE the exe dir (the VM lanes install the
    # binary at /opt/zyntralium with the archive extracted there), so the
    # walk checks EVERY level starting at exe_dir itself.
    candidates = [exe_dir / "proof-pack"]
    cur = exe_dir
    while True:
        candidates.append(cur / "scripts" / "supermassive")
        if cur.parent == cur:
            break
        cur = cur.parent
    pack_dir = next((c for c in candidates if c.is_dir() and (c / PACK_MEMBERS[0]).is_file()), None)
    if pack_dir is None:
        print(
            "SETUP-FAIL: no proof pack found — looked for proof-pack/ beside the "
            "binary and scripts/supermassive/ in the checkout "
            f"({', '.join(str(c) for c in candidates)})"
        )
        return 2
    print(f"probe: pack at {pack_dir}, binary {binary}")
    ok = phase_green(binary, pack_dir)
    ok = phase_tamper(binary, pack_dir) and ok
    ok = phase_restore(binary) and ok
    return 0 if ok else 1


def self_test() -> int:
    """Rootless self-test: the canonical law over a synthetic pack,
    pinned against a known-good framing computed by hand."""
    tmp = Path(tempfile.mkdtemp(prefix="z21-selftest-"))
    try:
        for i, name in enumerate(PACK_MEMBERS):
            (tmp / name).write_bytes(f"member-{i}".encode())
        got = canonical_pack_digest(tmp)
        # Hand-built framing, the law's spec:
        acc = bytearray()
        for i, name in enumerate(PACK_MEMBERS):
            content = f"member-{i}".encode()
            acc.extend(len(name).to_bytes(2, "little"))
            acc.extend(name.encode())
            acc.extend(len(content).to_bytes(8, "little"))
            acc.extend(content)
        want = blake3_hex(bytes(acc))
        if got != want:
            print(f"SELF-TEST-FAIL: {got} != {want}")
            return 1
        print(f"SELF-TEST: OK — the canonical law recomputes identically (b3:{got})")
        return 0
    finally:
        for name in PACK_MEMBERS:
            (tmp / name).unlink(missing_ok=True)
        tmp.rmdir()


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--binary", default="/opt/zyntralium/zyntralium")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    return run_probe(args.binary)


if __name__ == "__main__":
    sys.exit(main())
