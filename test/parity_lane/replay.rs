// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The replay entry — the VM's instrument. The supermassive gate
//! (verifier-parity-test.py) drives a leg's schedule on the real
//! kernel, writes the event log (every event's payload, ECT flag,
//! and the nanosecond interval that bounds the hook's ktime) to the
//! path in `ZYNTRALIUM_PARITY_INPUT`, and runs this test; the twin
//! replays the log through the same pure cores the shipped object
//! builds and writes the prediction document to
//! `ZYNTRALIUM_PARITY_OUTPUT`. The gate owns the comparison — the
//! twin only predicts, never grades itself.
//!
//! Env-gated by design: without the input path the test is a no-op
//! pass (the ordinary battery runs the LAW tests, not the replay —
//! the gate is the only caller that sets the env pair); with it, a
//! parse failure or an unreplayable document is a hard panic so the
//! gate's step fails loudly, never a silent skip.

use std::env;
use std::fs;

#[test]
fn parity_lane_replay() {
    let Ok(input_path) = env::var("ZYNTRALIUM_PARITY_INPUT") else {
        // The ordinary battery lane: nothing to replay, the law
        // tests beside this file carry the coverage.
        return;
    };
    let output_path = env::var("ZYNTRALIUM_PARITY_OUTPUT")
        .expect("ZYNTRALIUM_PARITY_OUTPUT is required when ZYNTRALIUM_PARITY_INPUT is set");
    let text = fs::read_to_string(&input_path)
        .unwrap_or_else(|e| panic!("parity replay: cannot read {input_path}: {e}"));
    let input = crate::io::parse_input(&text)
        .unwrap_or_else(|e| panic!("parity replay: the input document is rejected: {e}"));
    let prediction = crate::core::predict(&input);
    let out = crate::io::write_output(&prediction);
    fs::write(&output_path, out)
        .unwrap_or_else(|e| panic!("parity replay: cannot write {output_path}: {e}"));
}
