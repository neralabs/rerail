//! The fuzzer's bytes through `rerail_lean_fuzz::typescript`: its parser's tape read whole, a
//! runaway refusal a finding.
#![no_main]

libfuzzer_sys::fuzz_target!(|src: &[u8]| rerail_lean_fuzz::typescript(src));
