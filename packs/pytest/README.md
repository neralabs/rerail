# Rerail rule pack: Pytest

Rerail's own pytest rules, from the pytest docs and maintainers' review advice, for mocks that check what they claim.

## Rules

Both rules catch tests that pass without testing anything: a patch on a name the code under test never reads (the
first reads across files), and stacked patches whose mocks land in each other's parameters. Both start on. The three
rules on state a test changes and does not put back (a class-, module- or session-scoped fixture's value,
`os.environ`, a module global or class attribute) left the pack on 2026-11-30, below the release bar; they are
[candidates](candidates/README.md).

| Rule | Mode | On | Catches |
|---|---|---|---|
| `pytest-practice-patch-misses-from-import` | Steer | yes | Pytest practice: a mock patch on the defining module of a name its callers imported with from-import |
| `pytest-practice-patch-decorator-order` | Steer | yes | Pytest practice: stacked @patch mock parameters named in decorator order, so each holds the other's mock |

## Rule details

Each rule's `.test cases exactly` block reads a small Python repository, `upstream/pytest-practice/authored/<id>/`:
pack test data in S3, not in git (`npm run fixtures:pull -- --pack pytest`), recorded in
[`upstream/pytest-practice/UPSTREAM.md`](upstream/pytest-practice/UPSTREAM.md).

### `pytest-practice-patch-misses-from-import`

**Catches** a mock patch aimed at the module that defines a name, when the code the test runs copied that name with a
top-level `from pkg.mod import name`. The copy is an assignment: patching `pkg.mod.name` afterwards replaces a name that
module's callers never read again, so the code under test still sends real e-mail or makes real HTTP calls, and
`mock.assert_not_called()` passes vacuously. The forms read: `mock.patch("pkg.mod.name")` (decorator, context manager,
`.start()`), `mocker.patch("pkg.mod.name")`, `patch.object(mod, "name")`, `mocker.patch.object(mod, "name")`,
`monkeypatch.setattr("pkg.mod.name", v)` and `monkeypatch.setattr(mod, "name", v)`.

It reads across files: the target string is resolved to a workspace module that binds the name; the run's non-test
modules that copied it with a top-level from-import are collected, following re-exports (a package `__init__.py`
doing `from .sms import send_sms` passes its copy on); and the rule reports only when the test file imports one of
those modules, which the message names with the patch that works (`patch("<that module>.name")`). The message also
says to drop the patch when the test never runs that module.

```python
# shop/orders.py
from shop.mail import send_email

def place(order):
    send_email("a@example.com", str(order))

# tests/test_orders.py
from shop.orders import place

@mock.patch("shop.mail.send_email")        # reported: patch "shop.orders.send_email"
def test_place(send):
    place(1)
    send.assert_called_once()
```

**Leaves alone:**

- the name patched where it is read (`patch("shop.orders.send_email")`), or patched in both places by the same test
  or fixture;
- targets outside the workspace (`requests.get`): the run cannot see the library's importers;
- names any module reads as `mod.name` (`http.post(...)`, `getattr(mod, "name")`), names the defining module reads
  itself, and names imported inside a function (that import runs after the patch);
- attribute-of-attribute targets (`patch("shop.http.Client.get")`): a class attribute reaches every holder of the class;
- names the module does not bind (`patch` raises then), `patch.dict`, `monkeypatch.delattr`; `create=True` and
  `raising=False` change nothing when the module binds the name, so those patches are read like any other;
- names a Django management command imports: `call_command` imports the command's module when it runs, inside the
  patch, so its copy is the mock;
- a test that imports an importer in its own body while the patch is active, or a test file that reloads modules
  with `importlib` (both load the copy under the patch);
- copies read only in type annotations;
- a test file that imports no module holding a copy: on the corpus these were dead patches (the test never reaches an
  importer) or patches guarding the defining module's own code (`mod.run()` then `helper.assert_not_called()`).

**Gaps:** a patch made in a conftest.py fixture (an autouse "no real e-mail" guard) is not read against the test files
under that conftest.py, which import the importers; tests that reach the importer only through a test client or a
fixture, with no import of it in the test file, are not reported (`fastapi__full-stack-fastapi-template`
`backend/tests/api/routes/test_users.py:41` patches `app.utils.send_email` while the route imports it by name: real,
missed); when any module reads `mod.name`, the rule is silent even if the test runs another module's copy
(`sissbruecker__linkding` `bookmarks/tests/test_bookmarks_tasks.py:819`); a test module that imports the name itself
and calls it misses the patch the same way, but test modules are not read as importers; `from m import *` copies and
names read through `sys.modules` or a dotted string are not seen.

**Overlap:** none. No linter resolves patch targets; Ruff's PT family (ported in the `python` pack) has no such
check, and PT008 is about `lambda` as the patch's `new`.

**Sources:** unittest.mock, ["Where to patch"](https://docs.python.org/3/library/unittest.mock.html#where-to-patch)
("patch where an object is looked up, which is not necessarily the same place as where it is defined"); Ned
Batchelder, ["Why your mock doesn't work"](https://nedbatchelder.com/blog/201908/why_your_mock_doesnt_work.html)
(`from mod import val` is an assignment).

**Corpus:** 14 matches in 3 of the 20 repositories, 14/14 real. Re-measured after this pack's last changes on the 13
repositories under 1,000 `.py` files: `freqtrade` 1 (`tests/rpc/test_rpc_emc.py:298` patches
`freqtrade.rpc.api_server.ws.channel.create_channel`, which `external_message_consumer.py` imports by name), the
other 12 none. Not re-run (1,000 files or more; the independent review's reading, all real): `apache/superset` 8
(`tests/unit_tests/commands/databases/oauth2_test.py:78` patches `superset.utils.oauth2.decode_oauth2_state` beside a
correct patch of the importer), `saleor/saleor` 5 (`saleor/warehouse/tests/test_stock_management.py:837`, `:1249`,
`:1270`: a vacuous `assert_not_called()` on the back-in-stock webhook; `saleor/plugins/webhook/tests/test_webhook.py:1962`;
`saleor/graphql/webhook/tests/mutations/test_webhook_trigger.py:130`). The `create=True` / `raising=False` change
adds no match on the re-measured repositories.

**On #1120's engine (benchmark).** Findings unchanged from the baseline; no new matches.

### `pytest-practice-patch-decorator-order`

Rerail's own rule, not a port. Stacked `@mock.patch(...)` / `@mock.patch.object(...)` decorators pass their mocks
bottom-up: the decorator nearest the `def` gives the first argument. A test whose mock parameters are named after the
targets in top-down order gives each parameter another target's mock, so its set-ups go to the wrong mock and its
asserts check the wrong one, and the test passes without testing anything.

```python
@mock.patch("shop.tasks.cache")
@mock.patch("shop.tasks.statsd")
def test_cache_miss(self, celery_cache, celery_statsd):   # reported: celery_cache holds the statsd mock
    celery_cache.get.return_value = None                   # sets up statsd, not the cache
```

It matches a test (a function or method `test*` in test code, as `pt_test` reads it) with two or more decorators that
pass a mock: `unittest.mock.patch` (also the `mock` package), `patch.object`, without a replacement (`new`, or the
second positional argument); `new_callable` and `autospec` still pass one. Each such decorator's target name is the
last dotted part of the patch string (`target=` included), or `patch.object`'s attribute. Target and parameter names
are compared lower-cased with every underscore removed, so `mock_exists` matches `os.path.exists`, `mockExists` and
`exists_mock` do too, `mock_assert_true` matches `assertTrue` and `mock_email_client` matches `EmailClient`. The first
N positional parameters after `self`/`cls` (N mocks) are read: the rule reports when every parameter's name contains
its top-down target and one does not contain its bottom-up target. It reports at the first such parameter, saying
which target's mock it really receives, and asks for the parameters in bottom-up order and a rerun of the test (its
asserts were checking the wrong mock, so it may now fail).

It leaves alone: bottom-up names; names that follow neither order (`m1, m2`); two targets with the same name
(`shop.mail.send` and `shop.sms.send`); a parameter whose name contains both of its candidate targets (`mock_user`,
`mock_user_email` over `user` and `user_email`); a single mock; fewer positional parameters than mocks (`*mocks`);
marks, `patch.dict`, `patch.multiple` and patches with `new` between the others (skipped: only the mock-passing
patches count, in their order); a target given as a variable; parameters after the mocks (fixtures); defs that are not
tests, and `test*` defs outside test code; `patch` names that do not resolve to `unittest.mock` or `mock`.

**Gaps:** patches on a test class (their mocks follow the method's own and are not read); `patch.multiple` with
`DEFAULT`; a swap hidden by a parameter that matches both targets (`mock_send`, `mock_send_email`); names matched by
substring, so a short target (`get`, `id`) can match a parameter by accident, which only reports when that accident
also lines up with the top-down order.

**Overlap:** none. Ruff's flake8-pytest-style (PT), PGH005 and B003, pylint and flake8 have no check on the order of
patch parameters.

**Sources:**
- Python docs, [unittest.mock: Nesting patch decorators](https://docs.python.org/3/library/unittest.mock.html#nesting-patch-decorators):
  "When you nest patch decorators the mocks are passed in to the decorated function in the same order they applied
  (the normal Python order that decorators are applied). This means from the bottom up".
- Ned Batchelder, [Why your mock still doesn't work](https://nedbatchelder.com/blog/202202/why_your_mock_still_doesnt_work.html):
  the stacked-decorator mix-up, whose asserts on the wrong mock still pass.
- Stack Overflow, [Mock patches appearing in the wrong order?](https://stackoverflow.com/questions/47042196/mock-patches-appearing-in-the-wrong-order).

**Corpus:** 4 matches in 2 of the 20 repositories, 4/4 real, all in repositories of 1,000 files or more and not re-run
(the independent review's reading); the 13 re-measured repositories under 1,000 files have none, before and after
the underscore-free comparison. An independent `ast` scan of the corpus (2,558 tests with two or more mock-passing
patches) found the same 4 and none more with underscores removed.

- `src/olympia/amo/tests/test_celery.py:133` (addons-server): `@mock.patch('olympia.amo.celery.cache')
  @mock.patch('olympia.amo.celery.statsd') def test_handle_cache_miss_for_stats(self, celery_cache, celery_statsd)`:
  the cache-miss set-up `celery_cache.get.return_value = None` goes to the statsd mock, and
  `assert not celery_statsd.timing.called` checks the cache mock, so the assert can never fail.
- `src/olympia/amo/tests/test_monitor.py:70` (addons-server): `@patch('os.path.exists') @patch('os.access') def
  test_path(self, mock_exists, mock_access)`: swapped names; the body does not read them yet.
- `saleor/payment/gateways/stripe/tests/test_webhooks.py:1075` and `:1315` (saleor): the `order_voided` /
  `order_refunded` spies swapped; both asserts compare `.called` with the same expectation, so they pass only because
  the two functions are called together.

**On #1120's engine (benchmark).** Findings unchanged from the baseline; no new matches.
