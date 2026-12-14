//! The `.rerail` host layer: describing rules (`describe`), running policies (`run`), resolving spans (`spans`),
//! expanding fixes (`fixes`), building findings (`findings`), and applying linter suppression comments (`suppressions`).
//! The Node-API wrappers (`CodeRuleDslRuntime.describeRr`, `runRr`, `RrSession`) live in `rerail-engine`.

pub mod describe;
pub mod findings;
pub mod fixes;
pub mod run;
pub mod spans;
pub mod suppressions;
