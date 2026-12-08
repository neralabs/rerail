---
"@neralabs/rerail-pack-react": patch
---

`react-jsx-no-undef` no longer looks up every name of every file. It searched the scopes around each identifier, JSX or not; it now looks up only the names in JSX tags, and works out a file's first scopes only where it has a tag. It reports the same.
