// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-frontier-Z21 (the proof-carrying release): the build-time
//! side of the proof pack's digest stamp.
//!
//! THE HOLE this rung closes: the release ships its evidence — the
//! census pins (Z13 subprogram, Z18 atomicity), the ordering pins
//! (Z19), the verifier budget ledger (Z9), and the theorem ledger
//! (Z20) — but until now the evidence lived only in the repo. A
//! binary on a user's machine carried no proof, and the proof pack
//! shipped beside it (if it shipped at all) carried no seal: a pack
//! edited after the build was indistinguishable from the pack the
//! build saw. "Open source bisa dipelajari, license untuk jadi
//! produk" becomes "bukti ikut kirim sama binary" only when the
//! binary itself answers for the pack — the same law the eBPF
//! object digests carry (night-depth-hardening-Z2), one tier up:
//! the D4 row already re-hashes the ring-0 payload; this stamp
//! lets it re-verify the PROOF pack the release claims to carry.
//!
//! THE CANONICAL DIGEST LAW (stated here, consumed by the runtime
//! in src/info/proof_pack.rs — one law, two trees, the same bytes
//! both sides recompute): over the five pack members, in the fixed
//! order below, for each member: blake3( u16 little-endian
//! name-length || name bytes || u64 little-endian content-length
//! || content bytes ), all concatenated, one final blake3. The
//! length framing makes the concatenation unambiguous (no member's
//! content can impersonate the next member's header), and the
//! order is the file list's own order — the list is a `const`, so
//! a member added without updating both trees fails the runtime
//! comparison loudly (the pack's absence case), never silently.
//!
//! THE HONEST BOUNDARY, stated the D4 way: this stamp seals the
//! pack's BYTES, not the theorems' truth. The solver verdicts live
//! in the CI lanes that run them (the proofs workflow, the
//! supermassive verifier battery); this stamp proves the release
//! carries the exact pack those lanes certified — the chain
//! CI-verdict -> committed pack -> stamped digest -> runtime
//! re-verification. A pack the CI never ran is outside the claim,
//! and the report says so by naming the file it cannot find.

use std::path::Path;

use crate::blake3::blake3_hex;

/// The proof pack's members, fixed order, the runtime tree's
/// `PACK_MEMBERS` consumed here (src/info/proof_pack.rs keeps the
/// same list — the duplication is deliberate and guarded: a member
/// added here without the runtime side fails the absence case, and
/// the git history carries both sides in one commit).
pub(crate) const PACK_FILES: [&str; 5] = [
    "verifier-atomic-shape.json",
    "verifier-budget-ledger.json",
    "verifier-ordering-shape.json",
    "verifier-subprogram-shape.json",
    "verifier-theorem-ledger.json",
];

/// The directory the pack lives in, relative to the repo root (the
/// build runs from the root; the runtime resolves it against the
/// executable first, the checkout second).
const PACK_DIR: &str = "scripts/supermassive";

/// The canonical digest law, shared shape with the runtime: see the
/// module header. Pure — the tests drive it on synthetic member
/// lists, and the runtime tree recomputes the identical framing over
/// the pack it finds.
pub(crate) fn canonical_pack_digest(members: &[(String, Vec<u8>)]) -> String {
    let mut acc = Vec::new();
    for (name, content) in members {
        let name_len =
            u16::try_from(name.len()).expect("pack member name fits u16 (all under 40 bytes)");
        acc.extend_from_slice(&name_len.to_le_bytes());
        acc.extend_from_slice(name.as_bytes());
        let content_len = u64::try_from(content.len()).expect("pack member fits u64");
        acc.extend_from_slice(&content_len.to_le_bytes());
        acc.extend_from_slice(content);
    }
    blake3_hex(&acc)
}

/// Read the pack from the checkout and emit the stamp: one
/// `cargo:rustc-env=ZYNTRALIUM_PROOF_PACK={digest}` plus
/// `cargo:rerun-if-changed` on every member (a census row edit is a
/// rebuild, never a stale stamp). A missing member fails the build —
/// the fail-closed law the object digests carry: an unsealed pack is
/// an unverified pack, never a silent pass. This runs for EVERY lane
/// (dormant included): the pack is repo evidence, not eBPF evidence —
/// a dormant build carries the same proofs a source-built one does.
pub(crate) fn stamp_proof_pack() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut members = Vec::with_capacity(PACK_FILES.len());
    for name in PACK_FILES {
        let path = repo_root.join(PACK_DIR).join(name);
        println!("cargo:rerun-if-changed={}", path.display());
        let content = std::fs::read(&path).unwrap_or_else(|e| {
            panic!(
                "night-frontier-Z21: the proof pack member {name} is unreadable at {}: {e} — \
                 fail-closed, a release cannot carry a pack it cannot seal",
                path.display()
            )
        });
        members.push((name.to_string(), content));
    }
    let digest = canonical_pack_digest(&members);
    println!("cargo:rustc-env=ZYNTRALIUM_PROOF_PACK={digest}");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The law is deterministic: the same members, the same digest —
    /// and the framing is unambiguous: different members, different
    /// digests (no collision by construction is claimed, only that
    /// the mapping is a function of the ordered framed bytes).
    #[test]
    fn canonical_digest_is_deterministic_and_order_sensitive() {
        let a = ("one.json".to_string(), b"{'rows': []}".to_vec());
        let b = ("two.json".to_string(), b"{'rows': [1]}".to_vec());
        let d1 = canonical_pack_digest(&[a.clone(), b.clone()]);
        let d2 = canonical_pack_digest(&[a.clone(), b.clone()]);
        assert_eq!(d1, d2, "the same pack must digest identically");
        // Order matters: swapped members digest differently.
        let d3 = canonical_pack_digest(&[b.clone(), a.clone()]);
        assert_ne!(d1, d3, "member order is part of the law");
        // Content matters: one byte changed in one member.
        let b2 = ("two.json".to_string(), b"{'rows': [2]}".to_vec());
        let d4 = canonical_pack_digest(&[a, b2]);
        assert_ne!(d1, d4, "content is part of the law");
    }

    /// The framing kills the boundary-ambiguity: [nameA||contentA]
    /// where contentA itself encodes a second member's header must
    /// not equal the genuine two-member pack. The u16/u64 length
    /// prefixes make the parse unique by construction; the test
    /// pins the property on the adversarial input.
    #[test]
    fn framing_is_unambiguous_under_adversarial_content() {
        // Genuine pack: two members.
        let one = ("a.json".to_string(), b"1".to_vec());
        let two = ("b.json".to_string(), b"2".to_vec());
        let genuine = canonical_pack_digest(&[one.clone(), two.clone()]);
        // Adversarial: a single member whose content is the bytes
        // that would frame a second member if the law were
        // length-unprefixed. Under the real law the single member
        // digests differently (different framed bytes), which is the
        // property; the test also checks the adversarial content
        // round-trips the SAME framing when re-read as a member list
        // of one — the parse never splits inside content.
        let adversarial_content = {
            let mut c = Vec::new();
            c.extend_from_slice(&6u16.to_le_bytes()); // len("b.json")
            c.extend_from_slice(b"b.json");
            c.extend_from_slice(&1u64.to_le_bytes());
            c.push(b'2');
            c
        };
        let adversarial = canonical_pack_digest(&[("a.json".to_string(), adversarial_content)]);
        assert_ne!(
            genuine, adversarial,
            "a one-member pack carrying lookalike framing must not collide with the two-member pack"
        );
        // And the deterministic re-read: the adversarial pack as a
        // one-member list is stable (the law never looks inside).
        let adversarial2 = canonical_pack_digest(&[("a.json".to_string(), {
            let mut c = Vec::new();
            c.extend_from_slice(&6u16.to_le_bytes());
            c.extend_from_slice(b"b.json");
            c.extend_from_slice(&1u64.to_le_bytes());
            c.push(b'2');
            c
        })]);
        assert_eq!(adversarial, adversarial2);
        let _ = one; // silence unused warnings on moved values
    }
}
