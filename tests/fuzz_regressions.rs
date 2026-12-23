//! The properties of the fuzz targets in `fuzz/`, on the stable toolchain: over the
//! example streams, over the fixture model, and over each stored input that once
//! failed (`tests/fixtures/fuzz/<target>/`).

mod support;

#[path = "support/compare.rs"]
mod compare;
#[path = "support/fuzzed.rs"]
mod fuzzed;
#[path = "support/session_model.rs"]
mod session_model;

use std::fs;
use std::path::Path;

use fuzzed::{Readers, flow_report};
use ix_trace_rs::trace;
use support::flow::report;
use support::monitoring::monitoring;
use support::{files, fixtures, root};

/// The content of each file under a directory.
fn contents(directory: &Path) -> Vec<Vec<u8>> {
    files(directory)
        .iter()
        .map(|file| fs::read(directory.join(file)).expect("a file"))
        .collect()
}

#[test]
#[trace("FR-061-AC-16", "FR-061-AC-19", "FR-063-AC-6")]
fn a_stream_keeps_the_properties_of_its_fuzz_target() {
    let readers = Readers::new(&root());
    let streams = [
        monitoring("streams"),
        monitoring("sink-streams"),
        fixtures().join("fuzz/stream"),
    ];
    for stream in streams.iter().flat_map(|directory| contents(directory)) {
        readers.stream(&stream);
        // The same stream with two lines in each other's place, and cut short.
        let mut lines: Vec<&[u8]> = stream.split(|byte| *byte == b'\n').collect();
        lines.rotate_left(1);
        readers.stream(&lines.join(&b'\n'));
        readers.stream(&stream[..stream.len() / 2]);
    }
}

#[test]
#[trace("FR-064-AC-6", "FR-064-AC-7", "FR-064-AC-8")]
fn a_flow_report_keeps_the_properties_of_its_fuzz_target() {
    flow_report(report().as_bytes());
    for stored in contents(&fixtures().join("fuzz/flow_report")) {
        flow_report(&stored);
    }
}
