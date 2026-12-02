# Rerail rule pack: Python practice

Rerail's own Python rules for timeouts on HTTP calls made through a requests Session.

It ships one rule, on and steering: `python-practice-requests-session-without-timeout`, an HTTP call on a requests
Session without a timeout, which Bandit's and Ruff's timeout checks (they read the `requests.<verb>()` functions only)
leave out. Its async, retry and cleanup rules (a cancellation swallowed in a coroutine, a blocking call or a second
event loop reached from one, retries that never give up, coroutines that never run, context managers whose cleanup an
exception skips) are candidates under the bar, in [candidates/](candidates/README.md). Typing and packaging rules were
considered and dropped: mypy, pyright, Ruff and deptry already enforce them (`NOTES-python-practice.md`).

## Rules

A rule ships, and starts on, only when more than 90% of its judged matches on apps it was not tuned or fixed on are
real, with at least 5 such matches judged in at least 2 apps; under that floor it ships only if no false match of it is
known anywhere. Rules below the bar are [candidates](candidates/README.md), not shipped.

| Rule | Mode | Catches |
|---|---|---|
| `python-practice-requests-session-without-timeout` | Steer | Python practice: an HTTP call on a requests Session without a timeout |

Corpus numbers below are from `~/rerail-bench/python-arch/corpus/` at the commits in its `MANIFEST.tsv`: the brief's
20 repositories plus the extras named per rule. A match counts as real when the harm the message names can happen at
that site.

## Rule details

### `python-practice-requests-session-without-timeout`

Rerail's own rule, not a port. requests has no default timeout, on a `Session` as on the module functions: a server
that accepts the connection and then stops answering hangs the calling worker, request handler or task forever.
Bandit B113 (the `python` pack's `bandit-b113-request-without-timeout`, Ruff S113) reads only `requests.get(...)` and
its siblings, so code that follows the advice to "use a Session" loses the check. This rule reads the calls on a
Session instance, and binds the instance across statements, methods and modules.

It reports, in a def, lambda or class body outside test code, `.get/.post/.put/.patch/.delete/.head/.options/.request(...)`
with no `timeout=` (**`SessionCallWithoutTimeout`**) or with `timeout=None` (**`SessionCallTimeoutNone`**, as B113
reports it), on a receiver that holds a Session made by `requests.Session()`, `requests.session()`, or a class of the
run deriving from `requests.Session` that sets no timeout itself. The message names where the Session was created. The
receiver is bound through:

- a local name: `s = requests.Session(); s.get(url)` (the last assignment before the read), `with requests.Session() as
  s: s.post(...)`, and a name copied from one (`other = s`);
- a name of the enclosing function read in a lambda or nested def (`map(lambda u: s.get(u), urls)`), through the
  bindings that survive to the end of that function;
- `self.x` set in any method of the class or of a base class (`self.session = requests.Session()` in `__init__`, read in
  another method or in a subclass's), and a class attribute `session = requests.Session()`;
- a module global, read in its own module or imported from another (`from .net import session`, `net.session`);
- a call of a function or method of the run that returns a new Session (`make_session().get(url)`,
  `self._session = self._new_session()`), through its return value, across files.

It leaves alone:

- a call with any `timeout=` other than `None` (also a variable, or `(5, None)` for a stream), a call passing `*args`
  or `**kwargs` (a timeout may be inside), and `request()` with a ninth positional argument (the timeout);
- a Session of a class of the run that overrides `request()` or `send()` with a body naming `timeout` (the
  `TimeoutSession` idiom);
- a Session whose `request` or `send` (or the called verb itself) is replaced on the same instance by a value that
  sets a timeout: `self.session.request = functools.partial(self.session.request, timeout=10)`, a partial imported
  under another name, a lambda passing `timeout=`, a wrapper factory or a def of the run whose body names `timeout`.
  The replacement must reach this instance: it is in the scope that creates the Session (the factory, `__init__`, the
  module of a global), or it uses the same local name in the same function, or the same `self.x`. A factory's Session
  patched by one caller does not exempt another caller's; `partial(..., timeout=None)` sets no timeout;
- a Session on which `mount()` installs an adapter of a class of the run deriving from `HTTPAdapter` whose `send()`
  names `timeout` (`TimeoutHTTPAdapter`), when the `mount()` receiver binds to the same Session: in the factory, the
  function, or any method of the class. A plain `HTTPAdapter(max_retries=...)` sets no timeout and does not count;
- `httpx.Client` (5 s default timeout), `aiohttp.ClientSession`, SQLAlchemy's `Session`, and `requests.get(...)`
  (B113's);
- receivers it cannot bind: a parameter (annotated or not), `self.x` set from a parameter, a dict of sessions, a
  property;
- a call at module level, outside every def and class: a script run by hand, whose hang is in front of its operator
  (zenodo-rdm `scripts/new_api_flow.py`, 9 calls), and example and documentation directories (jupyterhub
  `examples/server-api/start-stop-server.py`);
- test files.

Whether an override, a replacement or an adapter "sets a timeout" is read from its text naming `timeout`: whether the
value is finite is not decidable there.

**Gaps:** a Session subclass whose `__init__` sets `self.timeout` is reported, rightly: requests never reads that
attribute. A timeout adapter mounted through a helper (`configure(session)`) is not seen, so that Session is reported.
Sessions passed as parameters (also annotated `requests.Session`), and a module-level function taking `self` as a
plain parameter (lemur `lemur_azure_dest/plugin.py:81`), are not bound. `session.send(prepared)` is not read.

**Sources:** requests docs, [Timeouts](https://requests.readthedocs.io/en/latest/user/advanced/#timeouts) ("By
default, requests do not time out unless a timeout value is set explicitly. Without a timeout, your code may hang for
minutes or more"), and the quickstart ("Nearly all production code should use this parameter in nearly all
requests"); Bandit [B113 request_without_timeout](https://bandit.readthedocs.io/en/latest/plugins/b113_request_without_timeout.html)
and its port `packs/python/rules/bandit-b113-request-without-timeout.json`.

**Overlap:** Bandit B113 / Ruff S113 cover the `requests.<verb>()` module functions, and this rule leaves them alone.
Semgrep's registry rule `python.requests.best-practice.use-timeout` covers a Session made and used in one scope. What
this rule adds: `self.x` across methods and subclasses, module globals across files, factories, closures, and the
timeout-adapter, `TimeoutSession` and patched-`request` exemptions. The python-security pack owns SSRF on the same
calls; this rule is about timeouts only.

**Corpus:** re-run after this change, every match read: 30 matches, 30 real (100%), the same 30 as the review's run.

| Repository | Matches | Real |
|---|--:|--:|
| Netflix/lemur (extra) | 24 | 24 |
| khoj-ai/khoj (extra) | 5 | 5 |
| pretix/pretix, `src/pretix/plugins/paypal2/` only (the full repository is over the fleet's limit) | 1 | 1 |
| letta, freqtrade, open-webui, jupyterhub, mealie, paperless-ngx, label-studio, dispatch, fastapi-users, full-stack-fastapi-template, linkding, healthchecks | 0 | 0 |

Real, by file: pretix `plugins/paypal2/client/core/paypal_http_client.py:141` (every PayPal API call goes through
`self.session.request(...)`, set in `__init__` with a retry-only `HTTPAdapter`); lemur
`plugins/lemur_digicert/plugin.py` (11 calls to DigiCert, `self.session` set in `__init__`),
`lemur_entrust/plugin.py` (5), `lemur_verisign/plugin.py` (5), `lemur_cfssl/plugin.py` (2),
`lemur_azure_dest/plugin.py:187`; khoj `processor/content/notion/notion_to_entries.py` (4) and
`github/github_to_entries.py:179` (a `stream=True` download). The review read the Sessions the rule leaves alone in
the brief's repositories (linkding, plane, addons-server, label-studio, freqtrade, superset): each passes `timeout=`,
forwards `**kwargs`, or hands the Session to a library.

**On #1120's engine (benchmark).** 14/14 real (osworld's vendored autogen, eve, wandbot); with the corpus run, 44/44
(100%).
