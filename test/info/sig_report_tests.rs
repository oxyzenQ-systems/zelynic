// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

use super::*;
use crate::commands::sig_commit_sig::PINNED_MAINTAINER_KEY_FPR;

#[test]
fn pristine_build_reports_the_stamped_signature_truth() {
    let (text, verdict) = sig_report();
    // The ladder's honesty law (night-solid-defense-2): the D5
    // row reports the BUILD's own verified verdict, so a tree on
    // an unsigned main reads FAIL "no GPG signature" (5/6) and
    // a tree whose HEAD is signed by the pinned maintainer key
    // reads AUTHENTIC 6/6 — both are the pristine truth for
    // their build, and the report must never claim otherwise.
    let stamp = crate::info::vcs_commit_sig();
    let sig_verified = stamp
        .strip_prefix("verified:")
        .is_some_and(|fpr| fpr == PINNED_MAINTAINER_KEY_FPR);
    if sig_verified {
        assert_eq!(verdict, SigVerdict::Authentic, "{text}");
        assert!(
            text.contains("SIGNATURE: AUTHENTIC (6/6 depths verified)"),
            "{text}"
        );
    } else {
        // night-dragon-fly-4: the verdict splits the unsigned
        // class — a no-GPG build reads UNSIGNED (the missing
        // provenance link, its own note line), every other
        // failure state stays TAMPERED.
        let state = commit_signature_state(stamp);
        if state == "unsigned" {
            assert_eq!(verdict, SigVerdict::Unsigned, "{text}");
            assert!(
                text.contains("SIGNATURE: UNSIGNED (5/6 depths verified)"),
                "{text}"
            );
        } else {
            assert_eq!(verdict, SigVerdict::Tampered, "{text}");
        }
        let d5 = text
            .lines()
            .find(|line| line.starts_with("D5 commit-signature"))
            .unwrap_or_else(|| panic!("the D5 row must exist:\n{text}"));
        assert!(
            d5.contains(" FAIL "),
            "an unstamped-truth build must fail D5 by name:\n{text}"
        );
    }
    for row in [
        "D0 runtime-identity",
        "D1 embedded-marker",
        "D2 anchor-integrity",
        "D3 binary-self-hash",
        "D4 object-integrity",
        "D5 commit-signature",
    ] {
        assert!(text.contains(row), "missing depth row {row}:\n{text}");
    }
}

/// night-depth-hardening-Z2: the D4 row must carry the digest
/// verdicts by object name — a pristine build shows both objects
/// sealed with their build-stamped digests.
#[cfg(feature = "ebpf")]
#[test]
fn d4_row_names_both_objects_and_their_digests() {
    let (text, _) = sig_report();
    assert!(
        text.contains("D4 object-integrity"),
        "D4 row present:\n{text}"
    );
    assert!(
        text.contains("zyntralium-observer b3:") && text.contains("zyntralium-limiter b3:"),
        "both objects named with their digests:\n{text}"
    );
}

/// night-depth-hardening-Z2 tamper test — the CI-visible proof the
/// task named: the exact bytes the binary embeds, ONE byte flipped,
/// must FAIL against the build-stamped digest, naming the object
/// and both hashes. The pristine comparison in the same test holds
/// the honest twin: the probe flips in memory, the artifact does
/// not. Runs on every push in the rootless test lane; the same
/// mechanism fails the D4 row (verdict TAMPERED, exit 1) when a
/// real artifact carries a patched object.
#[cfg(feature = "ebpf")]
#[test]
fn one_flipped_object_byte_fails_by_name() {
    let pristine = crate::ebpf::loader::OBSERVER_ELF;
    // `env!`, not `option_env!(...).expect(...)` (clippy::option_env_unwrap,
    // deny-by-default under -D warnings since the e406c47 pass): a test
    // build compiles only where build.rs stamped the digest, so the
    // compile-time macro is the honest shape — a build without the stamp
    // fails HERE, at its own compile, instead of at run time.
    let pinned = env!("ZYNTRALIUM_EBPF_OBJ_DIGEST_OBSERVER");

    // The artifact's own bytes pass against their stamp.
    assert!(
        object_matches_digest("zyntralium-observer", pristine, pinned).is_ok(),
        "pristine bytes must verify"
    );

    // One flipped byte must fail BY NAME.
    let mut bytes = pristine.to_vec();
    let before = bytes[0];
    bytes[0] ^= 0x01;
    assert_ne!(bytes[0], before, "the flip must change the byte");
    let err = object_matches_digest("zyntralium-observer", &bytes, pinned).unwrap_err();
    assert!(
        err.contains("zyntralium-observer"),
        "names the object: {err}"
    );
    assert!(err.contains("b3:"), "names both hashes: {err}");
    assert!(err.contains("stamped"), "names the drift shape: {err}");
}

#[test]
fn report_names_the_owner_identity() {
    let (text, _) = sig_report();
    assert!(
        text.contains("identity    rezky_nightky (oxyzenQ)"),
        "identity field must materialize the masked layers:\n{text}"
    );
    assert!(
        text.contains("anchor      b3:"),
        "anchor field present:\n{text}"
    );
    assert!(
        text.contains("fingerprint fp=") && text.contains(" (fnv1a64, dual-layer)"),
        "fingerprint field present:\n{text}"
    );
}

#[test]
fn self_hash_hashes_the_test_image() {
    // In the test build the "running image" is the test harness
    // binary; the only honest invariant available here is that the
    // hash succeeds and is 64 lowercase hex chars (or fails with a
    // named error on exotic hosts — both are honest outcomes).
    match binary_self_hash() {
        Ok(hex) => {
            assert_eq!(hex.len(), 64);
            assert!(
                hex.chars()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
            );
        }
        Err(e) => assert!(!e.is_empty(), "failure must name a reason"),
    }
}

#[test]
fn report_shape_is_stable() {
    let (text, verdict) = sig_report();
    // The banner is the brand-bold purple tier; when the test
    // surface is not color-capable it degrades to plain text — the
    // shape law only pins the glyphs and the field block.
    assert!(text.contains("━━━ zyntralium signature — depth matrix ━━━"));
    assert!(text.contains("verdict: SIGNATURE: "));
    assert!(text.contains("note: the self-hash is a fingerprint"));
    assert!(text.contains("commit      ") && text.contains("build-time  "));
    assert!(matches!(
        verdict,
        SigVerdict::Authentic | SigVerdict::Unsigned | SigVerdict::Tampered
    ));
}

/// night-frontier-Z21 (the proof-carrying release): the D4 row
/// must carry the proof pack's verdict by name — the five
/// members and the seal's digest, on a tree whose pack is the
/// one its build stamped. The row's second half rides no feature
/// gate (the pack is repo evidence), so this test runs on every
/// push; the live tamper walk (a census row flipped, a member
/// removed) is exercised end-to-end by the supermassive battery's
/// sig row against the real binary.
#[test]
fn d4_row_carries_the_proof_pack_verdict_by_name() {
    let (text, _) = sig_report();
    assert!(
        text.contains("D4 object-integrity"),
        "D4 row present:\n{text}"
    );
    // The pack verdict's detail: the five members by name and the
    // recomputation's digest (the checkout layout holds the pack
    // for a test build — the same tree the build stamped).
    match crate::info::proof_pack_verdict() {
        Ok(detail) => {
            assert!(
                text.contains("the proof pack re-verified: b3:"),
                "the pack's pass line must ride the D4 detail:\n{text}"
            );
            for member in [
                "verifier-atomic-shape.json",
                "verifier-budget-ledger.json",
                "verifier-ordering-shape.json",
                "verifier-subprogram-shape.json",
                "verifier-theorem-ledger.json",
            ] {
                assert!(
                    detail.contains(member),
                    "the detail names {member}:\n{detail}"
                );
            }
            let _ = detail;
        }
        Err(problem) => {
            // The honest fallback: a test tree whose pack cannot
            // verify must FAIL the D4 row by name, never pass on
            // absence. This branch is the fail-closed witness.
            let d4 = text
                .lines()
                .find(|line| line.starts_with("D4 object-integrity"))
                .unwrap_or_else(|| panic!("the D4 row must exist:\n{text}"));
            assert!(
                d4.contains(" FAIL "),
                "an unverified pack must fail D4 by name (problem: {problem}):\n{text}"
            );
        }
    }
}

/// night-frontier-Z21, the tamper witness at the unit tier: the
/// pack found beside this test binary, ONE member with one byte
/// flipped, must FAIL against the build's seal naming both
/// digests. The pristine comparison in the same test holds the
/// honest twin — the probe mutates in memory, the artifact does
/// not. The end-to-end walk (a real census row edited on disk)
/// is the supermassive battery's own row.
#[test]
fn one_flipped_pack_byte_fails_by_name() {
    // The pack member list, the runtime tree's own const, read
    // through the re-exported test bridge below.
    // The pristine pack (the checkout layout): every member
    // readable, recomputed, compared against the build's stamp.
    let exe = std::env::current_exe().expect("test binary path");
    let Some(exe_dir) = exe.parent() else {
        panic!("the test binary has no parent directory");
    };
    // Resolve the same way the runtime does (the law's own
    // resolution order); a test tree holds the pack in the
    // checkout layout.
    let stamped = match option_env!("ZYNTRALIUM_PROOF_PACK") {
        Some(s) => s.to_string(),
        None => {
            panic!("the test build must carry the proof-pack stamp (fail-closed at compile)")
        }
    };
    let dir = {
        // The runtime's own resolver, called as-is (one function, one
        // home — a duplicate walk here drifted from the runtime's on
        // the cross lanes, where the triple adds a directory level:
        // the CI red the first push carried). The resolver walks to
        // the filesystem root; the first candidate that exists wins.
        let candidates = crate::info::candidate_pack_dirs(exe_dir);
        candidates
            .into_iter()
            .find(|c| c.is_dir())
            .expect("the checkout layout must hold the pack for a test build")
    };
    let mut members = Vec::with_capacity(PACK_MEMBERS_FOR_TESTS.len());
    for name in PACK_MEMBERS_FOR_TESTS {
        members.push((
            name.to_string(),
            std::fs::read(dir.join(name)).unwrap_or_else(|e| panic!("read {name}: {e}")),
        ));
    }
    // Pristine: the recomputation matches the stamp.
    let pristine = proof_pack_tests_harness::recompute_for_tests(&members);
    assert_eq!(
        pristine, stamped,
        "the pristine pack must re-verify against the build's seal"
    );
    // One flipped byte in ONE member: the digest must drift and
    // the comparison must name both digests.
    members[0].1[0] ^= 0x01;
    let tampered = proof_pack_tests_harness::recompute_for_tests(&members);
    assert_ne!(pristine, tampered, "the flip must change the digest");
    let err = proof_pack_tests_harness::drift_answer_for_tests(&members, &stamped)
        .expect_err("a drifted pack must fail the comparison");
    assert!(err.contains("b3:"), "names both digests: {err}");
    assert!(err.contains("sealed"), "names the drift shape: {err}");
}

/// The pack member list for the tamper witness: the runtime
/// tree's PACK_MEMBERS mirrored at the test tier (the mirror's
/// drift is caught by the pack-shape walk in the battery).
const PACK_MEMBERS_FOR_TESTS: [&str; 5] = [
    "verifier-atomic-shape.json",
    "verifier-budget-ledger.json",
    "verifier-ordering-shape.json",
    "verifier-subprogram-shape.json",
    "verifier-theorem-ledger.json",
];

/// The test-only re-exports the tamper witness rides (the module
/// keeps its privates; the tests recompute through the same law).
mod proof_pack_tests_harness {
    pub(super) fn recompute_for_tests(members: &[(String, Vec<u8>)]) -> String {
        // The canonical law through the runtime module's own
        // function, re-exported by info (one law, one home).
        crate::info::canonical_pack_digest(members)
    }
    pub(super) fn drift_answer_for_tests(
        members: &[(String, Vec<u8>)],
        stamped: &str,
    ) -> Result<String, String> {
        crate::info::verify_pack_digest(members, stamped)
    }
}
