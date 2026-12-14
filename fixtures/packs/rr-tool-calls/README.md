# rr-tool-calls

A fixture pack whose one rule, `rerail-pack-data-through-publish`, is a copy of the Rerail pack's
`packs/rerail/rules/rerail-pack-data-through-publish.rerail` as the rule translations write it: the translation of the
JSON rule of that name the Rerail pack shipped before (`docs/rule-syntax/packs/rerail/originals/`), which reads the
command a coding agent runs (`.scope tool_calls`) and reports one that uploads pack data itself. Its examples are the
Rerail pack's: a command
each, with no path. Being a tool-call rule, it is a conversation rule, run at each call a session makes (decision
0721).

The pack is never published: its core range is `>=0.2.3-0`, the `rerail.core` it states, as a pack's range is once
core is at the release it states.
