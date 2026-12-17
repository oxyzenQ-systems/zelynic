// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The kernel release floor (night-netrunner-1 raised 5.13 -> 5.15;
//! night-before-newyear-1 raises 5.15 -> 6.6 LTS) — the oldest kernel
//! zyntralium supports, enforced identically in every build shape.
//!
//! 6.6 LTS is the documented minimum — every rung the helper ladder
//! itemizes (bpf_link 5.7+, BPF_ATOMIC 5.12+, bpf_skb_ecn_set_ce
//! 5.1+, the sock_ops family the three quota-saver lanes ride) sits
//! far beneath it, the verifier's own verified_insns pricing field
//! exists on it (the 5.15 line predates the v5.16 merge window, so
//! the old floor could never carry an honest verifier budget pin),
//! and 6.6 LTS is the oldest line the verified matrix still covers.
//! Kernels below the floor are refused at attach and flagged by the
//! doctor; nothing is conditionally degraded.
//!
//! This module is deliberately NOT gated behind the `ebpf` feature:
//! the doctor (a half-life build's main surface) rides the same pure
//! law the full-life attach paths refuse on — one floor, one message,
//! every shape (`bpf_syscall`, the syscall lanes it once lived in, is
//! ebpf-gated and cannot serve the half-life doctor).

/// The kernel release floor: the oldest kernel zyntralium supports.
pub const KERNEL_FLOOR: (u32, u32) = (6, 6);

/// Kernel release string ("6.8.0-45-generic") for the verbose trace
/// surface and the floor law (NIGHT-boost-6): the release decides
/// bpf_link support, verifier features, and the cgroup v2 shape — a
/// bug report that opens with it needs no follow-up uname. Lives here
/// (ungated) because the half-life doctor reads it for the floor
/// verdict; bpf_syscall re-exports for its syscall-lane callers.
/// ebpf-gated like its full-life consumers (the trace lines and the
/// attach gate) — a half-life build never calls it.
#[cfg(feature = "ebpf")]
pub fn kernel_release() -> String {
    nix::sys::utsname::uname()
        .map(|u| u.release().to_string_lossy().into_owned())
        .unwrap_or_else(|_| "unknown".to_string())
}

/// Parse a kernel release string into a comparable (major, minor)
/// tuple. Handles the shapes real distros ship: "6.6.42-0-lts",
/// "6.6.142.1-2-cachyos", "6.8.0-45". Returns None on an unparsable
/// release (the verdict then reports honestly that it cannot judge —
/// never guesses). Pure so the floor law is unit-pinned.
pub fn parse_kernel_release(release: &str) -> Option<(u32, u32)> {
    let first = release.split(['-', '+']).next()?;
    let mut parts = first.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    Some((major, minor))
}

/// The floor verdict for one release string: Ok(()) at or above the
/// floor, Err(actionable message) below it or when the release cannot
/// be judged. Pure — the Orchestra consumes it through
/// [`crate::ebpf::host_caps::HostCaps::probe`] (the one probe, every
/// attach decision; the pre-orchestra live gate fn retired with the
/// re-derivations it served).
pub fn kernel_floor_error(release: &str) -> Result<(), String> {
    match parse_kernel_release(release) {
        Some((major, minor)) if (major, minor) >= KERNEL_FLOOR => Ok(()),
        Some((major, minor)) => Err(format!(
            "kernel {major}.{minor} is below zyntralium's minimum {}.{} — the eBPF \
             surfaces zyntralium rides (BTF, ringbuf, the modern helper set) need \
             6.6.0 or newer. Upgrade the kernel (any current LTS qualifies) and \
             re-run this command",
            KERNEL_FLOOR.0, KERNEL_FLOOR.1
        )),
        None => Err(format!(
            "kernel release {release:?} cannot be parsed (wanted major.minor) — \
             zyntralium cannot verify the {}.{} floor here; upgrade to 6.6.0 or \
             newer and re-run this command",
            KERNEL_FLOOR.0, KERNEL_FLOOR.1
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_handles_the_distro_release_shapes() {
        assert_eq!(parse_kernel_release("5.15.0-52-generic"), Some((5, 15)));
        assert_eq!(parse_kernel_release("6.8.0-45"), Some((6, 8)));
        assert_eq!(parse_kernel_release("6.12.27-2-cachyos"), Some((6, 12)));
        assert_eq!(parse_kernel_release("5.10"), Some((5, 10)));
        // The garbage shapes a /proc/sys/kernel/osrelease can carry:
        // an honest None, never a guessed tuple.
        assert_eq!(parse_kernel_release("unknown"), None);
        assert_eq!(parse_kernel_release(""), None);
        assert_eq!(parse_kernel_release("x.y.z"), None);
    }

    #[test]
    fn floor_law_passes_at_and_above_6_6() {
        assert!(kernel_floor_error("6.6.0-0-generic").is_ok());
        assert!(kernel_floor_error("6.6.42-0-lts").is_ok());
        assert!(kernel_floor_error("6.6.142.1-2-cachyos").is_ok());
        assert!(kernel_floor_error("6.8.0-45-generic").is_ok());
        assert!(kernel_floor_error("6.12.27-2-cachyos").is_ok());
        assert!(kernel_floor_error("7.0.0-0620-generic").is_ok());
    }

    #[test]
    fn floor_law_refuses_below_6_6_with_the_actionable_fix() {
        for release in [
            "6.5.0-13-amd64",
            "6.1.0-13-amd64",
            "5.15.0-52-generic",
            "5.13.0-52-generic",
            "5.4.0-42-generic",
        ] {
            let err =
                kernel_floor_error(release).expect_err("below-floor releases must be refused");
            assert!(
                err.contains("below zyntralium's minimum 6.6"),
                "the refusal must name the floor: {err}"
            );
            assert!(
                err.contains("Upgrade the kernel"),
                "the refusal must name the fix: {err}"
            );
        }
    }

    #[test]
    fn unparsable_release_is_refused_not_guessed() {
        let err = kernel_floor_error("unknown").expect_err("an unparsable release must be refused");
        assert!(err.contains("cannot be parsed"), "{err}");
        assert!(err.contains("6.6.0"), "{err}");
    }

    #[test]
    fn floor_constant_is_the_documented_minimum() {
        assert_eq!(KERNEL_FLOOR, (6, 6));
    }
}
