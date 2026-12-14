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
    SelfCostRowRaw, bucket_bounded_bounds, corrected_mean, format_ns, self_cost_samples,
};
use crate::ebpf::limiter::types::Direction;
use crate::ebpf::limiter::types::SCHEMA_VERSION_EXPECTED;
use crate::ebpf::pin::read_pinned_schema_version;
use anyhow::Result;

use super::report::kv;

/// The machine's verdict-cost rows (night-frontier-Z22) and the
/// instrument's own weight rows (night-frontier-Z24): the folded
/// per-CPU SelfCostRow per direction, the fold law's product (buckets
/// and the exact mass add across CPUs; sum(buckets) IS the sample
/// count; the bounds ride the folded buckets) — plus the nested
/// probe's row per direction, kept ONLY when it pairs with its raw
/// counterpart (the pairing law below).
#[derive(Debug, Clone)]
pub struct SelfCostSection {
    pub download: Option<SelfCostRowRaw>,
    pub upload: Option<SelfCostRowRaw>,
    /// The nested probe's folded row per direction (the mirror's
    /// mirror) — None while the direction's raw half is absent or
    /// the pairing fails, the honest absence the corrected pair's
    /// null rides.
    pub sw_download: Option<SelfCostRowRaw>,
    pub sw_upload: Option<SelfCostRowRaw>,
}

impl SelfCostSection {
    /// The section's one constructor — the honest-absence law in one
    /// place: a direction whose row is absent OR zero-sampled carries
    /// None (a zero row dressed as a measurement is the lie class the
    /// histogram section's own constructor refuses), and a section
    /// with nothing on both sides is None wholesale — the caller's
    /// `Option` answers "the block carries nothing yet", never a
    /// fabricated empty.
    ///
    /// The pairing law (night-frontier-Z24): the sw half survives
    /// ONLY when its raw counterpart survived AND the two rows'
    /// sample counts are EQUAL — the same sampled arm records both
    /// rows (the structural pairing the datapath's tail holds and the
    /// battery's live row checks), so a count mismatch is an anomaly
    /// the publication names as absence, never a corrected figure
    /// born from mismatched populations. The containment law (the
    /// proofs crate's for-all tier) says the sw mass never exceeds
    /// the raw mass while the counts pair; `corrected_mean`'s own
    /// guard holds the last line.
    #[must_use]
    pub fn from_rows(
        download: Option<SelfCostRowRaw>,
        upload: Option<SelfCostRowRaw>,
        sw_download: Option<SelfCostRowRaw>,
        sw_upload: Option<SelfCostRowRaw>,
    ) -> Option<SelfCostSection> {
        let live = |row: &SelfCostRowRaw| self_cost_samples(row) > 0;
        let download = download.filter(|row| live(row));
        let upload = upload.filter(|row| live(row));
        // The pairing: one law, applied per direction — the sw row is
        // None unless its raw counterpart is Some and the counts
        // agree (the corrected figure's birth precondition, enforced
        // at the section's one constructor so no render site can
        // re-derive it wrong).
        let pairs = |raw: Option<&SelfCostRowRaw>, sw: Option<SelfCostRowRaw>| {
            let sw = sw.filter(|row| live(row));
            match (raw, sw) {
                (Some(raw), Some(sw)) if self_cost_samples(raw) == self_cost_samples(&sw) => {
                    Some(sw)
                }
                _ => None,
            }
        };
        let sw_download = pairs(download.as_ref(), sw_download);
        let sw_upload = pairs(upload.as_ref(), sw_upload);
        if download.is_none() && upload.is_none() {
            return None;
        }
        Some(SelfCostSection {
            download,
            upload,
            sw_download,
            sw_upload,
        })
    }
}

/// One cost half's human sentence (the text surface's read): the
/// sampled count, the exact mean (sum/samples — the one figure the
/// bucket bounds can never say), and the bucket-bounded bounds with
/// the >= / < prefixes (the format_ns law's own call-site rule: the
/// bounds are the log2 resolution's shape, the mean is exact).
/// night-frontier-Z24 appends the instrument's own weight and the
/// corrected pair when the half's sw row paired (the section's
/// pairing law already did the guarding): the self-weight mean is
/// exact, the corrected mean is the corrected mass's own division —
/// and the corrected figure errs HIGH by the named static residual
/// (the callee head's instruction count, the budget ledger's own
/// number), the tool does not flatter itself. A raw half whose sw row
/// did not pair says so plainly (the unpaired absence is an anomaly
/// the text names, never a silent skip).
fn self_cost_half_sentence(
    label: &str,
    row: &SelfCostRowRaw,
    sw_row: Option<&SelfCostRowRaw>,
) -> String {
    let samples = self_cost_samples(row);
    let mean = row.sum_ns / samples.max(1);
    let mut sentence = match bucket_bounded_bounds(row) {
        Some((lo, hi)) => format!(
            "{label} mean {} over {samples} samples (≥{} .. <{})",
            format_ns(mean),
            format_ns(lo),
            format_ns(hi),
        ),
        None => format!("{label} mean {} over {samples} samples", format_ns(mean)),
    };
    match sw_row {
        Some(sw) => {
            let sw_samples = self_cost_samples(sw);
            let sw_mean = sw.sum_ns / sw_samples.max(1);
            match corrected_mean(row.sum_ns, sw.sum_ns, sw_samples) {
                Some(corrected) => {
                    sentence.push_str(&format!(
                        " · self-weight {} · corrected {}",
                        format_ns(sw_mean),
                        format_ns(corrected),
                    ));
                }
                None => {
                    // The containment guard answered None: the
                    // instrument outweighed its subject — the
                    // anomaly the text names, the corrected figure
                    // never born from a wrapped fiction.
                    sentence.push_str(&format!(
                        " · self-weight {} · corrected unpaired",
                        format_ns(sw_mean),
                    ));
                }
            }
        }
        None => sentence.push_str(" · self-weight unpaired"),
    }
    sentence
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
        halves.push(self_cost_half_sentence(
            "download",
            row,
            section.sw_download.as_ref(),
        ));
    }
    if let Some(row) = &section.upload {
        halves.push(self_cost_half_sentence(
            "upload",
            row,
            section.sw_upload.as_ref(),
        ));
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
/// v36; the Z24 pair rides v37): one read for the whole document —
/// the enforcement's own verdict-cost rows folded from the pinned
/// per-CPU maps, gated on the pinned schema version (a pin that is
/// not exactly this binary's expected — pre-v36 OR pre-v37 — has no
/// answerable map set at all, the version gate's own law). Ok(None)
/// is the honest
/// absence — no session, a pre-v36 pin, or no sampled packet yet —
/// never zero-as-fact; read failures propagate (the stats reader's
/// contract).
pub(crate) fn self_cost_section(limiter: &Option<Limiter>) -> Result<Option<SelfCostSection>> {
    let Some(l) = limiter else {
        return Ok(None);
    };
    if !self_cost_schema_gate_open() {
        return Ok(None);
    }
    let download = l.read_self_cost_row(Direction::Download)?;
    let upload = l.read_self_cost_row(Direction::Upload)?;
    let sw_download = l.read_self_weight_row(Direction::Download)?;
    let sw_upload = l.read_self_weight_row(Direction::Upload)?;
    Ok(SelfCostSection::from_rows(
        download,
        upload,
        sw_download,
        sw_upload,
    ))
}
