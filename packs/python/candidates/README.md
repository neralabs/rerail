# Rerail rule pack: Python, candidates

The ports in `rules/` here are still being evaluated: scored against the tools' expected findings and reported, never
gated and never shipped. Rerail's own rules here are under the bar, below. This file is not published; the pack's [README](../README.md) covers the rules it ships.

## Python practice candidates

Rerail's own Python rules for async code, retries and context-manager cleanup that left the Python practice pack on 2026-11-30 and have
not passed the bar since. Nothing here is published or listed in `pack.json`; the pack's [README](../README.md) covers
the rule it ships, and [NOTES-python-practice.md](../NOTES-python-practice.md) the research behind every rule,
candidates included.

| Path | What |
|---|---|
| `rules/<id>.rerail` | A candidate rule, as it was when it left the pack; its `.test cases exactly` reads the pack's test data, `../../upstream/python-practice/authored/<id>/` (in S3, not in git), so `rerail rules test candidates/rules/<id>.rerail` runs its cases from here |
| `rules/lib/python_practice.rerail` | A copy of the shipped `rules/lib/python_practice.rerail`, which every candidate includes: a rule can include only files beside it. Keep it identical to the shipped library |

A rule ships, and starts on, only when more than 90% of its judged matches on apps it was not tuned or fixed on are
real, with at least 5 such matches judged in at least 2 apps; under that floor it ships only if no false match of it is
known anywhere. The rules below were tuned on the corpus (`~/rerail-bench/python-arch/corpus/` at the commits in its
`MANIFEST.tsv`, the repositories each rule's **Corpus** paragraph names), then measured on #1120's engine over the
benchmark's other repositories, which nobody used to write or tune them. None has met the bar: too many false matches
on the unseen apps, or too few unseen matches and a false one known. Five shipped off and contextmanager-cleanup-skipped
shipped on, all in log, until 2026-11-30, when the pack stopped shipping a rule under the bar. The mode below is the
one each shipped with; run from here, a rule takes the `.mode` its file sets (steer for cancellation-swallowed and
coroutine-never-awaited). Its `pack.json` entry (title, `on`, mode, dimensions, examples) is in git history, in
`packs/python-practice/pack.json`, and goes back with it.

| Rule | Mode | Catches | Corpus (tuning) | Benchmark, unseen apps |
|---|---|---|---|---|
| `python-practice-cancellation-swallowed` | Log | asyncio.CancelledError caught or suppressed in an async def and not re-raised | 21, 20 real (95%; 4 apps) | 16 of 30 sampled (of 48) real (53%; 17 apps) |
| `python-practice-blocking-call-reached-from-async` | Log | an async def calls a sync helper, in any module, that sleeps, does network I/O, runs a subprocess or starts an event loop | 18, 17 real (94%; 6 apps) | 21 of 30 sampled (of 172) real (70%; 18 apps) |
| `python-practice-retry-without-limit` | Log | a tenacity, backoff, retrying or retry decorator without a limit | 1, real | 12 of 18 real (67%; 2 apps) |
| `python-practice-retry-loop-without-limit` | Log | a hand-written retry loop that never gives up | 2, 2 real (1 app) | 17 of 24 real (71%; 6 apps) |
| `python-practice-coroutine-never-awaited` | Log | coroutine of an async def created and never run | 0 | 4 of 7 real (57%; 4 apps) |
| `python-practice-contextmanager-cleanup-skipped` | Log | release after an unguarded yield in a @contextmanager is skipped on error | 9, 8 real (89%; 5 apps) | 3 of 3 real (3 apps; under the floor) |

Matches read on the corpus are listed by repository in each rule's **Corpus** paragraph; the benchmark's false shapes
are in its **On #1120's engine (benchmark)** paragraph. A match counts as real when the harm the message names can
happen at that site.

## Python security candidates

Rerail's own Python security rules for request data in SQL, shell commands, file paths, outgoing URLs and ORM lookups
that left the Python security pack on 2026-11-30 and have not passed the bar since. Nothing here is published or listed in
`pack.json`; the pack's [README](../README.md) covers the rules it ships and the request model of `lib/security` that
every rule reads, and [NOTES-python-security.md](../NOTES-python-security.md) the research behind every rule,
candidates included.

| Path | What |
|---|---|
| `rules/<id>.rerail` | A candidate rule, as it was when it left the pack; its `.test cases exactly` reads the pack's test data, `../../upstream/python-security/authored/<id>/` (in S3, not in git), so `rerail rules test candidates/rules/<id>.rerail` runs its cases from here |
| `rules/lib/security.rerail` | A copy of the shipped `rules/lib/security.rerail`, which every candidate includes: a rule can include only files beside it. Keep it identical to the shipped library |

A rule ships, and starts on, only when more than 90% of its judged matches on apps it was not tuned or fixed on are
real, with at least 5 such matches judged in at least 2 apps; under that floor it ships only if no false match of it is
known anywhere. The rules below were tuned on the corpus (`~/rerail-bench/python-arch/corpus/` at the commits in its
`MANIFEST.tsv`, the repositories each rule's **Corpus** paragraph names, and the benchmark's baseline repositories),
then measured on #1120's engine over the benchmark's other repositories, which nobody used to write or tune them. None
has met the bar: too many false matches on the unseen apps, or too few unseen matches and false ones known. All five
shipped off, in log, until 2026-11-30, when the pack stopped shipping a rule under the bar. The mode below is the one
each shipped with; run from here, a rule takes the `.mode` its file sets (steer for sql-injection, command-injection
and orm-lookup-injection). Its `pack.json` entry (title, `on`, mode, dimensions, examples) is in git history, in
`packs/python-security/pack.json`, and goes back with it.

| Rule | Mode | Catches | Corpus (tuning) | Benchmark, unseen apps |
|---|---|---|---|---|
| `python-security-sql-injection` | Log | Don't build SQL from request data | 0 (4 repositories re-run; 23 in the review) | 0 of 3 real (1 app) |
| `python-security-command-injection` | Log | Don't run shell commands or programs built from request data | 0 (4 repositories re-run; 23 in the review) | 2 of 10 real (20%; 2 apps) |
| `python-security-path-traversal` | Log | Don't build file paths from request data | 11 of 11 real (1 app); 1 of 21 gained on #1120's engine real | 19 of 30 sampled (of 89) real (63%; 9 apps) |
| `python-security-ssrf` | Log | Don't let request data pick where the server sends HTTP requests | 2 of 2 real after the factory fix (1 app); 2 of 3 on #1120's engine | 14 of 22 real (64%; 5 apps) |
| `python-security-orm-lookup-injection` | Log | Don't let the client choose ORM lookup names | 2 of 2 real (1 app); 2 of 21 on #1120's engine (19 false, all on plane) | 0 |

Matches read on the corpus are listed in each rule's **Corpus** paragraph; the benchmark's false shapes are in its
**On #1120's engine (benchmark)** paragraph.

## Rule details

What each rule matches beyond its one-line description: exact matching, edge cases, upstream settings and known divergences.

Of the 77 Ruff candidates, 30 come from the stable-rules port (#191) and the rest from the first port. 43 report
something Ruff does not on its fixtures or Rerail's probes, 14 miss something Ruff reports, and one (SIM116) reports on a real-code sample labelled clean, each
outside any declared divergence; 11 (B911, B912, FA100, FA102, RUF053, UP017, UP040, UP042, UP044, UP046 and UP047)
have no fixture finding to show they catch anything; four (B024, B027, E741 and INP001) do not apply to a file type
`gates.yaml` says Ruff lints; and four (RET503, SIM110, SIM114 and SIM911) fail the compact check. Three rules #326
promoted went back because they disagree with Ruff on this port's larger fixture set; their sections say where. Of the 25
Bandit candidates, 19 disagree with Bandit on its tests, four miss a labelled line on its real-code samples, and two
(B202 and B607) pass every check. A pull request's Conformance comment names the check each candidate stops at.

### `bandit-b104-hardcoded-bind-all-interfaces`

Matches any Python string constant whose decoded value is exactly `0.0.0.0`, regardless of where it is used.

### `bandit-b108-hardcoded-tmp-directory`

Matches string constants (and implicitly concatenated strings as a whole) whose decoded value starts with `/tmp`, `/var/tmp` or `/dev/shm`; strings that are bare expression statements (docstrings) are skipped. In an f-string it checks each literal run as Bandit 1.9.4 sees it under CPython 3.12 and later, where a run is a constant of its own: the text at the start of the f-string or right after a replacement field, reported where that text starts, bare f-string statements included. In an implicit concatenation with a replacement field, a piece whose previous piece ends in literal text continues that piece's run; a plain piece that starts a run is reported at its quote. Not covered: the text of a format spec (`f"{x:/tmp}"`), escapes that spell a temp directory, and a run whose temp directory is split across pieces (`"/tm" f"p{x}"`). An f-string concatenation without a replacement field is still matched as a whole, at its first piece.

### `bandit-b202-tarfile-unsafe-members`

Port of Bandit 1.9.4's B202, which does not trace the receiver: a call whose function name contains `extractall` (`tar.extractall()`, `tarfile.extractall(...)`, a bare `extractall()`), after an `import tarfile` (aliased or not, anywhere earlier in the file) or a `from . import tarfile` (any number of dots, no module name), unless it passes `filter="data"` as a string literal. So an archive bound by `with tarfile.open(...) as tar` or `tarfile.TarFile.open` is reported, and so is any other `extractall`, `zipfile`'s included, in a file that imports `tarfile`, as Bandit does. `from tarfile import open` alone is not `import tarfile` to Bandit, and neither is `from .pkg import tarfile`, so they do not count. Bandit's severity levels for `members=` are not modelled; every reported call has one message. Bandit stops with an internal error on `members=` given a call whose callee is not a plain name (`members=self.pick(tar)`) and reports nothing there; the port reports it.

### `bandit-b324-hashlib-insecure-functions`

hashlib `md4/md5/sha/sha1` and `hashlib.new("md4"|"md5"|"sha"|"sha1")` unless `usedforsecurity=False`; `crypt.crypt`/`crypt.mksalt` with `METHOD_CRYPT`, `METHOD_MD5`, `METHOD_BLOWFISH`, or with no salt/method at all.

### `bandit-b501-request-with-no-cert-validation`

Covers requests HTTP-verb calls (get, options, head, post, put, patch, delete) and httpx request/stream/Client/AsyncClient calls whose `verify` keyword is the literal False or the string 'False'. The callee root is read as Bandit's call qualname does: through the head's import alias, with relative imports named by their module text and the dots ignored, otherwise by the head's own text.

### `bandit-b506-yaml-load`

Port of Bandit 1.9.4's B506 yaml_load: `yaml.load` without `Loader`, or with a `Loader` (by keyword or second position) other than SafeLoader or CSafeLoader. Port of the kernel test b506_yaml_load_without_a_safe_loader. `# nosec` honoured.

### `bandit-b604-any-other-function-with-shell-equals-true`

A `shell=` keyword counts as truthy per Bandit's has_shell: anything but a falsy constant (False, None, a zero number, an empty string or bytes), an empty list or an empty dict. Calls to subprocess.Popen/call/check_call/check_output/run are excluded (covered by B602).

### `bandit-b613-trojansource`

Closest AST-only approximation of Bandit B613: only bidirectional-control characters inside parsed Python string literals are detected (not comments or other tokens).

### `ruff-async109-async-function-with-timeout`

Port of Ruff's ASYNC109: a positional-only, positional or keyword-only parameter named `timeout` of an `async def` not decorated with `override` from `typing`, `_typeshed` or `typing_extensions`, reported on the parameter. `asyncio.timeout` exists from 3.11, so below 3.11 a parameter is flagged only after an absolute import of `trio` or `anyio` has been seen (Ruff's seen_module, M10a `resolves.seenBefore`; async_function_with_timeout.rs: `module == AsyncModule::AsyncIo && target_version < PY311`).

### `ruff-async110-async-busy-wait`

Port of Ruff's ASYNC110 (async-busy-wait): a `while` loop whose body is a single statement `await <call>` where the callee resolves to `trio.sleep`/`sleep_until`, `anyio.sleep`/`sleep_until` or `asyncio.sleep`, reported on the loop. Names resolve as in Ruff's resolve_qualified_name, through the engine's `resolves` (M7).

### `ruff-async212-blocking-http-call-httpx-in-async-function`

Port of Ruff's ASYNC212 (blocking-http-call-httpx-in-async-function): a blocking method call on a name whose binding holds an `httpx.Client(...)` call or is annotated with `httpx.Client` (directly or in `|`/`Optional`/`Union`: Ruff's check_type through `resolves.binding`) inside an `async def` body whose function is the nearest enclosing function, lambda body or class, reported on the callee. Names resolve as in Ruff's resolve_qualified_name, through the engine's `resolves` (M7). The binding is Ruff's only_binding (`resolves.binding` with `only`: it shadows no earlier binding of the name in its scope).

### `ruff-async220-create-subprocess-in-async-function`

Port of Ruff's ASYNC220 (create-subprocess-in-async-function): a call to `subprocess.Popen`, `os.popen`, or an `os.spawn*` function whose mode (Ruff's find_argument_value("mode", 0): `arguments` in syntactic mode) is given and is not `os.P_WAIT` (directly, or through a name whose value, read as find_assigned_value's lookup_symbol does (`resolves.binding` with `stopAtGlobal`), is `os.P_WAIT`) inside an `async def` body whose function is the nearest enclosing function, lambda body or class, reported on the callee. Names resolve as in Ruff's resolve_qualified_name, through the engine's `resolves` (M7).

### `ruff-async240-blocking-path-method-in-async-function`

Port of Ruff's ASYNC240 (blocking-path-method-in-async-function): a call to an `os.path` function, or a method on a `pathlib` path (a `Path(...)`-family call, or a name whose binding holds such a call or is annotated with a path class, directly or in `|`/`Optional`/`Union`: Ruff's check_type through `resolves.binding`), except Ruff's list of pure methods, inside an `async def` body whose function is the nearest enclosing function, lambda body or class, reported on the callee. Names resolve as in Ruff's resolve_qualified_name, through the engine's `resolves` (M7). A bare name imported from `os.path` resolves through `prefix`. The binding is Ruff's only_binding (`resolves.binding` with `only`: it shadows no earlier binding of the name in its scope).

### `ruff-b006-mutable-argument-default`

Port of Ruff's B006 (mutable-argument-default), stable behaviour: a function parameter default that is a list, dict or set display or comprehension, or a call of `dict`/`list`/`set` or `collections.Counter`/`OrderedDict`/`defaultdict`/`deque` (a subscripted callee judged by its value; parentheses transparent), unless the parameter's annotation is immutable by Ruff's `is_immutable_annotation`: an immutable builtin, `typing` or `collections.abc` type (generic ones also subscripted), `None`, `X | Y`, `Union[...]` of immutables, `Optional[X]`, `Annotated[X, ...]`. Names resolve with `resolves` (imports, their scope and order, and unshadowed builtins, as Ruff's semantic model sees them); `builtins.X` counts only where Ruff's table lists it. Stub files are skipped. Lambdas are not checked (Ruff runs B006 on `def` only). Reported on the default. Ruff's option `flake8-bugbear.extend-immutable-calls` adds immutable annotations.

### `ruff-b008-function-call-in-default-argument`

Port of Ruff's B008 (function-call-in-default-argument): every call inside a parameter default (of a `def` or a `lambda`), not looking inside lambdas, unless the parameter's annotation is immutable (Ruff's `is_immutable_annotation`, as in B006) or the callee is a known mutable constructor (`dict`/`list`/`set`, `collections.Counter`/`OrderedDict`/`defaultdict`/`deque`) or immutable-returning callable (`datetime` types, `decimal.Decimal`, `fractions.Fraction`, `operator` getters, `pathlib.Path`, `types.MappingProxyType`, `re.compile`, immutable builtins; a subscripted callee judged by its value). Names resolve with `resolves` (imports, their scope and order, and unshadowed builtins, as Ruff's semantic model sees them); `builtins.X` counts only where Ruff's table lists it. A bare-name callee whose binding (`resolves.binding`) is `X = NewType(name, <immutable annotation>)` (Ruff's `is_immutable_newtype_call`: a plain assignment, the type as `tp=` or the second positional argument) is exempt where that binding shadows no earlier binding of the name in its scope (Ruff's only_binding: `resolves.binding` with `only`) and is not an unpacking. Reported on each call. Ruff's option `flake8-bugbear.extend-immutable-calls` adds immutable calls and annotations.

### `ruff-b012-jump-statement-in-finally`

Port of Ruff's B012 (jump-statement-in-finally): a `return`, `break` or `continue` statement in a `finally` block, reached through the bodies of nested `if` (not `elif`/`else`), `try` (not handlers, `else` or `finally`), `with` and `match` cases; `return` also through `while`/`for` bodies (not their `else`), where `break`/`continue` stop. Function and class bodies stop the walk. Reported on the statement.

### `ruff-b017-assert-raises-exception`

Port of Ruff's B017 (assert-raises-exception): `<x>.assertRaises(...)` or `pytest.raises(...)` whose exception (first positional argument, or `exception=` / `expected_exception=`) resolves to the builtin `Exception` or `BaseException` (the unshadowed name, or through an import of `builtins`; parentheses transparent). `pytest.raises` is exempt with `match=` or a string/bytes literal second positional argument. Reported on a `with` item that has no `as` target, and on any such call with at least two positional arguments or a `func=` keyword (the call form). `pytest.raises` and the exception names resolve with `resolves` (imports, their scope and order, and shadowing, as Ruff's semantic model sees them).

### `ruff-b018-useless-expression`

Port of Ruff's B018 (useless-expression): an expression statement (parentheses transparent; a bare tuple counts) that is not a comparison, a string or f-string literal, or `...`, and has no effect in Ruff's `contains_effect` sense: no call other than an argument-less `set()`/`list()`/`tuple()`/`dict()`/`frozenset()`, no `await`, `yield`, walrus, comprehension, generator or subscript, and no binary operation with an operand that is not a literal or display, anywhere inside (lambda bodies included). An attribute access with an effect is reported as a useless attribute access. The builtin names must resolve to the unshadowed builtins (`resolves`, Ruff's `has_builtin_binding`). Reported on the expression.

Back to candidates in the stable-rules port (#191): on Ruff's `ISC.py` (line 201) the port reports a parenthesised t-string concatenation that Ruff 0.16.9 leaves alone.

### `ruff-b019-cached-instance-method`

Port of Ruff's B019 (cached-instance-method): a decorator `functools.cache` / `functools.lru_cache` (called or not) on an instance method: a function defined directly in a class body, not decorated with `staticmethod`/`classmethod` (or `abc.abstractstaticmethod`/`abc.abstractclassmethod`), not `__new__`, `__init_subclass__` or `__class_getitem__`, in a class that does not list an `enum` base (`Enum`, `Flag`, `IntEnum`, `IntFlag`, `StrEnum`, `ReprEnum`, `CheckEnum`). Names resolve with `resolves` (imports, their scope and order, and shadowing, as Ruff's semantic model sees them); a base naming a class defined in the file is followed to that class's bases (`resolves.binding` on its definition, cycles fail). Reported on the decorator.

### `ruff-b024-abstract-base-class-without-abstract-method`

Port of Ruff's B024 (abstract-base-class-without-abstract-method): a class with exactly one base or keyword, which is `abc.ABC` as a base or `abc.ABCMeta` as `metaclass=`, whose body has no method decorated with an `abc` abstract decorator and no annotated attribute without a value. Names resolve with `resolves` (imports and shadowing as Ruff's semantic model sees them). Not in stubs. Reported on the class name.

### `ruff-b027-empty-method-without-abstract-decorator`

Port of Ruff's B027 (empty-method-without-abstract-decorator): in a class whose only base or keyword is `abc.ABC` or `metaclass=abc.ABCMeta`, a method directly in the class body whose body is only `pass`, string literals and `...`, with no `abc` abstract decorator and no `typing.overload` / `typing_extensions.overload` decorator. Names resolve with `resolves` (imports and shadowing as Ruff's semantic model sees them). Not in stubs. Reported on the whole definition, decorators included.

### `ruff-b031-reuse-of-groupby-generator`

Partial port of Ruff's B031 (reuse-of-groupby-generator): in the body of `for k, g in itertools.groupby(...)`, a use of `g` inside a nested loop body or list/set/dict comprehension, or after an earlier statement (or the enclosing `if` test or `match` subject) that uses it. Ruff's per-branch use counting (maximum over if/match branches), resets at break/continue/return and reassignment of `g` are not modelled.

### `ruff-b035-static-key-dict-comprehension`

Port of Ruff's B035 (static-key-dict-comprehension): the key of a dict comprehension is constant: a literal, a name the comprehension's generators never store (targets and walrus targets, nested ones included), or an attribute, subscript, operator or tuple built only from such parts. Reported on the key, inside any parentheses.

Back to candidates in the stable-rules port (#191): on Ruff's `C420.py` (line 96) the port reports a dict comprehension split across lines by comments at a position Ruff 0.16.9 does not.

### `ruff-b911-batched-without-explicit-strict`

Port of Ruff's B911 (batched-without-explicit-strict), from target version 3.13 (`when`; `batched_without_explicit_strict.rs:72`): a call to `itertools.batched` with no `strict=` keyword (find_keyword, through `arguments` in syntactic mode) whose first positional argument exists, is not `*` unpacking and is not an infinite iterator. The callee resolves with `resolves` (imports, their scope and order as Ruff's semantic model sees them). Reported on the call.

### `ruff-b912-map-without-explicit-strict`

Port of Ruff's B912 (map-without-explicit-strict), from target version 3.14 (`when`; `expression.rs:797`): a call to builtin `map` (bare `map`, or `map` from `builtins`) with no `strict=` keyword (find_keyword, through `arguments` in syntactic mode), at least three positional arguments (a function and two iterables) or a `*` argument, and no infinite iterator among the arguments after the first. `map` and the itertools names resolve with `resolves`, so a shadowed `map` is not reported. Reported on the call.

### `ruff-ble001-blind-except`

Port of Ruff's BLE001 (blind-except): the first builtin `Exception` or `BaseException` (`resolve_builtin_symbol`: the unshadowed name or `builtins.`) in an `except` clause's type, searching nested tuples, reported on it, unless the handler body (not entering nested `try`, `def` or `class`) re-raises (`raise`, `raise e`, `raise ... from e` with the handler's name) or logs the exception: an expression-statement call of `exception`, or of another logger method with `exc_info` not known falsy, on a logger candidate (a value resolving to `logging` or `flask.current_app.logger`, an inline `logging.getLogger(...)`/`Logger(...)`, or a name whose last part starts with `log`/`LOG` or ends with `logger`/`logging` and that has no qualified name: `resolves.import: true`, Ruff's `resolve_qualified_name(..).is_some()`), or a name resolving to `logging.<method>`.

### `ruff-e402-module-import-not-at-top-of-file`

Port of Ruff's E402 (module-import-not-at-top-of-file): an `import` or `from ... import` statement directly at module level after an import boundary, reported on the statement. A boundary is any earlier module-level statement other than an import, the module docstring (a plain string literal as the first statement), a single-target assignment to a dunder name, and the allowed path/environment setup calls (`sys.path` mutation, `os.environ` edits, `os.putenv`/`unsetenv`, `matplotlib.use`, `pytest.importorskip`, `site.addsitedir`); `if`, `try`, `with` and `match` blocks and everything inside them are never boundaries. Qualified names are resolved through the file's imports as Ruff resolves them at that point of the module.

### `ruff-e712-true-false-comparison`

Port of Ruff's E712 (true-false-comparison) with default settings: `True` or `False` compared with `==` or `!=`, reported on the whole comparison. Operands are checked as for E711; `True == True` (same literal on both sides of `==`) is not reported.

### `ruff-e713-not-in-test`

Port of Ruff's E713 (not-in-test): `not` applied to a comparison whose only operator is `in` (the comparison may be parenthesized), reported on the comparison inside any parentheses; also inside a string Ruff parses as a type definition (M11a `parse` with `annotation`, nested strings included), reported on each such comparison inside the string.

### `ruff-e714-not-is-test`

Port of Ruff's E714 (not-is-test): `not` applied to a comparison whose only operator is `is` (the comparison may be parenthesized), reported on the comparison inside any parentheses; also inside a string Ruff parses as a type definition (M11a `parse` with `annotation`, nested strings included), reported on each such comparison inside the string.

### `ruff-e731-lambda-assignment`

Port of Ruff's E731 (lambda-assignment): a plain or annotated assignment statement with a single name target whose value is a `lambda` (parentheses are transparent), reported on the statement. Chained assignments are skipped, as are annotated assignments whose enclosing scope is a class body.

### `ruff-e741-ambiguous-variable-name`

Port of Ruff's E741 (ambiguous-variable-name): a name `l`, `I` or `O` bound as a variable: assignment, augmented-assignment, annotated, `for`/comprehension, `with ... as`, `except ... as` and walrus targets (through tuple, list and starred unpacking), `global`/`nonlocal` names, function and lambda parameters, and `type` alias names. Not match-pattern captures, imports, type parameters or `del`. Stub files (`.pyi`) are skipped.

### `ruff-f401-unused-import`

Port of Ruff's F401 (unused-import) on the engine's usedness (M10a `binds`): the latest binding of a name made by `import` or `from ... import` (not `__future__`, relative ones included as Ruff ignores their level; not `*`) in a module or function scope that nothing reads, not an explicit re-export (`x as x`, a name a static `__all__` lists), not under `global`, not an import of a module Ruff's option `pyflakes.allowed-unused-imports` lists (or of its submodules or members). Reads through a submodule's alias (`import pyarrow.csv` read as `pa.csv`) and `__all__` entries count. Reported on the unaliased import item's dotted name or on the alias. An `__all__` that may list names only at run time (a call, conditional or comprehension) leaves usedness unknown; names in strings Ruff parses as type definitions are reads (M11a).

### `ruff-f404-late-future-import`

Port of Ruff's F404 (late-future-import): a `from __future__ import` (also relative, by the module's text with `resolves.imported` and `relative: "text"`, as Ruff ignores the level) after the futures boundary, reported on the statement. The boundary is closed by any statement other than a `__future__` import or a string-literal module docstring in first position (ruff_python_parser semantic_errors.rs `visit_stmt`); a compound statement closes it before its body is visited, so a nested `__future__` import is always late.

### `ruff-f811-redefined-while-unused`

Port of Ruff's F811 (redefined-while-unused) with default settings, on the engine's shadowed-binding pairs (M10a `binds.redefines`): a binding (not a loop variable) whose shadowed binding is unused, on the same fork, where Ruff's Binding::redefines allows the pair (an import redefines an import, a definition or an assignment; a submodule import only the same qualified name, `sameImport`; an assignment only an import or a definition; any other binding an import, a definition or an assignment). Same scope: a dummy name is exempt unless the shadowed binding is an import, and a `def` decorated with an `overload` that resolves to `typing`, `_typeshed` or `typing_extensions` is never redefined. Across scopes: only a shadowed import that is no explicit re-export, and not from a class body. Reported on the redefining name. Ported from the Ruff conformance suite (rerail/conformance/ruff/rules/F811.json at 3f102adcb), with Ruff's `# noqa` honoured as the Ruff CLI honours it.

### `ruff-f821-undefined-name`

Port of Ruff's F821 (undefined-name), on the engine's name resolution (M10a `resolves.unresolved`): a reference with no binding in scope (or one an unconditional `del` unbound), no builtin of the target version or of Ruff's option `builtins` and no visible star import, outside a `try` body whose handler catches the builtin `NameError`; and such a name inside a string Ruff parses as a type definition (M11a `parse` with `annotation`: string annotations, `cast`/`TypeVar` arguments, typing generics' string slices, nested strings), reported on each such name inside the string. Ported from the Ruff conformance suite (rerail/conformance/ruff/rules/F821.json at 3f102adcb), with Ruff's `# noqa` honoured as the Ruff CLI honours it. Divergence: the string values of a functional `TypedDict`'s keyword fields (`TypedDict("T", None, field="Missing")`) are read as type definitions under the default target (3.10) whatever version a rule pins, since `.py` tables are shared across versions, while Ruff stops reading them at 3.13, so a rule pinned to 3.13 or later reports an undefined name there that Ruff does not.

### `ruff-f841-unused-variable`

Port of Ruff's F841 (unused-variable), on the engine's usedness (M10a `binds`): the latest binding of a name in a function or lambda scope made by `=` (plain or annotated), `+=`, `:=`, `with ... as name`, a match capture or a `type` alias (Ruff's Assignment, NamedExprAssignment and WithItemVar) that nothing reads, not under `global`/`nonlocal`, not an unpacked assignment (Ruff's is_unpacking_assignment: a name in a tuple-like target whose value is no display, or in a chain with a non-tuple target, a walrus in the value of an all-tuple unpacking, a `with` tuple target), not a dummy (Ruff's option `dummy-variable-rgx`) or traceback name; and any `except ... as name` nothing reads, not a dummy name. A `locals()` call in the function leaves its assignments' usedness unknown (Ruff's USES_LOCALS; not the `except` names'). Names in strings Ruff parses as type definitions are reads (M11a). Ported from the Ruff conformance suite (rerail/conformance/ruff/rules/F841.json at 3f102adcb), with Ruff's `# noqa` honoured as the Ruff CLI honours it.

### `ruff-n999-invalid-module-name`

Port of Ruff's N999 (invalid-module-name): a `.py` or `.pyi` file in a package (the host sent its module path) whose name is not a valid module name (`is_module_name`: `[a-z_][a-z0-9_]*`, not a keyword), reported at the start of the file. The name is the file's stem (`moduleName`), or for an `__init__` file the package root's directory (`package`: Ruff reads `package.path()`, the top package, not the file's own directory), as on disk. In a `versions` or `migrations` directory a leading digit is allowed (`is_migration_name`). Names matching `pep8-naming.ignore-names` (Ruff's option, with its defaults setUp, tearDown, ...) are exempt.

### `ruff-pie790-unnecessary-placeholder`

Port of Ruff's PIE790 (unnecessary-placeholder): a `pass` statement, or an expression statement that is only `...`, in a body (module, class, function or compound-statement block) of two or more statements. An `...` is kept in a `TYPE_CHECKING` block, a `typing.Protocol` class or an `abc.abstractmethod`-decorated function, and there Ruff stops scanning the body, so a later `pass` is kept too.

### `ruff-pie808-unnecessary-range-start`

Port of Ruff's PIE808 (unnecessary-range-start): `range(0, stop)` (an int literal zero, any spelling) with exactly two positional arguments and no keywords, where `range` resolves to the builtin (`match_builtin_expr`). Reported on the `0`.

### `ruff-ret503-implicit-return`

Port of Ruff's RET503 (implicit-return): a function that has a `return` with a value other than `None` and whose last statement can fall through (Ruff's has_implicit_return: recursively the last statement of each `if`/`elif`/`else`, `for`/`while` `else`, `match` case and `with` body; an `if` without `else` and a loop without `else` fall through; `while True`, `assert False`, `return`, `raise`, `try` and calls of known no-return functions do not). No-return functions are `exit`/`quit` (builtin, `sys`, `_thread`, `pytest`), `os`/`posix` `_exit`/`abort`, `_winapi.ExitProcess`, `pytest.fail`/`skip`/`xfail`, `assert_never` from `typing`/`_typeshed`/`typing_extensions`, and functions defined before the analysed function with a `NoReturn`/`Never` return annotation; the callee names are resolved through the file's bindings and imports. Reported on the function, from its first decorator.

### `ruff-ret504-unnecessary-assign`

Port of Ruff's RET504 (unnecessary-assign): `return x` whose preceding statement (comments aside) is `x = value` with a single name target, or a `with` block (not using `contextlib.suppress`) whose last statement is such an assignment, reported on the returned name. Skipped when `x` is declared `global`/`nonlocal` or bare-annotated in the function, referenced in a `finally` enclosing the return (a read or `del` resolving to a binding in the function's scope), or when the function scope's latest binding of `x` has a reference from another scope (`binds` with `latest` and `nestedUse`, which inherits the references of the bindings it shadows); generators and functions whose body is a lone `return` are skipped.

### `ruff-sim105-suppressible-exception`

Port of Ruff's SIM105 (suppressible-exception) at target 3.14: a `try` with one simple statement (expression, assignment, `del`, `assert`, import or `pass`), exactly one `except` handler whose body is only `pass` or `...`, no `else` or `finally`, and whose handled types are all names or attribute chains (or none). Reported on the `try` statement.

### `ruff-sim108-if-else-block-instead-of-if-exp`

Partial port of Ruff's SIM108 (if-else-block-instead-of-if-exp): an `if`/`else` whose two bodies are each one plain assignment `N = value` to the same name (no yield/await value), unless it is a `sys.version_info`/`sys.platform` or `TYPE_CHECKING` block. Missing: Ruff reports only when the generated ternary fits the line length.

### `ruff-sim110-reimplemented-builtin`

Partial port of Ruff's SIM110 (reimplemented-builtin): in a function scope, a `for` loop whose body is one `if` (no `elif`/`else`) returning a boolean literal, followed by a `return` of the opposite literal in the loop's `else` or as the next statement; the loop target and the `if` test contain no `await`/`yield`. Missing: Ruff reports only when the generated `return any(...)`/`all(...)` fits the line length.

### `ruff-sim114-if-with-same-arms`

Port of Ruff's SIM114 (if-with-same-arms): two consecutive `if`/`elif` branches whose bodies are equal as Ruff's ComparableStmt (`text: "structure"`; names without NFKC normalization) and whose body ranges hold the same comment texts in the same order, reported at the first branch. A branch's body range runs from the end of its test's line to the end of its last statement's line (M12a `layout`): a comment on the test's line or after the last statement's line is left out. Up to 3 comments per branch are compared; a branch with more is not reported.

### `ruff-sim115-open-file-with-context-handler`

Port of Ruff's SIM115 (open-file-with-context-handler): a call of a file-opening function (builtin `open`, `io.open`, `codecs.open`, `tempfile.TemporaryFile`, `tarfile.open`, `dbm.*.open`, ... from Ruff's table) or of `open` on a `pathlib.Path`/`zipfile.ZipFile`/`lzma.LZMAFile`/`tarfile.TarFile` instance created in place, outside a `with` or `return` statement, not immediately `.close()`d, not passed to `enter_context` under `with contextlib.ExitStack()` (or the async variant) or to unittest's `enterContext`, and not directly in `__enter__`. Names resolve through the file's imports and the builtin scope (`resolve_qualified_name`). Reported on the callee.

### `ruff-sim116-if-else-block-instead-of-dict-lookup`

Port of Ruff's SIM116 (if-else-block-instead-of-dict-lookup): an `if` whose test and every `elif` test is `N == <literal>` (one `==`, the same name `N`, a string/bytes/number/boolean/None/ellipsis literal), each branch (and any `else`) being one `return` whose value has no side effect (Ruff's `contains_effect`), with at least three distinct literals (Ruff's ComparableLiteral, `text: "structure-parts"`: type and value, `1 == 0x1`, `'a' == "a"`, not `1 == 1.0`; an implicit concatenation part by part), unless `N` resolves to `sys.version_info`/`sys.platform`.

### `ruff-sim201-negate-equal-op`

Port of Ruff's SIM201 (negate-equal-op): `not` applied to a comparison (through any parentheses) whose only operator is `==`, reported on the `not` expression. Exempt, as Ruff: when the enclosing statement is an `if` whose body is a single `raise` (Ruff's `is_exception_check` reads the `if` statement's own body, so an `elif` test counts with it), and when the nearest enclosing scope is a function named `__eq__`, `__ne__`, `__lt__`, `__le__`, `__gt__` or `__ge__` (lambdas, comprehensions and nested functions are their own scopes).

### `ruff-sim202-negate-not-equal-op`

Port of Ruff's SIM202 (negate-not-equal-op): `not` applied to a comparison (through any parentheses) whose only operator is `!=`, reported on the `not` expression. Exempt, as Ruff: when the enclosing statement is an `if` whose body is a single `raise` (Ruff's `is_exception_check` reads the `if` statement's own body, so an `elif` test counts with it), and when the nearest enclosing scope is a function named `__eq__`, `__ne__`, `__lt__`, `__le__`, `__gt__` or `__ge__` (lambdas, comprehensions and nested functions are their own scopes).

### `ruff-sim220-expr-and-not-expr`

Port of Ruff's SIM220 (expr-and-not-expr): an `and` expression (one run of the operator; parentheses start a new one) with a value `not A` and a value `A`, the same plain name (through parentheses), and no side effect anywhere in it (Ruff's `contains_effect`). Reported on the whole `and` expression, once per such pair.

### `ruff-sim221-expr-or-not-expr`

Port of Ruff's SIM221 (expr-or-not-expr): an `or` expression (one run of the operator; parentheses start a new one) with a value `not A` and a value `A`, the same plain name (through parentheses), and no side effect anywhere in it (Ruff's `contains_effect`). Reported on the whole `or` expression, once per such pair.

### `ruff-sim401-if-else-block-instead-of-dict-get`

Port of Ruff's SIM401 (if-else-block-instead-of-dict-get): `if K in D: V = D[K] else: V = DEFAULT` (or the `not in` form with the arms swapped), and the conditional-expression form, where the default has no side effect (`contains_effect`). Operands are compared by source text, where Ruff compares expressions (`ComparableExpr`). The statement form needs `D` to be a name whose binding is a dict (`is_dict` through `resolves.binding` with `only`: Ruff's is_known_to_be_of_type_dict, whose only_binding asks that the binding shadows no earlier one). Partial: Ruff also asks that the suggested `V = D.get(K, DEFAULT)` fits the line length.

### `ruff-sim911-zip-dict-keys-and-values`

Port of Ruff's SIM911 (zip-dict-keys-and-values): `zip(d.keys(), d.values())`, the same plain name on both calls, no arguments to either, no keyword but `strict`, and `zip` the builtin (or `builtins.zip`). Reported on the `zip` call, where `d`'s binding is a dict (Ruff's `is_dict` through `resolves.binding`: a `def`'s `**kwargs`, a dict-typed value or `dict(...)`, a `dict`/`Dict` annotation or return annotation; unpacking carries no value).

### `ruff-w605-invalid-escape-sequence`

Port of Ruff's W605 (invalid-escape-sequence): a backslash in a non-raw string, bytes, f-string or t-string literal part that does not start a valid escape (newline, backslash, quotes, `a b f n r t v`, octal digits `0`-`7`, `x`, `N`, `u`, `U`), one finding per backslash. tree-sitter-python leaves such a backslash as a bare `\` token inside `string_content` (valid escapes are `escape_sequence` nodes); f-string format specifiers keep their text unsplit, so a regex over the specifier walks its escapes and `each` reports every invalid backslash (a specifier with none binds no group and reports nothing).

Back to candidates in the stable-rules port (#191): in the probe `rerail/probes/PYI054-escaped-or-concatenated-string-annotation.pyi` (line 4) the port reports a `\q` inside a string annotation, which Ruff 0.16.9 does not.

### `ruff-a005-stdlib-module-shadowing`

Port of Ruff's A005 (stdlib-module-shadowing): a `.py` file whose module, or a package's `__init__.py` whose package, is named like a standard-library module of the target version (`is_known_standard_library`, one `when`-gated check per range of versions; `_private` names are allowed), reported at the start of the file. Its options are Ruff's, with Ruff's defaults: without `flake8-builtins.strict-checking` the scope takes only top-level modules (files directly under the project root or a `src` root, and `x/__init__.py` there, never a root's own `__init__.py`); `flake8-builtins.allowed-modules` leaves files and packages so named out of scope.

### `ruff-inp001-implicit-namespace-package`

Port of Ruff's INP001 (implicit-namespace-package): a `.py` file outside any package (the host sent no module path), reported at byte 0 (`file.start`) as Ruff reports it. Files directly under the project root or `src/` (Ruff's default `src`), files whose first comment starts at byte 0 with `#!` (a shebang: M12a `layout` `start`) and PEP 723 scripts (a `# /// script` comment block closed by `# ///`) are exempt.

### `ruff-arg001-unused-function-argument`

Port of Ruff's ARG001 (unused-function-argument): reports a parameter of a plain function (a `def` that is not directly in a class body, however deeply it sits in `if`, `try`, loops or other functions) whose binding is never read, on the parameter name only (`*args` and `**kwargs` included, reported on the bare name). A parameter is unused when the scope analysis finds no read of it, including reads from nested functions, classes, lambdas, comprehensions, f-strings, string annotations and annotation-only statements; a parameter that the body rebinds (assignment, `for`, `with`, `except`, import, walrus, `match` capture, `nonlocal` write) is not reported. Names matching `dummy-variable-rgx` (default `^(_+|(_+[a-zA-Z0-9_]*[a-zA-Z0-9]+?))$`, so `_`, `_x`, `__x` but not `_x_`) are skipped, and `flake8-unused-arguments.ignore-variadic-names` makes `*args` and `**kwargs` exempt. Functions are skipped when the body is a stub (only `pass`, string statements, `...` and `raise NotImplementedError`/`NotImplemented`, with or without a call), when it is Ruff's variable stub (an optional docstring, `msg = "..."` or an f-string assignment, then `raise NotImplementedError(msg)` with one positional argument naming the same variable, or neither being a plain name; a lone generator-expression argument counts as one non-name argument), when decorated with `typing.overload`, `typing_extensions.overload` or `_typeshed.overload` (not when written as a call, matching Ruff), and when the function body calls the bare name `locals()` in its own scope (nested functions, class bodies, lambdas and comprehension elements do not count; a comprehension's first iterable does). Files ending in `.pyi` are skipped, `# noqa: ARG001` and `# ruff: noqa` suppress as in Ruff. Divergences: Ruff's preview-only `# ruff: ignore[...]`, `disable[...]` and `file-ignore[...]` range comments are not modelled by the engine; a `locals()` in a class base list or keyword, a nested function's parameter or return annotation, or a `type` alias value is treated as a use by the engine but not by Ruff (Ruff reports); and a lone `[*locals()]` or `{*locals()}` is not recognised as a `locals()` call (Ruff skips the function).

### `ruff-d100-undocumented-public-module`

Port of Ruff's D100 (undocumented-public-module): reports, at the very start of the file (1:1, zero width, as Ruff does), a Python module whose first statement is not a docstring. A docstring is an expression statement holding a string literal: plain, raw or u-prefixed, triple-quoted, parenthesized, or implicitly concatenated from such parts. Not a docstring, as in Ruff: a bytes, f-string or t-string first statement (also one concatenated with a plain string), a tuple such as """doc""",, a call, subscript, operator or conditional on a string, a walrus, or a string after any other statement (a comment, shebang or encoding line before it is fine; from __future__ imports are not). Skipped as in Ruff: stub files (.pyi), __init__.py (that is D104) and private modules. A module is private when any name in its module path (sent by the host inside a package; otherwise the file stem) starts with an underscore and is not a dunder, so _x and __x are private while __x__, __main__ and __init__ are public. Divergences: the per-rule harness cannot send a module path, so Ruff's pkg/_priv/no_D100_priv.py test file (private only through its package path) is reported; and for a file outside a package whose stem contains a dot followed by an underscore name (a._b.py), file.module cannot tell the stem from a package path, so the file is treated as private where Ruff reports it. Defaults assumed.

### `ruff-d400-missing-trailing-period`

Port of Ruff's D400 (missing-trailing-period): matches a plain or raw/unicode (not bytes, f-string or t-string) string that is the first statement of a module, class or function body (also inside parentheses; not a tuple, not implicit concatenation) whose summary's logical line (first non-blank, non-underline line, plus following lines up to the first blank or underline line) does not end with a period. Lines break at `\n`, `\r\n` and a lone `\r`, as Ruff's universal newlines do (the content is normalised to `\n` before the check). Skips Sphinx field lines (`:param`, `:type`, `:raises`, `:return`, `:rtype`), a first line that is just a section name (with an optional leading colon), and a summary ending in a backslash. Reports the whole docstring literal. Question marks, exclamation marks, colons and semicolons count as missing a period, as in Ruff (only the autofix differs).

### `ruff-d401-non-imperative-mood`

Port of Ruff's D401 (non-imperative-mood): for the docstring of a function or method (not a class or module) whose name does not start with `test` and is not `runTest`, and which is not decorated with `property`, `builtins.property`, `enum.property`, `functools.cached_property`, `abc.abstractproperty` or `types.DynamicClassAttribute` (resolved through imports, called or not; a shadowed `property` does not count), takes the first whitespace-separated word of the trimmed docstring, deletes every non-alphanumeric character, lower-cases it and reports the docstring when that word is a blacklisted word (a, the, this, handler, subclasses, ...) or has the stem of a known imperative verb without being the verb itself (returns, running, creation, decorator, references, calculations). Leaves other words and empty words alone. The verb and stem list is a regex lexicon matching Ruff on about 270 verbs; rare derived forms (serializable, steppes) and stemmer coincidences (finale, teste) may differ.

### `ruff-d405-non-capitalized-section-name`

Port of Ruff's D405 (non-capitalized-section-name): reports, at the name only, a docstring section-name line whose name is not in its canonical capitalization (`Returns`, `See Also`, `Todo`, ...). A line counts as a section header when it holds only a recognised name, optionally followed by a colon, and it is underlined with - or =, follows a blank line, or follows a line ending in sentence punctuation. After such a line, a lower-case name counts only when no section precedes it. Names are recognised per docstring style. Shared names always count. NumPy-only names (Parameters, Receives, ...) count when the docstring is judged NumPy-style, and Google-only names (Args, Note, Todo, ...) count otherwise. The style follows Ruff's tie-breaks in order: Parameters, then Args, then which style has more sections, then underline versus colon. CRLF files behave like LF files. Divergences, all in unusual docstrings: (1) a lower-case or wrongly cased section name indented deeper than the previous section is approximated by excluding any docstring that has a capitalized line followed later by a deeper lower-case name; (2) a docstring whose RST directive body contains a section-name line is skipped whole, where Ruff skips only the directive body; (3) in the Google/NumPy tie-break (no Parameters or Args, equal counts) the document takes NumPy when any underlined shared header precedes a colon header, while Ruff looks only at the first decisive section; (4) Ruff's exception for a canonical nested name that matches a function parameter is not modelled.

### `ruff-d407-missing-dashed-underline-after-section`

Port of Ruff's D407 (missing-dashed-underline-after-section): in a NumPy-style docstring, reports a section header whose first non-blank following line is not a dash underline. It reports at the name when the section is empty or is followed by text or by a mixed -/= line, and at the underline when the underline is made of = signs. Consecutive empty sections separated by blank lines are each reported. Divergences, all in unusual docstrings: (1) a lower-case or wrongly cased name indented deeper than the previous section is still treated as a section, though Ruff treats it as one only when it is underlined; (2) a docstring whose RST directive body contains a section-name line is skipped whole, where Ruff skips only the directive body; (3) in the Google/NumPy tie-break (no Parameters or Args, equal counts) the document takes NumPy when any underlined shared header precedes a colon header, while Ruff looks only at the first decisive section; (4) Ruff's exception for a canonical nested name that matches a function parameter is not modelled.

### `ruff-d410-no-blank-line-after-section`

Port of Ruff's D410 (no-blank-line-after-section): reports a section name when another section follows and the line right before that next header is not blank. Header recognition follows Ruff's is_docstring_section: a section name (convention inferred from the names present) with an optional colon alone on its line counts when the next line is a dash or equals underline, or when the line before is blank or ends in , ; . - \ / ] } ); after a previous section a lowercase header needs a blank line before it. Module, class and function docstrings only (no b/f/t prefixes, no implicit concatenation). The reported section may be capitalized after a blank line or punctuation, lowercase after a blank line, or underlined (also after plain text); the next header is one after non-blank text: capitalized after punctuation or underlined. Sections are counted from the end, so at most the last four violating sections of one docstring are reported. Divergences: a capitalized header indented deeper than the previous section counts even when Ruff would treat it as a sub-section; a later lowercase header after a blank line counts only at indentation 0-4; docstrings whose reStructuredText directive block holds a header-like line are skipped; convention inference compares section counts only up to two. A lowercase first section directly after the summary is not reported, and text holding three double quotes between two sections hides the pair.

### `ruff-d413-missing-blank-line-after-last-section`

Port of Ruff's D413 (missing-blank-line-after-last-section): reports the last section name when the closing quotes follow its last content line without a blank line between. Header recognition follows Ruff's is_docstring_section: a section name (convention inferred from the names present) with an optional colon alone on its line counts when the next line is a dash or equals underline, or when the line before is blank or ends in , ; . - \ / ] } ); after a previous section a lowercase header needs a blank line before it. Module, class and function docstrings only (no b/f/t prefixes, no implicit concatenation). The last header is found greedily from the end of the docstring; a lowercase first section (after punctuation, or after a blank line at any indentation) counts when no other section follows. Divergences: a capitalized header indented deeper than the previous section counts even when Ruff would treat it as a sub-section; a later lowercase header after a blank line counts only at indentation 0-4; docstrings whose reStructuredText directive block holds a header-like line are skipped; convention inference compares section counts only up to two.

### `ruff-d414-empty-docstring-section`

Port of Ruff's D414 (empty-docstring-section): reports a section name followed only by blank lines (and possibly a dashed underline) up to the end of the docstring or the next section header. Header recognition follows Ruff's is_docstring_section: a section name (convention inferred from the names present) with an optional colon alone on its line counts when the next line is a dash or equals underline, or when the line before is blank or ends in , ; . - \ / ] } ); after a previous section a lowercase header needs a blank line before it. Module, class and function docstrings only (no b/f/t prefixes, no implicit concatenation). A lowercase first section (after punctuation, or after a blank line at any indentation) is handled as Ruff does. Divergences: a capitalized header indented deeper than the previous section counts even when Ruff would treat it as a sub-section; a later lowercase header after a blank line counts only at indentation 0-4; docstrings whose reStructuredText directive block holds a header-like line are skipped; convention inference compares section counts only up to two.

### `ruff-d415-missing-terminal-punctuation`

Port of Ruff's D415 (missing-terminal-punctuation): reports a module, class or function docstring whose first logical line does not end in a period, question mark or exclamation point, anchored at the whole string literal (prefix and quotes included, so multi-line docstrings end where the string ends). A docstring is a single plain, `r` or `u` string (single or triple quoted, optionally parenthesized) that is the first statement of the module, class or function body (comments before it are fine); f-strings, t-strings, bytes, implicit concatenations and strings that are not the first statement are not docstrings, as in Ruff. Lines break at `\n`, `\r\n` or a lone `\r`, as Ruff's universal newlines do. The first logical line is the first run of non-blank lines, ignoring lines made only of `-`, `~`, `=` or `#`; as in Ruff, the verdict is on that run's last line, so a wrapped summary is judged where it ends. Exempt as in Ruff: a first line starting with `:param`, `:type`, `:raises`, `:return` or `:rtype` (so `:ref:` or `:class:` summaries are still checked), a first line that is exactly a section name or a colon followed by one, case-sensitive (`Returns`, `:Returns`, `Keyword Args`, but not `Returns:`, `NOTE` or `See  Also`, which Ruff also reports), a logical line ending in a backslash (single-quoted continuation), and empty docstrings (left to the empty-docstring rule). A trailing `:` or `;`, `)`, a closing quote or non-ASCII punctuation such as `。` or `…` still counts as missing punctuation. No known divergence; the not-overfit gate lists the section names as hardcoded words only because its recording of Ruff's names omits crates/ruff_linter/src/docstrings/sections.rs.

### `ruff-d416-missing-section-name-colon`

Port of Ruff's D416 (missing-section-name-colon): under Ruff's default settings (no `convention`), reports the section name of a Google-style docstring section whose header line is the bare name or the name plus a colon followed by trailing whitespace (`Args`, `Returns `, `Args:  `; `Args:` and `Args :` are not reported, the latter is not a section header at all), anchored at exactly the name (`Keyword Args` is one name), one finding per header. Section names are Ruff's Google list matched case-insensitively (Args, Arguments, Attention, Attributes, Caution, Danger, Error, Example, Examples, Hint, Important, Keyword Args/Arguments, Methods, Note, Notes, Other Args/Arguments, Raises, References, Return, Returns, See Also, Tip, Todo, Warning, Warnings, Warns, Yield, Yields). A header counts only as Ruff's section detection allows: it is alone on its line, not on the docstring's first line, and either the next line is an underline of `-` or `=`, or the previous line is blank or ends in one of `, ; . - \\ / ] } )` (the first line counts as previous line for the second one). Single-quoted docstrings continued with backslashes are scanned too. A header starting with a lowercase letter (`returns`, `error`) is a subsection, not a section, as in Ruff, when the docstring has an earlier section header and the lowercase header follows a non-blank line or is indented deeper than that earlier header (so a word such as `error` in a list of values under `Args:` is not reported); this is judged per docstring, so a docstring holding such a subsection reports none of its lowercase headers. The docstring must be a single plain `r`/`u` string that is the first statement of a module, class or function, parenthesized or not. Style is decided as Ruff does: any NumPy `Parameters`/`Other Params`/`Other Parameters` header makes it NumPy (silent); otherwise an Args-like header, or any Google-only name (Example, Note, Todo, Return, ...) without a NumPy-only name, makes it Google; with only names both styles share it is Google when a colon-suffixed header exists and no dash-underlined header does. Underlined headers in a Google docstring (for example `Example` over dashes, as in Ruff's sphinx.py) get a separate message about dropping the underline. Divergences, all rare shapes: RST directive bodies are not skipped; the first-decisive-section order of the tie-break; NumPy-only names winning over any number of Google-only names; uppercase non-canonical headers (`TODO`, `NOTE`) and parameter-named headers indented deeper than the previous section are still reported; Unicode case folding (`ſ` matches `s`); bare CR line endings.

### `ruff-fa100-future-rewritable-type-annotation`

Port of Ruff's FA100 (future-rewritable-type-annotation): in a non-stub module with no `from __future__ import annotations` earlier in the file (an aliased import such as `annotations as ann` and a parenthesized name list count; one nested in a block only covers the rest of that block, as in Ruff), reports typing names inside annotations (parameter, return and annotated-assignment annotations, including names inside quoted annotations, but not strings inside `Literal[...]`, `Annotated` metadata or call arguments) that could be written more succinctly under PEP 563. Two clauses, each gated on the configured Python version as Ruff gates on target-version. The PEP 585 clause, at Python 3.7 and 3.8, reports every reference, bare or subscripted and through any import alias or `typing.` attribute, to the typing aliases Dict, FrozenSet, List, Set, Tuple, Type, Deque and DefaultDict (and typing_extensions Type, Deque and DefaultDict). The PEP 604 clause, at Python 3.7 to 3.9, reports the head of an Optional[...] or Union[...] subscript from typing, typing_extensions or _typeshed, and skips subscripts with a starred element and, unless inside an `if TYPE_CHECKING:` block (the test may be parenthesized, aliased or `x.TYPE_CHECKING`), an annotated assignment in a function body or a quoted annotation, subscripts with a quoted element. Names that are shadowed, not yet imported at that point, or not from the typing modules are not reported. Stub files are excluded by a file-path condition because Ruff treats them as future-annotations files, so scope stays `**/*`. The span is the name or attribute chain, as in Ruff. The document is silent at the engine default of Python 3.10, as Ruff is, and fires only when the host sends pythonVersion 3.9 or lower. Divergences: complex quoted annotations (escapes or implicit concatenation) hit a Ruff quirk where the Optional/Union head is reported only if the last name resolved inside the string is a head, which the document does not model, and findings with identical spans collapse to one; `lazy from __future__ import annotations` and a chained subscript in annotation position (`Optional[List][int]`) do not parse in the engine.

### `ruff-fa102-future-required-type-annotation`

Port of Ruff's FA102 (future-required-type-annotation): in a non-stub module with no `from __future__ import annotations` earlier in the file (aliased or parenthesized imports count; one nested in a block only covers the rest of that block), reports PEP 585 and PEP 604 syntax inside annotations that Python evaluates at runtime. Runtime-evaluated annotations are parameter and return annotations of any def (at any nesting depth) and annotated assignments whose nearest enclosing scope is the module or a class (module-level `if TYPE_CHECKING:` blocks, try, with, for and match blocks do not change that). They do not include annotated assignments inside function bodies, anything inside quoted annotations, or the runtime-required cases Ruff exempts: non-variadic parameters and the return annotation of a `@fun.register` implementation of a functools singledispatch or singledispatchmethod function, and ClassVar, InitVar or KW_ONLY annotations (parenthesized or not) directly in a dataclass-decorated class. PEP 585 clause (Python 3.8 and lower): reports the whole subscript (`list[int]`, `collections.deque[int]`, `(list)[int]`) when its head resolves, through any import alias or attribute chain and respecting shadowing and binding order, to a builtin generic (dict, frozenset, list, set, tuple, type) or one of the collections, collections.abc, asyncio, contextlib, dataclasses, functools, os, queue, re, shelve, types and weakref generics Ruff lists; no typing import is required. PEP 604 clause (Python 3.9 and lower): reports every `|` expression (each nested BinOp, including inside Literal, Annotated, Callable and call arguments). The tree-sitter grammar parses `list[int] | str | None` as the subscript plus one right-hand `str | None` node, so two more clauses recover Ruff's inner spans (`list[int] | str`, `list[int] | str | float`) with a regex over the union's text that skips bracketed and quoted operands. Stub files are excluded by a file-path condition and the scope stays `**/*`. Spans are the whole subscript or `|` node, as in Ruff. The document is silent at the engine default of Python 3.10 and fires only when the host sends pythonVersion 3.9 or lower (3.8 or lower for PEP 585). Divergences: in chains of five or more operands starting with a subscript, inner spans of four or more operands are missed, and so are the inner spans of chains whose operands nest brackets more than two levels deep; `@C.m.register` implementations reached through a class attribute are not exempted; `lazy from __future__ import annotations` and `list[int][int]` in annotation position do not parse in the engine.

### `ruff-pyi016-duplicate-union-member`

Port of Ruff's PYI016 (duplicate-union-member): walks `Union[...]`, `X | Y` chains and `Optional[...]` (resolved through typing, typing_extensions and _typeshed imports), through parentheses and nested unions, and reports each member structurally equal to an earlier one, on the later member; `Optional[X]` counts as a `None` member (reported on the `Optional` name when an earlier member already is `None`), and unions made only of `None` are reported too. A parenthesized tuple that is the whole slice of `Union[...]` is flattened, while a tuple beside other members or followed by a trailing comma is one member. Pipe chains are checked only where Ruff treats the expression as a type definition (annotations, TypeAlias values, cast, TypeVar, NewType, TypeForm and TypeAliasType arguments, NamedTuple and TypedDict functional field types, mypy_extensions Arg helpers, type statements, generic slices, string annotations), while `Union[...]` is checked anywhere. String annotations are parsed; for implicitly concatenated strings the report spans the whole string. Known divergences are listed under partial.

### `ruff-ruf036-none-not-at-end-of-union`

Port of Ruff's RUF036 (none-not-at-end-of-union): reports a union that contains `None` but does not end with it, written as `X | Y` or `Union[...]` (typing, typing_extensions and _typeshed, through aliases, from-imports and attribute access), anchored on the whole outermost union; unions nested in another union and unions outside type expressions (for example `isinstance(x, None | int)`) are not reported. It reproduces Ruff's notion of a type expression: annotations, quoted annotations (nested string forms included), PEP 695 aliases, bounds and defaults, the slots of runtime generics (`list[...]`, `Dict[...]`, `Optional[...]`, `Callable[...]`, ...) except inside a subscript that is an assignment, `for`, `with` or `del` target, `Annotated` (first slot only), `TypeAlias` values, the value slots of `TypedDict[{...}]`, the type arguments of `cast` (first or `typ=`), `TypeForm` (first), `NewType` (second or `tp=`), `TypeVar` (constraints, `bound=`, `default=`), `TypeAliasType` (second, `value=`, `type_params=`), `mypy_extensions` argument constructors (first positional, else `type=`), `NamedTuple` field types, keyword fields and `**{...}` values, and `TypedDict` field types, `extra_items`, `**` arguments and legacy keyword fields (when the call has only a name, or a name and `None`, as for Ruff's default target version before Python 3.13); a starred argument counts as positional. Divergence: syntax-error recovery is not reproduced (the engine finds nothing in a file it cannot fully parse), a TypedDict class is recognised for `extra_items` only when `TypedDict` is a direct base, and a parenthesized `(None)` second argument does not enable legacy TypedDict keyword fields.

### `ruff-ruf053-class-with-mixed-type-vars`

Port of Ruff's RUF053 (class-with-mixed-type-vars): reports the first positional base of a class with a PEP 695 type parameter list that is a subscript `Generic[...]` whose `Generic` resolves to typing, typing_extensions or _typeshed (parentheses around the base or around `Generic` allowed; the reported span is the subscript, parentheses excluded). Keyword, starred and nested uses are ignored, and a type parameter named `Generic` shadows it, as in Ruff. Only applies for target Python 3.12 or newer, as in Ruff. Ruff's expected findings are recorded at the CLI default target version, below 3.12, so on its fixture the conformance check has nothing of Ruff's to reproduce; the document was verified separately at 3.12 against live Ruff and Ruff's snapshot.

### `ruff-tc001-typing-only-first-party-import`

Port of Ruff's TC001 (typing-only-first-party-import): reports an import binding of a module or function scope that is used only in annotations Ruff treats as typing-only (annotations of local variables, any annotation under `from __future__ import annotations` except a singledispatch implementation's non-variadic parameters and return, and except the `InitVar`/`KW_ONLY` head of a `@dataclass` field annotation), in string type definitions, or inside an `if TYPE_CHECKING:` block (also parenthesized, `typing.TYPE_CHECKING`, aliases); it is never used at runtime, not exported through `__all__`, not itself inside an `if TYPE_CHECKING:` block, not a `__future__`, `typing` or `typing_extensions` import, and does not share its module name with another import used at runtime in the same or an enclosing scope, class bodies included (Ruff's non-strict default). Other `__future__` features than `annotations` leave annotations runtime-evaluated. Arguments after the first of `Annotated[...]` count as runtime uses. Findings are anchored on the bound name; `.pyi` files are skipped. First-party means a relative import (`from . import x`, `from .pkg import y`, `from .. import z`) or `__main__`. Divergences: Ruff also treats an absolute import as first-party when the module exists under the project's `src` roots or package, which cannot be seen from the document (those imports are classified as TC002 or TC003 here); and Annotated metadata written inside a string annotation is not recognized as a runtime use.

### `ruff-tc002-typing-only-third-party-import`

Port of Ruff's TC002 (typing-only-third-party-import): reports an import binding of a module or function scope that is used only in annotations Ruff treats as typing-only (annotations of local variables, any annotation under `from __future__ import annotations` except a singledispatch implementation's non-variadic parameters and return, and except the `InitVar`/`KW_ONLY` head of a `@dataclass` field annotation), in string type definitions, or inside an `if TYPE_CHECKING:` block (also parenthesized, `typing.TYPE_CHECKING`, aliases); it is never used at runtime, not exported through `__all__`, not itself inside an `if TYPE_CHECKING:` block, not a `__future__`, `typing` or `typing_extensions` import, and does not share its module name with another import used at runtime in the same or an enclosing scope, class bodies included (Ruff's non-strict default). Other `__future__` features than `annotations` leave annotations runtime-evaluated. Arguments after the first of `Annotated[...]` count as runtime uses. Findings are anchored on the bound name; `.pyi` files are skipped. Third-party means an absolute import whose top-level module is not `__main__`, `__future__` or a Python 3.10 standard library module. Divergences: Ruff classifies an absolute import as first-party (TC001) when the module exists under the project's `src` roots or package, which cannot be seen from the document; and Annotated metadata written inside a string annotation is not recognized as a runtime use.

### `ruff-tc003-typing-only-standard-library-import`

Port of Ruff's TC003 (typing-only-standard-library-import): reports an import binding of a module or function scope that is used only in annotations Ruff treats as typing-only (annotations of local variables, any annotation under `from __future__ import annotations` except a singledispatch implementation's non-variadic parameters and return, and except the `InitVar`/`KW_ONLY` head of a `@dataclass` field annotation), in string type definitions, or inside an `if TYPE_CHECKING:` block (also parenthesized, `typing.TYPE_CHECKING`, aliases); it is never used at runtime, not exported through `__all__`, not itself inside an `if TYPE_CHECKING:` block, not a `__future__`, `typing` or `typing_extensions` import, and does not share its module name with another import used at runtime in the same or an enclosing scope, class bodies included (Ruff's non-strict default). Other `__future__` features than `annotations` leave annotations runtime-evaluated. Arguments after the first of `Annotated[...]` count as runtime uses. Findings are anchored on the bound name; `.pyi` files are skipped. Standard library means the import's top-level module is in Python 3.10's standard library module list (Ruff's default target version). Divergence: Annotated metadata written inside a string annotation is not recognized as a runtime use.

### `ruff-tc004-runtime-import-in-type-checking-block`

Port of Ruff's TC004 (runtime-import-in-type-checking-block): reports the live import binding of a module or function scope (not class scope, not in .pyi stubs) made inside the body of an `if TYPE_CHECKING:` block (bare name, an imported alias of typing/typing_extensions/_typeshed TYPE_CHECKING, any `x.TYPE_CHECKING` attribute, parenthesized; not `elif`/`else`) when its name has a runtime reference. As in Ruff, a re-binding inherits the reads of every earlier binding of the name in the same scope (so `import foo; foo(); if TYPE_CHECKING: import foo` is reported), except across an unconditional `del` (one outside if/while/match bodies, except handlers and try-else). Typing-only contexts are excluded: other TYPE_CHECKING bodies, strings, `type` alias statements and PEP 695 type parameters, local variable annotations in functions, and every annotation under `from __future__ import annotations` except singledispatch implementation parameters/returns and the `ClassVar`/`InitVar`/`KW_ONLY` head of a field annotation in a `@dataclass` class. Names listed in a module-scope `__all__` (list/tuple literals, `+` chains, `list()`/`tuple()` calls, augmented and annotated assignments) count as runtime uses unless the module binds `__getattr__` (def, assignment, import, class, at any nesting, and not later deleted); an explicit `import a as a` re-export alone is not a use. Default settings only (quote-annotations, runtime-evaluated base classes and decorators are not modeled); a name left unbound by an `except ... as` clause is not modeled as breaking inherited reads. The span is the bound name; noqa applies on that line or the import statement's first line.

### `ruff-tc007-unquoted-type-alias`

Port of Ruff's TC007 (unquoted-type-alias): reports each name in the value of an explicit `X: TypeAlias = ...` assignment (typing, typing_extensions or _typeshed TypeAlias, a plain or parenthesized name target, outside an `if TYPE_CHECKING:` block and outside stub files) that resolves to a binding but has no runtime binding in the module scope before it. As in Ruff, the runtime lookup is always made in the module scope, whatever scope holds the alias: a name bound only inside an `if TYPE_CHECKING:` block, an annotation-only declaration or a `del` does not count, a module-level binding later in the file does not count, and an alias inside a function or class body is reported for names bound only locally there (a local class, a parameter, a class attribute). Names are collected as Ruff does: through binary operators, parentheses, list and tuple elements, starred items, the object of attribute chains and subscript values and slices, skipping the slice of `Literal[...]` and every `Annotated[...]` argument but the first (a lone `Annotated[*X]` slice is a one-element tuple and is read). The TC004-enabled exemption is not modelled because Ruff applies it only when that rule is enabled. Divergences: a type-checking-only or local name that shadows a builtin is reported where Ruff finds the builtin; a walrus inside the alias value makes Ruff report each name twice, the port once.

### `ruff-up017-datetime-timezone-utc`

Port of Ruff's UP017 (datetime-timezone-utc): Reports an expression that resolves through imports to `datetime.timezone.utc` (`datetime.timezone.utc`, `dt.timezone.utc` with `import datetime as dt`, `timezone.utc` after `from datetime import timezone [as tz]`, parenthesized forms, and the same inside f-strings, string annotations and match-case value and class patterns) when the project targets Python 3.11 or later. Shadowed or rebound names and look-alikes (`datetime.timezone.min`, `foo.timezone.utc`) are not reported. Only the attribute chain is reported, not an enclosing call or attribute access; in a case pattern with a longer dotted value (`case dt.timezone.utc.x`) only the `dt.timezone.utc` prefix is reported, as in Ruff.

### `ruff-up037-quoted-annotation`

Port of Ruff's UP037 (quoted-annotation): reports a string (or implicit concatenation) that Ruff reads as a type definition and that parses as an expression, when it sits in an annotation that is never evaluated at runtime: any annotation (parameter, return, annotated assignment) after a `from __future__ import annotations` (in any form, including parenthesized, aliased or with other features), any annotation in a `.pyi` stub or at target 3.14 and later, and an annotated assignment inside a function body otherwise (not in a class body nested in a function, and not at module level even under `if TYPE_CHECKING:`). Strings inside `Literal[...]`, `Annotated` metadata, bytes, f-strings and unparsable strings are skipped; parameter (non-variadic) and return annotations of `singledispatch`/`singledispatchmethod` implementations registered with a bare `@fun.register` are skipped (their annotations are read at runtime), and quoted types nested inside a quoted annotation are reported too, each at its own span. Keyword values of a functional `TypedDict` call follow Ruff: `extra_items` is always a type, `total` never, and any other keyword only before Python 3.13 and only when the call passes just the name or the name and `None` positionally; where the annotation grammar does not parse such a value, it is accepted by a charset check that also rejects two adjacent words and dangling brackets or separators. The `lint.future-annotations` preview behaviour is not modelled. Divergences: the three cases listed under the partial reason.

### `ruff-up040-non-pep695-type-alias`

Port of Ruff's UP040 (non-pep695-type-alias): reports `NAME: TypeAlias = value` (TypeAlias from typing, typing_extensions or _typeshed, through any import form, annotation possibly parenthesized) with a plain name target, and `NAME = TypeAliasType("NAME", value[, type_params=(T, ...)])` with exactly those arguments, a single assignment target (chained assignments are skipped), a string that equals the target, and a tuple of names (parentheses around a name allowed) for `type_params`. The annotation form is skipped when a name loaded anywhere in the value resolves to a plain assignment of TypeVar/TypeVarTuple/ParamSpec whose first argument is a plain string literal (not an f-string or bytes) and that has a `default=` argument, or is a TypeVarTuple or ParamSpec with a `bound=` or a second positional argument (a `**` splat is not a constraint); the TypeAliasType form applies the same test only to the names in `type_params`. Only fires at target 3.12 and later. The preview-only handling of type variable defaults at 3.13 is not modelled. Divergence: the lambda/comprehension case in the partial reason.

### `ruff-up042-replace-str-enum`

Port of Ruff's UP042 (replace-str-enum): reports the name of a class (not the whole definition) whose argument-list bases include both the builtin `str` and `enum.Enum`, in any order and with other bases or keyword arguments (such as `metaclass=`) alongside; names resolve through imports and aliases (`import enum as e`, `from enum import Enum as E`, `builtins.str`) and a shadowed `str` or a different `Enum` is ignored. Parenthesized bases count; starred bases (`*bases`) and `IntEnum` or `Flag` do not. Runs only when the target Python version is 3.11 or later, in stubs too, as Ruff does. Same as Ruff, except that Ruff's fix is not offered and a class inside a function that declares `global str` (with no module-level `str` binding) is not reported.

### `ruff-up044-non-pep646-unpack`

Port of Ruff's UP044 (non-pep646-unpack): on Python 3.11 and later, reports `Unpack[X]` (from typing, typing_extensions or _typeshed, through any alias) when X is a single name, attribute or subscript (not a tuple, union, constant, call or boolean/comparison expression) and the subscript is either an element of another subscript's index (alone or as a direct element of the index tuple, parentheses transparent) or the annotation of a `*args` parameter; `**kwargs`, ordinary parameters, return annotations, assignments, calls and PEP 695 type-parameter bounds and defaults are left alone. The reported span is the whole `Unpack[...]` expression, inside string annotations too (but not a string that is itself the `*args` annotation, as in Ruff). Divergence: string annotations written as implicit concatenations or with escape sequences are not read.

### `ruff-up045-non-pep604-annotation-optional`

Port of Ruff's UP045 (non-pep604-annotation-optional): reports each `Optional[X]` subscript (typing, typing_extensions or _typeshed, through `import` aliases, from-imports and `(Optional)[X]`), anchored on the whole subscript. It follows Ruff's version gates. At 3.10 and later it reports everywhere, including runtime expressions. In stubs it reports at every version. At 3.7 to 3.9 it reports only after `from __future__ import annotations`, in annotations and string type definitions. A quoted argument (`Optional["A"]`) is reported only in a typing context: a TYPE_CHECKING block, a function-local variable annotation, a PEP 695 type alias value or type parameter bound or default, an annotation after the future import, any annotation in a stub, and any annotation from 3.14 (deferred annotations). Inside string type definitions (annotations, type alias values, `List["..."]` and other typing generic slices, `cast`, `TypeVar` bounds and constraints, `NewType`, `TypeAliasType`, functional `NamedTuple` and `TypedDict` fields, but not `Literal` or `Annotated` metadata), it always reports. It skips `Optional[NamedTuple]` and starred slices. Divergence: a file whose annotation contains a comparison (`x: Optional[str] is True`) is not evaluated, because the grammar rejects it.

### `ruff-up046-non-pep695-generic-class`

Port of Ruff's UP046 (non-pep695-generic-class), applied from target 3.12: reports the first positional `Generic[...]` base (typing, typing_extensions or _typeshed, through aliases and parentheses) of a class that has no type parameters and is not nested in a class or function, anchored on the subscript. When Generic is the last positional base, it reports only if a name in the slice does not resolve to a TypeVar, TypeVarTuple or ParamSpec assignment (`X = TypeVar("X", ...)` with a string first argument, or `TypeVar[...]`), or if every resolved variable is usable. A variable is not usable when it has a `default=`, when a TypeVarTuple or ParamSpec has a bound or constraints, when a name repeats (AnyStr in any spelling included), or when the slice holds no variables (`Generic["T"]`). `AnyStr` counts as a variable unless `str` or `bytes` is rebound at module level before the class. A Generic that is not last is always reported.

### `ruff-up047-non-pep695-generic-function`

Port of Ruff's UP047 (non-pep695-generic-function), applied from target 3.12. It reports a module-level function (not nested in a class or function, with no type parameters) when a parameter annotation (not the return annotation) references a TypeVar, TypeVarTuple or ParamSpec assignment, or `AnyStr` while `str` and `bytes` are not rebound at module level before it. It does not report when any referenced variable has `default=`, or when a referenced TypeVarTuple or ParamSpec has a bound or constraints. Unresolvable names are ignored. The span runs from the function name to the closing parenthesis of its parameter list. That parenthesis is found by a balanced match to four levels of nesting, skipping strings and comments, then by the first `)` followed by `:` or `->`. Divergence: at pythonVersion 3.14 and later, TypeVars are resolved with deferred-annotation semantics (the binding the module leaves), where Ruff uses the binding visible at the def.

### `python-practice-cancellation-swallowed`

**Left the pack on 2026-11-30:** on the benchmark's repositories, which it was not tuned on, 16 of 30 sampled
matches (of 48) were real (53%, in 17 apps), below the 90% bar. It had shipped off, in log.

Rerail's own rule, not a port. asyncio implements `Task.cancel()`, `asyncio.timeout()`, `wait_for()` and `TaskGroup` by
throwing `CancelledError` into the coroutine. A coroutine that catches it and goes on keeps running after it was
cancelled, and the coroutine that awaits it resumes as if the work had finished: a timeout no longer fires, a
TaskGroup waits on it, shutdown hangs.

It reports, in an `async def`'s own frame and outside test code:

- an `except` clause that catches cancellation (`asyncio.CancelledError`, also through `asyncio.exceptions`, an
  import alias or a tuple; `BaseException`; a bare `except:`) of a try whose body awaits (`await`, `async with`,
  `async for`), when some path through the handler ends without re-raising: it falls through, returns, breaks,
  continues, or raises another exception first;
- a `with contextlib.suppress(...)` naming one of those classes whose body awaits, when more of the function runs
  after it (a later statement, or the next turn of a loop around it).

A path re-raises when it ends in a bare `raise`, `raise <the caught name>`, `raise CancelledError()`, a raise of a
`BaseExceptionGroup` (builtin, the `exceptiongroup` backport, or a subclass of the run; through import aliases) whose
arguments carry the caught exception (directly, in a list or tuple, or through a name the handler builds from it),
an `if` whose every branch re-raises or tests `isinstance(e, T)` against a class a cancellation is not, a `with` or a
nested `try ... finally` that does, `if isinstance(e, CancelledError): raise` (when the handler also catches
`Exception`), or a call of a function of the run whose body always raises. `raise ExceptionGroup(..., [e])` is no
re-raise: an `ExceptionGroup` refuses a `CancelledError` and raises `TypeError`.

It leaves alone the idioms a reviewer accepts:

- the drain: `t.cancel()` (or a loop or comprehension cancelling each of `ts`) earlier in the function, or in a
  helper of the same class (or a base class) or module that the call graph resolves (`self._stop()`), and the try
  (or the suppress) awaits `t`, `asyncio.gather(*ts)`, `asyncio.wait_for(t, ...)` or `asyncio.shield(t)`. `t` is
  compared by its text, a dotted name or a subscript (`self.tasks[k]`). `asyncio.wait(ts)` is not a drain: it never
  raises a child's CancelledError;
- a handler that reads `asyncio.current_task().cancelling()` (or calls `uncancel()`) and raises;
- the coroutine an event-loop runner starts: `asyncio.run(main())`, `uvloop.run(main())`,
  `loop.run_until_complete(main())`, `asyncio.run_coroutine_threadsafe(main(), loop)`, `.run(main())` on an
  `asyncio.Runner` (also `with asyncio.Runner() as runner`), and the function `anyio.run(main)` or `trio.run(main)`
  takes (also inside `functools.partial`);
- a handler that ends its function when no code of the run resumes after it: the try is the function's last
  statement (also inside a final `with`/`async with`, or in a top-level loop the handler leaves with `break` or
  `return`), nothing follows but `return`/`return None`, the handler returns no value, and either the function only
  ever runs as a task (`create_task`, `loop.create_task`, `ensure_future`, or a spawn helper of the run such as
  `safe_create_task(pump())`), or no code of the run awaits it (it is handed to a framework,
  `StreamingResponse(events(q))`, passed uncalled, `scheduler.add_job(self.refresh)`, or registered by a decorator,
  `@router.websocket("/ws")`) and the handler only records or logs. A function that returns a partial result after
  the handler, an async generator that yields after it or in it, and a function some code of the run awaits are
  reported;
- a deferred re-raise: the handler sets `cancelled = True` and a later `if cancelled: raise asyncio.CancelledError`
  raises it after the bookkeeping;
- a handler or suppress nested in a cancellation handler that itself re-raises on every path;
- anyio and trio code: a handler that catches cancellation only as `BaseException` or bare `except:` (or a
  `suppress(BaseException)`) in a function that uses anyio or trio itself. Their cancel scopes deliver a swallowed
  cancellation again at the next checkpoint. An explicit `except asyncio.CancelledError` there is still reported;
- `except Exception` (CancelledError has been a BaseException since Python 3.8), sync defs (also one nested in an
  async def), a try body that does not await, an application class named `CancelledError`,
  `concurrent.futures.CancelledError`, and test files.

**Gaps:** a drain whose task travels through another name (`t = self._task; self._task.cancel(); await t`), or whose
cancel is in a helper the call graph cannot resolve, is reported; a CancelledError that an async generator or library
hands up from a child it cancelled is reported when the function does not cancel that child by name (jupyterhub's
progress stream); a handler that sets a flag a loop reads and then exits cleanly is reported; a coroutine only code
outside the run awaits (a library's public API) is reported unless it is handed off, and one handed to an outside API
that does await it and resume is taken as ended; a suppress that ends its function is left alone; an exception group
class bound by assignment (`Group = BaseExceptionGroup`) is not resolved; anyio is decided per function, so code that
runs in an anyio scope without naming anyio is read as asyncio code.

**Sources:** Python docs, [Task cancellation](https://docs.python.org/3/library/asyncio-task.html#task-cancellation)
("asyncio.TaskGroup and asyncio.timeout() are implemented using cancellation internally and might misbehave if a
coroutine swallows asyncio.CancelledError"); flake8-async
[ASYNC103/ASYNC104](https://flake8-async.readthedocs.io/en/latest/rules.html) (no-reraise-cancelled,
cancelled-not-raised); Ruff has not ported them ([ruff#8451](https://github.com/astral-sh/ruff/issues/8451)); anyio,
[Cancellation and timeouts](https://anyio.readthedocs.io/en/stable/cancellation.html) (level cancellation, shielding).

**Overlap:** flake8-async ASYNC103/104, a flake8 plugin that is not in Ruff or the `python` pack. ASYNC103 reports
every handler of the drain idiom, the `cancelling()` check, the runner's `main()`, a task's last handler and a
handler nested in one that re-raises, the shapes the corpus shows are deliberate. This rule leaves them alone, and
reads across files what a single-file linter cannot: whether a coroutine is only ever started as a task or handed to
a framework (also through a spawn helper in another module), whether the cancel of a drain sits in a helper, and
whether a handler's call goes to a helper that always raises.

**Corpus:** re-run after this change, every match read: 21 matches, 20 real (95%).

| Repository | Matches | Real | Not real |
|---|--:|--:|---|
| letta-ai/letta (extra) | 11 | 11 | |
| freqtrade/freqtrade | 3 | 3 | |
| open-webui/open-webui | 3 | 3 | |
| jupyterhub/jupyterhub | 2 | 1 | `apihandlers/users.py:1097`: the CancelledError comes from the spawn future `iterate_until` wraps, not from the handler's own task |
| polarsource/polar, `sdk/` only (292 files; the full repository is over the fleet's limit) | 0 | | |
| khoj, lemur, mealie, paperless-ngx, label-studio, dispatch, fastapi-users, full-stack-fastapi-template, linkding, healthchecks | 0 | | |

Real, by file: letta's streaming interfaces (`interfaces/openai_streaming_interface.py:264`, `:770`, `:1195`,
`anthropic_streaming_interface.py:251`, `:802`, `anthropic_parallel_tool_call_streaming_interface.py:260`,
`gemini_streaming_interface.py:175`: the stream keeps yielding after a cancel), `server/rest_api/streaming_response.py:248`
and `:358`, `services/tool_executor/tool_execution_manager.py:131` (a cancelled tool call returns an error result and
the agent loop goes on), `services/tool_sandbox/e2b_sandbox.py:103`; freqtrade `exchange/exchange.py:3658` and
`:3697` (a cancelled trade download returns the partial list as a success), `rpc/telegram.py:144`; open-webui
`main.py:1782`, `:1784`, `:1808`; jupyterhub `app.py:4124`. Against the review's run, the change removed exactly the
named not-real matches: letta `server/rest_api/routers/v1/tools.py:753` (an SSE generator handed to a streaming
response, ending in a logging handler) and polar's six in `sdk/python/polar/metering/` and its generator template
(`__init__.py:222`, a `BaseExceptionGroup` re-raise; `buffered.py:327` and `:361`, `except BaseException` in anyio
code). dify (`api/`, 4,921 files) is not run: over the fleet's limit, and the review's own runs did not finish.

**On #1120's engine (benchmark).** 16 of 30 sampled matches (of 48) real on repositories the corpus does not cover;
with the corpus run, 36/51 (71%). The main false shape is an idiom the rule allows within one function, used one call
away: a saved exception re-raised later (`cancel = e ... raise cancel`, 10xGraph
`tenxgraph/core/graph/utils/utils.py:132`), or a coroutine only ever run as a task whose cancel ends it (remnawave
`node-agent/src/pty_provider.py:240`). Below 90%; it suits code whose cancellation handlers re-raise in their own
function rather than through a saved exception or a task's end.

### `python-practice-blocking-call-reached-from-async`

**Left the pack on 2026-11-30:** on the benchmark's repositories, which it was not tuned on, 21 of 30 sampled
matches (of 172) were real (70%, in 18 apps), below the 90% bar. It had shipped off, in log.

Rerail's own rule, not a port. A coroutine runs on the event loop's thread until its next `await`. A blocking call
anywhere below it, also in a plain helper in another module, stops every other task on the loop until it returns:
under load one slow upstream stalls the whole service. And a helper that starts an event loop (`asyncio.run()`,
`run_until_complete()`, asgiref's `async_to_sync`) raises RuntimeError when a coroutine reaches it, because a loop
already runs in that thread.

It reports, in an `async def`'s own frame (not a nested def, lambda or class body) and outside test files, a call
whose target, by the call graph across the files of the run, is a sync function that blocks its thread, itself or
through a chain of calls through other sync functions in any module. The message names the helper and the
nearest blocking site (`path:line`), one finding per call:

- **blocking calls:** `time.sleep`, the sync `requests` and `httpx` module functions (`requests.get`, `httpx.post`,
  `requests.request`, ...), `urllib.request.urlopen`, `subprocess.run`/`call`/`check_call`/`check_output`/
  `getoutput`/`getstatusoutput`, `os.system`, `os.popen`, `os.wait*`, `socket.create_connection`/`getaddrinfo`/
  `gethostbyname`, `smtplib.SMTP(...)`/`SMTP_SSL(...)`. Message: run the helper with
  `await asyncio.to_thread(helper, ...)` or make it async, and leave it when it runs only before the server serves;
- **loop starts:** `asyncio.run()`, `<loop>.run_until_complete()`, `async_to_sync(f)(...)`, with their own message
  (a crash, not a stall): await the coroutine instead. A loop start written directly in the `async def` is reported
  too: no linter checks it.

A step of the chain is a sure call target, or a helper under a decorator that keeps calling it in the caller's
thread: `functools.lru_cache`/`cache`, cachetools, tenacity's `@retry`, `backoff.on_exception`, `retrying`,
`stamina`, or a decorator of the run whose wrapper calls the wrapped function (`@functools.wraps(f) def wrapper(*a):
return f(*a)`, also from a factory such as `@retrying(3)`). So a `@retry`-wrapped `requests.get` helper is followed.
Names resolve through imports, so `from time import sleep` counts, and `from app import requests; requests.get(...)`
with `app/requests.py` a module of the run does not. FastAPI and Starlette routes are `async def`s like any other and
are reported.

It leaves alone:

- a blocking call written in the `async def` itself: the `python` pack's ASYNC210/221/222/230/251 ports report it;
- a helper run in a thread: `await asyncio.to_thread(helper, x)`, `await loop.run_in_executor(None, helper)`,
  `await sync_to_async(helper)()`, `anyio.to_thread.run_sync(helper)`, a helper decorated with
  `@sync_to_async`/`@database_sync_to_async`, or one under a decorator of the run that hands it to a thread or an
  executor;
- a chain through an `async def` (calling it only makes a coroutine), through a call whose target the call graph
  cannot settle (a parameter, a dict lookup, a method on an object of unknown type), or through a decorator imported
  from a library the rule does not know;
- a loop start that cannot raise, because it runs only where no loop runs: in the `except RuntimeError` of a `try`
  that calls `asyncio.get_running_loop()`, in the branch `if loop is None:` or `if not loop.is_running():` leads to
  (or the `else:` of `if loop and loop.is_running():`), or after `nest_asyncio.apply()`. Such a dual-mode helper
  starts a loop only when called from sync code;
- startup code: a lifespan (an `asynccontextmanager` passed as `lifespan=`), an `on_event("startup")`/
  `add_event_handler("startup", f)` handler (or shutdown), an `on_startup=[...]`/`on_shutdown=[...]` entry, and any
  coroutine that only startup code awaits, at any depth (the lifespan awaits `server.init_async()`, which awaits
  `self._prepare()`). It runs while no request is served. A coroutine also awaited from a route, spawned as a task
  (`asyncio.create_task(poll())` in the lifespan), handed on by name (`scheduler.add_job(job)`) or decorated by
  anything but the known decorators is not startup code. A loop start in startup code is still reported, since it
  raises all the same;
- a blocking call that runs once per process: under a once-guard (`if self._x is None:`, or a module global, whose
  body assigns that same name: the lazy `git --version` probe), or in a memoized helper with no argument but
  `self`/`cls` (`@lru_cache def git_sha()`). A memoized helper with arguments blocks for each new key and is reported;
- `self.m()` in a method of class `K` follows `K`'s own `m` (or the one it inherits), not a subclass's override: a
  base class's `async def` that calls `self.m()` is judged with the base's `m`, so a subclass that overrides both
  methods is not blamed on the base;
- look-alikes: `trio.sleep`, `asyncio.sleep`, `httpx.AsyncClient().get`, a module of the run named `requests`;
- a call in a nested def, lambda or class body inside the `async def`;
- test files.

**Gaps:** file I/O (`open()`, `Path.read_text()`) is left out on purpose: short local reads are common in async code
and rarely what stalls a loop. Sync clients reached through an object (`requests.Session().get`, `smtplib.SMTP().sendmail`,
a sync database driver) are not followed; the Django ORM is `django-practice-sync-orm-reached-from-async`'s, sync
SQLAlchemy sessions are the sqlalchemy and fastapi packs'. A class body nested in the `async def` runs at once, but
is skipped with defs and lambdas. A call the call graph resolves to several targets is followed only when none is
unknown. A subclass that inherits a base's `async def` and overrides only the sync method it calls is not reported,
nor is `self.m()` where `m` is under a decorator of the run. The decorators kept as same-thread are a name list: a
library decorator outside it is not followed. A loop start guarded by a test the rule does not read (a flag, a helper
that returns whether a loop runs) is reported. Startup code the rule cannot tie to a lifespan is reported: a main
coroutine run by `asyncio.run(main())` or tornado's `IOLoop.run_sync(...)`, whose first awaits run before the server
listens (jupyterhub's `initialize()`). The message says to leave it when it runs only before serving.

**Overlap:** Ruff's ASYNC210/221/222/230/251 (ported in the `python` pack) see only a call written in the
`async def`; the helper in `services/http.py` the route calls is invisible to them, and no Ruff rule checks a loop
start in a coroutine.

**Sources:**
- Python docs, [Developing with asyncio: Running Blocking Code](https://docs.python.org/3/library/asyncio-dev.html#running-blocking-code): "Blocking (CPU-bound) code should not be called directly. ... if a function performs a CPU-intensive calculation for 1 second, all concurrent asyncio Tasks and IO operations would be delayed by 1 second."
- Python docs, [Runners: asyncio.run](https://docs.python.org/3/library/asyncio-runner.html#asyncio.run): "This function cannot be called when another asyncio event loop is running in the same thread."
- asgiref, [`sync.py`](https://github.com/django/asgiref/blob/main/asgiref/sync.py): AsyncToSync raises "You cannot use AsyncToSync in the same thread as an async event loop - just await the async function directly."
- Ruff, [blocking-http-call-in-async-function (ASYNC210)](https://docs.astral.sh/ruff/rules/blocking-http-call-in-async-function/): the check and its limit to calls written in the async function.

**Corpus:** re-run after this change, every match read: 18 matches, 17 real (94%).

| Repository | Matches | Real | Not real |
|---|--:|--:|---|
| khoj-ai/khoj (extra) | 7 | 7 | |
| letta-ai/letta (extra) | 5 | 5 | |
| jupyterhub/jupyterhub | 2 | 1 | `app.py:3612`: `initialize()` runs the alembic upgrade before any task starts (startup code the rule cannot tie to a lifespan) |
| apache/superset, `superset/mcp_service/` with `superset/utils/version.py` (254 files; the full repository is over the fleet's limit) | 2 | 2 | |
| mealie-recipes/mealie | 1 | 1 | |
| paperless-ngx/paperless-ngx | 1 | 1 | |
| freqtrade, open-webui, lemur, label-studio, dispatch, fastapi-users, full-stack-fastapi-template, linkding, healthchecks | 0 | | |

Real, by file: khoj `processor/tools/online_search.py:74` (`requests.head("https://www.google.com")` with no timeout
before every online search), `routers/api_chat.py:220` (text-to-speech `requests.post` in the route),
`processor/conversation/anthropic/utils.py:208` and `google/utils.py:324` (message formatting downloads images with
`requests.get`), and three the change newly reaches: `processor/image/generate.py:119` (Replicate image generation
with `requests.post`/`get` in the async generator), `:123` and `routers/helpers.py:1703` (an image download with
`requests.get` in `send_message_to_model`); letta `routers/v1/sandbox_configs.py:146`/`:150` (`pip install` through
`subprocess.run` in a request), `services/mcp_manager.py:821` and `mcp_server_manager.py:992` (`socket.getaddrinfo`
per MCP client), `schemas/providers.py:907` (`requests.post` per model); superset
`mcp_service/system/tool/health_check.py:78` and `generate_bug_report.py:312` (`git` through
`subprocess.check_output`); mealie `pkgs/safehttp/transport.py:216` and paperless `src/paperless/network.py:178` (the
async SSRF-pinning transports resolve the host with `socket.getaddrinfo` per request); jupyterhub `proxy.py:730`
(`start()` may `time.sleep` up to 3 s while `init_spawners` runs in the background). Against the review's run, the
startup fixpoint removed letta `server/server.py:420` (`init_async`, awaited only from the lifespan). dify is not run.

**On #1120's engine (benchmark).** 21 of 30 sampled matches (of 172) real; with the corpus run, 38/48 (79%). The main
false shape is startup or one-off CLI code the rule cannot tie to a lifespan (pyaleph `src/aleph/api_entrypoint.py:70`:
`git describe` in the aiohttp app factory), then `time.sleep(0)` (agentic `src/agentic/tools/rest_api_tool.py:189`).
Below 90%; it suits code whose coroutines serve requests and whose startup runs through a lifespan.

### `python-practice-retry-without-limit`

**Left the pack on 2026-11-30:** on the benchmark's repositories, which it was not tuned on, 12 of its 18 matches
were real (67%, in 2 apps), below the 90% bar. It had shipped off, in log.

Rerail's own rule, not a port. A retry that never gives up turns a permanent failure (bad credentials, a 4xx, a deleted
row, a schema error) into an endless loop: a request that never returns, a worker that never takes the next job, a hot
loop hammering the dependency that already failed. This rule reads the retry libraries, whose unbounded default is a
documented fact; hand-written loops are `python-practice-retry-loop-without-limit`'s.

It reports, outside test code, one violation per library, names resolved through imports (`import tenacity`,
`from tenacity import retry as r`, `from retrying import retry`):

- **`TenacityWithoutStop`**: tenacity's `@retry`, `@retry(...)`, `retry(...)(f)`, `Retrying(...)` and
  `AsyncRetrying(...)` with no `stop=`. Tenacity's default is `stop_never` with `wait_none`: it retries forever,
  without waiting, on any exception. A `retry=` predicate alone does not bound it: it picks which errors (or results)
  are retried, not how often.
- **`BackoffWithoutLimit`**: `@backoff.on_exception(...)` and `@backoff.on_predicate(...)` with neither `max_tries=`
  nor `max_time=`. `max_value=` caps the wait between tries, not their number.
- **`RetryingWithoutStop`**: the `retrying` package's `@retry`, `@retry(...)` and `Retrying(...)` with none of
  `stop_max_attempt_number=`, `stop_max_delay=`, `stop_func=` or `stop=`: its default never stops.
- **`RetryWithoutTries`**: the `retry` package's `@retry`, `@retry(...)` and `retry_call(...)` with no `tries` (by
  keyword, or the second positional argument of `retry()`, the fifth of `retry_call()`): its default, -1, is forever.

It leaves alone a limit of any value (`stop_never`, `max_tries=None` and `tries=-1` say the forever is meant),
keywords passed through `**kwargs` (they may hold the limit), tenacity's positional `Retrying(sleep, stop)`, `retry`
names of other libraries (urllib3's `Retry`, Celery's `self.retry()`, which the celery pack owns, a function of the
run named `retry`), and test files.

**Gaps:** a tenacity `.retry_with(stop=...)` at the call site is not followed; a retry object configured after it is
built is read where it is built.

**Sources:** tenacity API reference, [`Retrying(stop=stop_never, wait=wait_none)`](https://tenacity.readthedocs.io/en/latest/api.html);
tenacity docs, ["the default behavior is to retry forever without waiting"](https://tenacity.readthedocs.io/en/latest/);
backoff [configuration](https://backoff.readthedocs.io/en/latest/user-guide/configuration.html) (`max_tries` and
`max_time` are its only limits); retrying's [README](https://github.com/rholder/retrying) ("the default behavior is to
retry forever without waiting"); retry's [README](https://github.com/invl/retry) (`tries`: "the maximum number of
attempts. default: -1 (infinite)").

**Overlap:** none. Ruff, pylint and Bandit have no retry rule; Celery task retries belong to the celery pack.

**Corpus:** re-run after this change: 1 match, 1 real. dispatch
`src/dispatch/plugins/dispatch_google/drive/drive.py:117` (`@retry(wait=wait_exponential(multiplier=1, max=10))`
around Google Drive calls: a revoked credential or a 404 is retried forever). The other 13 repositories of the
re-run (letta, khoj, lemur, freqtrade, open-webui, jupyterhub, mealie, paperless-ngx, label-studio, fastapi-users,
full-stack-fastapi-template, linkding, healthchecks) report nothing; every other tenacity and backoff use the
review found sets a stop (superset, dify, khoj), and lemur's `retrying` uses set `stop_max_attempt_number`. One
match is too few to measure the rule on.

**On #1120's engine (benchmark).** 12/18 real (67%); with the corpus run, 13/19 (68%): below 90%.

### `python-practice-retry-loop-without-limit`

**Left the pack on 2026-11-30:** on the benchmark's repositories, which it was not tuned on, 17 of its 24 matches
were real (71%, in 6 apps), below the 90% bar. It had shipped off, in log.

Rerail's own rule, not a port, split from `python-practice-retry-without-limit`. The same harm as that rule's, in a
hand-written loop. Whether a loop is a retry is read from its shape, not its intent, so this rule stays in `log`:
each new large repository has shown a new shape of `while True: try:` that is not a retry.

It reports, outside test code, **`RetryLoopWithoutLimit`**: a loop that only ends from inside (`while True:`,
`while 1:`, `for _ in itertools.count():` also imported under another name, or `while not done:` where `done` is set
in the loop) with a `try` in its own body (a statement of it, or inside an `if`, `with` or another `try` there, not
inside a nested loop) that leaves the loop once its work is done (a `return`, a `break` of this loop, or `done = ...`,
as a statement of the try body or its `else`, or of a `with` there), when one of the try's `except` clauses never
raises, returns, leaves the loop or calls `sys.exit()`/`os._exit()`, and nothing else in the loop (a statement before
or after the try, its `finally`) does either: no attempt counter or deadline the loop checks. A raise in a def or
lambda nested in the loop does not end it.

It leaves alone:

- a `for attempt in range(n)` loop; a loop whose handler re-raises once a counter or deadline is exceeded, or whose
  loop checks one before or after the try (healthchecks `hc/api/transports.py:180`, mealie
  `mealie/repos/repository_group.py:25`), or whose handler sets the `done` flag;
- a worker, polling or reconnect loop whose exits are only conditional (`if msg is None: break`,
  `if stop.is_set(): break`: a stop signal, not a retry's success) or that has none, since it is meant to run until
  told to stop (jupyterhub `singleuser/extension.py:502`, open-webui `utils/automations.py:87`, the subscriber's
  reconnect loop in open-webui `socket/redis_room_channels.py:136`, dify `api/core/mcp/client/streamable_client.py:414`);
- a loop whose looping handlers catch only what is not a failure of the work: a wait's timeout (`q.get(timeout=1)`
  then `except queue.Empty: continue`, also `asyncio.QueueEmpty`; a redis `Lock(..., blocking_timeout=3)` then
  `except LockError`; dify `api/core/mcp/session/base_session.py:235`, breatheco-de/apiv2
  `breathecode/celery.py:182`), or a person's Ctrl-C (`except KeyboardInterrupt: continue` in an interactive shell:
  polar `server/scripts/shell.py:86`). A handler that also catches a real error (`except (KeyboardInterrupt,
  OSError)`) is still read;
- a handler of a name-conflict error (`EntityExistsError`, `IntegrityError`, a class named for a duplicate, conflict
  or unique error) that assigns a new value the try reads: each turn sends something new (zenml
  `src/zenml/zen_stores/sql_zen_store.py:11509`);
- a loop that prompts the person at the terminal on every turn (`input()`, `getpass()`, `click.prompt()`,
  `typer.prompt()`, rich's `Prompt.ask()`), in the loop or in a function of the run it calls, at any depth through
  sure call targets (superset `superset-extensions-cli/src/superset_extensions_cli/cli.py:732`). A prompt behind an
  `if`, an `and`/`or` or a conditional expression does not count, there or in the helper: `os.getenv("EMAIL") or
  input("Email: ")` prompts only while the variable is unset, so with it set the loop spins;
- a `while` with a real condition; test files.

The lists of wait, conflict and prompt names stay names: what an exception class means for the loop is not decidable
from the code. They resolve through imports.

**Gaps:** a loop whose bound sits in a helper its handler calls (`self._check_attempts()`, which raises) is reported;
a poll-until-ready loop (`try: r = get(); if r.ok: break`) is not read; a retry by recursion (`except OSError: return
fetch()`) is not read.

**Sources:** as `python-practice-retry-without-limit`; Google SRE book, [Handling Overload: Deciding to
Retry](https://sre.google/sre-book/handling-overload/) (per-request retry budgets, "a failure from a request that has
already been retried 3 times ... is not retried").

**Overlap:** none in Ruff, pylint, Bandit or mypy.

**Corpus:** re-run after this change, every match read: 2 matches, 2 real. khoj `src/khoj/utils/initialization.py:257`
and `:266` (start-up retries creating the admin user and the chat configuration on `except Exception`, with no sleep
and no bound; the helper prompts only when the environment variables are unset, so with them set a database error
spins start-up in a hot loop). The review's not-real match, polar `server/scripts/shell.py:86` (an asyncio REPL's
`except KeyboardInterrupt`), is gone (run over `server/scripts/`, 105 files). Before the review, the writer's runs
removed 12 loop matches one exclusion at a time (listed under "It leaves alone"); a shape-based claim with that
history and two matches stays in `log`.

**On #1120's engine (benchmark).** 17/24 real (71%); with the corpus run, 19/26 (73%): below 90%.

### `python-practice-coroutine-never-awaited`

**Left the pack on 2026-11-30:** on the benchmark's repositories, which it was not tuned on, 4 of its 7 matches
were real (57%, in 4 apps), below the 90% bar. It had shipped off, in log.

Rerail's own rule, not a port. Calling an `async def` runs none of its body: it returns a coroutine (an async
generator when the def yields), which runs only when it is awaited, scheduled as a task or iterated. When the
coroutine is thrown away, the work silently never happens; the only sign is `RuntimeWarning: coroutine '...' was
never awaited`, printed when the object is garbage collected, far from the call.

For typed code the team's type checker already reports the plain dropped call: pyright and basedpyright's
`reportUnusedCoroutine` is an error by default and needs no annotations, and mypy's `unused-coroutine` reports it in
the functions mypy checks. This rule's own value is the shapes they let through and code they do not check: an async
def handed to an API that calls it synchronously (no type checker reports it), `_ = f()` (mypy issue 20570), a
coroutine call inside a comprehension or `and`/`or` statement, and untyped code in projects without pyright.

It reports, outside test code:

- **a dropped coroutine** (`DroppedInAsync`, `DroppedInSync`, with advice for where the call is written, and
  `DroppedGenerator` for an `async def` that yields): a coroutine call whose value nothing can read: a statement of
  its own (`notify(user)` instead of `await notify(user)`), the element of a list, set or generator comprehension
  written as a statement (`[notify(u) for u in users]`), an operand of an `and`/`or` written as a statement
  (`ok and notify(user)`), or the value assigned to a name its function never reads (`_ = notify(user)`, also `_` at
  module level). A coroutine call is one whose every target by the call graph (across files, through imports,
  `self.m()` with every override in the run's subclasses) is an `async def` of the run, and which can call nothing
  else;
- **an async def handed to a sync caller** (`HandedToThread`, `HandedToExecutor`, `HandedToAtexit`, `HandedToSignal`,
  `HandedToLoopCallback`, each with the fix that fits the API): an async def of the run, named directly, through an
  import, as `self.m`, inside `functools.partial(...)`, or as a lambda whose body is a coroutine call
  (`target=lambda: notify(user)`), passed to an API that calls it as a plain function and ignores (or only stores)
  what it returns: `threading.Thread(target=...)`, `multiprocessing.Process(target=...)`,
  `threading.Timer(interval, fn)`, `<executor>.submit(fn, ...)`, `<loop>.run_in_executor(executor, fn, ...)`,
  `asyncio.to_thread(fn, ...)`, `atexit.register(fn)` (also as a decorator), `signal.signal(sig, fn)`, and an
  asyncio loop's `call_soon`, `call_soon_threadsafe`, `call_later` and `call_at` (asyncio refuses a coroutine
  function there only in debug mode).

It leaves alone: `await f()`, `asyncio.create_task(f())`, `ensure_future`, `TaskGroup.create_task`, `asyncio.run(f())`,
`return f()`, `x = f()` when the function reads `x` anywhere (also in a nested def), a module-level name other than
`_` (another module may import it), `f()` as an argument (`gather(f(), g())`, `asyncio.wait([f(u) for u in users])`);
a lambda that runs or schedules the coroutine (`lambda: asyncio.run(f())`); a call that may also reach a sync def (a
sync override in a subclass); a def under a decorator from outside the run (`@async_to_sync`: the call graph leaves
the call open) or a workspace decorator returning a sync wrapper; a method resolved through a base outside the run; a
reference to a decorated async def (only `staticmethod`, `classmethod` and `abstractmethod` are known to keep it a
coroutine function); `submit` on a receiver neither built nor named as an executor (`JobQueue().submit(fn)` may await
what it gets); `call_soon`/`call_later` on a receiver not built as an asyncio loop in the same def, module or class
(tornado's `IOLoop`, often named `loop`, runs the awaitable a callback returns); sync defs handed to any of these
APIs; and test code.

**Gaps:** an async def reached through a variable, a container or `getattr`; `executor.map(async_fn, ...)` and
`list(map(async_fn, ...))`; a conditional expression written as a statement; reading a name is not flow-sensitive
(`c = f()` read on one path counts as read); async defs outside the run (a library's coroutine function), which the
call graph does not see; an asyncio loop held in a parameter or another module's variable; `self.hook()` in a
framework base class when a subclass in the run has a base the call graph cannot follow (in fastapi-users, the
`examples/` and `docs/` subclasses `UserManager(UUIDIDMixin, BaseUserManager[User, uuid.UUID])` leave
`self.on_after_register(...)` in `BaseUserManager` open). `loop.add_signal_handler` is left out on purpose: asyncio
always raises `TypeError` for a coroutine function there, so the bug is loud.

**Overlap:** pyright `reportUnusedCoroutine` (default error) and mypy `unused-coroutine` (checked functions only)
report the plain dropped call; neither reports `_ = f()`, and neither reports the second shape. Ruff's RUF006 is about
tasks (`asyncio.create_task(...)` whose result is dropped), not coroutines; flake8-async ASYNC105 is trio only.

**Corpus:** 0 matches, re-run after this change over 14 repositories of under 1,000 `.py` files (letta, khoj, lemur,
freqtrade, open-webui, jupyterhub, mealie, paperless-ngx, label-studio, dispatch, fastapi-users,
full-stack-fastapi-template, linkding, healthchecks; commits in `MANIFEST.tsv`). The review's earlier run over the
other repositories (and polar, which this run did not repeat) found 0 too. Precision cannot be measured on merged
code, which rarely keeps this bug: the work visibly never happens. A seeded copy of fastapi-users (the writer's check:
a `Thread(target=self.on_after_login)` and a dropped cross-module `ping()`) reported both. Every match's shape is a
coroutine that cannot run, and each message's fix only adds an `await`, a task or a loop entry; the benchmark's misses
below come from the call graph binding the wrong function.

**On #1120's engine (benchmark).** 4 of 7 matches real (57%), the rule's first matches on real code. All three false
ones are call-graph errors: two modules resolving to `src.main` in one run (remnawave `node-agent/src/main.py:418`,
bound to the root's `async def main` instead of the same module's sync `main`), and `super().__init__` resolved to an
async base rather than the MRO's sync one. Below 90%; it suits runs whose module names are unique
and whose classes never mix sync and async `__init__` bases.

**Sources:**
- Python docs, [Developing with asyncio: Detect never-awaited coroutines](https://docs.python.org/3/library/asyncio-dev.html#detect-never-awaited-coroutines):
  "When a coroutine function is called, but not awaited (e.g. `coro()` instead of `await coro()`) or the coroutine
  is not scheduled with `asyncio.create_task()`, asyncio will emit a RuntimeWarning".
- mypy docs, [Check that coroutine return value is used [unused-coroutine]](https://mypy.readthedocs.io/en/stable/error_code_list.html#check-that-coroutine-return-value-is-used-unused-coroutine):
  "Mypy ensures that return values of async def functions are not ignored, as this is usually a programming error,
  as the coroutine won't be executed at the call site"; mypy issue 20570 (`_ = foo()` escapes the check).
- pyright docs, [Configuration: reportUnusedCoroutine](https://microsoft.github.io/pyright/#/configuration?id=reportunusedcoroutine)
  (an error in the default rule set).
- Python docs, [asyncio event loop: run_in_executor](https://docs.python.org/3/library/asyncio-eventloop.html#asyncio.loop.run_in_executor),
  [asyncio.to_thread](https://docs.python.org/3/library/asyncio-task.html#asyncio.to_thread),
  [threading.Thread](https://docs.python.org/3/library/threading.html#threading.Thread),
  [Executor.submit](https://docs.python.org/3/library/concurrent.futures.html#concurrent.futures.Executor.submit),
  [atexit.register](https://docs.python.org/3/library/atexit.html#atexit.register) and
  [signal.signal](https://docs.python.org/3/library/signal.html#signal.signal): each calls the function it is given
  as `fn(*args)` and keeps or drops the return value; none awaits it.

### `python-practice-contextmanager-cleanup-skipped`

**Left the pack on 2026-11-30:** on the benchmark's repositories, which it was not tuned on, all 3 of its matches
were real (3 apps), under the floor of 5 judged matches; a rule under the floor ships only with no false match known,
and 1 of its 9 corpus matches is false (paperless-ngx `src/documents/search/_schema.py:294`). It had shipped on, in
log.

Rerail's own rule, not a port. contextlib runs a generator context manager up to its `yield`, runs the with-block, and,
when the block raises, throws the exception in at the `yield`. Code after the yield then runs only if a handler around
the yield catches the exception and goes on: otherwise the lock stays held, the file descriptor, cursor or connection
leaks, the temp directory stays, and a patched attribute, thread-local, environment variable, signal handler, pending
alarm, `sys.path` entry or working directory stays changed for every later caller.

It reports, outside test code, a `yield` in the own frame of a def decorated with `contextlib.contextmanager` or
`asynccontextmanager` (resolved through imports and aliases) when a release follows it on the normal path: a later
statement of a block that holds the yield, with no `return` or `raise` between them and no handler between them that
swallows the exception. Only two things swallow it: an `except` that catches everything (bare, `Exception`,
`BaseException`) and neither re-raises nor returns, and `with contextlib.suppress(Exception)`. A `finally` runs its own
body and re-raises, a narrow or re-raising `except` and any other `with` let the exception through, so code after them
is skipped. A release is:

- `X.close()`, `aclose()`, `release()`, `unlock()`, `shutdown()`, `stop()`, `terminate()`, `kill()`,
  `disconnect()`, `dispose()`, `rollback()`, `cleanup()`, `unlink()`;
- `os.remove()`, `os.unlink()`, `os.rmdir()`, `shutil.rmtree()`;
- `X.reset(...)`/`X.restore(...)` of something the def touched before the yield (`token = var.set(v)`);
- `T = old` where the def saved `old = T` before the yield (T an attribute or subscript, by its text), and
  `T = False` where it set `T = True` before the yield;
- `del T` or `delattr(o, "a")` of an attribute or subscript the def set before the yield
  (`_context.call = Call(); yield; del _context.call`, `sys.modules[n] = m; yield; del sys.modules[n]`);
- writes to `os.environ` (`os.environ[k] = old`, `del os.environ[k]`, `pop()`, `update()`);
- a removal from a container the def added to before the yield, on the same receiver: an add verb before (`append`,
  `insert`, `add`, `extend`, `push`, `register`, `subscribe`, `attach`, `install`, or a name starting with one, such as
  `addHandler`), a remove verb after (`remove`, `pop`, `discard`, `clear`, `unregister`, `unsubscribe`, `detach`,
  `uninstall`, or a name starting with one, such as `removeHandler`): `sys.path.insert(0, p); yield;
  sys.path.remove(p)`; and `X.pop(k)` after `X[k] = v`;
- a paired call: a call statement after the yield to the same function as a call before it (by resolved name), with
  as many positional arguments, where the function is neither a builtin nor a class of the run and the call before is
  a statement of its own or the whole value of an assignment. Either it restores: it passes, at one position, a name
  holding the state read before the set, where the call before passed something else (`old = get_user();
  set_user(u); yield; set_user(old)`, `os.chdir(old)`, `signal.signal(sig, old)`); or it resets: every argument is a
  neutral constant (0, `None`, `False`, a named constant such as `logging.NOTSET` or `signal.SIG_DFL`) other than
  before (`signal.alarm(n); yield; signal.alarm(0)`, `logging.disable(CRITICAL); yield; logging.disable(NOTSET)`).

The message names the release and its line, and says to leave the code alone when the release must happen only on
success.

It leaves alone: `try: yield x finally: x.close()`; `try: yield except Exception: log()` followed by a release (the
handler swallows the error, so the release runs); `try: yield except: rollback(); raise` followed by `commit()`; code
after the yield that commits, flushes, enqueues, logs or records success (meant to run only on success); a call
computed before and after the yield (`label = str(key); yield label; log.info("%s", str(key))`); a paired call with
the same arguments, or whose later argument is neither saved state nor a neutral constant (`notify("start"); yield;
notify("end")`, `bar.update(0); yield; bar.update(100)`); an early `if x is None: yield; return` (code after it is
unreachable from that yield); `X.cleanup()` of a `tempfile.TemporaryDirectory`, whose finalizer removes the directory
as soon as the generator's frame drops it; `X.reset()` or `del T` of something the def did not touch before the yield;
ASGI lifespan functions (named `*lifespan*`, or passed as `lifespan=`), whose shutdown is the server's; pytest
fixtures (pytest runs the code after a fixture's yield also when the test fails); a yield in a nested def; a
`contextmanager` decorator that is not contextlib's; test files.

**Gaps:** a release in a helper called after the yield (`self._teardown()`) is not followed; a release that is meant
to be skipped on error (a marker file left behind on purpose so the next run retries) is reported, and the message
says to leave it; a named constant used as an event rather than a state (`emit(EVENT_START); yield; emit(EVENT_END)`)
reads as a reset; a logging call that logs a saved value where the call before logged another reads as a restore; a
`with` whose own exit swallows exceptions, other than `contextlib.suppress`, is not known to.

**Sources:** Python docs, [contextlib.contextmanager](https://docs.python.org/3/library/contextlib.html#contextlib.contextmanager)
("If an unhandled exception occurs in the block, it is reraised inside the generator at the point where the yield
occurred. Thus, you can use a try…except…finally statement to trap the error (if any), or ensure that some cleanup
takes place"); pylint
[R1732 consider-using-with](https://pylint.readthedocs.io/en/stable/user_guide/messages/refactor/consider-using-with.html)
("the release of the allocated resources is ensured even in the case of an exception").

**Overlap:** none. Ruff SIM115 and pylint R1732 check `open()`, `Popen`, pools and lock acquires used without `with`;
pylint W0135 `contextmanager-generator-missing-cleanup` warns at a generator that uses such a context manager; none
reads what a generator context manager runs after its `yield`.

**Corpus:** re-run after this change, every match read: 9 matches, 8 real (89%).

| Repository | Matches | Real | Not real |
|---|--:|--:|---|
| mozilla/addons-server, `src/olympia/core/` and `src/olympia/amo/` | 3 | 3 | |
| HumanSignal/label-studio | 2 | 2 | |
| saleor/saleor, `saleor/webhook/` | 2 | 2 | |
| pretix/pretix, `src/pretix/control/` | 1 | 1 | |
| paperless-ngx/paperless-ngx | 1 | 0 | `src/documents/search/_schema.py:294`: the docstring says the marker is left behind on error on purpose (the case the message tells the reader to leave) |
| polarsource/polar, `server/polar/billing_entry/` | 0 | | |
| letta, khoj, lemur, freqtrade, open-webui, jupyterhub, mealie, dispatch, fastapi-users, full-stack-fastapi-template, linkding, healthchecks | 0 | | |

The large repositories were run over the subtree that holds the review's matches (the fleet refuses 1,000 files or
more). Real: addons-server `olympia/amo/utils.py:329` (`no_jinja_autoescape`: Jinja autoescaping stays off for the
process after an exception in the block), `olympia/core/__init__.py:59` (`override_user`: the thread-local current
user stays overridden) and `:72`; label-studio `core/utils/io.py:74` (fd and temp file leak) and `:81` (temp dir
left); saleor `webhook/observability/utils.py:161` and `:172` (`del _context.api_call` / `gql_operation` after the
yield: on an exception the thread-local stays set for the next request on that thread), newly caught; pretix
`control/views/users.py:71` (session expiry not restored after a failed hijack). The polar false positive
(`billing_entry/service.py:134`, `str(meter_id)` read as a restore) is gone.

**On #1120's engine (benchmark).** 3/3 real (osworld's vendored fast_depends `provider.py:35`, cornserve
`task_executors/utils.py:131`, HaloWebUI `runtime_migrations.py:353`); with the corpus run, 11/12 (92%). Over 90%
together, but the unseen sample is under the floor and the corpus has a false match (above).

### `python-security-sql-injection`

**Left the pack on 2026-11-30:** on the benchmark's repositories, which it was not tuned on, none of its 3 matches
was real (1 app): under the floor of 5 judged matches, with false matches known. It had shipped off, in log.

Rerail's own rule, not a port. It reports a query call whose SQL text holds client request data, in the same
function or through the project's helpers in other files. The client data is what `lib/security` calls a source:
Django/DRF `request.GET`, `.POST`, `.data`, `.query_params`, `.body`, `.headers`, `.META`, `.COOKIES`; Flask
`request.args`, `.form`, `.json`, `.values`; Starlette `request.query_params`, `.json()`; FastAPI and Flask route
parameters that carry text; and Django URL kwargs captured as text (`path("p/<str:name>/", view)`, a non-digit
`re_path()` group, `self.kwargs` in a class-based view routed so). Two messages:

- **SqlInjection:** the value is spliced into SQL text by an f-string, `%`, `+`, `.format()` or `.join()`. The sink is
  the SQL-text argument only, never the params argument:
  - Django: `<qs/manager>.raw(sql, …)`, the string items of `.extra(select=…, where=[…], tables=[…], order_by=[…])`,
    `django.db.models.expressions.RawSQL(sql, …)`;
  - SQLAlchemy: `text(sql)` and `literal_column(sql)` (resolved through imports, so a `text()` of an HTML builder is not
    one), `exec_driver_sql(sql)`, `<session|conn|engine>.execute(<str>)`;
  - DB-API and async drivers: `.execute()`, `.executemany()`, `.executescript()`, and asyncpg's and `databases`'
    `fetch`, `fetchrow`, `fetchval`, `fetch_all`, `fetch_one`, `fetch_val`, `iterate`, on a database handle: a
    `….cursor()`, `….connect(…)`, `asyncpg.connect/create_pool(…)`, `pool.acquire()` or `databases.Database(…)` call,
    a name bound to one (awaited, or `with`/`async with … as c`), a parameter annotated with a connection, cursor,
    pool or session class (sqlite3, psycopg, asyncpg, databases, SQLAlchemy), or a receiver named like a handle
    (`cursor`, `cur`, `conn`, `connection`, `session`, `engine`, `db`, `database`, `pool`). The name list stays only
    for an unannotated parameter or attribute, whose type the engine cannot decide;
  - pandas `read_sql` / `read_sql_query`.
- **SqlFragment:** a client string used whole as a fragment inside a server-built query: `text(x)` or
  `literal_column(x)` given to `order_by`, `where`, `filter`, `having`, `group_by`, a join or a column list, an
  `.extra(…)` item, `RawSQL(x)`. This is the sort-column injection (`select(User).order_by(text(sort))`).

The message names the source and its file and line, which for a helper is the view that read the request:
`reports.run(request.GET["q"])` in `views.py` and `cursor.execute(f"… WHERE author = '{term}'")` in `reports.py` is
reported at the execute call, naming `views.py`'s line.

```python
def search(request):
    q = request.GET.get("q", "")
    Product.objects.raw(f"SELECT * FROM p WHERE name LIKE '%{q}%'")         # reported
    Product.objects.raw("SELECT * FROM p WHERE name LIKE %s", [f"%{q}%"])   # not reported: q is a parameter
    session.execute(select(User).order_by(text(request.GET["sort"])))      # reported (SqlFragment)
```

It leaves alone:

- parameterised calls: `cursor.execute("… %s", [request.GET["q"]])`, `raw("… %s", [q])`,
  `text("… :n").bindparams(n=q)`, `session.execute(text("… :n"), {"n": q})`, `extra(where=["name = %s"], params=[q])`,
  asyncpg's `fetchrow("… $1", name)`;
- the placeholder list `f"… IN ({','.join(['%s'] * len(ids))})"` with the values in params;
- values the framework already reduced to a number, date, UUID or fixed choice (`lib/security`'s typed values): a
  DRF serializer's or Django form's `IntegerField`, `DecimalField`, `DateField`, `UUIDField`, `ChoiceField` or
  `TypedChoiceField` read from `validated_data`/`cleaned_data` (the class's own fields and its bases', also through
  `self.get_serializer()` and the view's `serializer_class`); a pydantic body field typed `Literal`, an `Enum`, `int`,
  `UUID` or a date, or `Field(pattern="^(a|b)$")`; a FastAPI parameter typed so, or with `Query/Path(pattern=…)` that
  admits fixed words or digits only; `int()`, `float()` and `UUID()` casts. A free-text field (`CharField`) and a
  pattern such as `^[a-z_]+$` (any identifier) are still reported;
- identifiers picked through a mapping (`col = SORTS[request.GET["sort"]]`), or a name the same function checks: an
  allow-list `in` test (`if order not in ALLOWED_COLUMNS: raise`) or a call whose name starts with a checking verb
  (`validate_name(q)`, `is_safe_column(c)`). A block list (`if q in BLOCKED: raise`), a call that merely contains a
  checking word (`run_spellcheck(q)`), and a "check" that runs the query itself (`check_exists(q)`) are no checks;
- a whole client statement run as written (`cursor.execute(request.POST["sql"])`, `session.execute(text(sql))`: an
  "SQL lab" feature such as Superset's or Dify's);
- a built string that never reaches a query (a log line), ORM lookups (`filter(name=request.GET["q"])`), and test
  files.

**Gaps:** values stored on objects or read back from the database are not followed; calls the call graph cannot
resolve pass nothing on; captures of an `include()`d URLconf's prefix are not read; a check done in the caller does
not clear a helper's parameter; SQL built by appending to a list (`parts.append(…)`) and joined later;
`",".join(map(str, ids))`; `Func(template=…)`; a client query wrapped in fixed SQL (`f"SELECT * FROM ({sql}) LIMIT
10"`) is reported although running the client's SQL is the feature; a ModelSerializer's or ModelForm's fields
generated from the model are not typed.

**Overlap:** Ruff S608 and Bandit B608 flag every SQL-looking string built by formatting, whatever the value's source,
and the safe placeholder-list shape; S610/S611 and B610/B611 flag every non-literal `extra()` and `RawSQL`. The
`python` pack ports none of B608/B611. In this lineup, `sqlalchemy-practice-text-interpolation` (sqlalchemy pack,
log) reports every `text()`/`exec_driver_sql()` built from any non-constant value, a superset of this rule's
SQLAlchemy sinks; both fire on `text(f"…{request_value}…")`. This rule adds the request source (a security signal
where the other is a hygiene rule), the Django, DB-API and async-driver sinks, the whole-fragment shape and the walk
across files. Keep both.

**Sources:**

- Django, [Performing raw SQL queries](https://docs.djangoproject.com/en/5.1/topics/db/sql/): "Do not use string
  formatting on raw queries or quote placeholders in your SQL strings"; pass values in `params`.
- Django, [QuerySet API, `extra()`](https://docs.djangoproject.com/en/5.1/ref/models/querysets/) and
  [query expressions, `RawSQL`](https://docs.djangoproject.com/en/5.1/ref/models/expressions/): escape user values
  with `params`.
- SQLAlchemy, [working with transactions and the DBAPI](https://docs.sqlalchemy.org/en/20/tutorial/dbapi_transactions.html):
  "a Python literal value … should never be stringified into SQL string directly; a parameter should always be
  used"; [`text()`](https://docs.sqlalchemy.org/en/20/core/sqlelement.html) and
  [`exec_driver_sql`](https://docs.sqlalchemy.org/en/20/core/connections.html).
- [OWASP SQL Injection Prevention Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/SQL_Injection_Prevention_Cheat_Sheet.html):
  parameterise values; map identifiers through an allow-list.
- Advisories: [GHSA-pwh4-6r3m-j2rf](https://github.com/advisories/GHSA-pwh4-6r3m-j2rf) (pyload-ng, request values
  joined into an f-string `IN ('{…}')`), [GHSA-r75f-5x8p-qvmc](https://github.com/advisories/GHSA-r75f-5x8p-qvmc)
  (litellm, a header value in the query text), [GHSA-h7j7-3rx6-xvcg](https://github.com/advisories/GHSA-h7j7-3rx6-xvcg)
  (CKAN), [GHSA-8ppf-x4gr-2x7g](https://github.com/advisories/GHSA-8ppf-x4gr-2x7g) (calibreweb).

**Corpus:** re-measured after the rework, the three injection rules and ssrf run together at the commits of
`~/rerail-bench/python-arch/corpus/MANIFEST.tsv`: 0 matches on rachelos/we-mp-rss `8fe5bf93` (FastAPI),
sissbruecker/linkding `27b7303b` (Django), lookit/lookit-api `78562b50` (Django) and open-webui/open-webui
`0666e59d` (FastAPI). The review measured 0 on 23 web repositories with the rule before the rework. With no match,
precision had no denominator there: the rule was silent in mature code. The other repositories of the review were not
re-run: the machine's local engine runs were stopped during this fix.

**On #1120's engine (benchmark).** 0 of 3 new matches real (0%), all on Case211/remnawave-admin; with none earlier,
0 of 3 overall. The main false-positive shape is a conditional allow-list not read as one: `valid_order = order if
order in ('asc', 'desc') else 'desc'`, then `ORDER BY … {valid_order}` (`shared/db/violations.py:264`). The other is
a check before a project SQL builder (`web/backend/core/admin_accounts.py:415`). Below 90%; it suits code
that clears SQL identifiers with a mapping or an `if x not in ALLOWED` check, not a conditional expression.

### `python-security-command-injection`

**Left the pack on 2026-11-30:** on the benchmark's repositories, which it was not tuned on, 2 of its 10 matches
were real (20%, in 2 apps), below the 90% bar. It had shipped off, in log.

Rerail's own rule, not a port. It reports a call that runs an OS command when client request data reaches the
command, in the same function or through the project's own functions across files. The sources are the pack's: Django
and DRF `request.GET`, `.POST`, `.data`, `.FILES`, `.headers`, `.META`, …; Flask `request.args`, `.form`, …; Starlette
`request.query_params`, `.json()`, …; FastAPI and Flask route parameters; Django URL kwargs captured as text
(`path("convert/<str:name>/", views.convert)`). Two messages:

- **Shell command.** The command reaches a shell:
  - the first argument (or `args=`) of `subprocess.run`, `call`, `check_call`, `check_output` or `Popen` when the shell
    is on. That means `shell=True`; a `shell=` name that is True (a local, a parameter defaulting to True, or a
    parameter some call of the run passes True, as motionEye's `call_subprocess(cmd, shell=True)` does); or a `**kw`
    dict holding `"shell": True`. The rule finds that dict in a literal, `dict(shell=True)`, `kw["shell"] = True`
    (Modoboa's `exec_cmd`), `kw.setdefault("shell", True)` or `kw.update(shell=True)`. It also takes a function's own
    `**kw` when a call passes it `shell=True`;
  - the command of `os.system`, `os.popen`, `subprocess.getoutput` and `getstatusoutput`, `commands.getoutput` and
    `getstatusoutput`, and `asyncio.create_subprocess_shell`;
  - the item after `-c` in an argument list that starts a shell by name (`["sh", "-c", cmd]`,
    `create_subprocess_exec("bash", "-c", cmd)`).

  A list command under `shell=True` counts by its first item only.
- **Program.** The client picks the executable: the first item of a `subprocess.*` argument list without a shell. The
  rule reads that list from a literal, `[*argv]`, `prefix + args`, a name assigned a list, a parameter given one, a
  project function returning one, or `shlex.split(…)`. The other program sinks are `executable=`, the first argument
  of `os.exec*`, `os.posix_spawn*`, `os.startfile` and `asyncio.create_subprocess_exec`, the second of `os.spawn*`, and
  the argv of `pty.spawn` (pyLoad's client-set executable).

A project wrapper counts by itself. In `net.ping(request.POST["host"])` running
`subprocess.run(f"ping -c1 {host}", shell=True)` in another module, the rule reports the `subprocess.run` line, and
the message names `request.POST` and its file and line.

```python
os.system(f"ping -c1 {request.GET['host']}")                  # reported
subprocess.Popen([request.POST["scanner"], "--scan", path])   # reported: the client picks the program
subprocess.run(["git", "log", request.GET["ref"]])            # not reported: fixed program, no shell
subprocess.run(f"ls {shlex.quote(p)}", shell=True)            # not reported: quoted
```

It leaves alone:
- list-form calls with a fixed program and request data in a later argument (`subprocess.run(["git", "log", ref])`);
- values passed through `shlex.quote()` or `shlex.join()`, `int()` or any other library call;
- values the framework already reduced to a fixed choice or a number: a serializer's or form's `ChoiceField`
  (`subprocess.run([s.validated_data["tool"], "-h"])` with `choices=["ls", "df"]`), an `IntegerField`, a pydantic
  `Literal` or `Enum` field;
- values picked by a dict lookup (`TOOLS[op]`, `TOOLS.get(op)`);
- a name its function checks against an allow-list: tested with `in` or `not in` (`if zone not in ALLOWED_ZONES:
  raise`), or passed to a call whose name starts with a checking verb (`is_valid_host(host)`, `validate_ref(ref)`);
  a function so named returning the value also counts. A function that itself runs a command is never a check, whatever
  its name (`check_disk(path)` running `df`, `run_healthcheck(host)` running `ping`), and a name that merely contains a
  checking word is none either: the review's `host = request.GET["host"]; git.run_healthcheck(host)` is reported in
  the helper;
- request data only in `env=`, `cwd=` or `input=`;
- fully literal commands; test files; code with no request source (management commands, `sys.argv`).

Hand-written quotes (`f"v4l2-ctl -d '{device}'"`, motionEye) are not quoting and are reported. A block list (`if host
in BLOCKED: raise`) is no check and is reported.

**Gaps:**
- Argument injection into a fixed program (`["git", "fetch", ref]` with `ref = "--upload-pack=…"`, as in GitPython's
  GHSA-rpm5-65cw-6hj4) is out of scope.
- Checks are flow-insensitive: a name checked anywhere in its function is trusted everywhere in it.
- `shlex.quote` is trusted on every platform, but it quotes only for POSIX shells.
- These are not followed: values stored on objects, in the session or in the database (second-order, as OctoPrint's
  stored filename); calls the call graph cannot resolve; `**kw` dicts built over more than one step;
  `loop.subprocess_shell`; captures of an `include()`d URLconf's prefix.
- A wrapper's shell flag is per function, not per call: when one caller passes `shell=True`, every call into the
  wrapper is read with the shell on.

**Overlap:** Ruff S602/S604/S605 and Bandit B602/B604/B605 flag every non-literal shell command, whatever its source;
the `python` pack ports none of them (it ports B606 and B609). They also flag `shlex.quote`d values and miss `shell`
set through `**kwargs` (Modoboa). This rule reports only request data, trusts the quoting, and follows wrappers across
files. Semgrep's `subprocess-injection` rules are taint rules too, but their only sanitiser is a dict lookup.

**Sources:**
- Python docs, [subprocess, Security Considerations](https://docs.python.org/3/library/subprocess.html#security-considerations):
  with `shell=True`, "it is the application's responsibility to ensure that all whitespace and metacharacters are
  quoted appropriately to avoid shell injection vulnerabilities."
- Python docs, [shlex.quote](https://docs.python.org/3/library/shlex.html#shlex.quote): it returns "a shell-escaped
  version of the string", and it is "only designed for Unix shells".
- [OWASP OS Command Injection Defense Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/OS_Command_Injection_Defense_Cheat_Sheet.html).
- Advisories:
  - [GHSA-g5mq-prx7-c588](https://github.com/advisories/GHSA-g5mq-prx7-c588) (motionEye: a hand-quoted device name
    under `shell=True`, through a wrapper);
  - [GHSA-wwv8-cqpr-vx3m](https://github.com/advisories/GHSA-wwv8-cqpr-vx3m) (Modoboa: `shell` set through `**kwargs`);
  - [GHSA-6hw7-j4jw-wpff](https://github.com/advisories/GHSA-6hw7-j4jw-wpff) (galaxy_ng: a git ref in a shell command);
  - [GHSA-79h8-gxhq-q3jg](https://github.com/advisories/GHSA-79h8-gxhq-q3jg) (lollms, FastAPI: an environment name
    under `shell=True`);
  - [GHSA-9fpx-fr6j-2vh6](https://github.com/advisories/GHSA-9fpx-fr6j-2vh6) (GeoNode: an uploaded file's layer name);
  - [GHSA-w48f-wwwf-f5fr](https://github.com/advisories/GHSA-w48f-wwwf-f5fr) (pyLoad: a client-set executable in a list
    form call).

**Corpus:** re-measured after the rework, the three injection rules and ssrf run together at the commits of
`~/rerail-bench/python-arch/corpus/MANIFEST.tsv`: 0 matches on rachelos/we-mp-rss `8fe5bf93` (FastAPI),
sissbruecker/linkding `27b7303b` (Django), lookit/lookit-api `78562b50` (Django) and open-webui/open-webui
`0666e59d` (FastAPI). The review measured 0 on 23 web repositories with the rule before the rework. With no match,
precision had no denominator there: the rule was silent in mature code. The other repositories of the review were not
re-run: the machine's local engine runs were stopped during this fix.

**On #1120's engine (benchmark).** 2 of 10 new matches real (20%), on osworld and Phoenix-Agent; with none earlier,
2 of 10 overall. The 8 false ones are endpoints whose purpose is running the client's command as written, where an
argument list or `shlex.quote` would break the feature: osworld's in-VM `/execute`
(`desktop_env/server/main.py:98`) and Phoenix-Agent's `/shell/exec` (`sandbox/app/services/shell.py:44`). Below
90%; it suits code with no route meant to run a client's command (no sandbox, VM-control or remote-shell API).

### `python-security-path-traversal`

**Left the pack on 2026-11-30:** on the benchmark's repositories, which it was not tuned on, 19 of 30 sampled
matches (of 89) were real (63%, in 9 apps), below the 90% bar. It had shipped off, in log.

Rerail's own rule, not a port. It reports a call that uses a filesystem path when client request data that can climb
out of a directory reaches the path, in the same function or through the project's own functions across files, and
nothing reduced the value to a bare name or checked that the resolved path stays under its base. The sources are the
pack's: Django and DRF `request.GET`, `.POST`, `.data`, `.FILES`, …; Flask `request.args`, `.form`, `.files`, …;
Starlette `request.query_params`, `.json()`, …; FastAPI and Flask route parameters, `UploadFile` parameters included;
Django URL kwargs captured as text, and `self.kwargs` in a class-based view routed so. An upload's client filename
counts: `request.FILES["f"].name`, Flask `request.files["f"].filename`, `UploadFile.filename`.

The rule carries, with every client value, what its text can do in a path:

| Shape | Text | Climbs |
|---|---|---|
| free | may hold `/`: a query parameter, a body field, an upload filename, FastAPI `{x:path}`, Flask `<path:x>`, Django `<path:x>`, a `re_path()` group, `self.kwargs` | `../..` and absolute paths |
| one segment | a route parameter bound to one path segment: FastAPI `{x}`, Flask `<x>`/`<string:x>`, Django `<str:x>`/`<slug:x>`/`<x>` | only as the whole segment `..`, one level |
| prefixed | free text after fixed text of its own segment (`f"{user}_{date}_{upload.filename}"`) | only if the prefixed directory exists, or after a lexical normalisation, or where the sink creates directories |

The text around a value comes from the library's `sec_text_before`/`sec_text_after`. A one-segment value with fixed
text before or after it in the same segment (`f"{name}.json"`, `f"v_{name}"`, `name + ".csv"`, `"report-%s" % name`)
cannot be `..` and is not reported; `f"{name}."` still is. A one-segment value becomes free text through any step that
may add `/` (`unquote()`, a decoder, `.replace()`, any library call but a join or a normalisation). A prefixed value is
not reported at an open, send or remove, and is reported again after `normpath`/`abspath`/`realpath`/`.resolve()` (which
skip the kernel's check of the missing directory), or at `os.makedirs` / `.mkdir(parents=True)` (which create it) and
Django's `FileSystemStorage`. An extension cut off a client name (`rsplit(".", 1)[-1]`) can still hold `/`; it is the
server name before it in the same segment that makes `f"{uuid4().hex}.{ext}"` safe.

Two messages:

- **PathTraversal**, at a call that reads, writes, lists or deletes the path:
  - `open`, `io.open`, `codecs.open`, `os.open`, `aiofiles.open`;
  - `os.remove`, `unlink`, `rmdir`, `removedirs`, `mkdir`, `makedirs`, `listdir`, `scandir`, `os.walk`,
    `shutil.rmtree`, `glob.glob`/`iglob`, `shutil.make_archive` (archive name, `root_dir`, `base_dir`);
  - both paths of `os.rename`, `os.replace`, `shutil.copy`, `copy2`, `copyfile`, `copytree` and `move`;
  - a pathlib path's `.read_text()`, `.read_bytes()`, `.write_text()`, `.write_bytes()`, `.unlink()`, `.rmdir()`,
    `.mkdir()`, `.touch()`, `.iterdir()`, `.glob()`, `.rglob()`, and its `.open()`, `.rename()` and `.replace()` when the
    receiver is known to be a path (`Path(…)`, `a / b`, `.resolve()`, `.parent`, a name assigned one, a parameter
    annotated `Path`);
  - readers that take a path: `PIL.Image.open`, pandas `read_csv`/`read_json`/`read_excel`/`read_parquet`/… (not
    `read_pickle`, which is code-injection's), `zipfile.ZipFile`, `tarfile.open`/`TarFile`;
  - Flask/Werkzeug `send_file(path)` and the **directory** of `send_from_directory(directory, path)`, never its `path`
    (changedetection.io's GHSA-9jj8-v89v-xjvw); Starlette/FastAPI `FileResponse(path)`; Django
    `FileSystemStorage(location)` (Django's `FileResponse` takes an open file, so the `open()` inside it is the sink);
  - Werkzeug `FileStorage.save(dst)` on an upload from `request.files`, and Flask-Uploads' `UploadSet.save(upload,
    name=…, folder=…)` (Flask-Reuploaded's GHSA-65mp-fq8v-56jr).
- **PathProbe**, a weaker message, at a call that only tests the path: `os.path.exists`/`lexists`/`isfile`/`isdir`/
  `islink`/`getsize`/`get*time`, `os.stat`/`lstat`/`access`, a path's `.exists()`/`.is_file()`/`.is_dir()`/`.stat()`.
  It leaks existence and size, not content, and it is reported only where no full sink in the same function takes the
  same client data (`exists(p)` then `open(p)` is one finding, at the `open`).

A file-like argument is never a path: an upload object (`request.FILES["f"]`, an `UploadFile`, a `FileStorage`), its
`.file` or `.stream`, `io.BytesIO`/`StringIO`. So `Image.open(BytesIO(f.read()))` and `pd.read_csv(upload.file)` stay
silent.

A helper counts by itself. When a Flask route passes `<path:name>` to `files.read_note(name)` and that helper, in
another module, runs `open(os.path.join(NOTES, name + ".md"))`, the rule reports the `open` line, and the message names
the route parameter and its file and line.

```python
open(os.path.join(MEDIA, request.GET["name"]))                         # reported
f = request.files["file"]; f.save(os.path.join(UPLOADS, f.filename))   # reported
open(os.path.join(BASE, f"{name}.json"))   # name a FastAPI {name}     # not reported: cannot be `..`
open(os.path.join(MEDIA, os.path.basename(request.GET["name"])))       # not reported
```

It trusts these sanitisers:
- every library call the library stops at: `os.path.basename`, `werkzeug.utils.secure_filename`,
  `django.utils.text.get_valid_filename`, `werkzeug.security.safe_join` / `flask.safe_join`, a storage's
  `get_valid_name` / `generate_filename`, `int()`, `uuid4()`, `os.path.splitext(x)[1]`, …;
- `Path(x).name`, `.stem` and `.suffix`, and a name reassigned from any of these (`filename =
  secure_filename(filename)`);
- an upload's `.temporary_file_path()` and `.file` (a server temp file, not a client path);
- a pydantic model field the model validates (`@field_validator("locale")`, `@validator`, `Field(pattern=…)`), read
  off a parameter annotated with the model;
- a function of the run whose name starts with a checking verb (`is_safe_path`), unless it opens the path itself;
- a name its function checks:
  - an allow-list `in` / `not in` test, or a call whose name starts with a checking verb;
  - `x.isalnum()`, `isdigit()` and the other character-class tests;
  - a containment test on a **resolved** path that reads the name: `.is_relative_to(base)` or `.relative_to(base)`,
    `os.path.commonpath([...]) == base`, or `.startswith(base + os.sep)` (or a base ending in `/`, or a name assigned
    one, as Open WebUI's `cache_root`), where the tested path comes from `.resolve()`, `os.path.realpath`, `abspath`
    or `normpath`;
  - `x.parent.samefile(base)` and `os.path.samefile`;
  - a call passing it to a function of the run that tests its parameter in one of those ways (freqtrade's
    `is_file_in_dir(fn, base)` and `is_path_in_dir`);
  - for a one-segment value only, whose only climb is `..`: `startswith(base)` on its resolved path without a
    separator, and a `".." in x` / `x == ".."` test.

These are not sanitisers, and the rule still reports: `normpath` alone, `.replace("../", "")`,
`os.path.commonprefix`, `startswith(base)` without a separator on free text (langflow's GHSA-ph9w-r52h-28p7: an
absolute path or `base-x` passes), `".." in x` on free text, `base in str(target)`, `is_relative_to` on a path never
resolved, a block list (`if name in BLOCKED: raise`), and a function merely named like a check (`resolve_safe`).

It leaves alone:
- `send_from_directory(CONST_DIR, user_path)` (it applies `safe_join` itself);
- `default_storage.save(name, f)` and `FileField` uploads: Django's storages refuse `..`;
- an upload's content (`Image.open(BytesIO(f.read()))`, pretix's shape);
- server-generated names (`uuid4().hex`), paths read back from the database, `int()`-cast ids, and `<int:…>` / `int`
  route parameters;
- test files.

**Gaps:**
- Values stored on objects or in the database are not followed (second-order paths); calls the call graph cannot
  resolve pass nothing on; captures of an `include()`d URLconf's prefix and of a FastAPI router's `prefix` are not
  read (the latter is taken for free text: it over-reports).
- Checks are flow-insensitive: a name checked, or reassigned to a sanitised value, anywhere in its function is trusted
  everywhere in it. A check in a caller does not clear a helper's parameter.
- The text after a value is read for f-strings and `+` only, so a one-segment parameter in `"{}.json".format(name)`
  or `"%s.json" % name` is still reported.
- Fixed text is judged by its characters: a server value that may be empty (`f"{prefix}{name}"`) is trusted as a name.
- `os.path.dirname()` ends the taint, so `os.makedirs(os.path.dirname(p))` before `open(p)` with a prefixed upload name
  is not read.
- A custom Flask or Django converter makes the parameter free text (over-reports).
- A path parameter without a `Path` annotation is not known to be a path, so its `.open()` is not read. Symlinks
  inside the base are not considered.
- It cannot tell an API meant to expose the whole filesystem (an agent sandbox, an admin file browser) from a
  vulnerable one: a client-chosen absolute path is reported in both.

**Overlap:** none in Ruff or Bandit (the pack's research found no path-traversal check in either; the `python` pack's
`ruff-pth*` rules are pathlib style only). Semgrep's `django/security/injection/path-traversal/*`,
`request-data-fileresponse` and `flask/security/injection/path-traversal-open` are search-mode `request.$W.get(...)`
patterns inside one function. They do not cover FastAPI parameters, `UploadFile.filename`, `send_file`, Starlette
`FileResponse`, `shutil.rmtree`/`os.remove`, or the directory argument of `send_from_directory`. This rule follows the
value across the project's functions and files, knows which route parameters can only climb one level, and knows the
containment checks that clear a value.

**Sources:**
- Flask docs, [`send_file`](https://flask.palletsprojects.com/en/stable/api/#flask.send_file): "Never pass file paths
  provided by a user … Use `send_from_directory()` to safely serve user-requested paths".
- Python docs, [`os.path.join`](https://docs.python.org/3/library/os.path.html#os.path.join): "If a segment is an
  absolute path … all previous segments are ignored". And [pathlib
  `is_relative_to`](https://docs.python.org/3/library/pathlib.html): string-based, it "neither accesses the
  filesystem nor treats '..' segments specially".
- [OWASP Path Traversal Prevention Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Path_Traversal_Prevention_Cheat_Sheet.html):
  the `realpath` + `commonpath` recipe; character filters fail on decoded input.
- Werkzeug [`secure_filename` and `safe_join`](https://werkzeug.palletsprojects.com/en/stable/utils/), Django
  [file storage](https://docs.djangoproject.com/en/5.1/ref/files/storage/) and FastAPI
  [`UploadFile.filename`](https://fastapi.tiangolo.com/reference/uploadfile/) ("the original file name").
- Advisories:
  - [GHSA-9jj8-v89v-xjvw](https://github.com/advisories/GHSA-9jj8-v89v-xjvw) (changedetection.io, Flask: a route
    parameter in the directory of `send_from_directory`);
  - [GHSA-ph9w-r52h-28p7](https://github.com/advisories/GHSA-ph9w-r52h-28p7) (langflow, FastAPI: path parameters
    joined under a base, checked with `startswith` and no separator);
  - [GHSA-9whx-c884-c68q](https://github.com/advisories/GHSA-9whx-c884-c68q) (langflow: request names in a path
    passed to `shutil.rmtree`);
  - [GHSA-wqmh-qccw-pqwf](https://github.com/advisories/GHSA-wqmh-qccw-pqwf) (mlflow, Flask: a trace ID from the body
    in a FileStore path, arbitrary write);
  - [GHSA-65mp-fq8v-56jr](https://github.com/advisories/GHSA-65mp-fq8v-56jr) (Flask-Reuploaded: client input as
    `save(name=…)`).

**Corpus:** re-measured after the rework, this rule alone, at the commits of `~/rerail-bench/python-arch/corpus/MANIFEST.tsv`:

| Repository | Commit | Stack | Matches | Real |
|---|---|---|--:|--:|
| rachelos/we-mp-rss | `8fe5bf93` | FastAPI | 11 | 11 |
| mealie-recipes/mealie | `8dbb9280` | FastAPI | 0 | |
| open-webui/open-webui | `0666e59d` | FastAPI | 0 | |
| paperless-ngx/paperless-ngx | `faa6f09f` | Django, DRF | 0 | |
| inventree/InvenTree | `939df605` | Django, DRF | 0 | |

11 of 11 read matches are real (100%), against the review's 7 of 12 (58%). The review's 7 real matches stay:
`apis/tools.py:181` (`os.remove` of `./data/docs/{mp_id}/{zip_filename}`, both from the JSON body), and the same
`mp_id` directory reaching `core/exporter.py:223`, `:250`, `:291`, `tools/mdtools/html2doc.py:206` and
`tools/mdtools/pdf_extractor.py:104`, `:206`. Its 5 false positives are gone: `apis/tools.py:752` (an extension after
a server name), `:793`, `:807` (a one-segment path parameter, `abspath` and `startswith(temp_dir)`),
`apis/user.py:566` (an upload filename after `{username}_{date}_`), `core/rss.py:46` (a path parameter with `.json`
appended). Four new matches are real: `apis/tools.py:182` (`zipfile.ZipFile` writing the archive at the same
client path), `:183` (`os.walk` of the client's `mp_id` directory, whose files are zipped then removed), `:401`
(`os.walk` of a query `mp_id` joined under `safe_root`, checked with `startswith` and no separator: a sibling
directory starting with `docs` passes), and `core/exporter.py:109` (PathProbe: `os.path.exists` under the body's
`mp_id` directory). All these matches come from one repository; the benchmark below measured other codebases.

**On #1120's engine (benchmark).** 11 of 11 earlier, 1 of 21 matches gained on the baseline repositories, and 19 of a
30-match sample of 89 new ones on 9 repositories: 31 of 62 real (50%). The main false-positive shape is an API whose
purpose is reaching any path: Phoenix-Agent's agent sandbox (`sandbox/app/services/file.py`) and osworld's in-VM
`/list_directory` (`third_party/osworld/desktop_env/server/main.py:1102`). Next is a helper that contains the path but
whose name doesn't start with a checking verb: Case211/remnawave-admin's `_safe_backup_path`
(`web/backend/core/backup_service.py:208`). Below 90%; it suits code where no API is meant to reach
any path and path guards are named with a checking verb (`is_safe_path`).

### `python-security-ssrf`

**Left the pack on 2026-11-30:** on the benchmark's repositories, which it was not tuned on, 14 of its 22 matches
were real (64%, in 5 apps), below the 90% bar. It had shipped off, in log.

Rerail's own rule, not a port. It reports an outgoing HTTP request whose scheme or host comes from client request
data, in the same function or through the project's own functions across files (a `fetch(url)` wrapper around
`requests.get(url)` is followed into its parameter), at the call that sends the request. The sources are the pack's:
Django/DRF `request.GET`, `.POST`, `.data`, …; Flask `request.args`, `.get_json()`, …; Starlette
`request.query_params`, `.json()`, …; FastAPI and Flask route parameters; a pydantic body's fields; Django URL kwargs
captured as text.

The sinks, by their URL argument (the first positional, the second after the method, or `url=`):

- `requests.get/post/put/patch/delete/head/options/request`; `httpx.get/…/request/stream`; `urllib3.request`,
  `aiohttp.request`; `urllib.request.urlopen`, `urlretrieve` and `Request`;
- the same methods (and `ws_connect`, `stream`, `urlopen`) on a client: `requests.Session()`,
  `httpx.Client()`/`AsyncClient()`, `aiohttp.ClientSession()`, `urllib3.PoolManager()`, bound to a name (`s = …`,
  `with … as s`, `async with`), returned by a function of the run (`get_client().get(url)`), held in `self.<attr>` by
  the class, or a parameter annotated with the class.

Only the part of the URL that decides where the request goes counts. The value must be the whole URL (through
`str()`, `urljoin`, unquote, `.strip()`, `x or DEFAULT`, subscripts and attributes of it), or be spliced in while the
host is still open: the library's `sec_text_before` gives the literal text before the splice (with the file's string
constants resolved), and the host is open when that text is empty or has `://` with no `/`, `?` or `#` after it.

```python
requests.get(request.GET["url"])                                          # reported
requests.get(f"https://{request.GET['host']}/status")                     # reported
requests.get(API + request.GET["path"])                                   # reported: API = "https://api.example.com"
                                                                          # has no `/`, so `@evil.com` moves the host
requests.get(urljoin(API_BASE, target))                                   # reported: an absolute target replaces it
requests.get(f"https://{settings.API_HOST}/items/{request.GET['id']}")    # not reported: the host is fixed
requests.post(TOKEN_URL, data={"code": request.GET["code"]})              # not reported: an OAuth code exchange
```

It leaves alone:

- a client with a connection-time guard: an httpx `transport=` or aiohttp `connector=` built from a class of the run,
  or a requests session that mounts an adapter class of the run (`session.mount("https://", GuardedHTTPAdapter())`,
  in the same function or in the class's `__init__`). That is the fix for a product whose feature is fetching the URL
  a user gives (link previews, imports, webhooks), which cannot allow-list. A library transport or adapter
  (`httpx.HTTPTransport(retries=3)`, `HTTPAdapter(max_retries=3)`) guards nothing and is still reported;
- data sent by staff (`lib/security`'s admin-only code): a Django view decorated `@staff_member_required` or
  `@user_passes_test(lambda u: u.is_superuser)`, or one that rejects `not request.user.is_staff`; a `ModelAdmin` or
  `AdminSite` method; a DRF view whose `permission_classes` require `IsAdminUser` (not under `|`); a FastAPI route
  depending (`Depends(...)` or `dependencies=[...]`) on a function named for admins (`get_admin_user`);
- a name its function checks against an allow-list: an `in`/`not in` test, or a call whose name starts with a checking
  verb (`is_allowed_url(url)`), also through a chain of names assigned from it (`parsed_url = urlparse(path); host =
  parsed_url.netloc; if host not in HOSTS: return`); a function so named, whose return carries nothing;
- every library call the library stops at (`int()`, `urlparse()`…); client data only in `data=`, `json=`, `params=`,
  `headers=`; URLs from settings or the database; test files.

Not checks, so still reported: Django's `URLValidator`, `validators.url()`, pydantic `HttpUrl` and
`TypeAdapter(...).validate_python` (they check the format, not the destination: changedetection.io's and langflow's
advisories); a block list (`if url in BLOCKED: raise`); a "check" that fetches the URL itself (`check_url(url)`
running `requests.head`).

**Gaps:** values stored on objects or in the database are not followed; calls the call graph cannot resolve pass
nothing on. Checks are flow-insensitive and trusted even though resolve-then-check helpers are bypassable by redirects
and DNS rebinding (Label Studio's and Open WebUI's advisories). A check in a caller clears the value it passes on, not
a helper that re-reads the request. `BASE + client_text` with `BASE` a parameter, a setting or an import is left alone
(only the file's own constants are read). A guard is trusted for being the run's own adapter or transport class, not
for what it does, and an admin dependency is recognised by its name (what a dependency checks is not decidable in
general).

**Overlap:** Ruff S310 / Bandit B310 (ported in the `python` pack) audit only `urlopen`'s scheme, from any source;
nothing covers requests, httpx, aiohttp or urllib3. Semgrep's Django/Flask `ssrf-requests` rules are single-function
`requests.*` searches.

**Sources:** [OWASP SSRF Prevention Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Server_Side_Request_Forgery_Prevention_Cheat_Sheet.html)
(allow-list destinations; redirects and DNS rebinding bypass a one-time check);
[PortSwigger SSRF](https://portswigger.net/web-security/ssrf). Advisories:
[Label Studio GHSA-p59w-9gqw-wj8r](https://github.com/advisories/GHSA-p59w-9gqw-wj8r) (SSRF on import bypassing
`SSRF_PROTECTION_ENABLED`), [Open WebUI GHSA-h6x2-583h-x99r](https://github.com/advisories/GHSA-h6x2-583h-x99r) (DNS
rebinding bypass of a resolve-then-check helper).

**Corpus:** re-measured after the rework, at the commits of `~/rerail-bench/python-arch/corpus/MANIFEST.tsv`, on the
repositories where the review had matches and two more:

| Repository | Commit | Stack | Review | Now | Real |
|---|---|---|--:|--:|--:|
| rachelos/we-mp-rss | `8fe5bf93` | FastAPI | 3 (2 real) | 2 | 2 |
| open-webui/open-webui | `0666e59d` | FastAPI | 4 (0 real) | 0 | |
| sissbruecker/linkding | `27b7303b` | Django | 1 (0 real) | 0 | |
| mealie-recipes/mealie | `8dbb9280` | FastAPI | 1 (0 real) | 1, then fixed | 0 |
| lookit/lookit-api | `78562b50` | Django | 0 | 0 | |

- Real (2): we-mp-rss `apis/tools.py:843`, the `/image/proxy` route with no auth dependency fetching any `url` query
  value with `follow_redirects=True`; and `apis/tools.py:708`, the authenticated image-crop route downloading
  `image_url` from the form.
- Gone, as the review asked: we-mp-rss `apis/res.py:67` (an allow-list two assignments away from the URL); open-webui's
  four admin-only routes (`Depends(get_admin_user)`); linkding's `GuardedHTTPAdapter` session.
- mealie `mealie/pkgs/safehttp/fetch.py:186` was still reported on the run: its `AsyncClient(transport=transport)`
  gets the transport from `_build_transport()`, a function returning `AsyncSafeTransport(**kwargs)`. Transports and
  adapters built by a function of the run are now followed (case `hosts/guarded.py`, `guarded_factory`); mealie was
  not re-run after that change, because local engine runs were stopped.
- Netflix/dispatch `plugins/dispatch_core/plugin.py:188` (the review's f-string bug: a settings `region` before the
  host's end and the client's `kid` after its `/`) is the shape of case `hosts/aggregates.py`, `server_region`, now
  silent; dispatch was not re-run for the same reason.

On the runs, 2 of 3 read matches were real; with the factory fix, every read match is real (2 of 2). The benchmark
below measured the fixes on more repositories, as the review asked.

**On #1120's engine (benchmark).** 2 of 3 earlier and 14 of 22 new matches: 16 of 25 real (64%). The main
false-positive shape (7 of the 9 false) is an admin-only route whose dependency isn't named like `get_admin_user`:
Case211/remnawave-admin's `/finance/accounts/test`, behind `Depends(require_permission("finance", "edit"))`, sending
the admin body's `base_url` to `client.post(f"{base}/auth.php")` (`web/backend/core/finance/adapters/hostkey.py:130`).
Below 90%; it suits code where every admin-only route depends on a function named for admins
(`get_admin_user`).

### `python-security-orm-lookup-injection`

**Left the pack on 2026-11-30:** it has no match on the benchmark's repositories it was not tuned on, so it is under
the floor of 5 judged matches, and false matches are known: 19 of its 21 matches on #1120's engine, all on plane, a
repository it was tuned on. It had shipped off, in log.

Rerail's own rule, not a port. It reports a Django ORM call where the client chooses the lookup or field names, not
just the values, in the same function or through the project's helpers in other files. The client data is what
`lib/security` calls a source (Django/DRF `request.GET`, `.POST`, `.data`, `.query_params`, …; Flask and Starlette
request data; FastAPI/Flask route parameters that carry text; Django URL kwargs captured as text, such as
`path("books/<str:sort>/", views.sorted_books)`). Two shapes:

- **Client-chosen keys expanded with `**`** into `filter`, `exclude`, `get`, `get_or_create`, `update_or_create`,
  `annotate`, `alias`, `aggregate`, `values`, `order_by` (any receiver: the method name and a request-keyed splat
  are enough), into `update` on a queryset receiver, or into `django.db.models.Q(**…)`. A mapping is request-keyed
  when it is the request's own mapping or read off it (`request.GET.dict()`, `request.data`,
  `request.query_params.copy()`, `request.data["filters"]`), a dict literal or comprehension with a request-derived
  key (`{f"{field}__icontains": value}`, `{k: v for k, v in request.GET.items()}`), or a name filled by
  `d[key] = …` with such a key or by `d.update(request.GET)`. This is key-level taint: a dict with fixed keys and
  request values (`{"title__icontains": q}`) is not request-keyed.
- **A request string used as a field name**: a positional (or `*`-splatted) argument of `order_by`, `values`,
  `values_list`, `only` or `defer` on a queryset receiver, or the name of `F(name)`, the kind of `Trunc(…, kind)` and
  the lookup name of `Extract(…, lookup_name)`. A free-text value of a serializer's `validated_data` or a form's
  `cleaned_data` counts (`order_by(p.validated_data["ordering"])` with a `CharField`, `values(*fields)` with a
  `ListField(child=CharField())`): only their keys are declared, not their values.

Queryset receivers are resolved, not guessed from names: a chain from `.objects`/`_default_manager`,
`get_queryset()`, `filter_queryset()`, `.queryset`; a related manager of a model of the run (a ForeignKey's or
ManyToManyField's `related_name`, `<model>_set`, a ManyToManyField's own name); a name bound to one; the return of a
function of the run that returns one; a parameter that some call of the run passes one to, whatever its name
(`items`, `objects`, `books`); the queryset parameter of a DRF or django-filter hook in a subclass of the framework's
class.

The message names the source and its file and line, which for a helper is the view that read the request:
`helpers.apply_sort(Book.objects.all(), request.GET["sort"])` in `views.py` and `return items.order_by(sort)` in
`helpers.py` is reported at the `order_by` call, naming `views.py`'s line. For DRF views it names the framework fix,
`OrderingFilter` with `ordering_fields`.

Sanitisers it trusts: a name its function tests with `in`/`not in` or passes to a check call
(`if sort not in ALLOWED_SORTS: …`, `{k: v for k, v in request.GET.items() if k in ALLOWED}`,
`sort = sanitize_order_by(sort, ALLOWED)`), the same expression text checked in the function, a field-name sink
inside an `if`/`elif` that tests the name or one derived from it with `in` or `==`, a name resolved with
`Model._meta.get_field(name)` (it raises for anything but one of the model's own fields, so no `__` path), a dict
lookup (`SORTS[request.GET["sort"]]`, `SORTS.get(…)`), the return of a function named like a check, a typed validated
value (a `ChoiceField`, number, boolean, UUID or date field); and, for a `**` splat only, a form's `cleaned_data` or
a serializer's `validated_data` (their keys are the declared fields), and a check of every key of the same request
mapping in the same function (`for k in request.GET: if k not in ALLOWED: raise`, also over `.keys()`/`.items()`,
`set(request.GET) - ALLOWED`, `set(request.GET) <= ALLOWED`, `.issubset(ALLOWED)`).

It leaves alone:

- keyword lookups with request values, `filter(title__icontains=request.GET["q"])`, and fixed-key dicts with request
  values, `filter(**{"title__icontains": q})`: Django passes values as query parameters;
- `**kwargs` and the keys of `self.kwargs` (the URLconf's capture names), server-built dicts;
- `Book.objects.create(**request.data)`: mass assignment, the drf pack's concern;
- `order_by(x)` on a receiver not resolved to a queryset (a table widget's own `order_by`), and a plain dict's
  `update(**request.GET)`; a field name under `if "<text>" in name:` (only names holding that text pass);
- staff-only code, where the client is staff who already see and sort the admin's data (`lib/security`'s admin-only
  code): a view that rejects `not request.user.is_staff`/`is_superuser`, `@staff_member_required`,
  `@user_passes_test(lambda u: u.is_staff)`, `@permission_required(…)`, DRF `@permission_classes([IsAdminUser])` or
  `permission_classes = [IsAdminUser]` (not `IsAdminUser | IsAuthenticated`), a `method_decorator` of one of these,
  `ModelAdmin`/`AdminSite`/`InlineModelAdmin`/list-filter methods, a class with an admin-only `dispatch` or a
  staff-only `test_func`, `PermissionRequiredMixin`; a call under `if request.user.is_staff:`; and a helper every
  call of which comes from such a function. The review's django-shop admin view is now silent;
- test files.

**Gaps:** values stored on objects or read back from the database, such as a saved view's filters, are not followed;
calls the call graph cannot resolve pass nothing on; a check in a caller clears a helper's parameter only for the
argument it checked; the `in`, check-call and key-loop checks are flow-insensitive (a test anywhere in the function
counts); a queryset reached only through an unresolved call or an attribute that is not a related manager's name
(`self.items`) is not a receiver; admin and staff bases outside the run are a name list (Django's own, `braces`'
staff mixins, and any base from an `admin` module named `…Admin`/`…Inline`/`…ListFilter`); a helper is staff-only
only when the call graph sees every call of it; `QuerySet.extra(order_by=…)` is the sql-injection rule's.

**Overlap:** none in Ruff, Bandit, pylint, flake8-django or the drf pack. Semgrep's
`django/security/injection/mass-assignment` covers only `objects.create(**request.X)` and `update(**request.X)`
followed by `save()`; it has no lookup, ordering or `Q` rule. This rule follows the names across files into the
project's query helpers and knows which keys a dict has.

**Sources:**

- elttam, [plORMbing your Django ORM](https://www.elttam.com/blog/plormbing-your-django-orm/) (2024):
  `Model.objects.filter(**request.data)` lets the client send `{"created_by__user__password__startswith": "a"}` and
  leak a hidden field one character at a time.
- Django REST framework, [filtering guide, OrderingFilter](https://www.django-rest-framework.org/api-guide/filtering/):
  specify the ordering fields "to prevent unexpected data leakage, such as allowing users to order against a
  password hash field".
- Django security releases: [CVE-2025-64459](https://www.djangoproject.com/weblog/2025/nov/05/security-releases/)
  (SQL injection through a dictionary expanded into `filter()`, `exclude()`, `get()`, `Q()`),
  [CVE-2025-57833](https://www.djangoproject.com/weblog/2025/sep/03/security-releases/) (`annotate()`/`alias()`
  with an expanded dictionary), [CVE-2021-35042](https://www.djangoproject.com/weblog/2021/jul/01/security-releases/)
  (unsanitised input to `order_by()`), [CVE-2024-42005](https://www.djangoproject.com/weblog/2024/aug/06/security-releases/)
  (`values()`/`values_list()` with a crafted key), CVE-2022-34265 (`Trunc(kind)`/`Extract(lookup_name)`).
- Label Studio, [GHSA-6hjj-gq77-j4qw / CVE-2023-47117](https://github.com/HumanSignal/label-studio/security/advisories/GHSA-6hjj-gq77-j4qw):
  a user-supplied filter key (`…__active_users__password`) leaked password hashes.

**Corpus:** re-measured after the rework, the rule alone:

| Repository | Commit | Stack | Matches | Real |
|---|---|---|--:|--:|
| lookit/lookit-api | `78562b50` | Django | 2 | 2 |
| andreynovikov/django-shop | `2b8dc600` | Django | 0 | |
| UB-Mannheim/escriptorium | `7e06bd31` | Django, DRF | 0 | |
| inventree/InvenTree | `939df605` | Django, DRF | 0 | |

2 of 2 read matches are real. lookit `exp/views/user.py:54`: the researcher-facing participant list runs
`qs.order_by(self.get_ordering())` with `get_ordering()` returning `request.GET["sort"]`, so `?sort=password` orders
participants by password hash (the DRF docs' exact warning). lookit `studies/queries.py:585`: `_apply_sort(queryset,
sort)` with `sort` from the study list's `request.GET` in `exp/views/study.py:290`, the queryset resolved through the
`_apply_*` helper chain. The review's third match, django-shop `shop/admin/product.py:534` (a `ModelAdmin` view that
raises `PermissionDenied` unless `request.user.is_staff`), is now silent. pretix/pretix gave 0 on an earlier state of
this rework; the final rule was not re-run there, because local engine runs were stopped.

**On #1120's engine (benchmark).** 2 of 2 earlier and 0 of 19 gained: 2 of 21 real (10%). All 19 are on plane:
`.order_by(self.kwargs.get("order_by", "-created_at"))` counted as client data, though no route of plane captures
`order_by`, so the value is always the default (`apps/api/plane/api/views/cycle.py:93`). Below 90%; it
suits code whose views read only the `self.kwargs` keys their routes capture.
