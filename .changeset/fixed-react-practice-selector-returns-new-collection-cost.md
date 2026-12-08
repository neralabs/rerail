---
"@neralabs/rerail-pack-react": patch
---

`react-practice-selector-returns-new-collection` now reads object and array literals only in files that call a store Hook, so files without one cost it nearly nothing. It reports the same.
