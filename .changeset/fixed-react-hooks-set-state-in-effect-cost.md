---
"@neralabs/rerail-pack-react": patch
---

`react-hooks-set-state-in-effect` no longer takes minutes on large checkouts. It compared every call with every earlier `if` in every function, React or not; it now does that only in the effects it checks. It reports the same.
