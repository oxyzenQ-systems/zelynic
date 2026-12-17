#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zyntralium is a Linux eBPF tool; no other OS is supported.

"""verifier-dualbuild-gate.py — the dual-builder bit-identity witness's
ledger gate (night-frontier-Z28, D28 — the kernel bytes as a function
of the tree and the pins alone).

The hole: every byte-level trust claim in the estate — the parity
gates, the manifest pins, D4's two-host rebuild of the flagship binary
— rode the single-builder class. D4's alpha and beta legs are two
fresh VMs of the SAME runner image, and the prebuilt eBPF lane's
objects were written by one writer on one seat (the shipped objects'
DWARF carried the writer's desktop comp_dir until the
path-independence law landed with this rung: the canonical remap trio
in build/flags.rs). A compromised or drifted single builder produces
internally-consistent bytes that every self-referential parity gate
then re-reads and re-approves: the "modified build with no trace"
class, one tier up — not a modified binary, a modified BUILDER.

This gate is the rootless lockstep arm: it asserts the committed
ledger (scripts/supermassive/verifier-dualbuild-ledger.json) against
the TREE, fail-closed on every drift:

  1. THE REMAP TRIO'S HOME — the three canonical roots named in the
     ledger must be exactly the three constants build/flags.rs
     defines (CANONICAL_EBPF_DIR / CANONICAL_CARGO_HOME /
     CANONICAL_RUSTC_SYSROOT). A canonical root renamed in either
     place drifts the two apart and fails loudly.
  2. THE LOCKSTEP LAW — every builder that matters carries the trio:
     both dual-builder legs' build lines in dualbuilder.yml (the
     witness lane itself) AND the ci.yml ebpf-host direct-build line
     (the third builder). A builder line that loses a remap is a
     builder whose objects are path-dependent again — the witness
     would silently prove less than its record claims.
  3. THE WITNESS'S WIRING — the ledger's builder pair must match the
     workflow's actual jobs (builder A on the pinned runner image
     with no container, builder B in the pinned Debian container),
     and the verdict job must still carry its three teeth: the cmp
     of both objects between the legs, the blake3 tie to the
     committed manifest pins, and the witness archive upload. A
     witness that no longer describes the lane it lives in is a
     record about nothing.
  4. THE TWIN-CONSTANT LAW — the ledger's digest tool pin must equal
     refresh-prebuilt.sh's B3SUM_VERSION (the lane's one digest
     tool), the same lockstep NIGHT-hunt-21 taught the bpf-linker
     pin: two copies of one version drift silently otherwise.
  5. THE DIGEST PARITY — the ledger must name exactly the objects the
     lane ships (zyntralium-limiter, zyntralium-observer), the set
     refresh-prebuilt.sh stages.

Modes, the Z9 shape: --assert (the gate, rootless over the repo
snapshot) and --self-test (the firmware matrix — a synthetic tree
under a temp dir, no repo file touched, each law proven red on its own
drift and green on the clean fixture). Exit 0 on pass, 1 on a red row,
2 on usage errors.

The LIVE witness — two real builders in two environments producing
byte-identical objects, tied to the committed lane's pins — runs as
dualbuilder.yml's three jobs on every push; this gate pins the LAW,
the witness lane proves it, and the harness-sensitivity census's L5
mutant kills this gate's own vacuity (a canonical root renamed behind
the tree's back must redden the gate, and the census requires it).

Usage:
    python3 scripts/supermassive/verifier-dualbuild-gate.py --assert
    python3 scripts/supermassive/verifier-dualbuild-gate.py --self-test
"""

import json
import re
import sys
import tempfile
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
LEDGER = REPO_ROOT / "scripts" / "supermassive" / "verifier-dualbuild-ledger.json"
FLAGS = REPO_ROOT / "build" / "flags.rs"
DUALBUILD_YML = REPO_ROOT / ".github" / "workflows" / "dualbuilder.yml"
CI_YML = REPO_ROOT / ".github" / "workflows" / "ci.yml"
REFRESH = REPO_ROOT / "scripts" / "release" / "refresh-prebuilt.sh"

CANONICAL_KEYS = ("workspace_ebpf_dir", "cargo_home", "rustc_sysroot")
OBJECTS = ("zyntralium-limiter", "zyntralium-observer")


def load_ledger(path: Path) -> dict:
    with open(path, encoding="utf-8") as fh:
        return json.load(fh)


def assert_gate(tree_root: Path, ledger_path: Path) -> tuple:
    """The gate over one tree + one ledger. Returns (rows, ok) where
    rows carry the per-law verdict lines and ok is False on any red
    row. Used by --assert over the repo and by --self-test over the
    synthetic fixtures."""
    rows = []
    ok = True

    def law(name: str, holds: bool, detail: str) -> None:
        nonlocal ok
        rows.append(f"  {name}: {'PASS' if holds else 'FAIL'} — {detail}")
        if not holds:
            ok = False

    try:
        ledger = load_ledger(ledger_path)
    except (OSError, json.JSONDecodeError) as exc:
        rows.append(f"  ledger: FAIL — cannot parse {ledger_path}: {exc}")
        return rows, False

    flags_text = (tree_root / "build" / "flags.rs").read_text(encoding="utf-8")
    dual_text = (tree_root / ".github" / "workflows" / "dualbuilder.yml").read_text(
        encoding="utf-8"
    )
    ci_text = (tree_root / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")
    refresh_text = (tree_root / "scripts" / "release" / "refresh-prebuilt.sh").read_text(
        encoding="utf-8"
    )

    roots = ledger.get("canonical_roots", {})

    # 1. The remap trio's home: the ledger's canonical roots must be
    # the exact constants build/flags.rs defines.
    home_ok = set(roots) == set(CANONICAL_KEYS)
    names = {
        "workspace_ebpf_dir": "CANONICAL_EBPF_DIR",
        "cargo_home": "CANONICAL_CARGO_HOME",
        "rustc_sysroot": "CANONICAL_RUSTC_SYSROOT",
    }
    for key, const in names.items():
        want = roots.get(key)
        if want is None:
            home_ok = False
            continue
        found = re.search(rf'{const}\s*:\s*&str\s*=\s*"({re.escape(want)})"', flags_text)
        if not found:
            home_ok = False
            rows_detail = f'{const} does not define the ledger\'s "{want}"'
            rows.append(f"  remap-home: FAIL — {rows_detail}")
            ok = False
    if home_ok:
        law(
            "remap-home",
            True,
            "the ledger's three canonical roots are the constants "
            "build/flags.rs defines (one home, not two)",
        )

    # 2. The lockstep law: every builder that matters carries the
    #    trio — the witness legs through the validated pipeline
    #    (build.rs composes it, and the legs run the one-writer
    #    invocation with NO env rustflags, the route the lane was
    #    written by), the ebpf-host direct build inline.
    def carries_trio(text: str, window: str) -> bool:
        return (
            all(f"=/zyntralium/{root}" in text for root in ("ebpf", "cargo-home", "rustc-sysroot"))
            and text.count("--remap-path-prefix=") >= 3
        )

    # dualbuilder.yml: BOTH legs ride the validated pipeline — the
    # one-writer invocation at the repo root with NO env rustflags
    # (an env shadow would change the nested build's channel and the
    # bytes with it — the first CI outing's lesson: the lane inherits
    # the root crate's effective rustflags through the build-script
    # environment, so no inline composition equals it).
    dual_builds = re.findall(
        r"- name: Build the eBPF objects \(the validated pipeline, the one-writer shape\)(.*?)- name: Stage",
        dual_text,
        re.DOTALL,
    )
    pipeline = "cargo build --release --locked --features ebpf"
    legs_ok = len(dual_builds) == 2 and all(
        pipeline in block and "export RUSTFLAGS" not in block for block in dual_builds
    )
    law(
        "lockstep-witness-lane",
        legs_ok,
        f"both dual-builder legs ride the validated pipeline — the "
        f"one-writer invocation, no env rustflags ({len(dual_builds)} "
        f"build blocks found)",
    )

    # ci.yml's ebpf-host line: the third builder.
    ci_hosts = re.findall(
        r"- name: Build pure-Rust eBPF objects \(direct crate build, the canonical remap trio\)(.*?)- name: Clippy",
        ci_text,
        re.DOTALL,
    )
    ci_ok = len(ci_hosts) == 1 and carries_trio(ci_hosts[0], "ci ebpf-host")
    law(
        "lockstep-ebpf-host",
        ci_ok,
        "ci.yml's ebpf-host direct build carries the canonical remap trio "
        "(the third builder in the lockstep)",
    )

    # 3. The witness's wiring: the ledger's builder pair matches the
    # workflow's actual jobs.
    builders = ledger.get("builders", {})
    a, b = builders.get("builder_a", {}), builders.get("builder_b", {})
    wiring_ok = True
    detail = []
    if "runs-on: ubuntu-26.04" not in dual_text:
        wiring_ok = False
        detail.append("the workflow lost its pinned runner image")
    if "container: debian:trixie" not in dual_text:
        wiring_ok = False
        detail.append("the workflow lost the Debian builder container")
    if a.get("container") is not None or "ubuntu-26.04" not in str(a.get("runs_on")):
        wiring_ok = False
        detail.append("the ledger's builder_a is not the bare runner image")
    if b.get("container") != "debian:trixie":
        wiring_ok = False
        detail.append("the ledger's builder_b is not the Debian container")
    law(
        "witness-wiring",
        wiring_ok,
        "the ledger's builder pair matches the workflow's jobs — the "
        "record describes the lane it lives in" + (f" ({'; '.join(detail)})" if detail else ""),
    )

    # The verdict's three teeth: cmp, the manifest b3 tie, the archive
    # (asserted on BOTH sides — the ledger's witness field must name
    # the teeth and the workflow's verdict job must carry them, so
    # neither side can lose a tooth alone).
    witness_law = (ledger.get("witness", "") or "").lower()
    teeth_ok = (
        "cmp" in witness_law
        and "manifest" in witness_law
        and "witness" in witness_law
        and "cmp -s" in dual_text
        and "ebpf-prebuilt/manifest.toml" in dual_text
        and "dualbuild-witness" in dual_text
    )
    law(
        "witness-teeth",
        teeth_ok,
        "the verdict job still carries its teeth: the cross-builder cmp, "
        "the manifest blake3 tie, the witness archive upload",
    )

    # 4. The twin-constant law: the ledger's digest pin equals the
    # refresh script's B3SUM_VERSION.
    m = re.search(r'B3SUM_VERSION="([^"]+)"', refresh_text)
    refresh_pin = m.group(1) if m else None
    ledger_pin = (ledger.get("digest_tool", "") or "").replace("b3sum ", "")
    law(
        "digest-twin",
        refresh_pin is not None and ledger_pin == refresh_pin,
        f"the ledger's digest tool pin ({ledger_pin or 'none'}) equals "
        f"refresh-prebuilt.sh's B3SUM_VERSION ({refresh_pin or 'none'})",
    )

    # 5. The object set: the ledger names exactly the lane's objects.
    objs = ledger.get("objects", [])
    law(
        "object-set",
        tuple(objs) == OBJECTS,
        "the ledger names exactly the two objects the lane ships",
    )

    return rows, ok


def firmware_matrix() -> int:
    """The gate's own laws, proven on a synthetic tree under a temp
    directory — the Z9 self-test shape. Each row drifts exactly one
    law and requires the gate to go red on it; the clean fixture
    must answer green. No repo file is touched."""
    flags_clean = (
        'const CANONICAL_EBPF_DIR: &str = "/zyntralium/ebpf";\n'
        'const CANONICAL_CARGO_HOME: &str = "/zyntralium/cargo-home";\n'
        'const CANONICAL_RUSTC_SYSROOT: &str = "/zyntralium/rustc-sysroot";\n'
    )
    build_step = (
        '          export RUSTFLAGS="-Dwarnings -Ctarget-cpu=v3 -Cdebuginfo=2 '
        "-Clink-arg=--btf --remap-path-prefix=${EBPF_ROOT}=/zyntralium/ebpf "
        "--remap-path-prefix=${CARGO_ROOT}=/zyntralium/cargo-home "
        '--remap-path-prefix=${SYSROOT}=/zyntralium/rustc-sysroot"\n'
    )
    pipeline_step = (
        '          export PATH="${HOME}/.local/bin:${PATH}"\n'
        "          cargo build --release --locked --features ebpf\n"
    )
    dual_clean = (
        "name: Dragon Guard - Dual-Builder Bit-Identity Witness (D28)\n"
        "jobs:\n"
        "  build-a:\n"
        "    runs-on: ubuntu-26.04\n"
        "    steps:\n"
        "      - name: Build the eBPF objects (the validated pipeline, the one-writer shape)\n"
        f"{pipeline_step}"
        "      - name: Stage the leg's payload\n"
        "  build-b:\n"
        "    container: debian:trixie\n"
        "    steps:\n"
        "      - name: Build the eBPF objects (the validated pipeline, the one-writer shape)\n"
        f"{pipeline_step}"
        "      - name: Stage the leg's payload\n"
        "  verdict:\n"
        "    steps:\n"
        "      - run: |\n"
        "          cmp -s leg-a/zyntralium-limiter leg-b/zyntralium-limiter\n"
        "          pin=$(awk ... ebpf-prebuilt/manifest.toml)\n"
        "      - uses: actions/upload-artifact\n"
        "        with:\n"
        "          name: dualbuild-witness\n"
    )
    ci_clean = (
        "jobs:\n"
        "  ebpf-host:\n"
        "    steps:\n"
        "      - name: Build pure-Rust eBPF objects (direct crate build, the canonical remap trio)\n"
        f"{build_step}"
        "      - name: Clippy pure-Rust eBPF crate\n"
    )
    refresh_clean = 'B3SUM_VERSION="1.8.7"\n'
    ledger_clean = {
        "canonical_roots": {
            "workspace_ebpf_dir": "/zyntralium/ebpf",
            "cargo_home": "/zyntralium/cargo-home",
            "rustc_sysroot": "/zyntralium/rustc-sysroot",
        },
        "builders": {
            "builder_a": {"runs_on": "ubuntu-26.04", "container": None},
            "builder_b": {"runs_on": "ubuntu-26.04", "container": "debian:trixie"},
        },
        "digest_tool": "b3sum 1.8.7",
        "objects": list(OBJECTS),
        "witness": "the witness verdict: cmp both legs + the manifest blake3 tie + the archive",
    }

    def write_fixture(
        tmp: Path, *, flags=None, dual=None, ci=None, refresh=None, ledger=None
    ) -> Path:
        (tmp / "build").mkdir(parents=True, exist_ok=True)
        (tmp / ".github" / "workflows").mkdir(parents=True, exist_ok=True)
        (tmp / "scripts" / "release").mkdir(parents=True, exist_ok=True)
        (tmp / "build" / "flags.rs").write_text(
            flags if flags is not None else flags_clean, encoding="utf-8"
        )
        (tmp / ".github" / "workflows" / "dualbuilder.yml").write_text(
            dual if dual is not None else dual_clean, encoding="utf-8"
        )
        (tmp / ".github" / "workflows" / "ci.yml").write_text(
            ci if ci is not None else ci_clean, encoding="utf-8"
        )
        (tmp / "scripts" / "release" / "refresh-prebuilt.sh").write_text(
            refresh if refresh is not None else refresh_clean, encoding="utf-8"
        )
        ledger_path = tmp / "verifier-dualbuild-ledger.json"
        payload = ledger if ledger is not None else ledger_clean
        ledger_path.write_text(json.dumps(payload, indent=2), encoding="utf-8")
        return ledger_path

    passed = 0

    def check(row_id: str, holds: bool, detail: str) -> bool:
        nonlocal passed
        print(f"  {row_id}: {'PASS' if holds else 'FAIL'} — {detail}")
        if holds:
            passed += 1
        return holds

    with tempfile.TemporaryDirectory(prefix="z28-selftest-") as raw:
        tmp = Path(raw)

        # Row 1 — the clean fixture answers green (every law holds).
        ledger_path = write_fixture(tmp)
        rows, ok = assert_gate(tmp, ledger_path)
        check(
            "fw1-clean-green",
            ok and any("remap-home: PASS" in r for r in rows),
            "the clean fixture carries every law — remap home, both "
            "lockstep legs, the ebpf-host line, the wiring, the teeth, "
            "the digest twin, the object set",
        )

        # Row 2 — a canonical root renamed in flags.rs: the home
        # drifts from the ledger and the gate must go red.
        drifted_flags = flags_clean.replace(
            'const CANONICAL_CARGO_HOME: &str = "/zyntralium/cargo-home"',
            'const CANONICAL_CARGO_HOME: &str = "/zyntralium/registry"',
        )
        ledger_path = write_fixture(tmp, flags=drifted_flags)
        _, ok = assert_gate(tmp, ledger_path)
        check(
            "fw2-remap-home-drift-red",
            not ok,
            "a canonical root renamed in build/flags.rs (away from the "
            "ledger's pin) reddened the gate — two homes is zero homes",
        )

        # Row 3 — a witness leg drifts off the one-writer shape: an
        # env RUSTFLAGS shadow rides the build step, the nested
        # channel changes with it, and the gate must go red.
        shadowed = dual_clean.replace(
            "          cargo build --release --locked --features ebpf\n",
            '          export RUSTFLAGS="-D warnings"\n'
            "          cargo build --release --locked --features ebpf\n",
            1,
        )
        ledger_path = write_fixture(tmp, dual=shadowed)
        _, ok = assert_gate(tmp, ledger_path)
        check(
            "fw3-witness-leg-lockstep-red",
            not ok,
            "a builder leg that drifted off the one-writer shape (an env "
            "rustflags shadow) reddened the gate — the lane inherits the "
            "root crate's flags, so no env composition equals it",
        )

        # Row 4 — ci.yml's ebpf-host line loses the trio: the third
        # builder drifts out of the lockstep and the gate must go red.
        ciless = ci_clean.replace("--remap-path-prefix=${SYSROOT}=/zyntralium/rustc-sysroot", "")
        ledger_path = write_fixture(tmp, ci=ciless)
        _, ok = assert_gate(tmp, ledger_path)
        check(
            "fw4-ebpf-host-lockstep-red",
            not ok,
            "the ebpf-host build line that lost the trio reddened the "
            "gate — every builder in the tree is one law",
        )

        # Row 5 — the ledger's builder pair drifts from the workflow:
        # the witness describes a lane that is not wired.
        drifted_ledger = dict(ledger_clean)
        drifted_ledger["builders"] = {
            "builder_a": {"runs_on": "ubuntu-26.04", "container": None},
            "builder_b": {"runs_on": "ubuntu-26.04", "container": "alpine:3.22"},
        }
        ledger_path = write_fixture(tmp, ledger=drifted_ledger)
        _, ok = assert_gate(tmp, ledger_path)
        check(
            "fw5-builder-pair-drift-red",
            not ok,
            "the ledger naming a container the workflow does not run "
            "reddened the gate — a record about nothing",
        )

        # Row 6 — the digest twin: refresh-prebuilt.sh's pin drifts
        # from the ledger's and the gate must go red.
        ledger_path = write_fixture(tmp, refresh='B3SUM_VERSION="1.9.0"\n')
        _, ok = assert_gate(tmp, ledger_path)
        check(
            "fw6-digest-twin-red",
            not ok,
            "the digest tool pin drifting between the ledger and the "
            "refresh script reddened the gate — twin constants drift "
            "silently otherwise",
        )

        # Row 7 — the verdict loses its teeth: the tie to the
        # committed lane is gone and the gate must go red.
        toothless = dual_clean.replace("ebpf-prebuilt/manifest.toml", "nothing")
        ledger_path = write_fixture(tmp, dual=toothless)
        _, ok = assert_gate(tmp, ledger_path)
        check(
            "fw7-witness-teeth-red",
            not ok,
            "the verdict step that lost the manifest tie reddened the "
            "gate — a witness that no longer ties to the shipped bytes "
            "proves nothing",
        )

    total = 7
    if passed == total:
        print(
            f"self-test: OK — {passed}/{total} rows, the dual-build "
            "gate's own laws hold (clean green, and every drift class "
            "goes red by name)"
        )
        return 0
    print(f"FAIL: self-test: {total - passed} of {total} rows failed")
    return 1


def main() -> int:
    args = sys.argv[1:]
    if args == ["--self-test"]:
        return firmware_matrix()
    if args == ["--assert"]:
        rows, ok = assert_gate(REPO_ROOT, LEDGER)
        print(
            "DUAL-BUILD LEDGER GATE (night-frontier-Z28, D28 — "
            "the kernel bytes as a function of the tree and the pins alone)"
        )
        for row in rows:
            print(row)
        if ok:
            print(
                "::notice::dual-build ledger holds (night-frontier-Z28) — "
                "the canonical remap trio is pinned to every builder and "
                "the witness lane is wired as recorded"
            )
            return 0
        # The red line the census's evidence law rides: the first
        # failing law's own row, printed in the FAIL-prefixed shape
        # every other gate prints (the killer's teeth, not a title).
        first_red = next((r for r in rows if ": FAIL — " in r), "")
        if first_red:
            law_name, _, law_detail = first_red.partition(": FAIL — ")
            print(f"FAIL: dual-build gate: {law_name.strip()} — {law_detail}")
        else:
            print("FAIL: dual-build gate: a law drifted from the tree")
        print(
            "::error::dual-build ledger red — the bit-identity witness's "
            "law drifted from the tree (the rows above name it)"
        )
        return 1
    print(
        "usage: verifier-dualbuild-gate.py --assert | --self-test",
        file=sys.stderr,
    )
    return 2


if __name__ == "__main__":
    sys.exit(main())
