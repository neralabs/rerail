# rr-parts

A fixture pack whose two rules are each written as several `.rerail` documents of one `.policy` id, one a language,
listed in `pack.json` as the rule's `document` and its `parts` (decision 0721). Each document is a copy of the Rerail
pack's rule document of that name under `packs/rerail/rules/`:

- `rerail-generator-placement`: TypeScript and JavaScript (`rules/rerail-generator-placement.rerail`), PHP, Python and
  shell scripts read as text (`.php`, `.python` and `.shell` parts).
- `rerail-ui-color-tokens`: CSS (`rules/rerail-ui-color-tokens.rerail`), HTML and JavaScript (`.html` and
  `.javascript` parts), each including core's `rr/rerail-ui-colours.rerail`.

The pack is never published: its core range stays `>=0.2.2-0` (its rules give `dimensions`) beside the
`rerail.core` it states, as a pack's range does until core is at the release it states, so this checkout's core loads
it.
