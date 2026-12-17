// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//
// NIGHT-improve-31 phase 2, executed by NIGHT-improve-44: the
// RUSTFLAGS surgery — the host-poison strip (NIGHT-hunt-28) and the
// bpf-v3 force — plus the leak-shape tests that pin them.
/// Everything else survives verbatim, so CI's `RUSTFLAGS="-D
/// warnings"` contract keeps covering the ebpf crate. This is
/// deliberately narrower than aya-build 0.2.0 upstream, which
/// replaces the variable wholesale with its own fixed flag set
/// (`--cfg=bpf_target_arch`, `-Cdebuginfo=2`, `-Clink-arg=--btf`) and
/// thereby discards any inherited contract — zyntralium's nested build
/// instead keeps the inheritance minus the poison.
///
/// night-frontier-Z28 (the dual-builder bit-identity witness, D28):
/// the path-independence law joins the forced set. The emitted object
/// bytes embed their builder's absolute paths in DWARF `DW_AT_comp_dir`
/// — the workspace path, the cargo registry roots, and the rust-src
/// roots under the nightly sysroot (the leak census of the shipped
/// lane found all four). A build whose bytes depend on where it
/// happened can never be reproduced by a second builder at a second
/// path, which is the single-builder trust hole: every parity gate
/// re-reads the one writer's bytes and nothing can contradict them.
/// The remap trio canonicalizes the three roots for every builder of
/// the lane — the nested invocation below, and every direct crate
/// build that matters (ci.yml's ebpf-host row, the dual-builder
/// witness lanes) composes the same three pairs inline. The full law
/// and the witness that proves it live in
/// scripts/supermassive/verifier-dualbuild-gate.py and
/// docs/research/NIGHT_Z28_DUAL_BUILDER_BIT_IDENTITY.md.
pub(crate) fn strip_host_poison_rustflags(cmd: &mut std::process::Command) {
    if let Some(value) = std::env::var_os("CARGO_ENCODED_RUSTFLAGS") {
        match strip_host_poison(&value.to_string_lossy(), "\u{1f}") {
            Some(filtered) => {
                cmd.env("CARGO_ENCODED_RUSTFLAGS", filtered);
            }
            None => {
                cmd.env_remove("CARGO_ENCODED_RUSTFLAGS");
            }
        }
    }
    if let Some(value) = std::env::var_os("RUSTFLAGS") {
        match strip_host_poison(&value.to_string_lossy(), " ") {
            Some(filtered) => {
                cmd.env("RUSTFLAGS", filtered);
            }
            None => {
                cmd.env_remove("RUSTFLAGS");
            }
        }
    }
}

/// night-frontier-Z28 (D28) — the three canonical remap roots.
///
/// The canonical TARGETS are fixed strings no real builder path can
/// collide with (a fake root namespace, deliberately outside every
/// real filesystem layout), disjoint from one another (none is a
/// prefix of another, so no remap output can be re-matched by a
/// sibling), and identical across every builder that composes them:
/// the runner image, the Debian container, the owner's seat. They are
/// the space axis of reproducibility the way SOURCE_DATE_EPOCH (the
/// root build.rs's stamp, D4's lineage) is the time axis.
const CANONICAL_EBPF_DIR: &str = "/zyntralium/ebpf";
const CANONICAL_CARGO_HOME: &str = "/zyntralium/cargo-home";
const CANONICAL_RUSTC_SYSROOT: &str = "/zyntralium/rustc-sysroot";

/// One remap pair: (the actual root on THIS builder, the canonical
/// root every builder agrees on).
pub(crate) type RemapRoot = (String, &'static str);

/// The actual rustc sysroot of the pinned nightly, resolved through
/// rustup exactly the way the nested build resolves its compiler —
/// not guessed from a default location (a relocated RUSTUP_HOME would
/// make a guessed prefix miss and the leak would survive silently;
/// this query answers the true root whatever the seat).
///
/// Hard-fail on any resolution failure (the die-loudly law): a remap
/// that silently skips a root produces path-dependent bytes today and
/// a red witness verdict later — the build refuses instead.
pub(crate) fn nightly_sysroot(toolchain: &str) -> String {
    let out = std::process::Command::new("rustup")
        .args(["run", toolchain, "rustc", "--print", "sysroot"])
        .output()
        .unwrap_or_else(|e| {
            panic!(
                "failed to launch `rustup run {toolchain} rustc --print sysroot` \
                 for the path-independence remap: {e}"
            )
        });
    if !out.status.success() {
        panic!(
            "`rustup run {toolchain} rustc --print sysroot` exited {} — the \
             canonical remap refuses to guess the sysroot: {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

/// The cargo home this build's nested cargo resolves its registry
/// under (CARGO_HOME when set — CI runners export it — else the
/// ~/.cargo default). The registry source roots the dependency
/// comp_dirs point into (aya-ebpf and friends) live under here.
fn cargo_home_root() -> String {
    match std::env::var_os("CARGO_HOME") {
        Some(v) => v.to_string_lossy().into_owned(),
        None => match std::env::var_os("HOME") {
            Some(h) => format!("{}/.cargo", h.to_string_lossy()),
            None => "~/.cargo".to_owned(),
        },
    }
}

/// The three remap pairs every builder of the lane composes: the
/// workspace ebpf dir (the crate's own comp_dir), the cargo home (the
/// registry roots the dependency comp_dirs point into), and the
/// nightly rustc sysroot (the rust-src roots core and
/// compiler-builtins compile under). Pure: the sysroot string is
/// resolved by the caller ([`nightly_sysroot`]), so this function is
/// unit-testable without a toolchain.
pub(crate) fn canonical_remap_roots(ebpf_dir: &std::path::Path, sysroot: &str) -> Vec<RemapRoot> {
    vec![
        (ebpf_dir.display().to_string(), CANONICAL_EBPF_DIR),
        (cargo_home_root(), CANONICAL_CARGO_HOME),
        (sysroot.to_owned(), CANONICAL_RUSTC_SYSROOT),
    ]
}

/// Format one remap pair as the rustc flag the nested and inline
/// builders both carry. The REMAP is a top-level rustc flag
/// (`--remap-path-prefix=FROM=TO`), NOT a `-C` codegen option — the
/// `-Cremap-path-prefix` spelling is rejected by the compiler (the
/// seat's own first run caught exactly that), and being top-level it
/// rides RUSTFLAGS verbatim like any other rustc argument: one token,
/// separator-safe in the 0x1F channel, and never a host-poison match
/// in the strip above (no `-C` prefix to collide with).
fn remap_flag(actual: &str, canonical: &str) -> String {
    format!("--remap-path-prefix={actual}={canonical}")
}

/// NIGHT-boost-38: force the v3 BPF codegen level onto the nested
/// build, whatever survived the poison strip.
///
/// The SMP-safe token bucket (ebpf/src/math.rs) compiles its
/// read-modify-write steps down to the BPF_ATOMIC ISA (fetch-add /
/// cmpxchg, Linux 5.12+), and the LLVM BPF backend selects those
/// instructions — and successfully lowers the whole atomic chain —
/// only at cpu v3 or higher. bpf-linker takes its codegen level from
/// rustc's `-C target-cpu`, so the flag must ride RUSTFLAGS.
///
/// Why not rely on ebpf/.cargo/config.toml's `[build] rustflags`
/// alone: a set environment variable SHADOWS config rustflags
/// entirely, and every CI workflow that drives a pro-* alias exports
/// RUSTFLAGS ("-D warnings -C target-cpu=native" in ci.yml, the
/// matrix baselines in release.yml, the v3/v4 legs of
/// maintenance.yml). The strip above already removed the host-poison
/// `target-cpu` tokens; this pass then appends the bpfel v3 flag to
/// whichever rustflags variable remains on the command. With no env
/// rustflags at all (the plain `cd ebpf && cargo build` route, or
/// setup.sh's alias whose flags ride `--config`, not env) the
/// command historically carried neither variable and the config file
/// supplied the same flag — one value, two delivery routes.
///
/// v3 bytecode is alu32 (kernel 5.1+), far inside the 5.15.0 verified
/// floor; the flag changes nothing for code that uses no atomics
/// (the observer object is byte-identical either way).
///
/// night-T-4 (schema v32) added the second member of the set: the
/// sk-storage hint maps are BTF maps (the #[btf_map] .maps section),
/// and aya-obj refuses to parse a .maps section out of an object
/// with no BTF ("no BTF parsed for object") — the lean no-debuginfo
/// default the phase-2 evaluation measured emitted none. The BTF
/// pair (-C debuginfo=2 feeding bpf-linker's type data, the --btf
/// link-arg emitting the section) joins the forced merge so both
/// rustflags routes — config file and env shadow — deliver the same
/// three flags; the aya-build parity shape the config comment
/// carried since phase 2.
///
/// night-frontier-Z28 (D28) added the third member of the set and
/// closed the two-routes gap: the canonical remap trio rides the
/// forced merge (the path-independence law — see the module doc and
/// the roots above), and the no-channel branch now sets the full
/// forced set explicitly on the 0x1F channel instead of leaving the
/// route to the config file (the config's static rustflags cannot
/// express the DYNAMIC remap roots, so the lane's every route now
/// composes them here — one law, every builder, every route).
pub(crate) fn force_bpf_v3_rustflags(cmd: &mut std::process::Command, roots: &[RemapRoot]) {
    /// The codegen-relevant forced set: v3, the BTF pair, and the
    /// Z28 path-independence remap trio.
    fn forced_flags(roots: &[RemapRoot]) -> Vec<String> {
        let mut flags = vec![
            "-Ctarget-cpu=v3".to_owned(),
            "-Cdebuginfo=2".to_owned(),
            "-Clink-arg=--btf".to_owned(),
        ];
        for (actual, canonical) in roots {
            flags.push(remap_flag(actual, canonical));
        }
        flags
    }
    // Snapshot the two rustflags channels the poison strip may have
    // left on the command (explicit sets only — an inherited-but-
    // untouched variable is not in get_envs, and that case needs no
    // amendment: the config file supplies the flag).
    let mut encoded: Option<std::ffi::OsString> = None;
    let mut plain: Option<std::ffi::OsString> = None;
    for (key, value) in cmd.get_envs() {
        // None = an explicit env_remove from the poison strip: the
        // variable is deliberately gone, leave it that way.
        let Some(value) = value else { continue };
        if key.to_str() == Some("CARGO_ENCODED_RUSTFLAGS") {
            encoded = Some(value.to_os_string());
        } else if key.to_str() == Some("RUSTFLAGS") {
            plain = Some(value.to_os_string());
        }
    }
    if let Some(mut value) = encoded {
        // The encoded variable wins over RUSTFLAGS in cargo, so when
        // both survived the strip this is the one to amend
        // (separator: 0x1F).
        for flag in forced_flags(roots) {
            value.push("\u{1f}");
            value.push(flag);
        }
        cmd.env("CARGO_ENCODED_RUSTFLAGS", value);
    } else if let Some(mut value) = plain {
        for flag in forced_flags(roots) {
            value.push(" ");
            value.push(flag);
        }
        cmd.env("RUSTFLAGS", value);
    } else {
        // Neither channel live (the owner's bare root build, the
        // registry-sdist route). Before Z28 this branch did nothing —
        // the config file supplied v3/BTF and no remap existed. Now
        // the remap MUST ride this route too, so the full forced set
        // is set explicitly on the 0x1F channel (which shadows the
        // config's rustflags wholesale, the same shadowing rule the
        // strip above rides in reverse) with -Dwarnings restored from
        // the config's own list so the route keeps its warnings-deny
        // contract. Every route now composes the identical
        // codegen-relevant flag set: env shadow, encoded shadow, or
        // clean — one law, every builder.
        let mut value = std::ffi::OsString::new();
        for flag in forced_flags(roots) {
            value.push(flag);
            value.push("\u{1f}");
        }
        value.push("-Dwarnings");
        cmd.env("CARGO_ENCODED_RUSTFLAGS", value);
    }
}

/// Filter one rustflags value split on `sep` (the 0x1F separator for
/// CARGO_ENCODED_RUSTFLAGS, a space for RUSTFLAGS).
///
/// Returns None when every token was host poison — the caller then
/// removes the variable so the nested cargo falls back to
/// ebpf/.cargo/config.toml (which sets no rustflags). Returns the
/// ORIGINAL, byte-identical string when nothing matched — a clean
/// value is never rewritten, so quoting oddities in the space form
/// survive untouched. Only a value that actually contained poison is
/// rebuilt by rejoining the survivors, and a poison token can never
/// contain whitespace, so the rebuild cannot corrupt quoting either.
///
/// Poison tokens, in both the fused (`-Ctarget-cpu=native`) and
/// pair (`-C` + `target-cpu=native`) spellings:
///   - `target-cpu=` — becomes bpf-linker's `--cpu <host-cpu>`, invalid
///   - `target-feature=` — host feature set, meaningless-to-harmful for bpfel
///   - `link-arg=` — host linker args (mold/lld/fuse-ld) on bpf-linker's line
fn strip_host_poison(value: &str, sep: &str) -> Option<String> {
    let tokens: Vec<&str> = value.split(sep).collect();
    let mut kept: Vec<&str> = Vec::with_capacity(tokens.len());
    let mut i = 0;
    while i < tokens.len() {
        if is_host_poison_token(tokens[i]) {
            i += 1;
            continue;
        }
        // Pair spelling: "-C" followed by the flag with an "=" payload.
        if tokens[i] == "-C"
            && let Some(next) = tokens.get(i + 1)
            && (next.starts_with("target-cpu=")
                || next.starts_with("target-feature=")
                || next.starts_with("link-arg="))
        {
            i += 2;
            continue;
        }
        kept.push(tokens[i]);
        i += 1;
    }
    if kept.len() == tokens.len() {
        Some(value.to_string())
    } else if kept.is_empty() {
        None
    } else {
        Some(kept.join(sep))
    }
}

/// Fused-spelling poison check (`-Ctarget-cpu=...` as ONE token).
fn is_host_poison_token(token: &str) -> bool {
    token.starts_with("-Ctarget-cpu=")
        || token.starts_with("-Ctarget-feature=")
        || token.starts_with("-Clink-arg=")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// NIGHT-hunt-28: the rustflags sanitizer must reproduce the exact
    /// leak the owner's Zen 3 host hit — the alias-shaped
    /// CARGO_ENCODED_RUSTFLAGS (`-C\x1ftarget-cpu=native`) is entirely
    /// poison, so the variable is removed (None), while every clean
    /// token survives byte-identically.
    #[test]
    fn host_poison_stripping_matches_the_live_leak_shapes() {
        // The exact value the native-CPU alias rustflags produce
        // (verified live by dumping the build script env): pure
        // poison -> None.
        assert_eq!(
            strip_host_poison("-C\u{1f}target-cpu=native", "\u{1f}"),
            None
        );

        // The pro-native-musl shape: CPU + feature, both poison -> None.
        assert_eq!(
            strip_host_poison(
                "-C\u{1f}target-cpu=native\u{1f}-C\u{1f}target-feature=+crt-static",
                "\u{1f}"
            ),
            None
        );

        // Poison plus CI's contract: the -D warnings pair survives.
        assert_eq!(
            strip_host_poison("-C\u{1f}target-cpu=native\u{1f}-D\u{1f}warnings", "\u{1f}"),
            Some("-D\u{1f}warnings".to_string())
        );

        // The plain build's value (root .cargo/config.toml): clean
        // passthrough, byte-identical.
        assert_eq!(
            strip_host_poison("-C\u{1f}codegen-units=1", "\u{1f}"),
            Some("-C\u{1f}codegen-units=1".to_string())
        );

        // build.sh's fast-linker export (mold hosts): link-arg is
        // poison for bpf-linker even in the pair spelling.
        assert_eq!(
            strip_host_poison(
                "-C\u{1f}link-arg=-fuse-ld=mold\u{1f}-D\u{1f}warnings",
                "\u{1f}"
            ),
            Some("-D\u{1f}warnings".to_string())
        );

        // The space-separated RUSTFLAGS form: clean value passes
        // through untouched (quoting survives because no rewrite
        // happens), poison is removed by space token.
        assert_eq!(
            strip_host_poison("-D warnings -C codegen-units=1", " "),
            Some("-D warnings -C codegen-units=1".to_string())
        );
        assert_eq!(
            strip_host_poison("-C target-cpu=native -D warnings", " "),
            Some("-D warnings".to_string())
        );

        // Fused single-token spellings.
        assert_eq!(strip_host_poison("-Ctarget-cpu=native", "\u{1f}"), None);
        assert_eq!(strip_host_poison("-Ctarget-feature=avx2", " "), None);

        // A trailing lone "-C" (malformed value) must survive intact
        // rather than panic or eat the next token.
        assert_eq!(
            strip_host_poison("-D warnings -C", " "),
            Some("-D warnings -C".to_string())
        );

        // "-C" followed by a NON-poison payload is kept whole.
        assert_eq!(
            strip_host_poison("-C\u{1f}debug-assertions=on", "\u{1f}"),
            Some("-C\u{1f}debug-assertions=on".to_string())
        );
    }

    /// night-frontier-Z28 (D28): the canonical remap roots compose the
    /// three pairs in the fixed order (workspace, cargo home, sysroot),
    /// each actual root mapped to its pinned canonical twin — the
    /// composition every builder of the lane must agree on, proven
    /// here in the pure function the builders share.
    #[test]
    fn canonical_remap_roots_compose_the_pinned_pairs() {
        let roots = canonical_remap_roots(
            std::path::Path::new("/home/rezky/Desktop/labs-coding/freeze-lts/zyntralium/ebpf"),
            "/home/rezky/.rustup/toolchains/nightly-2026-09-18-x86_64-unknown-linux-gnu",
        );
        assert_eq!(roots.len(), 3);
        assert_eq!(roots[0].1, CANONICAL_EBPF_DIR);
        assert_eq!(roots[1].1, CANONICAL_CARGO_HOME);
        assert_eq!(roots[2].1, CANONICAL_RUSTC_SYSROOT);
        // The canonical twins are mutually non-prefixing: no remap
        // output can be re-matched by a sibling pair.
        let canons = [
            CANONICAL_EBPF_DIR,
            CANONICAL_CARGO_HOME,
            CANONICAL_RUSTC_SYSROOT,
        ];
        for (i, a) in canons.iter().enumerate() {
            for (j, b) in canons.iter().enumerate() {
                if i != j {
                    assert!(!a.starts_with(b), "canonical roots must not nest");
                }
            }
        }
    }

    /// night-frontier-Z28: the flag form itself — the TOP-LEVEL rustc
    /// spelling (`--remap-path-prefix`, not a `-C` codegen option —
    /// the seat's first live run caught the compiler rejecting the
    /// `-C` spelling), the actual root on the left, the canonical root
    /// on the right, the exact shape the inline CI builders compose in
    /// shell so the two compositions cannot drift apart silently.
    #[test]
    fn remap_flag_is_the_top_level_actual_equals_canonical_form() {
        assert_eq!(
            remap_flag(
                "/home/runner/work/zyntralium/zyntralium/ebpf",
                CANONICAL_EBPF_DIR
            ),
            "--remap-path-prefix=/home/runner/work/zyntralium/zyntralium/ebpf=/zyntralium/ebpf"
        );
        assert!(!remap_flag("/ws/ebpf", CANONICAL_EBPF_DIR).starts_with("-C"));
    }

    /// night-frontier-Z28: every channel state composes the full forced
    /// set. The env-shadow route appends the trio to the surviving
    /// variable; the no-channel route (the owner's bare root build —
    /// the route that used to fall through to the config file) now
    /// carries the whole set plus -Dwarnings on the 0x1F channel, so
    /// the nested build's codegen-relevant flags are route-invariant.
    #[test]
    fn forced_set_rides_every_channel_state() {
        let roots = canonical_remap_roots(
            std::path::Path::new("/ws/ebpf"),
            "/rustup/toolchains/nightly",
        );
        let expect_remaps: Vec<String> = roots
            .iter()
            .map(|(actual, canonical)| remap_flag(actual, canonical))
            .collect();

        // Plain RUSTFLAGS live (CI's contract): appended, verbatim.
        let mut cmd = std::process::Command::new("cargo");
        cmd.env("RUSTFLAGS", "-D warnings");
        force_bpf_v3_rustflags(&mut cmd, &roots);
        let plain = env_value(&cmd, "RUSTFLAGS").expect("plain channel stays live");
        assert!(plain.starts_with("-D warnings "));
        for flag in &expect_remaps {
            assert!(plain.contains(flag), "plain channel must carry {flag}");
        }
        assert!(plain.contains("-Ctarget-cpu=v3"));
        assert!(plain.contains("-Cdebuginfo=2"));
        assert!(plain.contains("-Clink-arg=--btf"));

        // Neither channel live: the encoded channel carries the whole
        // set (and -Dwarnings — the config route's own contract).
        let mut cmd = std::process::Command::new("cargo");
        force_bpf_v3_rustflags(&mut cmd, &roots);
        let encoded = env_value(&cmd, "CARGO_ENCODED_RUSTFLAGS")
            .expect("the no-channel route now sets the encoded channel");
        let tokens: Vec<&str> = encoded.split('\u{1f}').collect();
        assert_eq!(tokens.last(), Some(&"-Dwarnings"));
        assert!(tokens.contains(&"-Ctarget-cpu=v3"));
        assert!(tokens.contains(&"-Cdebuginfo=2"));
        assert!(tokens.contains(&"-Clink-arg=--btf"));
        for flag in &expect_remaps {
            assert!(
                tokens.contains(&flag.as_str()),
                "encoded channel must carry {flag}"
            );
        }

        // The plain channel is NOT set in the no-channel state (the
        // encoded channel alone is the single authority).
        assert!(env_value(&cmd, "RUSTFLAGS").is_none());
    }

    /// Pull one environment variable's value off a Command (helper
    /// for the channel-state assertions above).
    fn env_value(cmd: &std::process::Command, key: &str) -> Option<String> {
        for (k, v) in cmd.get_envs() {
            if k.to_str() == Some(key) {
                return v.map(|os| os.to_string_lossy().into_owned());
            }
        }
        None
    }
}
