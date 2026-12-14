// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The mirror's JSON block (night-frontier-Z22, schema v36; the Z24
//! pair rides v37) — the additive machine-scope block beside the
//! depth doc's bypass_audit (the Z6-audit position) and the status
//! document's tail. Numeric only, the HistJson discipline: hand-
//! written wire bytes the pins hold exactly, None rides null (the
//! depth doc's additive law; the status surface shares the writer).
//! The bucket-bounded bounds carry their semantics in the docs:
//! min_ns is the first nonempty bucket's LOWER bound (the true
//! smallest sampled cost is at least it), max_ns is the last
//! nonempty bucket's UPPER ceiling minus one (the true largest is
//! below it) — the log2 resolution's own shape, the text render's
//! ≥ / < prefixes and the README's JSON contract both say it;
//! mean_ns is exact (sum/samples, floored). night-frontier-Z24
//! appends the instrument's own weight per half: self_weight is the
//! nested probe's own distribution (the SAME shape, the SAME
//! semantics — the section's pairing law kept it only while its
//! sample count pairs with the raw half's), corrected_sum_ns /
//! corrected_mean_ns are the raw mass with the measured weight
//! removed (the corrected mean errs HIGH by the named static
//! residual — the callee head's instruction count, the budget
//! ledger's own number; the docs say it, the wire carries figures
//! only). All three ride null while the half's sw row is absent —
//! the honest absence, never zero-as-fact.

use super::super::selfcost_section::SelfCostSection;
use crate::ebpf::limiter::selfcost::{
    SELF_COST_SAMPLE_SHIFT, SelfCostRowRaw, bucket_bounded_bounds, corrected_mass, corrected_mean,
    self_cost_samples,
};
use crate::json::write::{write_array, write_number};

/// One direction's folded cost row as JSON. All fields numeric —
/// the scripting surface's own law (the HistStatsJson precedent:
/// numbers, never formatted strings).
#[derive(Debug, Clone)]
pub struct SelfCostHalfJson {
    /// sum(buckets) — the sample count IS the buckets, no second
    /// count source exists (the Z1 structural law).
    pub samples: u64,
    /// The 32 log2 bucket counters, exactly as the kernel wrote them.
    pub buckets: [u64; 32],
    /// The sampled set's exact mass, nanoseconds.
    pub sum_ns: u64,
    /// sum_ns / samples, floored — the exact mean's integer form
    /// (the sub-ns remainder stays in sum_ns/samples; the text
    /// surface renders the same figure).
    pub mean_ns: u64,
    /// The bucket-bounded LOWER bound (the true minimum is at least
    /// this — the first nonempty bucket's floor, 2^first).
    pub min_ns: u64,
    /// The bucket-bounded UPPER bound (the true maximum is below
    /// this — the last nonempty bucket's ceiling minus one).
    pub max_ns: u64,
    /// The instrument's own weight (night-frontier-Z24): the nested
    /// probe's distribution over the SAME sampled set, present only
    /// while the pairing held (the section's law — equal counts).
    /// None rides null (the honest absence), the SAME shape and
    /// semantics as the outer half. The Box is the recursion's own
    /// stop: the shape is defined in terms of itself one level down
    /// (the nested half's nested tail is always None — a regress the
    /// shape refuses), and the Box breaks the infinite size the
    /// compiler refuses.
    pub self_weight: Option<Box<SelfCostHalfJson>>,
    /// The raw mass with the measured weight removed (the
    /// corrected_mean law's own subtraction). None while
    /// self_weight is None.
    pub corrected_sum_ns: Option<u64>,
    /// The corrected mass over the paired sample count — errs HIGH
    /// by the named static residual (the callee head's instruction
    /// count), the tool does not flatter itself. None while
    /// self_weight is None.
    pub corrected_mean_ns: Option<u64>,
}

/// The machine-scope block: the sampling cadence plus one half per
/// direction, null while no packet has sampled (the honest absence —
/// the same posture the histogram block rides).
#[derive(Debug, Clone)]
pub struct SelfCostJson {
    pub sample_shift: u32,
    pub download: Option<SelfCostHalfJson>,
    pub upload: Option<SelfCostHalfJson>,
}

/// Build the block from the folded section. None in, None out — the
/// constructor's honest-absence law already did the zero filtering
/// (and the Z24 pairing: the sw half survives only while its counts
/// pair — the section's one constructor's law, never re-derived
/// here).
#[must_use]
pub fn self_cost_json(section: Option<&SelfCostSection>) -> Option<SelfCostJson> {
    let section = section?;
    let half = |row: &SelfCostRowRaw, sw_row: Option<&SelfCostRowRaw>| {
        let samples = self_cost_samples(row);
        let mean_ns = row.sum_ns / samples.max(1);
        let (min_ns, max_ns) = bucket_bounded_bounds(row).unwrap_or((0, 0));
        let self_weight = sw_row.map(|sw| {
            let sw_samples = self_cost_samples(sw);
            let (sw_min, sw_max) = bucket_bounded_bounds(sw).unwrap_or((0, 0));
            Box::new(SelfCostHalfJson {
                samples: sw_samples,
                buckets: sw.buckets,
                sum_ns: sw.sum_ns,
                mean_ns: sw.sum_ns / sw_samples.max(1),
                min_ns: sw_min,
                max_ns: sw_max,
                self_weight: None,
                corrected_sum_ns: None,
                corrected_mean_ns: None,
            })
        });
        let corrected = match (sw_row, self_weight.as_ref()) {
            (Some(sw), Some(_)) => {
                let sw_samples = self_cost_samples(sw);
                corrected_mean(row.sum_ns, sw.sum_ns, sw_samples).map(|mean| {
                    (
                        corrected_mass(row.sum_ns, sw.sum_ns),
                        mean,
                    )
                })
            }
            _ => None,
        };
        SelfCostHalfJson {
            samples,
            buckets: row.buckets,
            sum_ns: row.sum_ns,
            mean_ns,
            min_ns,
            max_ns,
            self_weight,
            corrected_sum_ns: corrected.as_ref().map(|(sum, _)| *sum),
            corrected_mean_ns: corrected.map(|(_, mean)| mean),
        }
    };
    Some(SelfCostJson {
        sample_shift: SELF_COST_SAMPLE_SHIFT,
        download: section
            .download
            .as_ref()
            .map(|row| half(row, section.sw_download.as_ref())),
        upload: section
            .upload
            .as_ref()
            .map(|row| half(row, section.sw_upload.as_ref())),
    })
}

impl SelfCostJson {
    /// The wire contract (the S1 law: field order = declaration
    /// order, one compact line). pub(crate) so the status surface
    /// shares the exact bytes — one block, two documents, one wire
    /// law (the duplicate-shape drift the estate refuses).
    pub(crate) fn write_json(&self, out: &mut String) {
        out.push_str("{\"sample_shift\":");
        write_number(out, u64::from(self.sample_shift));
        out.push_str(",\"download\":");
        self_half_json(out, self.download.as_ref());
        out.push_str(",\"upload\":");
        self_half_json(out, self.upload.as_ref());
        out.push('}');
    }
}

/// One half's wire bytes (None rides null — the honest absence).
/// night-frontier-Z24 appends the instrument's own weight and the
/// corrected pair at the END of the half object — additive keys, the
/// wire law's own append discipline (existing keys never move).
fn self_half_json(out: &mut String, half: Option<&SelfCostHalfJson>) {
    match half {
        None => out.push_str("null"),
        Some(h) => {
            out.push_str("{\"samples\":");
            write_number(out, h.samples);
            out.push_str(",\"buckets\":");
            write_array(out, h.buckets.len(), |out, i| {
                write_number(out, h.buckets[i]);
            });
            out.push_str(",\"sum_ns\":");
            write_number(out, h.sum_ns);
            out.push_str(",\"mean_ns\":");
            write_number(out, h.mean_ns);
            out.push_str(",\"min_ns\":");
            write_number(out, h.min_ns);
            out.push_str(",\"max_ns\":");
            write_number(out, h.max_ns);
            // The Z24 additive tail: the self-weight half rides the
            // SAME wire shape recursively (its own self_weight stays
            // null — the nested probe's nested probe is a regress the
            // shape refuses), the corrected pair rides None while the
            // half's sw row is absent (the honest absence).
            out.push_str(",\"self_weight\":");
            self_half_json(out, h.self_weight.as_deref());
            out.push_str(",\"corrected_sum_ns\":");
            match h.corrected_sum_ns {
                Some(sum) => write_number(out, sum),
                None => out.push_str("null"),
            }
            out.push_str(",\"corrected_mean_ns\":");
            match h.corrected_mean_ns {
                Some(mean) => write_number(out, mean),
                None => out.push_str("null"),
            }
            out.push('}');
        }
    }
}
