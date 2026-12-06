# 0768. A pack's `.rerail` rule may read tool calls, and may be several documents of one id

Numbered 0721 where it was written.

Status: built. Builds on 0720 (a pack's `.rerail` rules take options, offer fixes and name suppression comments), 0168
(a batch's policies as one pack) and the pack format's "Rules written in .rerail".

## Intro

The shipped packs' JSON rules are being replaced by hand translations to `.rerail`. Two shapes of translation could
not ship in a pack:

- **A rule that reads tool calls.** The Rerail pack's `rerail-pack-data-through-publish` is a JSON conversation rule
  that matches the command a coding agent runs. Its translation reads `tool_call` and `tool_input` under
  `.scope tool_calls`, and the engine runs it when a run is given tool calls (`run-policies --tool-calls`). The product
  refused it ("not supported yet in a pack"), `runRr` took no tool calls, and nothing ran a pack's `.rerail` rule at a
  session's call.
- **A rule of several languages.** A `.rerail` file has one `.language`, and a JSON rule's clauses may read several. Seven
  of the Rerail pack's rules are translated as several files of one `.policy` id (`rerail-generator-placement` in four:
  TypeScript, PHP, Python, and shell scripts read as text; `rerail-ui-color-tokens` in three). `pack.json` lists one
  document a rule, named for its id, so such a rule could be listed only as several rules, each with its own id, on/off
  and mode, which is not the rule users turn on.

## Decision

1. **A `.rerail` rule that reads tool calls is a conversation rule, run at each call.** `ruleKindOf` gives a `.rerail`
   document whose description says `toolCalls` the kind `conversation`, so the repository's configuration lists it
   with the conversation rules of a session's folder, on, off and at a mode as they are, and the checkout's code
   catalog never places it. The session's conversation rule source gives it beside the JSON rules
   (`ConversationRuleSource.toolCallRules`, kept by `LiveConversationRules`), and the runtime, where it matches a
   JSON rule at a call's sample, runs these at the same sample (`rerailToolCallFindings`): one `runRr` of the rules'
   documents over an empty folder, given the call alone (`toolCalls: [{ id, tool, input }]`, the sample's event id,
   its tool and its arguments). Each finding is delivered as a JSON match is, a steer at the call with the finding's
   message, at the rule's mode. It keeps no repeat state: a JSON rule's `repeat` has no `.rerail` counterpart, and the
   shipped tool-call rule repeats always. The run reads no file, so it takes no turn among the checkout's `.rerail`
   runs (one at a time, minutes long) and has a deadline of its own, 30 seconds; it is gated as every conversation
   rule is, on internal testing's conversation rules. A file of the rule changed since the catalog read it leaves it
   out, as a checkout's run does. A run that fails steers nothing and says why on the daemon's log, as a `.rerail`
   steer not delivered does. A call none of the rules can be found at starts no run, and its input is parsed only
   where a rule reads tool calls: the engine's description of a rule (`describeRr`, `scope.calls`) states the calls a
   finding of it can be at, in a run given one call, read from the positive `tool_call` and `tool_input` atoms its
   findings derive from: the tools, and the string arguments, one of which the call must have (`null`: open). The
   shipped rule reads only a `command`, so a Read, an Edit or a Write is given none. A long-lived child for these runs
   was weighed and left: the checkout's resident session (decision 0727) is busy for seconds with an edit's check,
   which a call would wait behind, and a child of their own would be one more process kept per daemon for calls most
   of which no rule reads.
2. **`runRr` takes `toolCalls`.** The request's calls are put among each run group's settings, where the engine's
   corpus reads them (`corpus::added`); a `.scope tool_calls` policy's finding is in no file, with no span. No option
   may take the name, as before (`RUN_SETTINGS`).
3. **A rule may be several `.rerail` documents, listed as its `document` and its `parts`.** A `pack.json` rule entry
   whose `document` is `rules/<id>.rerail` may list `parts`: its other documents, `rules/<id>.<part>.rerail`, each
   once, the part named for what it reads (`php`, `shell`). The alternatives weighed: a `documents` array in place of
   `document` would change the one field every consumer keys a rule by (ports' `policy`, check 1's listing, the
   release scripts' headers), and documents found by name with no listing would make an unlisted file part of a rule
   silently. Every document carries the rule's `.policy` id, revision and `.mode`, and all read files or all read tool
   calls (`rerailPartMismatch`); the catalog and check 1 refuse a part that does not, naming it. The catalog reads
   them as one `RerailRule`: its first document's file, language, scope and description, the codes, options and
   violations of every document, and `parts`, each with its file, language, scope, text and includes. One rule is
   one id, one on/off, one mode, one example pair and one set of option values: the checkout catalog's entry lists
   every document (`RerailRuleEntry.documents`), a run is given each as a policy with the rule's option values, a
   write starts a run when any document takes the file, and every finding, whose policy is the rule's id, is the
   rule's. Its digest covers every document and the files each includes; a single document's digest is as before.
4. **The pack checks read every document.** Check 1 lists each part as the rule's (a `rules/` file a rule lists is
   not unlisted) and reads each with the engine; check 2 asks each document for a `.test` block and holds each
   one's `suppress` lines to the rule's port; check 3 runs the examples with every document of the rule, and runs
   every document's `.test` blocks. A tool-call rule's examples are commands, as a JSON `tool:*` rule's: each is run
   as a Bash call whose `command` is its text, through `rerailToolCallFindings`, the path a session's call takes.
   Check 4 reads a port's suppression over every document's violations, each in its own document's language (Biome's
   comments go only with the languages that honour them). A rule that reads tool calls or has parts needs the release
   that first runs it, 0.2.3: an older core refuses both and leaves the pack out, so check 5 holds
   such a pack's `rerail.core` to `RERAIL_RULE_FEATURES_SINCE`, as for fixes and suppression comments. Check 8 asks a
   tool-call rule for no `.description`, as a conversation rule has none (the shipped translation gives none), and
   checks one it gives; a rule of several documents is described by its first.

The fixture packs `fixtures/packs/rr-tool-calls` (a copy of `rerail-pack-data-through-publish`'s translation) and
`fixtures/packs/rr-parts` (copies of `rerail-generator-placement`'s four documents and `rerail-ui-color-tokens`'s
three) prove the path end to end (`test/engine/catalog/rerail-rules/rerail-tool-calls-and-parts.test.ts`, a call no
rule can be found at among them, which starts no run, and every other finding what a run of the rules finds);
`rr_host::tests` proves a request's tool calls in the engine, and the calls a rule's description states
(`describe_gives_the_calls_a_tool_call_rules_finding_can_be_at`). The shipped packs' entries stay JSON: moving them is a
shipping decision of its own.
