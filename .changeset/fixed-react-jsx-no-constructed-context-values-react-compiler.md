---
"@neralabs/rerail-pack-react": patch
---

`react-jsx-no-constructed-context-values` no longer asks for `useMemo` in a package that uses the React Compiler, which memoizes context values itself. A file is skipped when its package.json lists `babel-plugin-react-compiler` or `react-compiler-runtime` among its dependencies.
