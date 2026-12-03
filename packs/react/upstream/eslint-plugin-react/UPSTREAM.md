# eslint-plugin-react 7.37.5: cases Rerail wrote

The fixtures listed below were written by Rerail for the pinned plugin to score, beside the cases extracted from the plugin's own tests (`licenses/eslint-plugin-react/UPSTREAM.md`). Each is a file of another JSX library, which the plugin, enabled on every file, reports and the React ports skip (`divergences.json`), a file in a package that uses the React Compiler, which the plugin reports and a React port asking for manual memoization skips (`divergences.json`), or a React file whose JSX goes through Emotion, which the plugin and the React ports both report. `../common.mjs` holds them (`AUTHORED`) and records the plugin's findings on them in `fixtures.expected.json`. They are Rerail's (Apache-2.0, the pack's licence), so nothing goes under `licenses/`. Paths are relative to the pack directory.

| File | Origin |
|---|---|
| `upstream/eslint-plugin-react/fixtures/jsx-key/rerail-stencil-h.tsx` | written by Rerail |
| `upstream/eslint-plugin-react/fixtures/jsx-key/rerail-jsx-import-source-emotion.jsx` | written by Rerail |
| `upstream/eslint-plugin-react/fixtures/jsx-no-constructed-context-values/rerail-react-compiler-package/package.json` | written by Rerail |
| `upstream/eslint-plugin-react/fixtures/jsx-no-constructed-context-values/rerail-react-compiler-package/src/theme.tsx` | written by Rerail |
