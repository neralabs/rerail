---
"@neralabs/rerail-pack-react": patch
---

`react-jsx-no-constructed-context-values` needs Rerail 0.2.4 or later, the first release that tells a package using the React Compiler apart, so the pack now asks for it. On Rerail 0.2.3, `rerail packs update` could not load React 0.2.0 because of this rule and kept the version you had.
