#![no_main]

mod support;

#[path = "../../tests/support/compare.rs"]
mod compare;
#[path = "../../tests/support/fuzzed.rs"]
mod fuzzed;
#[path = "../../tests/support/session_model.rs"]
mod session_model;

libfuzzer_sys::fuzz_target!(|data: &[u8]| fuzzed::flow_report(data));
