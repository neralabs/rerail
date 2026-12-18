---
"@neralabs/rerail-pack-rust": patch
---

`clippy-redundant-at-rest-pattern` no longer reports slice patterns that include a `_` wildcard beside the rest binding, such as `[_, rest @ ..]` or `[rest @ .., _]`.
