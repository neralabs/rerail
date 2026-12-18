# py-bandit-b202-b607: two Bandit rules translated at promotion

B202 and B607 passed every conformance check as JSON candidates and were translated when promoted. Both follow
Bandit 1.9.4 through `lib/python/security.rerail` and `lib/python/ast.rerail`, as the other Bandit rules do
(NOTES-py-bandit.md), and add no library vocabulary.

| rule | lines, tests aside | fixtures TP / FP / FN | samples TP / FP / FN | deviations from the JSON |
|---|---|---|---|---|
| `bandit-b202-tarfile-unsafe-members` | 33 | 7 / 0 / 0 | 5 / 0 / 0 | aliased names, walk order |
| `bandit-b607-start-process-with-partial-path` | 30 | 6 / 0 / 0 | 40 / 0 / 0 | D1, the finding's column |

Scores: `npm run conformance:languages -- --pack python --rule <id> --samples`, on the Bandit data re-derived with
both rules' `# nosec` cases.

## B202

`tarfile_imported` is Bandit's `is_module_imported_exact("tarfile")`, written in the rule from security's
`import_entry` and walk order: security's `imported_exact` reads only its `exact_probe` rows, which a rule may not
add to (not `extensible`, decision 0263). Library change proposed: declare `like_probe`, `exact_probe` and `kw_probe`
`extensible`, so a rule names the module it asks about. Only the str constant `"data"` as `filter=` exempts a call: Bandit 1.9.4, run on `filter=data`,
`filter=tarfile.data` and `filter=b"data"`, reports all three, and does not report `filter=("da" "ta")`. No deviation
from the JSON on the corpora (`translations:check`: same on examples, fixtures and samples), but inputs run through
Bandit 1.9.4 show where the rule follows Bandit and the JSON did not: `call_leaf` is the alias-resolved name,
so `from shutil import unpack_archive as extractall; extractall(x)` is not reported and
`from foo import extractall_safe as ex; ex(x)` is (the JSON read the callee's text); and an `import tarfile` inside a
function body counts for that function's decorators, which Bandit's walk visits after the body (the JSON missed
`@t.extractall(x)` there). Kept from the JSON: `members=` given a call through an attribute (`filters.safe(tar)`)
stops Bandit's test with an `AttributeError`, so Bandit reports nothing; the rule reports it (pack README).

## B607

`qual_call` and `process_fn` are Bandit's `call_function_name_qual` and its shell_injection lists (all three groups).
The first positional argument, or a list's first element, must be a str constant (`ast.Constant`: a plain or
implicitly concatenated string, no bytes, f-string or name) not matching `^(?:[A-Za-z](?=\:)|[\\\/\.])`.
**D1:** the JSON resolved the callee through the file's real imports (`resolves.import`), so a call such as
`subprocess.call(["ls"])` with no `import subprocess`, or with a local `subprocess` bound over the import, differed
from Bandit, which reads the callee's dotted text through its import aliases only. The rule follows Bandit. The
finding is at the call, as Bandit's: for `(subprocess.call)("ls")` the call starts at the parenthesis, where the JSON anchored the callee.
