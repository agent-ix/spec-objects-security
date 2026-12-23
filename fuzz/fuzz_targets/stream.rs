#![no_main]

mod support;

#[path = "../../tests/support/compare.rs"]
mod compare;
#[path = "../../tests/support/fuzzed.rs"]
mod fuzzed;
#[path = "../../tests/support/session_model.rs"]
mod session_model;

use std::path::Path;
use std::sync::LazyLock;

static READERS: LazyLock<fuzzed::Readers> =
    LazyLock::new(|| fuzzed::Readers::new(&Path::new(env!("CARGO_MANIFEST_DIR")).join("..")));

libfuzzer_sys::fuzz_target!(|data: &[u8]| READERS.stream(data));
