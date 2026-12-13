// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The mirror's machine-scope section (night-frontier-Z22, schema
//! v36) — split beside hist_section.rs at the sibling-split lineage:
//! the section's struct, its one constructor (the honest-absence
//! law in one place), and the render push live here; the depth
//! handler and the status JSON surface compose them. MACHINE-scope
//! by construction: the enforcement cost is the machine's verdict
//! path, not one cgroup's — the folded rows ride beside the depth
//! doc's bypass_audit (the Z6-audit position) and the status JSON's
//! tail, never inside a per-target report.

use crate::ebpf::limiter::Limiter;
use crate::ebpf::limiter::selfcost::{
    SelfCostRowRaw, bucket_bounded_bounds, format_ns, self_cost_samples,
};
use crate::ebpf::limiter::types::Direction;
use crate::ebpf::limiter::types::SCHEMA_VERSION_EXPECTED;
use crate::ebpf::pin::read_pinned_schema_version;
use anyhow::Result;

use super::report::kv;

/// The machine's verdict-cost rows (night-frontier-Z22): the folded
/// per-CPU SelfCostRow per direction, the fold law's product (buckets
/// and the exact mass add across CPUs; sum(buckets) IS the sample
/// count; the bounds ride the folded buckets).
#[derive(Debug, Clone)]
pub struct SelfCostSection {
    pub download: Option<SelfCostRowRaw>,
    pub upload: Option<SelfCostRowRaw>,
}

impl SelfCostSection {
    /// The section's one constructor — the honest-absence law in one
    /// place: a direction whose row is absent OR zero-sampled carries
    /// None (a zero row dressed as a measurement is the lie class the
    /// histogram section's own constructor refuses), and a section
    /// with nothing on both sides is None wholesale — the caller's
    /// `Option` answers "the block carries nothing yet", never a
    /// fabricated empty.
    #[must_use]
    pub fn from_rows(
        download: Option<SelfCostRowRaw>,
        upload: Option<SelfCostRowRaw>,
    ) -> Option<SelfCostSection> {
        let live = |row: &SelfCostRowRaw| self_cost_samples(row) > 0;
        let download = download.filter(|row| live(row));
        let upload = upload.filter(|row| live(row));
        if download.is_none() && upload.is_none() {
            return None;
        }
        Some(SelfCostSection { download, upload })
    }
}

/// One cost half's human sentence (the text surface's read): the
/// sampled count, the exact mean (sum/samples — the one figure the
/// bucket bounds can never say), and the bucket-bounded bounds with
/// the >= / < prefixes (the format_ns law's own call-site rule: the
/// bounds are the log2 resolution's shape, the mean is exact).
fn self_cost_half_sentence(label: &str, row: &SelfCostRowRaw) -> String {
    let samples = self_cost_samples(row);
    let mean = row.sum_ns / samples.max(1);
    match bucket_bounded_bounds(row) {
        Some((lo, hi)) => format!(
            "{label} mean {} over {samples} samples (≥{} .. <{})",
            format_ns(mean),
            format_ns(lo),
            format_ns(hi),
        ),
        None => format!("{label} mean {} over {samples} samples", format_ns(mean)),
    }
}

/// The section's one-line machine read (the text tail the depth doc
/// prints after the targets, the bypass audit keeping its "last"
/// seat): `self cost (1/1024 per-CPU sampled): download mean … ·
/// upload mean …` — absent directions render nothing, a both-absent
/// section never reaches this fn (the constructor's law).
#[must_use]
pub fn self_cost_section_lines(section: &SelfCostSection) -> Vec<String> {
    let mut halves: Vec<String> = Vec::new();
    if let Some(row) = &section.download {
        halves.push(self_cost_half_sentence("download", row));
    }
    if let Some(row) = &section.upload {
        halves.push(self_cost_half_sentence("upload", row));
    }
    if halves.is_empty() {
        return Vec::new();
    }
    vec![kv(
        "self cost (1/1024 per-CPU sampled)",
        &halves.join(" · "),
    )]
}

/// The version gate the two surfaces share (the rate_ring gate's
/// one-epoch law): the pinned schema version EQUALS this binary's
/// expected, else the block is the honest absence — a pre-v36 pin
/// has no mirror maps at all, and the version is the one gate
/// distinguishing "no samples yet" from "no such lane".
#[must_use]
pub fn self_cost_schema_gate_open() -> bool {
    read_pinned_schema_version() == Some(SCHEMA_VERSION_EXPECTED)
}

/// The mirror's machine-scope section (night-frontier-Z22, schema
/// v36): one read for the whole document — the enforcement's own
/// verdict-cost rows folded from the pinned per-CPU maps, gated on
/// the pinned schema version (a pre-v36 pin has no mirror maps at
/// all). Ok(None) is the honest absence — no session, a pre-v36 pin,
/// or no sampled packet yet — never zero-as-fact; read failures
/// propagate (the stats reader's contract).
pub(crate) fn self_cost_section(limiter: &Option<Limiter>) -> Result<Option<SelfCostSection>> {
    let Some(l) = limiter else {
        return Ok(None);
    };
    if !self_cost_schema_gate_open() {
        return Ok(None);
    }
    let download = l.read_self_cost_row(Direction::Download)?;
    let upload = l.read_self_cost_row(Direction::Upload)?;
    Ok(SelfCostSection::from_rows(download, upload))
}
