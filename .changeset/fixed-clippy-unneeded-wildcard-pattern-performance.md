---
"@neralabs/rerail-pack-rust": patch
---

`clippy-unneeded-wildcard-pattern` now scopes struct-field traversal to struct patterns with both a rest pattern and a wildcard field, avoiding full-file sibling scans on large Rust codebases.
