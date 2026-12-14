# Rerail rule pack: Django, candidates

Rules of Rerail's own for Django that left the pack on 2026-11-30, when the pack stopped shipping a rule below the
release bar, and have not passed it since. Nothing here is published or listed in `pack.json`; the pack's
[README](../README.md) covers the rules it ships, [NOTES-django.md](../NOTES-django.md) how the first batch was chosen,
[NOTES-django-stack.md](../NOTES-django-stack.md) the later one and [REVIEW-django-stack.md](../REVIEW-django-stack.md)
the later batch's independent review.

| Path | What |
|---|---|
| `rules/<id>.rerail` | A candidate practice rule, as it was when it left the pack; its `.test cases exactly` reads `../../upstream/django-practice/authored/<id>/` (pack test data in S3, `npm run fixtures:pull -- --pack django`), so `rerail rules test candidates/rules/<id>.rerail` runs its cases from here |
| [`rules/lib/django.rerail`](rules/lib/django.rerail) | A copy of the pack's [`lib/django`](../rules/lib/django.rerail), kept identical to it: a rule includes only files beside it |
| [`rules/lib/django_tests.rerail`](rules/lib/django_tests.rerail) | `lib/django_tests`, test code under Django's runner and pytest: tests, fixtures and set-up hooks, the helpers they call, fixture lookup through conftest.py, active patches, and the changes to state and the code that undoes them. Only settings-in-test reads it |

## Candidates

A rule ships, and starts on, only when more than 90% of its judged matches on apps it was not tuned or fixed on are
real, with at least 5 such matches in at least 2 apps; under that floor, only when no false match of it is known. Two
batches of the pack's rules fell below it:

- Seven of its first 27 rules, written and measured on the 31 apps of the pack's corpus
  ([README.md](../README.md#the-corpus)), then judged match by match on the benchmark's other repositories
  (`bench/judge/<rule>.tsv` under `~/rerail-bench/python-arch/`). Five shipped on, in Steer; get-handler-writes and
  host-header-without-get-host shipped in Log and off.
- Five of the seven later rules, written and tuned on the 10 Django repositories of the pack's second corpus
  (linkding, healthchecks, paperless-ngx, label-studio, plane, InvenTree, pretix, addons-server, DefectDojo, saleor),
  then run on #1120's engine over the benchmark's repositories. Each had at least 5 judged benchmark matches in at
  least 2 apps and fell below 90% there. They shipped in Log and off.

Each now keeps the mode its rule file sets; its `pack.json` entry (title, mode, `on`, examples) is in git history and
goes back with it.

| Rule | Mode (rule file) | Catches | Tuning corpus | Unseen apps (benchmark) |
|---|---|---|---|---|
| `django-practice-bulk-write-skips-hooks` | Steer | a queryset bulk write on a model whose save()/delete() override or pre/post_save receiver it skips | 31 apps: 340 (20), 89 of 89 read real (a spread sample) | 21 of 30 judged real (70%, 7 apps) |
| `django-practice-read-modify-write` | Steer | a numeric field read into Python, changed and saved back instead of updated with `F()` | 31 apps: 18 (8), 18 real (100%) | 1 of 2 judged real (2 apps) |
| `django-practice-get-or-create-needs-unique` | Steer | `get_or_create()`/`update_or_create()` whose lookup no unique field or constraint covers | 31 apps: 92 (19), 82 of 82 read real (a spread sample) | 3 of 5 judged real (60%, 3 apps) |
| `django-practice-enqueue-on-commit` | Steer | a task enqueued or a mail sent inside `transaction.atomic` | 31 apps: 30 (6), 30 real (100%) | 1 of 3 judged real (2 apps) |
| `django-practice-get-handler-writes` | Log | a GET/HEAD handler that writes rows, itself or through what it calls | 31 apps: 122 (12), 61 of 85 read real (72%) | 3 of 3 judged real (1 app) |
| `django-practice-host-header-without-get-host` | Log | the Host or X-Forwarded-Host header read directly instead of `request.get_host()` | 31 apps: 12 (5), 10 real (83%) | 1 of 2 judged real (2 apps) |
| `django-practice-async-request-user` | Steer | `request.user` read inside `async def` instead of `await request.auser()` | 31 apps: 45 (1), 45 real (100%) | 0 of 11 judged real (1 app) |
| `django-practice-settings-env-fails-open` | Steer | DEBUG, ALLOWED_HOSTS or SECRET_KEY that falls back to an insecure value when its environment variable is unset | 10 apps: 6 (5), 6 real (100%) | 6 (6), 4 real (67%) |
| `django-practice-addfield-default-runs-once` | Steer | an AddField on an existing table whose generated or unique default every existing row shares | 10 apps: 6 (2), 6 real (100%) | 17 (4), 8 real (47%) |
| `django-practice-runpython-with-schema-change` | Log | a RunPython that writes rows in the same migration transaction as a schema change to that table | 10 apps: 89 (7), 65 real (73%) | 65 (9), 25 of 30 sampled real (83%) |
| `django-practice-alterfield-rewrites-table` | Log | an AlterField whose column type change makes PostgreSQL rewrite an existing table | 10 apps: 172 (7), 129 real (75%) | 87 (6), 22 of 30 sampled real (73%) |
| `django-practice-settings-in-test` | Steer | a test that writes `django.conf.settings` directly, outside `override_settings`, `self.settings()` or pytest-django's `settings` fixture, and nothing undoes it | 10 apps: 24 (4), 19 real (79%) | 16 (6), 8 real (50%) |

Matches are the engine's findings, with the number of apps in parentheses; each rule's details below list the matches
read and how "real" is judged for it. Beyond the numbers:

- bulk-write-skips-hooks' 9 false benchmark matches are writes that already do the skipped hook's work, rows whose
  `save()` never calls `super().save()` (saving them one by one, as advised, would write nothing), and receivers that
  act only on creation, which an update never triggers.
- get-or-create-needs-unique's 2 false ones are lookups the advised unique constraint would break or need not guard: a
  table that holds several rows per lookup on purpose (wger's repeatable trophies) and a lookup already serialized by
  a row lock (django-shop's baskets).
- enqueue-on-commit's and read-modify-write's single false matches are deliberate: a dispatch kept inside atomic so a
  failed enqueue rolls back its row (django-shop), and a counter only one task writes (escriptorium).
- async-request-user and host-header-without-get-host read FastAPI/Starlette handlers as Django views (khoj): a
  Starlette request has neither `auser()` nor `get_host()`.
- get-handler-writes' unseen matches are all real, but too few, and 24 of its 85 corpus matches read could not be
  shown to write: late-bound calls lead to writes a given request never makes.
- settings-env-fails-open's two false benchmark matches are a literal `DEBUG = True` with no environment read, one of
  them in a development module whose name the rule does not know.
- addfield-default-runs-once's 9 false benchmark matches are one shape: a backfill through a project helper that takes
  the historical model as an argument, which the rule does not follow.
- runpython-with-schema-change and alterfield-rewrites-table cannot see a table's size: their misses are backfills and
  rewrites of configuration tables that hold a few rows, and a self-hosted product that migrates with the application
  stopped pays upgrade time for what they report, not an outage.
- settings-in-test's 8 false benchmark matches are all plain writes under an autouse fixture's pytest-django
  `settings` override, which drops them at teardown.

## Django REST framework candidates

Rules of Rerail's own for Django REST framework that left the `drf` pack on 2026-11-30 and have not passed the bar since.
Nothing here is published or listed in `pack.json`; the pack's [README](../README.md) covers the rules it ships, and
[NOTES-drf.md](../NOTES-drf.md) the sources and verdicts for every rule, candidates included.

| Path | What |
|---|---|
| `rules/<id>.rerail` | A candidate rule, as it was when it left the pack; its `.fixture` lines read its cases from the pack's test data, `../../upstream/drf-practice/authored/<id>/`, so `rerail rules test candidates/rules/<id>.rerail` runs its cases from here |
| [`rules/lib/drf.rerail`](rules/lib/drf.rerail) | A copy of the pack's [`lib/drf`](../rules/lib/drf.rerail), which the DRF candidates include beside `lib/django`: a rule includes only files beside it. It is the shipped file, unchanged below a two-line header; keep them identical |

A rule ships, and starts on, only when more than 90% of its judged matches on apps it was not tuned or fixed on are
real, with at least 5 such matches judged in at least 2 apps; under that floor it ships only when no false match of it
is known anywhere, on unseen apps or the tuning corpus. The rules were tuned on the corpus repositories each rule's
details name (`~/rerail-bench/python-arch/corpus`, commits from `MANIFEST.tsv`) and then run, on #1120's engine, on
the benchmark's other repositories, which nobody used to write or tune them. Both rules below shipped off, in `log`,
until 2026-11-30, when the pack stopped shipping a rule under the bar. Each keeps the mode its rule file sets; its
`pack.json` entry (title, dimensions, examples) is in git history, in `packs/drf/pack.json`, and goes back with it.

| Rule | Mode | Catches | Corpus (tuning) | Benchmark (unseen apps) |
|---|---|---|---|---|
| `drf-practice-serializer-exposes-secret-field` | Log | a ModelSerializer that returns a password, token or API key | 15 (6), 7 real (47%) | 0 |
| `drf-practice-list-without-pagination` | Log | a list endpoint with no pagination, or a pagination class with no page size | 31 (4), 7 real (23%) | 15 (1), 1 real (7%) |

Matches are the engine's findings, with the number of apps in parentheses; each rule's details below list the corpus
matches read, with their verdicts.

## Rule details

What each candidate matches beyond its one-line description: exact matching, edge cases and gaps, with its sources and
corpus numbers. Each moves to the pack's README when the rule ships.

### `django-practice-bulk-write-skips-hooks`

**Left the pack on 2026-11-30:** on the benchmark's apps, which it was not tuned on, 21 of its 30 judged matches
were real (70%, 7 apps), below the 90% bar; on the 31-app corpus, 89 of 89 read (a spread sample of 340). The false
ones: the write already does the skipped hook's work (Tandoor's search-vector updates), the advised one-by-one save
would lose data (khoj's `Entry.save()` never calls `super().save()`), or the skipped receiver acts only on creation
(lookit's `add_researcher_to_labs`).

Rerail's own rule, not a port. It matches a queryset bulk write, `update()`, `bulk_create()` or `bulk_update()`, on a
chain that starts at `M.objects` (or `_default_manager`, `_base_manager`), when M or a base class of M in the run
(abstract bases and mixins in other modules included) overrides `save()` with more than a bare base-class call, or a
`pre_save`/`post_save` receiver for `sender=M` is connected in any non-test file of the run
(`@receiver(sig, sender=M)`, sig maybe a list or tuple; `sig.connect(fn, sender=M)`); and a queryset `delete()` when M
or a base overrides `delete()` (a bulk delete still sends pre_delete/post_delete). Signals and senders resolve through
imports to `django.db.models.signals`. The message names every hook the write skips, with its path and line, and says
to do their work at the call site or save the objects one by one, with `F()` for a counter.

It leaves alone: an `update()` whose every value is `F("x") ± n` on its own field x, an atomic counter bump, the write
Django documents for counters and `django-practice-read-modify-write` recommends (pretix `orders.py`, zulip
`stream_subscription.py`); an override whose body, docstring aside, is only `super().save(…)` or the old style
`models.Model.save(self, …)`; a write inside M's own save()/delete() or inside one of M's receivers, decorated or
named by `.connect(fn, …)` (they write in bulk on purpose, to avoid recursion); migrations; test code.

**Gaps:** querysets not rooted at a manager name (related managers, custom manager names, `self.get_queryset()`, a
queryset held in a variable); string senders (`sender="app.Model"`); hooks in base classes outside the run; a counter
bump wrapped in a function (pretix `Greatest(0, F('redeemed') - usage_count)` is reported); a counter bump whose
model's hooks do depend on that counter is left alone. Many matches are deliberate (comments such as "QuerySet.update()
bypasses Django signals — intentional"); they hold the pattern. Examples: sissbruecker/linkding
`bookmarks/services/bookmarks.py` (`Bookmark…update()` skips Bookmark.save(), which recomputes `url_normalized`),
pretix/pretix `src/pretix/base/models/event.py` (`Checkin…delete()` skips Checkin.delete(), which touches the order and
the check-in list), zulip/zulip `zerver/lib/alert_words.py` (`AlertWord…bulk_create()` skips the post_save receiver
`flush_alert_word`), ansible/awx `awx/main/scheduler/task_manager.py` (`bulk_update()` skips
CreatedModifiedModel.save(), which maintains `modified`). By method: update 177, bulk_create 109, bulk_update 40,
delete 14. The precision is from a spread sample of 89 matches, 4-5 per repository, every repository represented.

**Sources:**
- Django docs, [Overriding predefined model methods](https://docs.djangoproject.com/en/5.2/topics/db/models/#overriding-predefined-model-methods): "Note that the delete() method for an object is not necessarily called when deleting objects in bulk using a QuerySet or as a result of a cascading delete. To ensure customized delete logic gets executed, you can use pre_delete and/or post_delete signals. Unfortunately, there isn’t a workaround when creating or updating objects in bulk, since none of save(), pre_save, and post_save are called."
- Django docs, [QuerySet API reference](https://docs.djangoproject.com/en/5.2/ref/models/querysets/): bulk_create: "The model’s save() method will not be called, and the pre_save and post_save signals will not be sent."; update(): "Finally, realize that update() does an update at the SQL level and, thus, does not call any save() methods on your models, nor does it emit the pre_save or post_save signals (which are a consequence of calling Model.save())."; delete(): "The delete() method does a bulk delete and does not call any delete() methods on your models. It does, however, emit the pre_delete and post_delete signals for all deleted objects (including cascaded deletions)."
- djangoproject.in, [Django bulk_create and bulk_update: Performance and the …](https://djangoproject.in/blog/django-bulk-operations): "But bulk_create bypasses Django's save machinery entirely: no pre_save , no post_save , no auto_now update for existing rows. If your application depends on those signals for correctness — not just performance — bulk_create introduces silent data inconsistency."
- Stack Overflow, [How can i use signals in django bulk create](https://stackoverflow.com/a/30632974), accepted answer: "As mentioned bulk_create does not trigger these signals"

### `django-practice-read-modify-write`

**Left the pack on 2026-11-30:** on the benchmark's apps, which it was not tuned on, 1 of its 2 judged matches was
real (2 apps): under the 5-match floor, with a false match known (escriptorium's import progress counter, which one
task writes at a time); on the 31-app corpus, 18 of 18.

Rerail's own rule, not a port. In one function (outside test code), it matches `o.x += n`, `o.x -= n`,
`o.x = o.x ± n` or `o.x = n + o.x`, followed later in the same function (not a nested def) by `o.save(...)`, where o
is a plain name, x is a numeric field (IntegerField and its small, big and positive variants, DecimalField,
FloatField, DurationField) that o's model declares in its body or in a base class of the run, and o's model is
known: `self` in a method of model M; or o bound in the function by `M.objects….get()/first()/last()/latest()/
earliest()`, `o, created = M.objects….get_or_create(...)` (or update_or_create), `get_object_or_404(M or
M.objects…, ...)`, or `for o in M.objects…:`, M resolved across files. The message offers both F() forms:
`o.x = F("x") + n` before save(), which still runs save() and its signals, and
`M.objects.filter(pk=o.pk).update(x=F("x") + n)`, which skips them (`django-practice-bulk-write-skips-hooks` leaves
such a counter update alone); or a row lock with select_for_update() inside transaction.atomic().

It leaves alone: a function that calls `select_for_update()` anywhere; `o.x = F("x") + n`; a new instance
(`o = M(...)`), which is inserted, not updated; a non-numeric field (`a.title = a.title + "!"`); a change with no
later save() of the same name; test code.

**Gaps:** o as an attribute chain (`self.object.hits += 1` in a DetailView); a parameter whose model only callers
know; a save() in a helper; a row the caller locks: a model method is reported even when every caller holds
select_for_update(), since the method itself holds the pattern (14 of the 18 matches are model methods). Examples:
django-oscar/django-oscar `src/oscar/apps/voucher/abstract_models.py` (`self.num_orders += 1; self.save()`),
healthchecks/healthchecks `hc/api/models.py` (token bucket `obj.tokens -= …`, under the file's own comment "Race
condition: two concurrent authorize calls can overwrite each other's changes"), allegro/ralph
`src/ralph/accessories/models.py` (after get_or_create), openedx/edx-platform
`common/djangoapps/student/models/user.py` (login failure counter), inventree/InvenTree
`src/backend/InvenTree/stock/models.py` (stock quantity). pretix and saleor, which lock with select_for_update(), have
no match.

**Sources:**
- Django docs, [Avoiding race conditions using F()](https://docs.djangoproject.com/en/stable/ref/models/expressions/#avoiding-race-conditions-using-f): "If two Python threads execute the code in the first example above, one thread could retrieve, increment, and save a field's value after the other has retrieved it from the database. The value that the second thread saves will be based on the original value; the work of the first thread will be lost."
- freeCodeCamp, [How to Prevent Race Conditions in Django](https://www.freecodecamp.org/news/how-to-prevent-race-conditions-in-django): "Imagine two requests try to increase a post’s view count from 100. Both read 100 before either saves a change. Each adds one and writes 101. The counter should have reached 102, so one update disappears. This is a lost update, …".

### `django-practice-get-or-create-needs-unique`

**Left the pack on 2026-11-30:** on the benchmark's apps, which it was not tuned on, 3 of its 5 judged matches were
real (60%, 3 apps), below the 90% bar; on the 31-app corpus, 82 of 82 read (a spread sample of 92). The false ones:
django-shop's basket lookup already runs under a lock on the session row, and wger's repeatable trophies hold several
rows per lookup on purpose, so the advised unique constraint would break them.

Rerail's own rule, not a port. It matches `M.objects.get_or_create(...)` or `update_or_create(...)` (also after
`.all()`, `.using()` or `.select_for_update()`, and `cls.objects…` in a method of a model whose own Meta is not
abstract), outside test code, where M is a model class of the run, every lookup keyword (all but `defaults` and
`create_defaults`) names a field M declares in its body or a base class of the run (`x_id` read as relation x), and
the database keeps none of them unique: no lookup is `pk` or `id`, a OneToOneField, or a field with `unique=` or
`primary_key=` other than False, and no `unique_together` group (flat or nested) or `UniqueConstraint(fields=[...])`
without a condition lies within the lookup. M's Meta options are read as Django inherits them: M's own Meta; an
abstract base's when M declares no Meta or its Meta subclasses the base's (`class Meta(Base.Meta)`); and a concrete
base's (multi-table inheritance or a proxy: that table's constraints hold for M's rows too). The message names the
lookup and suggests the UniqueConstraint to add.

It leaves alone, as unknown: a `__` lookup or any keyword that is not a field the run declares (a field from a base
outside the run such as AbstractUser.username), `**kwargs`, a positional Q; a conditional UniqueConstraint within
the lookup (the row may meet the condition: Weblate's MachineryExclusion, Mathesar's Server); a Meta whose
unique_together or constraints are not literal lists, an expression UniqueConstraint (`Lower("name")`), `fields=`
not a literal; an unmanaged model (`managed = False`: its table and indexes are made outside Django); a manager the
model sets itself whose class, queryset class (`as_manager()`, `from_queryset()`) or the class its `get_queryset()`
returns overrides the method in the run (Read the Docs' BuildConfigManager turns `get_or_create(data=...)` into a
lookup on a unique `data_hash`). Related managers (`author.book_set.get_or_create(...)`) and querysets after
`filter()`/`exclude()` are not followed.

**Gaps:** related managers and custom manager names; uniqueness added only in a migration (RunSQL, an AddConstraint
not mirrored in Meta) or enforced only by `validate_unique()` (nautobot Device names) is not read, so such a call is
reported. Many matches are in management commands and data generators; they hold the pattern. Examples:
django/djangoproject.com `fundraising/views.py` (the model says `# TODO: Make this unique.`), DefectDojo/django-DefectDojo
`dojo/finding/ui/views.py` (catches MultipleObjectsReturned right after), LibrePhotos/librephotos
`apps/backend/api/models/cluster.py` (same), goauthentik/authentik `authentik/sources/telegram/api/source.py`,
openedx/edx-platform `common/djangoapps/student/models/user.py`. Borderline but real: taigaio/taiga-back Points looked
up by (project, value) under unique (project, name), whose IntegrityError path re-gets the row. The precision is from
a spread sample of 82 matches, every repository represented, each checked against its model's fields and Meta.

**Sources:**
- Django docs, [get_or_create()](https://docs.djangoproject.com/en/stable/ref/models/querysets/#get-or-create): "This method is atomic assuming that the database enforces uniqueness of the keyword arguments (see unique or unique_together). If the fields used in the keyword arguments do not have a uniqueness constraint, concurrent calls to this method may result in multiple rows with the same parameters being inserted."
- BaoDev.studio, [Django get_or_create: the race condition nobody expects](https://baodev.studio/blog/django-get-or-create-race-condition): "get_or_create is SELECT-then-INSERT with a gap, not atomic on its own. Under concurrency both callers miss the get and both insert. A DB UniqueConstraint on the lookup fields is the real fix; the method's error handling is built to rely on it." and "update_or_create carries the same risk."

### `django-practice-enqueue-on-commit`

**Left the pack on 2026-11-30:** on the benchmark's apps, which it was not tuned on, 1 of its 3 judged matches was
real (2 apps): under the 5-match floor, with a false match known (django-shop sends two `.delay()` calls inside atomic
on purpose, so a failed enqueue rolls back the code it sends); on the 31-app corpus, 30 of 30.

Rerail's own rule, not a port. It matches, inside an atomic region (a `with transaction.atomic():` body or an
`@transaction.atomic` function, or the body of a `with` whose item calls a function whose name contains `atomic`, e.g.
Saleor's `traced_atomic_transaction()`; no nested def, lambda or class in between): `<x>.delay(...)`,
`<x>.apply_async(...)`, `<x>.send_task(...)`, `<x>.enqueue(...)`/`<x>.aenqueue(...)` (Django 6 tasks; also
`task.using(...).enqueue`), django-q `async_task(...)`, `django.core.mail.send_mail`/`send_mass_mail`/`mail_admins`/
`mail_managers`, and `.send()` on an `EmailMessage`/`EmailMultiAlternatives` built inline or bound to a name in the
same function. The message names the call. A task method needs a receiver that can be a task: a name an import
binds and `sym_of` resolves, or an attribute of one, other than a plain undecorated function of the run, or a call on
one (`t.s(...)`, `t.using(...)`).

It leaves alone: what a `transaction.on_commit(...)` argument defers (`partial(...)`, a lambda, `task.s(...).delay`;
a call written as the argument itself, `on_commit(task.delay(1))`, runs at once and is reported);
`.delay_on_commit()`/`apply_async_on_commit()`; calls after the atomic block; nested defs; signal `.send(...)`; test
files; and tasks that already wait for the commit: a task declared `@app.task(base=X)` where X's own or inherited
`apply_async`/`delay` calls `transaction.on_commit` (pretix's `TransactionAwareTask`,
`TransactionAwareProfiledEventTask`), and every `.delay`/`.apply_async` in a run whose app is
`Celery(..., task_cls=X)` for such an X (mozilla/addons-server's `AMOTask`). Also left alone: calls in an except
handler whose every path re-raises (the block rolls back, so an on_commit callback would never run: a failure mail
belongs there); `r = t.apply_async(...)` / `r = t.delay(...)` whose result the function reads afterwards (Weblate
`weblate/trans/views/create.py`, which stores `task.id` for a progress page: on_commit returns nothing, so the call
cannot simply move); `.delay()` on a parameter or local (`client.delay(2.0)`). Cache writes and HTTP calls inside
atomic are not matched ([NOTES-django.md](../NOTES-django.md)).

**Gaps:** `ATOMIC_REQUESTS` (`django-practice-dispatch-in-atomic-request` takes those views) and a caller's atomic
(the saleor#18906 source below: the atomic wraps the whole `perform_mutation`); signal receivers that run inside
`save()`; tasks called through helpers; a task kept in a local before `.delay()`; `task_cls` given as a string
(`Celery("saleor", task_cls="saleor.core.tasks:RestrictWriterDBTask")` is not resolved; there it would not matter, as
that class does not defer). Harmless in context: saleor/saleor
`saleor/webhook/transport/asynchronous/transport.py` (the atomic is
`transaction.atomic(using=<replica>, savepoint=False)`, a read-only snapshot on a replica, so there is nothing to
commit first) and ansible/awx `awx/main/models/inventory.py` (`delete_inventory.delay` comes from
`dispatcherd.publish.task`, not Celery; whether its broker waits for the commit is not visible from the repo). The
rest: WeblateOrg/weblate (5, `@transaction.atomic` views and `billing/tasks.py`; its `OriginTask` offers
`delay_on_commit` but these calls do not use it), makeplane/plane (2, batch reschedules inside
`with transaction.atomic()`), mozilla/pontoon (2), pretix/pretix (16: `tickets.invalidate_cache` on `EventTask`,
`send_webhook` on `ProfiledTask`, scheduled exports; none of these task classes defers), saleor/saleor (3 inside
`traced_atomic_transaction()`).

**Sources:**
- Django docs, [Performing actions after commit](https://docs.djangoproject.com/en/5.2/topics/db/transactions/#performing-actions-after-commit): "Sometimes you need to perform an action related to the current database transaction, but only if the transaction successfully commits. Examples might include a background task, an email notification, or a cache invalidation."
- Django 6.0 docs, [Tasks](https://docs.djangoproject.com/en/6.0/topics/tasks/) (Transactions): "When using a transaction, without waiting for it to commit, workers could start to process a Task which uses objects it can't access yet."
- Celery docs, [First steps with Django](https://docs.celeryq.dev/en/stable/django/first-steps-with-django.html): "A common pitfall with Django is triggering a task immediately and not wait until the end of the database transaction, which means that the Celery task may run before all changes are persisted to the database."
- Simon Charette (core), [django#18627](https://github.com/django/django/pull/18627#discussion_r2353820975): "encourage usage of `transaction.on_commit(partial(tasks.enqueue, ...), alias)` instead of providing `ENQUEUE_ON_COMMIT` at first?"
- korycins, [saleor#18906](https://github.com/saleor/saleor/pull/18906#discussion_r2894325732): "You're inside transaction here. This needs to be called as `on_commit` action. (till end of the transaction block, created for the whole `perform_mutation`, your changes are isolated and not visible by other queries.)"
- Adam Johnson, [Common Celery issues on Django projects](https://adamj.eu/tech/2020/02/03/common-celery-issues-on-django-projects/): "If you enqueue a task from within a database transaction, it might execute before the database commits the transaction. … The solution is to enqueue your tasks after the transaction commits, using Django's transaction.on_commit."

### `django-practice-get-handler-writes`

**Left the pack on 2026-11-30:** on the benchmark's apps, which it was not tuned on, 3 of its 3 judged matches were
real (Tandoor, 1 app): under the 5-match floor, and a false match is known, since 24 of the 85 read on the 31-app
corpus could not be shown to write (61 real, 72%). It shipped off.

Rerail's own rule, not a port. The handlers it reads, outside test code: for each view class K (Django's View and
generic views, DRF views and viewsets, through the run's classes), the method K resolves `get` or `head` to, its own
or inherited, and for a DRF class (a `rest_framework` base, or a vendored copy's `ViewSetMixin` such as taiga's
`taiga.base.api`) also `list` and `retrieve`; and a function decorated `@require_GET`, `@require_safe`,
`@require_http_methods([...])` or DRF's `@api_view([...])` listing only GET, HEAD or OPTIONS (any case), or a bare
`@api_view()`. It matches such a handler when it, or a function it reaches through the call graph (python/calls,
across files), runs a QuerySet write (`create`, `update`, `delete`, `get_or_create`, `update_or_create`,
`bulk_create`, `bulk_update`, or their async twins) or `save()`/`delete()` on a model instance: `self` in a model
method, a name bound to `M(...)`, to a fetch (`M.objects….get()/first()/…`, `get_object_or_404(M, …)`), to
`self.get_object()` in a view class with `model = M` or `queryset = M.objects…`, a for-loop target over
`M.objects…`, or a receiver the type program proves is a model; where the call graph has no target for `obj.m()` on
such an instance, it runs M's method m. `self.m()` in K's methods goes to what K resolves m to, so a base view's get
is judged with the overrides of the class that inherits it. One finding per handler, naming one write: at the def for
a view's own method or a function view, at `class K` when K inherits the handler and only K's overrides make it
write.

It leaves alone: handlers of unsafe methods (`post`, `@require_POST`, `@require_http_methods(["GET", "POST"])`);
`list`/`retrieve` on a plain Django View, which never routes to them; a `get` on a class that is not a view; test
code.

**Gaps:** writes through related managers (`obj.tags.add`), custom managers, `form.save()` or raw SQL; handlers chosen
by URLconf or `http_method_names`; calls the call graph cannot resolve; views whose base only a two-dot relative
import names (`from .. import BaseAPIView`, makeplane/plane: [ENGINE-BUGS.md](../ENGINE-BUGS.md) #4). A call resolved
late-bound, to whichever class runs at run time, may lead to a write this request never runs: goauthentik/authentik's
flow views reach every flow stage's writes through `plan.to_redirect()` and `executor.stage_ok()`/`stage_invalid()`
(18 of its 41 matches are unclear for that reason, e.g. `authentik/sources/telegram/views.py`,
`authentik/stages/consent/stage.py`). The write the message names is any one of those reachable, not the nearest:
zulip/zulip `zerver/views/auth.py` (`api_get_server_settings`) names a push-device registration reached through its
queue workers, while its real write is `process_client`'s lazy `get_client` row. Real examples: python-discord/site
`pydis_site/apps/home/views.py` (`get` refreshes cached repository metadata with bulk_create), taigaio/taiga-back
`taiga/projects/settings/api.py` (`list` lazily creates per-user settings), archesproject/arches
`arches/app/views/api/search.py` (`get` saves a SearchExportHistory row), inventree/InvenTree
`src/backend/InvenTree/users/api.py` (`get` deletes and creates an API token), WeblateOrg/weblate
`weblate/accounts/views.py` (an AuditLog row on viewing recovery codes; a TOTP device on GET), openedx/edx-platform
`lms/djangoapps/user_tours/v1/views.py` (bulk_create on GET) and its lazy writes on read: anonymous user ids, cohort
assignment, course grades, user activity (59 matches). The precision is from 85 matches read: all 63 outside
openedx/edx-platform and a random 22 of its 59, every repository represented; the 24 not counted are unclear, not
wrong. The 122 matches fall on 121 lines: taigaio/taiga-back `taiga/projects/notifications/api.py` reports one class for
both its inherited list and retrieve.

**Sources:**
- Django docs, [Cross Site Request Forgery protection](https://docs.djangoproject.com/en/stable/ref/csrf/): "The first defense against CSRF attacks is to ensure that GET requests (and other 'safe' methods, as defined by :rfc:`9110#section-9.2.1`) are side effect free." and "It deliberately ignores GET and QUERY requests (and other requests that are defined as 'safe' by :rfc:`9110#section-9.2.1`). These requests ought never to have any potentially dangerous side effects, and so a CSRF attack with a GET request ought to be harmless."
- RFC 9110, [§9.2.1 Safe Methods](https://www.rfc-editor.org/rfc/rfc9110#section-9.2.1): "Request methods are considered "safe" if their defined semantics are essentially read-only; i.e., the client does not request, and does not expect, any state change on the origin server as a result of applying a safe method to a target resource." The same section allows incidental effects: "most servers append request information to access log files at the completion of every response, regardless of the method, and that is considered safe".

Why Log: the handler-to-write chains go through the call graph, which follows late-bound calls to every class that
may run; in plugin-style code (authentik's flow stages, zulip's queue workers) that reaches writes a given request
never makes, and 24 of the 85 read could not be shown to write. Many real matches are deliberate lazy writes on read
(openedx's anonymous ids, cohort assignment and grade caching; read tracking in Misago; audit rows in Weblate), which
RFC 9110's allowance for incidental effects covers in spirit and a team may keep. The rule records where GET
handlers write.

Why it shipped off: 61 of the 85 read matches (72%) were real, below the 90% a rule needed to start on.

### `django-practice-host-header-without-get-host`

**Left the pack on 2026-11-30:** on the benchmark's apps, which it was not tuned on, 1 of its 2 judged matches was
real (2 apps): the false one reads the Host header of khoj's Starlette request, which has no `get_host()`; on the
31-app corpus, 10 of 12 (83%). It shipped off.

Rerail's own rule, not a port. It matches a load of `<x>.META["HTTP_HOST"]`, `<x>.META.get("HTTP_HOST")`,
`<x>.headers["host"]`, `<x>.headers.get("Host")` and the X-Forwarded-Host spellings (`HTTP_X_FORWARDED_HOST`,
`x-forwarded-host`, `x_forwarded_host`), the key a string literal in any case. django-upgrade's `headers` fixer
rewrites the META form to the headers form, so both are matched.

It leaves alone: stores and `del` (`request.META["HTTP_HOST"] = ...`, test and RequestFactory setup); reads in the
arguments of a logger call (`<…log…>.warning/info/error/…(…)`), such as pretix `src/pretix/control/views/auth.py`
lines 140 and 177, which log the raw header in an origin-mismatch warning; test files.

**Gaps:** keys built dynamically; WSGI `environ["HTTP_HOST"]`; `"HTTP_HOST" in request.META` (only a presence test).
Not real: pretix `src/pretix/multidomain/middlewares.py:144` shows the raw X-Forwarded-Host on a 400 "unknown host"
page, and taiga-back `taiga/feedback/api.py:36` puts the raw header in a feedback email's metadata: both diagnostics.
Harmless in context but real: pretix `src/pretix/multidomain/middlewares.py:75,77`, which resolves custom domains
itself and raises DisallowedHost for unknown ones. Real: DefectDojo `dojo/reports/ui/views.py` (URL built from the
header), edx-platform `common/djangoapps/util/cache.py` (cache key), `lms/djangoapps/branding/views.py`,
`xmodule/util/xmodule_django.py`, Misago `misago/core/utils.py` (four reads in the referrer check).

**Sources:**
- Django docs, [Host header validation](https://docs.djangoproject.com/en/5.2/topics/security/#host-header-validation): "Django validates Host headers against the ALLOWED_HOSTS setting in the django.http.HttpRequest.get_host() method. This validation only applies via get_host(); if your code accesses the Host header directly from request.META you are bypassing this security protection."
- David Cramer (Sentry), [commit b5c36ac "Use request.get_host instead of HTTP_HOST"](https://github.com/getsentry/sentry/commit/b5c36accdb6448ecb9493ca4ae2a20fb3bef05b4): `member.get_dsn(request.META['HTTP_HOST'], …)` replaced by `member.get_dsn(request.get_host(), …)`.

Why Log: 2 of 12 matches are diagnostics that show the raw header on purpose (an error page, a feedback email), which
one file cannot tell from a host used to build links or keys; the message says to leave the raw read for logging or
diagnostics.

Why it shipped off: 10 of the 12 read matches (83%) were real, below the 90% a rule needed to start on.

### `django-practice-async-request-user`

**Left the pack on 2026-11-30:** on the benchmark's apps, which it was not tuned on, none of its 11 judged matches
was real (khoj, 1 app): khoj's FastAPI/Starlette handlers, read as Django views, where `request.user` is what
Starlette's AuthenticationMiddleware stored; on the 31-app corpus, 45 of 45 (all in Weblate).

Rerail's own rule, not a port. It matches, outside test code, a load of the attribute `user` on `request` or
`self.request`, and `getattr(request, "user", …)`, where `request` is a name whose lookup lands on a function
parameter named `request` (any position, so closures over an outer view's `request` count), and the read's nearest
def, lambda or class is an `async def`.

It leaves alone: files that import neither Django nor DRF (a Starlette or FastAPI `async def me(request)` handler is
not a Django view); `await request.auser()`; writes (`request.user = …` in middleware); reads inside a nested sync def
or lambda (code handed to `sync_to_async`); `request.user` passed whole as an argument of `sync_to_async(f)(…)` /
`database_sync_to_async(f)(…)`, where only the lazy object crosses into the thread; a `request` that is not a
parameter (a module global); test code.

**Gaps:** a request passed to a helper coroutine under another name (`req.user`); templates rendered from async views
that read `user`; `request.user` passed whole to an ordinary call (`await service.asearch(unit, request.user)`) is
matched although passing it does not evaluate the lazy object (the callee then uses it in async code, which is the
same problem one call later). All 45 matches are in WeblateOrg/weblate (`weblate/vcs/views.py`,
`weblate/accounts/views.py`, `weblate/screenshots/views.py`, …), whose own
`weblate.accounts.middleware.AuthenticationMiddleware` resolves the user in a thread
(`sync_to_async(self.prepare_request)`) and stores a loaded user in `request.user`, so these reads are harmless in
context; chained relations on it (`request.user.profile.watched`, `request.user.subscription_set`) still query
lazily. The message names this case.

**Sources:**
- Django docs, [Authentication in web requests](https://docs.djangoproject.com/en/5.2/topics/auth/default/#authentication-in-web-requests): "These provide a request.user attribute and a request.auser async method on every request which represents the current user." followed by "Or in an asynchronous view: `user = await request.auser()`".
- Django docs, [HttpRequest.auser()](https://docs.djangoproject.com/en/5.2/ref/request-response/#django.http.HttpRequest.auser): "This is similar to the user attribute but it works in async contexts."
- Carlton Gibson (former Django fellow), [Django Forum: Workaround for SynchronousOnlyOperation when using AuthenticationMiddleware](https://forum.djangoproject.com/t/workaround-for-synchronousonlyoperation-when-using-authenticationmiddleware/22889) (post #5): "I'm going to assume — but guessing — it's this issue that you're hitting: https://code.djangoproject.com/ticket/31920 Unwrapping request.user in an async view… So is there a workaround? — You can use one of the examples from the report (Cases 4 and 5 from the description there.)"

### `django-practice-settings-env-fails-open`

**Left the pack on 2026-11-30:** on the benchmark's new repositories, which it was not tuned on, 4 of its 6
matches were real (67%, in 6 apps), below the 90% bar; with the corpus, 10 of 12 (83%).

Rerail's own rule, not a port. It reports a module-level assignment in a Django settings module that reads `DEBUG`,
`ALLOWED_HOSTS` or `SECRET_KEY` from the environment and is insecure when the variable is unset: `DEBUG` true, `"*"`
in `ALLOWED_HOSTS`, or a literal (non-empty) `SECRET_KEY`. One deploy that forgets the variable then runs with debug
pages that show settings and source code, accepts any Host header (password-reset links can be poisoned), or signs
sessions, cookies and reset tokens with a key anyone can read in the repository (CWE-1188, initialization with an
insecure default). Each setting has its own message: DEBUG's asks for a bool read with a false fallback, turned on
only in development settings or `.env`; ALLOWED_HOSTS's for a fallback without `"*"`; SECRET_KEY's for a required
variable with no fallback. Each says to leave the code alone when only development loads the module.

An env read is a call of `os.environ.get` or `os.getenv`, of a django-environ `Env`/`FileAwareEnv` instance (`env(...)`,
`env.bool`, `env.str`, `env.int`, `env.list`, `env.tuple`; the instance may be built in another module), of
python-decouple's `config`, or of a def of the run whose body reads `os.environ`/`os.getenv`, directly or through the
defs it calls (resolved by name across files: healthchecks' `envbool`/`envsecret`, saleor's `get_bool_from_env`,
label-studio's `get_bool_env` → `get_env` and `get_env_list`, InvenTree's `get_setting`). Its fallback is the
default argument (`default=`, the second positional of `os.environ.get`/`os.getenv`/`config`/`env.bool`, the third
of `env(...)`/`env.list`); for a helper, the argument given for a parameter named like `default`/`fallback`, or one
the helper returns or passes on as an env read's default, and the parameter's own default when the call passes
none; for `env("X")` without a default, the `X=(type, default)` of the `Env(...)` schema; for
`os.getenv("X") or "literal"`, the literal.

`DEBUG` is evaluated rather than matched by shape: the rule computes the Python value the whole expression has when
the variable is unset, and reports it when that value is truthy, as Django's `if settings.DEBUG` sees it. A read
returns its fallback as written (`os.environ.get`, `os.getenv`, decouple without `cast=`, and django-environ, which
never parses a default) or `None` (`os.environ.get`/`os.getenv` without one); decouple with `cast=bool`, `int` or
`str` casts the fallback, as decouple does; a project helper is taken to parse its fallback as a bool. `bool()`,
`int()`, `str()`, `.lower()`, `.casefold()`, `.upper()`, `.strip()`, a str-to-bool converter (`strtobool` and
callees named like it), `==`, `!=`, `in`/`not in` a literal tuple, list or set, `is`/`is not None`, `not`, `and` and
`or` then follow Python's rules. So it reports `os.getenv("DEBUG", "False")` (a non-empty str is true),
`bool(os.environ.get("DEBUG", "False"))`, `os.environ.get("DJANGO_DEBUG") != "0"` (`None != "0"`),
`not os.getenv("DISABLE_DEBUG")`, `os.environ.get("APP_ENV", "development") == "development"` and
`envbool("DEBUG", "True")`, and leaves `int(os.environ.get("DEBUG", "0"))`, `os.getenv("DEBUG", "False") == "True"`,
`config("DEBUG", default="False", cast=bool)` and `strtobool(os.getenv("DEBUG", "no"))` alone. `ALLOWED_HOSTS` is open
when a read anywhere in its value falls back to `"*"` (alone or in a comma-separated string) or to a list holding
`"*"`.

Settings modules are files named `settings.py`, files under a `settings/` package, and modules that assign two or more
of `DEBUG`, `ALLOWED_HOSTS`, `SECRET_KEY`, `DATABASES`, `INSTALLED_APPS`, `MIDDLEWARE` at module level, in a run that
imports Django.

It leaves alone: safe fallbacks (`False`, `"False"` once parsed or compared, `"0"` through `int()`, `[]`,
`"localhost,127.0.0.1"`), `os.environ["SECRET_KEY"]`, an empty `SECRET_KEY` fallback (Django refuses an empty key),
random fallbacks (`os.environ.get("SECRET_KEY") or get_random_secret_key()`, saleor's `if not SECRET_KEY and DEBUG:
SECRET_KEY = get_random_secret_key()`); test code and development modules (`dev.py`, `local.py`, `test.py`, `ci.py`,
`settings_test.py`, `unittests.py`, `dev/`, `local/`, `testutils/` packages); an assignment under an `if` that tests
`DEBUG`; other settings (`TEMPLATE_DEBUG`, `SITE_DEBUG`, `CSRF_TRUSTED_ORIGINS`); config-file reads (pretix's
`config.getboolean('django', 'debug', fallback=...)`); and a literal `SECRET_KEY = "..."`, which Bandit S105 reports.
It also leaves a setting alone when the module production loads settles it: the module refuses the setting in a
module-level `if` that raises (`if SECRET_KEY == "change-me": raise ImproperlyConfigured`), or the module is a base
that other modules star-import (`from .base import *`) and every non-development one of them assigns the setting again
or refuses it that way. label-studio's `core/settings/base.py` has `DEBUG = get_bool_env('DEBUG', True)`, and
`core/settings/label_studio.py`, the module `manage.py` and `server.py` load, sets `DEBUG = get_bool_env('DEBUG',
False)`, so a deploy without the variable runs with DEBUG off; reporting base.py's line would ask for a change that
changes nothing a deploy runs. Its `ALLOWED_HOSTS` default `['*']` is not overridden and is reported. Likewise a base
`SECRET_KEY = os.environ.get("SECRET_KEY", "insecure-dev-key")` whose `production.py` raises when the key is still the
default is left alone. A relative star import is resolved from the importing file's directory; an absolute one is
matched by path suffix (label-studio imports `core.settings.base` from `label_studio/`, not the repository root).

Existing checks do not cover it: `manage.py check --deploy` (security.W018, W009, W020) judges only the value in the
environment where it runs, and never reports `'*'`; Ruff/pylint PLW1508 flags only a non-str `os.getenv` default
(`os.getenv("DEBUG", True)`, as a type error, not a security issue), never a str one like `"False"`; Bandit S105/B105
only a literal `SECRET_KEY = "..."`. The rule's value is the value the code would use, read through the project's
own helpers in other modules and the settings modules that import it.

**Gaps:** a fallback chosen by a branch on the variable (linkding's `prod.py`: `if host_name: ALLOWED_HOSTS =
[host_name] else: ALLOWED_HOSTS = ["*"]`); a fallback held in a variable or a constant of another module; an override
or refusal in a module that imports the base by name, two star-imports deep, or inside a function; a refusal counts
whatever its condition, as long as it names the setting; an `assert` is not a refusal (`python -O` strips it); a
project helper that returns a str fallback unparsed (`get_env("DEBUG", "False")`) is taken to parse it, since its body
is not evaluated; str-to-bool converters are recognised by name (`strtobool`, `str_to_bool`, `is_true`, ...);
helpers reached only through a method or a call the name lookup cannot resolve.

**Sources:** Django settings docs ("Never deploy a site into production with DEBUG turned on"; ALLOWED_HOSTS and Host
header validation; SECRET_KEY), Django deployment checklist, CWE-1188; django-environ's `Env.get_value` (a default is
returned unparsed) and python-decouple's `Config.get` (the default goes through `cast`).

**Corpus** (10 Django repositories at the commits in `MANIFEST.tsv`): 6 matches, 6 real (100%).

| Repository | Matches | Real | Match |
|---|--:|--:|---|
| healthchecks | 2 | 2 | `hc/settings.py:69` `SECRET_KEY = envsecret("SECRET_KEY", "---")`; `:71` `DEBUG = envbool("DEBUG", "True")` |
| label-studio | 1 | 1 | `label_studio/core/settings/base.py:335` `ALLOWED_HOSTS = get_env_list('ALLOWED_HOSTS', default=['*'])` |
| plane | 1 | 1 | `apps/api/plane/settings/common.py:95` `ALLOWED_HOSTS = os.environ.get("ALLOWED_HOSTS", "*").split(",")` |
| addons-server | 1 | 1 | `src/olympia/lib/settings_base.py:349` `SECRET_KEY = env('SECRET_KEY', default='this-is-a-dummy-key-and-its-overridden-for-prod-servers')` |
| saleor | 1 | 1 | `saleor/settings.py:86` `DEBUG = get_bool_from_env("DEBUG", True)` |
| linkding, paperless-ngx, InvenTree, pretix, DefectDojo | 0 | 0 | no settings read fails open; their DEBUG reads: paperless `get_bool_from_env("PAPERLESS_DEBUG", "NO")`, InvenTree `get_boolean_setting(..., False)`, DefectDojo `env("DD_DEBUG")` with a `(bool, False)` schema, linkding literals, pretix a config file |

The new DEBUG shapes (str fallback used raw, `bool()` of one, `!=`/`not in` of a read without a fallback) have no
match in the corpus; they are the shapes a deploy gets wrong, proven by the cases.

**On #1120's engine (benchmark).** The corpus findings are unchanged; on the benchmark's new repositories, 6
matches, 4 real (the `SECRET_KEY` fallbacks of Tandoor, escriptorium, khoj and lookit): together 10 of 12 (83%). Both
false matches are a literal `DEBUG = True` with no environment read, reported as falling back "when its environment
variable is unset" (readux `config/settings/base.py:22`); one of them is in a development module whose name the rule
does not know (wger `settings/local_dev.py:9`). Below 90%: it fits a project where DEBUG is always read
from the environment and development settings use the module names listed above.

### `django-practice-addfield-default-runs-once`

**Left the pack on 2026-11-30:** on the benchmark's new repositories, which it was not tuned on, 8 of its 17
matches were real (47%, in 4 apps), below the 90% bar; with the corpus, 14 of 23 (61%).

Rerail's own rule, not a port. A migration's `AddField` on a table that already exists fills every existing row with
the field's default, and Django computes that default once: "the value used to populate existing rows is generated
only once" (Django docs, "Migrations that add unique fields"; ticket #37031). A nullable field is no exception: the
schema editor writes the effective default into the `ADD COLUMN` for it too (`BaseDatabaseSchemaEditor.add_field`
and `_iter_column_sql`), so existing rows get the one value, not NULL. The rule reads `AddField` operations that
change the database (a `SeparateDatabaseAndState`'s `database_operations` included, its `state_operations` not) on a
model the same migration does not create, and reports the field's `default=` value in two cases:

- **A default that generates a fresh identifier or secret per call**, on a field that is not unique, nullable or
  not: `uuid.uuid1/4/6/7`, `os.urandom`, any `secrets.*`, `random.SystemRandom`,
  `django.utils.crypto.get_random_string`, `shortuuid.uuid`/`random`, under any import alias, a `functools.partial` of
  one of these, or a function of the run (in the migration, or imported from the models module) whose body calls one
  of these, directly or through one more function of the run (pretix's `generate_secret` calls
  `get_random_string`). Every existing row shares one token, secret or UUID. The generators are a list: whether a
  function returns a value meant to differ per row is not decidable from its code. The message names the default and
  the field, says to add the field nullable, fill each row in `RunPython`, then `AlterField`; for a migration already
  applied, to regenerate the values in a new data migration; and to leave it when rows may share one value.
- **Any default other than `None` on a unique field** (`unique=True`, `primary_key=True`, a `OneToOneField`),
  constant or callable: the migration fails with an `IntegrityError` on a table with two or more rows, and passes on
  an empty test database.

The message does not suggest `db_default`: a per-row database default is a volatile expression, and adding a column
with one rewrites the whole table on PostgreSQL under an ACCESS EXCLUSIVE lock.

It leaves alone: a constant or time default (`timezone.now`, `date.today`, `dict`, a project function that calls no
generator); a default from the `random` module's shared generator (`random.choice`, `random.random`, a helper that
calls only those, as plane's `get_random_color`), which the module documents as unfit for secrets and which the
corpus uses for colours; a default that is already a call (`default=uuid.uuid4()`: one value, as written); a field
with `db_default`; an `AddField` on a model created in the same migration; squashed migrations (`replaces = [...]`),
which run only on a database that applied none of the migrations they replace, themselves still in the tree and
reported; migrations under test directories; and an `AddField` of a field that is not unique whose rows a backfill
fills afterwards, later in the same migration or in a later migration of the same app:

- a `RunPython` whose function (or a function of the run it calls) names the same model, through
  `apps.get_model("app", "Model")` (positional or keyword), `apps.get_model("app.Model")` or a manager of a name
  bound to it (`Order.objects`, `Client._default_manager` after `from shop.models import Customer as Client`), and
  writes the field (`obj.<field> = …`, `setattr(obj, "<field>", …)`, `update(<field>=…)`);
- a `RunSQL` (one string, a list of strings, or of `(sql, params)` pairs) whose `UPDATE` targets a table whose name
  ends in the model's name and sets the column.

The documented pattern (add, backfill, `AlterField` to unique) stays silent end to end; a unique `AddField` fails
before any backfill runs, so it is reported regardless. It also leaves alone a model the project's code reads as
its one row: `<Model>.objects.get()` with no arguments, a lazy singleton's `.first()` beside `create()` or
`get_or_create()`, django-solo's `get_solo()`, or the current site's row through the related name of the model's
`OneToOneField`, `Site.objects.get_current().settings` (saleor's `SiteSettings`): one value is right for such a table.

`django-practice-default-called-once` reports `default=uuid.uuid4()` (called) in models and skips migrations; this
rule reads migrations and callable defaults, so the two never report the same line. django-migration-linter has no
such check; pylint-django's opt-in `new-db-field-with-default` flags every `AddField` with a default, for lock time.

**Gaps:** a backfill's model and field are matched within its functions, not tied to one object, so a backfill
that names two models and writes a same-named field of the other one silences this one; a backfill through a
generic helper that takes the column or the model as a variable (`setattr(obj, column, …)`,
`apps.get_model("shop", name)`) is not seen; a `RunSQL` backfill is matched by the table name's ending, so a custom
`db_table` is not followed; a one-row table read otherwise (`get(pk=1)`, a cache) is reported; a per-site row is
silent also in a project serving several sites; generators outside the list (`nanoid`) and functions more than two
calls deep are not followed.

**Corpus** (10 Django repositories of the BRIEF corpus, commits from `MANIFEST.tsv`; runs
`django-fix-fin-<repo>`, `django-fix-af-lead-<repo>` for linkding, healthchecks and label-studio, and the
worker's `django-fix-addfield-default-runs-once-<repo>-<n>`; every match read). "Real" means a generated secret,
token or identifier that every existing row now shares, or a unique default that fails on two rows.

| Repository | Commit | Matches | Real |
|---|---|--:|--:|
| sissbruecker/linkding | `27b7303b` | 0 | |
| healthchecks/healthchecks | `c1039ad2` | 0 | |
| paperless-ngx/paperless-ngx | `faa6f09f` | 0 | |
| HumanSignal/label-studio | `2f42caec` | 0 | |
| makeplane/plane | `723bb178` | 0 | |
| inventree/InvenTree | `939df605` | 0 | |
| pretix/pretix | `40ea9097` | 5 | 5 |
| mozilla/addons-server | `7e3374fe` | 0 | |
| DefectDojo/django-DefectDojo | `cd0a4483` | 0 | |
| saleor/saleor | `e1ccf4d5` | 1 | 1 |

6 matches, 6 real (100%); the review's run had 8, 6 real (75%). Read strictly (a shared token nobody reads is no
harm), pretix's two `invite_token` matches below are latent and precision is 4 of 6. The matches:

- pretix `0122_orderposition_web_secret.py`: `web_secret` (`generate_secret`, which calls `get_random_string`) is one
  value for every order position that existed then; it is part of the ticket download URL.
- pretix `0078_auto_20171206_1603.py`: `notifications_token` is one value for every existing user, and
  `control/views/user.py` looks a user up by `notifications_token` and `pk` from the URL, so one user's unsubscribe
  link works for any existing user's id.
- pretix `0147_user_session_token.py`: `session_token` is one value for every existing user.
- pretix `0054_auto_20170107_1058.py` and `0056_auto_20170107_1251.py`: `invite_token`, added `null=True`, is one
  value for every existing event and organizer permission instead of NULL. Those rows all had a user, and the later
  team migration copies only user-less rows' tokens, so the shared token was never sent.
- saleor `account/migrations/0046_user_jwt_token_key.py`: `partial(get_random_string, length=12)`, one
  `jwt_token_key`, the per-user key that revoking a user's tokens rotates, for every existing user.

Silent as intended: pretix's two squashes that repeat `0078` and `0122`; plane's `get_random_color` colours; saleor
`account/migrations/0020_user_token.py` (backfilled by `0021_unique_token.py`, then made unique) and
`site/migrations/0044_sitesettings_instance_id_and_more.py` (the current site's settings row).

**On #1120's engine (benchmark).** The corpus findings are unchanged; on the benchmark's new repositories, 17 matches,
8 real (khoj's `corpus_id`, lookit's four uuid fields made unique later with no backfill, escriptorium's
`ocrmodel.revision` and wger's two history-mirror tables; the last three harmless, so strictly 5): together 14 of 23
(61%). The 9 false matches are one shape, the gap above: wger fills each new uuid column afterwards through a project
helper that takes the historical model as an argument, `backfill_uuid_column(apps.get_model(...))`
(`wger/weight/migrations/0005_add_uuid.py:23`). Below 90%: it fits a project whose backfills name their
model and field in the migration's own RunPython or RunSQL.

### `django-practice-runpython-with-schema-change`

**Left the pack on 2026-11-30:** on the benchmark's new repositories, which it was not tuned on, 25 of 30
sampled matches (of 65, in 9 apps) were real (83%), below the 90% bar; with the corpus, 90 of 119 (76%).

Rerail's own rule, not a port. On PostgreSQL, Django runs a migration in one transaction unless the migration sets
`atomic = False`, and its RunPython operations run inside it: `RunPython(..., atomic=False)` takes effect only in a
non-atomic migration (`Migration.apply` wraps an operation in its own transaction only when the migration is not
atomic). The RunPython docs warn: "on PostgreSQL, for example, you should avoid combining schema changes and RunPython
operations in the same migration or you may hit errors like OperationalError: cannot ALTER TABLE "mytable" because it
has pending trigger events". Zulip's schema-migration guide explains why (Django creates foreign keys `DEFERRABLE
INITIALLY DEFERRED`, so their checks queue until commit, and PostgreSQL refuses `ALTER TABLE` while they are queued)
and recommends splitting the migration in two; Stack Overflow 12838111 collects teams that hit it on production data
their tests did not have.

The rule reads RunPython operations of atomic migrations whose function (in the migration or imported from another
module, and the functions of the run it calls) binds `apps.get_model("app", "Model")` (or `"app.Model"`) to a name and
writes that model's rows through it: `.objects…update/create/bulk_create/bulk_update/delete/get_or_create/
update_or_create`, `Model(...).save()`, or `save()`/`delete()` on rows fetched from it. It pairs each with the
operations of the same migration that alter the same model's table (`AddField`, `AlterField`, `RemoveField`,
`RenameField`, `AddIndex`, `RemoveIndex`, `RenameIndex`, `AddConstraint`, `RemoveConstraint`, `AlterUniqueTogether`,
`AlterIndexTogether`, `AlterModelTable`, `RenameModel`, `DeleteModel`, and these inside a `SeparateDatabaseAndState`'s
`database_operations`) and reports the RunPython in two cases:

- **The schema change comes after the RunPython, and the RunPython queues foreign-key checks on that table**
  (`PendingTriggerEvents`): the migration fails with "cannot ALTER TABLE … because it has pending trigger events"
  once the table has the right data, and passes on an empty test database. PostgreSQL queues a check only for some
  writes (it skips one whose key is unchanged), so only these count: inserting rows into a model that has a foreign
  key (`create`, `bulk_create`, `get_or_create`, `update_or_create`, `Model(...).save()`); setting a foreign key
  (`update(customer=…)`, `bulk_update(rows, ["customer"])`, `obj.customer_id = …` then `save()`); deleting rows that a
  foreign key or many-to-many field points at. Foreign keys are read from the run's migrations and models. One that an
  `AddField` earlier in the same migration added does not count: Django's PostgreSQL backend adds it with
  `SET CONSTRAINTS … IMMEDIATE` "to allow changing data in the same transaction"; nor does any, when
  `SET CONSTRAINTS ALL IMMEDIATE` runs before the alteration (a `RunSQL` with it, as DefectDojo's
  `0286_cicd_infrastructure.py` does, or a string with it in the RunPython's own code): it runs the queued checks.
- **The schema change comes before the RunPython** (`LockedBackfill`): the `ALTER TABLE`'s ACCESS EXCLUSIVE lock (an
  index's SHARE lock) is held until the migration commits, so the table stays locked, for reads too, through the whole
  backfill. Split, the schema change commits at once and the backfill holds only row locks. Not when every write of
  the RunPython touches one row once: a write on a row fetched with `get()`, `first()` or `last()`, or filtered by an
  exact lookup on a unique column (the primary key, a field the migrations declare unique or a `OneToOneField`), or a
  single insert, with no loop around it in its function or around the call into its function. That lock is held for
  milliseconds.

A model is the one `apps.get_model()` returns, by its literal name, `"app.Model"`, or each literal of a loop over
model names (`for name in ["Order", "Invoice"]: apps.get_model("shop", name)`).

The messages (199 and 196 characters with their placeholders) say to split the migration, or for the first case to
run `SET CONSTRAINTS ALL IMMEDIATE` before the alteration, and to leave an applied migration as it is; the second
also says to keep it for a small table. `atomic = False` is no longer offered: a failing operation would no longer
roll back the ones before it.

**Which writes count after the schema change (the foreign-key question).** The rule restricts the first case to
writes that queue a foreign-key check, which is narrower than "models with a foreign key": by PostgreSQL's
`AfterTriggerSaveEvent` (`RI_FKey_fk_upd_check_required`, `RI_FKey_pk_upd_check_required`), an update that leaves the
key columns as they are queues nothing, and that is what most backfills are (`Model.objects.update(flag=True)`,
`bulk_update(rows, ["sort_order"])`). Without the restriction, the 6 smaller repositories and DefectDojo gave 12
after-order RunPythons, and 11 of them queue no check that a later operation could trip on: updates of other columns
(paperless `0007_optimize_integer_field_sizes.py`, plane `0035_auto_20230704_2225.py`, DefectDojo
`0104_endpoint_userinfo_creation.py`), keys that the same migration's `AddField` had just added, which Django makes
immediate (plane `0069_alter_account_provider_and_more.py`, InvenTree `part/0145_auto_20251203_1238.py`), a key the
later `AlterField` changes itself (DefectDojo `0120_sonarqube_test_and_clean.py`: Django runs `SET CONSTRAINTS <it>
IMMEDIATE` before dropping it, which also counts as not queued), or a squashed migration. The one left is real:
DefectDojo `0263_language_type_unique_language.py` reassigns `Languages` to the kept `Language_Type` rows, deletes the
duplicates (rows a foreign key points at, so PostgreSQL queues a check for each) and then makes
`Language_Type.language` unique in the same transaction: on a database with duplicates it fails with the
pending-trigger error; on a clean one, and in tests, it passes. Whether a deleted row can be pointed at is read from
the foreign keys the app's migrations had added by then.

**Left alone:** migrations with `atomic = False`; squashed migrations (`replaces`), which run only on databases that
applied none of the migrations they replace; a run that configures MySQL (`django.db.backends.mysql`, a `mysql://`
URL) and names no PostgreSQL database, since MySQL commits each DDL statement and Django runs no migration in one
transaction there (addons-server); a model the same migration creates (its table is new, and Django adds its foreign
keys at the end of the migration); before the RunPython, a model the project's code (outside migrations and tests)
reads as one row, `Model.objects.get()` with no arguments, a lazy singleton (`Model.objects.first()` in a function that
creates the row when there is none; a bare `first()` reads one row of many and does not count) or django-solo's
`Model.get_solo()`, a settings table whose lock costs nothing (DefectDojo's `System_Settings`, paperless's
`ApplicationConfiguration`); RunPython code that only reads the model, or writes another model than
the one altered; after the RunPython, writes that queue no check; an `AlterField` that changes only what Django keeps
out of the database (`choices`, `help_text`, `verbose_name`, `blank`, `default`, `validators`, `related_name`,
`on_delete`, ...), judged against the field's nearest earlier definition in the app's migrations (a dependency on a
migration that a squashed migration replaces is followed into it); `RunPython.noop` and reverse code; `RunSQL`;
`state_operations`; migrations in test directories. django-migration-linter has no such check; Squawk reads SQL,
which a RunPython has none of.

**Gaps:** a model is matched by its lowercased name, not its app label; a model name held in a variable other than a
loop over literal names, a model passed to a helper, writes through related managers (`order.tags.add()`) or raw SQL
(`schema_editor.execute("DELETE …")`), and helpers more than one call deep are not followed. Foreign keys and their
targets are matched by model name across the run, so another app's same-named model counts. An `AlterField` whose
earlier definition is not in the run (another app's migrations, a deleted history) counts as a change. An update of
rows that an earlier operation of the same transaction rewrote queues checks even when the key is unchanged; such a
migration is reported as `LockedBackfill`. The rule cannot see a table's size, so a backfill of a small table under
the lock is reported too; and a self-hosted product that migrates with the application stopped pays upgrade time,
not an outage. That is why it was `log`, and off in the pack.

**Corpus** (10 Django repositories of the BRIEF corpus, commits from `MANIFEST.tsv`; runs `django-fix-fin-<repo>`,
and `django-fix-mig4-<repo>` for linkding and healthchecks; every match read, counted in findings as the review did).
"Real" means the hazard holds and matters at production size: a lock held through a backfill of a table that grows
with use or tenants (orders, issues, documents, log entries; per-project and per-event tables in plane and pretix),
or a pending-trigger failure. A backfill of a table bounded by configuration (teams, menus, plugin configurations,
warehouses) is not real, though the lock does happen.

| Repository | Commit | Matches | Real | Notes |
|---|---|--:|--:|---|
| sissbruecker/linkding | `27b7303b` | 1 | 1 | `bookmarks/migrations/0044_bookmark_latest_snapshot.py`: every bookmark updated under the AddField's lock |
| healthchecks/healthchecks | `c1039ad2` | 0 | | keeps every data migration in a file of its own (`hc/api/migrations/0117_fill_badge_key.py`), the fix this rule asks for |
| paperless-ngx/paperless-ngx | `faa6f09f` | 1 | 1 | `documents/migrations/0016_sha256_checksums.py` reads every original file with `documents_document` locked |
| HumanSignal/label-studio | `2f42caec` | 0 | | |
| makeplane/plane | `723bb178` | 18 | 17 | `0045_…`: every `issueactivity` row rewritten after AddField; not real: `0063_state_is_triage_alter_state_group.py` (a filtered update of "Triage" states) |
| inventree/InvenTree | `939df605` | 4 | 2 | `audit/0002_actor_username.py`, `part/0149_bomitem_raw_amount.py`; not real: `part/0145_…` (parameter templates), `users/0017_…` (API tokens) |
| pretix/pretix | `40ea9097` | 29 | 22 | `0252_logentry_organizer.py` every log entry; not real: `team` ×4, `eventmetaproperty`, pretixdroid's app configuration, sendmail's rules |
| mozilla/addons-server | `7e3374fe` | 0 | | MySQL only: skipped by design |
| DefectDojo/django-DefectDojo | `cd0a4483` | 5 | 4 | `0263_language_type_unique_language.py` (pending-trigger failure), `0286_cicd_infrastructure.py`, `0291_dojometa_location_product.py`; not real: `0272_…` (tool configurations) |
| saleor/saleor | `e1ccf4d5` | 31 | 18 | order, order line, order event, cart line, checkout, transaction item, variant and product (×5) backfills; not real: menus ×3, pages and page translations ×4, attribute, attribute variant, app extension, plugin configuration, product type, warehouse |
| **Total** | | **89** | **65 (73%)** | |

Against the review's run (85 matches, 60 real, 71%): saleor's `sitesettings` backfill is gone (the current site's
row is one row: `Site.objects.get_current().settings`), and five backfills of saleor's `product` table under the lock
are new and real: the review's run had taken `product` for a one-row table, from a bare `Product.objects.first()`
in a `.semgrep` example file, which the one-row test no longer accepts. DefectDojo's `0286_cicd_infrastructure.py`
runs `SET CONSTRAINTS ALL IMMEDIATE` before its `RemoveField`s, now read as the fix for the pending-trigger case; its
`LockedBackfill` on `engagement` stays. No corpus RunPython writes a single row by key under a lock, so that
exemption changes no corpus count. Precision is 73%, the misses are configuration tables the rule cannot tell apart
from large ones: `log`, and off in the pack.

**On #1120's engine (benchmark).** The 24 findings on the measured repositories it ran on are unchanged; on the
benchmark's new repositories, 25 of 30 sampled matches (of 65) are real (83%). With the corpus, 90 of 119 (76%).

### `django-practice-alterfield-rewrites-table`

**Left the pack on 2026-11-30:** on the benchmark's new repositories, which it was not tuned on, 22 of 30
sampled matches (of 87, in 6 apps) were real (73%), below the 90% bar; with the corpus, 151 of 202 (75%).

Rerail's own rule, not a port. `ALTER TABLE … ALTER COLUMN … TYPE` takes an ACCESS EXCLUSIVE lock and "will normally
cause the entire table and its indexes to be rewritten", unless the old type is binary coercible to the new one
(PostgreSQL, ALTER TABLE notes; Squawk "changing-column-type": int → bigint rewrites, varchar → text and a longer
varchar do not). On a large table that blocks every read and write for minutes. A migration's `AlterField` names only
the new field, so the rule reads the old one from the app's migration history (the library's `dj_field_src`): the
nearest earlier definition of the same model and field (a `CreateModel` `fields` item, an `AddField` or an
`AlterField`, followed back through a `RenameField` onto the name) in a migration applied before this one (by
`dependencies`, transitively, a dependency on a migration a squash replaces reaching the squash too) or earlier in the
same migration, with no other definition of that field between them. A `SeparateDatabaseAndState`'s
`state_operations` count as definitions (saleor declares an M2M through table there before widening its key), but an
`AlterField` among them changes no table and is not reported.

Column types are resolved, not matched by class name alone: a field class is Django's own (`django.db.models`,
`django.contrib.postgres.fields`, ...) or a class of the project derived from one, through its bases, with no
`db_type` override on the way (`class MoneyField(models.DecimalField)` is numeric). A `ForeignKey` or
`OneToOneField` column has its target's primary key type: for the new field, the key as the target's migration
history has it at that point; for the old one, the type every definition of the key has (unknown when the key was
widened, since the relation's column was widened with it). It reports:

- **Integers of another width**: `AutoField`/`IntegerField`/`PositiveIntegerField` (integer),
  `SmallAutoField`/`SmallIntegerField`/`PositiveSmallIntegerField` (smallint),
  `BigAutoField`/`BigIntegerField`/`PositiveBigIntegerField` (bigint), either way. The `DEFAULT_AUTO_FIELD` switch to
  `BigAutoField` is one; Django changes the foreign key columns that point at a widened key in the same statement, so
  the key's `AlterField` stands for them. An `IntegerField` made a `ForeignKey` to a bigint key, and a relation
  retargeted to a key of another type, are one too.
- **A shorter varchar** (`CharField`, `SlugField`, `EmailField`, `URLField`, `FileField`, `ImageField`,
  `FilePathField`, by `max_length` or Django's default for the class), or a text or unlimited varchar that gets a
  limit (`TextField` → `CharField(max_length=n)`): PostgreSQL checks every row and rewrites.
- **A `DecimalField`** whose `decimal_places` change or whose `max_digits` shrink.
- **Any other change of PostgreSQL type**: `CharField` → `IntegerField`, `IntegerField` → `CharField`, `FloatField`
  → `DecimalField`, `DateField` → `DateTimeField`, `TextField` → `JSONField`, `CharField` → `UUIDField`, ...

The message (180 characters with its placeholders) names the model, the field and the old and new types, says
PostgreSQL rewrites the table under a lock that blocks reads and writes, and advises a new column with a backfill and
a swap on a large table, or keeping the change for a small one.

It leaves alone the changes PostgreSQL makes in the catalog only, and those that are no type change: a longer or
unlimited varchar, varchar → text, `CharField` ↔ `SlugField`/`EmailField`/`URLField` without a shorter limit, a
`DecimalField` with more `max_digits` and the same `decimal_places`, the same type with other
`null`/`blank`/`default`/`choices`/`db_index`/`unique`/`help_text` (other hazards), and a relation whose target key
keeps its type (the same target, or one with the same key type). It also leaves alone an `AlterField` on a model the
same migration creates; a model the project's code reads as its one row (`M.objects.get()` with no arguments, a lazy
singleton `first()` beside a `create()`, `M.get_solo()`, outside migrations and tests: paperless's
`ApplicationConfiguration`), whose rewrite is instant; a run that configures MySQL and names no PostgreSQL database
(addons-server), where other changes copy the table and this classification does not hold; a field with no earlier
definition in the run (a squashed or third-party history, another app's model); a squashed migration
(`replaces = [...]`: its operations already ran wherever the migrations it replaces did, and its author did not
choose them); migrations in test directories; a third-party field class
(`django_countries.fields.CountryField`) or one that sets its own `db_type`; the length or precision of a project
field class with an `__init__` on the way, which may rewrite its arguments (InvenTree's `InvenTreeURLField` forces
`max_length=2000` whatever the migration says), so only its type is judged; a `max_length`, `max_digits` or
`decimal_places` that is no integer literal; a relation whose target key is unknown or has had several types. Model
names are matched per app (the migrations package), so two apps' `Order` models never mix in a field's history.

django-migration-linter's `ALTER_COLUMN` check flags every `ALTER COLUMN … TYPE` it sees in the SQL, the safe ones
included, with "Could be backward compatible. You may ignore this migration."; Squawk works on SQL, not on Django
migrations. This rule's value is the classification from the history: widening a varchar, varchar → text and a
`DecimalField` precision increase stay silent, so what it reports really rewrites the table.

**Gaps:** a `RunSQL` `ALTER COLUMN … TYPE` is no definition; a renamed model loses its history (silent); a
relation's target is matched by model name across the run; a table the previous migration created is reported though
it may still be empty; `ArrayField`, citext and hstore changes are not judged; where a squashed migration sits beside
the migrations it replaces, a field can have two nearest definitions and one `AlterField` two findings on its line
(pretix `0120_…`). The field history reads a migration's dependencies by migration name, without their app label: a
squash that depends on another app's `0001_initial` while replacing its own reads as depending on itself, and its
fields lose their earlier definitions. On #1120's engine this hid the 10 findings of paperless
`paperless_mail/migrations/0002_optimize_integer_field_sizes.py` (configuration tables, not real ones) and can hide
real ones elsewhere; runpython-with-schema-change's `AlterField` judgment reads the same history. The rule cannot see
a table's size, so a small table's rewrite (a lookup or configuration table) is reported too; and a self-hosted
product that migrates with the application stopped pays upgrade time, not an outage. That is why it was `log`,
and off in the pack.

**Corpus** (10 Django repositories of the BRIEF corpus, commits from `MANIFEST.tsv`; runs
`django-fix-fin-<repo>`, and `django-fix-mig4-<repo>` for linkding and healthchecks, which have no squashed
migrations). "Real" means the table grows with use or tenants (orders, users, log entries; in multi-tenant plane and
pretix, per-event and per-project tables too); a table bounded by configuration is not real. Counted by line; pretix's
78 one-line `id` → `BigAutoField` changes in `*_bigint.py` were judged by table, every other match read in its file.

| Repository | Commit | Matches | Real | Not real |
|---|---|--:|--:|---|
| sissbruecker/linkding | `27b7303b` | 0 | | |
| healthchecks/healthchecks | `c1039ad2` | 1 | 1 | |
| paperless-ngx/paperless-ngx | `faa6f09f` | 19 | 1 | correspondents, tags, document types, storage paths, saved-view rules, workflows, mail accounts and rules |
| HumanSignal/label-studio | `2f42caec` | 0 | | |
| makeplane/plane | `723bb178` | 9 | 9 | |
| inventree/InvenTree | `939df605` | 5 | 5 | |
| pretix/pretix | `40ea9097` | 88 | 80 | settings store, staff sessions and their audit log, exchange rates, Apple Pay domains, U2F and WebAuthn devices, medium key sets |
| mozilla/addons-server | `7e3374fe` | 0 | | MySQL only: skipped (7 matches before, 3 of them real) |
| DefectDojo/django-DefectDojo | `cd0a4483` | 7 | 6 | `finding_template` |
| saleor/saleor | `e1ccf4d5` | 43 | 27 | categories, collections, pages and their translations, sales, shipping methods, warehouses |
| **Total** | | **172** | **129 (75%)** | |

Against the review's run (153 matches, 112 real, 73%): paperless's four `ApplicationConfiguration` changes are gone
(its lazy singleton), and addons-server's seven (MySQL only). Resolution found 30 more, 20 of them real: saleor's
`_amount` money fields after their `RenameField` (`order`, `orderline`, `voucher`, `giftcard`, `productvariant`:
numeric(12,2) → (12,3)) and its `TextField` → `SanitizedJSONField` descriptions (mostly catalogue tables, not
real), pretix's `0304_tax_rate_decimals.py` (`NormalizedDecimalField`, a project subclass of `DecimalField`, on
`orderposition`, `invoiceline`, `orderfee`, `cartposition`, `transaction` and `taxrule`), InvenTree's
`stockitemtestresult.attachment` (`ForeignKey` → `FileField`: integer to varchar). InvenTree's `stockitem.link`
stays silent: `InvenTreeURLField`'s `__init__` forces `max_length=2000`, so the
migration's 125 is not its length. Precision stays below 90% because table size is out of reach: `log`, and off in the pack.

**On #1120's engine (benchmark).** On the benchmark's new repositories, 22 of 30 sampled matches (of 87) are real
(73%). With the corpus, 151 of 202 (75%).

### `django-practice-settings-in-test`

**Left the pack on 2026-11-30:** on the benchmark, 8 of its 16 matches were real (50%, in 6 apps), below the 90%
bar; on the corpus, 19 of 24 (79%).

Rerail's own rule, not a port. A value a test writes on `django.conf.settings` stays there: Django does not put the
old value back after the test and sends no `setting_changed` signal for the write, so the value leaks into the tests
that run after it, and caches built from the setting (DRF's throttle rates, storage backends, template engines) go
stale. `override_settings`, `modify_settings`, a TestCase's `self.settings()` and pytest-django's `settings` fixture
revert their changes and send the signal. The rule reads Django's test runner and pytest alike: unittest/TestCase
classes, pytest functions, fixtures through the conftest.py files.

```python
from django.conf import settings

def test_svg_upload_sanitize(client):
    settings.SVG_SECURITY_CLEANUP = True        # reported: every later test runs with it on
    ...

@override_settings(SVG_SECURITY_CLEANUP=True)  # the fix; with pytest-django, the `settings` fixture parameter
def test_svg_upload_sanitize(client):
    ...
```

It matches, in a test document (a `tests`/`test`/`testing`/`unittests` directory, `test_*.py`, `*_test.py`,
`*_tests.py`, `tests.py`, `test.py`, `conftest.py`), a write to an upper-case attribute of `django.conf.settings`,
resolved through imports (`from django.conf import settings as s`, `django.conf.settings.X`), made inside a test (a
test, fixture, set-up hook, or a helper a test calls): an assignment, augmented assignment or `del` of the setting, or
of an item or attribute inside it (`settings.CACHES["default"]["LOCATION"] = ...`), a list/dict/set mutator called on
it (`settings.MIDDLEWARE.append(...)`), and `setattr`/`delattr` on settings with a literal name. A def reports each
setting once, at its first write.

It leaves alone:
- pytest-django's `settings` fixture parameter (it resolves to no import, so it is not `django.conf.settings`);
- `override_settings`, `modify_settings` and `self.settings()`, and a plain write inside one of them (as a `with`, a
  decorator of the test or its class, or an override the test starts with `.enable()`): it lands on the override's
  copy, which is dropped with it. An item write inside an override still changes the shared value and is reported,
  unless the override replaces that setting;
- a write that is put back: by a write of the same setting, or of a container it runs through, in undo code (after
  the yield of a fixture or `@contextmanager`, in a `finally`, in a `tearDown`/`tearDownClass` or `__exit__` of the
  class or a base class, in `teardown_module`, in an `addCleanup`/`addfinalizer` callback such as
  `self.addCleanup(setattr, settings, "X", old)`, in a def that undo code calls, in the teardown of a fixture the test
  requests or of an autouse one), or by a patch active where the write runs (`patch.object(settings, "X", ...)`,
  `monkeypatch.setattr(settings, "X", ...)`); the restoring write itself;
- module-level code of a test module or `conftest.py`: it runs once at import, before the first test, so every test
  sees one value;
- session-wide set-up: pytest hooks and helpers only hooks call, autouse session fixtures and the session fixtures
  they request, pytest-django's database set-up fixtures (`django_db_setup`, `django_db_modify_db_settings*`). A
  session-scoped fixture that is not autouse is reported: the tests that run before the first one requesting it see
  another value;
- a def no test calls: a runner script's `main()` under `tests/`;
- lower-case attributes (`settings._wrapped`) and calls (`settings.configure(...)`), reads, `setattr` with a computed
  name;
- code outside test documents: `django-practice-settings-runtime-assignment` reports it there;
- another library's `settings` (Dynaconf, a pydantic settings object).

**Gaps:** an alias (`apps = settings.INSTALLED_APPS; apps.append(x)`) is not followed; `setattr(settings, name, v)`
with a computed name is not read. A restore by hand without `finally` is reported on purpose: it leaks whenever the
test fails before it. A plain write while an autouse fixture's pytest-django `settings` override is active (a
conftest fixture that writes through its `settings` parameter, which keeps an override on for every test under it) is
reported, though the write lands on that override and is dropped at teardown.

**Overlap:** none in Ruff (its PT family, PGH005 and B003 do not look at Django settings), pylint, flake8-django or
pylint-django. `django-practice-settings-runtime-assignment` reports the same writes outside test documents and skips
them on purpose; both rules read the library's `dj_test_doc`, so a write is reported by exactly one of them. A helper
in a non-test module such as `shop/testing.py` is that rule's.

**Sources:**
- Django docs, [Testing tools: Overriding settings](https://docs.djangoproject.com/en/5.2/topics/testing/tools/#overriding-settings):
  "Don't manipulate django.conf.settings directly as Django won't restore the original values after such
  manipulations"; `setting_changed` is sent only by `override_settings` and its kin.
- pytest-django docs, [the `settings` fixture](https://pytest-django.readthedocs.io/en/latest/helpers.html#settings):
  it will "automatically revert any changes made to the settings (modifications, additions and deletions)".
- flakytest.dev, [Keep tests independent of each other](https://flakytest.dev/guides/test-isolation): order-dependent
  tests come from shared state such as module globals, the environment and shared fixtures.

**Corpus** (the 10 Django repositories of the second corpus; written and reviewed in the pytest pack, whose
[review](../../pytest/REVIEW-pytest.md) moved it here). 24 matches in 4 repositories, every match read. The review
counted all 24 real; label-studio's 5 are not (see below), so 19 are real (79%). label-studio and InvenTree were
re-run after the rule's last rework, with the same matches; pretix and DefectDojo hold the review's reading.

| Repository | Matches | Real |
|---|--:|--:|
| HumanSignal/label-studio | 5 | 0 |
| inventree/InvenTree | 2 | 2 |
| pretix/pretix | 2 | 2 |
| DefectDojo/django-DefectDojo | 15 | 15 |
| linkding, healthchecks, paperless-ngx, plane, addons-server, saleor | 0 | |

- label-studio `label_studio/tests/test_upload_svg.py:13`, `:43`, `:67` (`SVG_SECURITY_CLEANUP`) and its conftest's
  `enable_sentry` fixture at `label_studio/tests/conftest.py:83`, `:85`: not real. The same conftest's autouse
  `disable_sentry(settings)` writes through pytest-django's `settings` fixture, so every test under it runs inside an
  override; these plain writes land on that override and are dropped at teardown.
- InvenTree `src/backend/InvenTree/common/test_tasks.py:35` sets `USE_TZ = True` in `setUp` while `tearDown` restores
  another setting.
- pretix `src/tests/base/test_mail.py:691`: a forgotten `settings` fixture parameter.
- DefectDojo `unittests/test_cleanup_alerts.py:24` never restores `MAX_ALERTS_PER_USER`; seven
  `DEDUPE_ALGO_ENDPOINT_FIELDS` writes are restored by hand at the end of the test, which leak when it fails; three
  writes (`unittests/test_generic_meta_import.py:23`, `unittests/test_tags.py:418`, `:435`) set
  `SECURE_SSL_REDIRECT = False`, the value the test settings already have: a leak with no effect today, still worth
  `override_settings`. DefectDojo has no pytest dependency or `conftest.py`: a pytest pack never installs there.

**On #1120's engine (benchmark).** 16 matches, label-studio's 5 above among them, 8 real (50%): InvenTree
`InvenTree/tests.py:1319` and `common/test_tasks.py:35`, lookit, taiga ×3 (hand restores without `finally`) and
wger ×2. All 8 false matches are
writes under an autouse `settings` override: label-studio's 5 and readux `apps/templates/tests/test_ga_id.py:12`,
`:19`, `:23` (under `apps/conftest.py`'s `media_storage(settings, tmpdir)`). Below 90%: it fits a project
where no autouse fixture writes through pytest-django's `settings` fixture.

### `drf-practice-serializer-exposes-secret-field`

**Left the pack on 2026-11-30:** it has no match on an app it was not tuned on (none on #1120's benchmark), so it is
under the 5-match floor, and 8 of its 15 read corpus matches are not real (7 real, 47%), so it cannot ship under the
floor either. It shipped off, in `log`, until then.

Rerail's own rule, not a port. A ModelSerializer returns every model field its `Meta` lets in: all of them with
`fields = "__all__"`, every one an `exclude` does not name, or the ones `fields` lists. When one of them holds a
secret, the serializer's output carries it (OWASP API3, Broken Object Property Level Authorization). The rule resolves
the serializer's `Meta.model` to a model of the run in any module, reads its fields, its own and those it inherits from
the run's model bases (an abstract base in a third module), and reports:

- at the `Meta` value that lets the secret in: the `"__all__"` string or the `exclude` value (once per secret field),
  or the listed string in `fields` (lists joined with `+`, `Base.Meta.fields`, and a module constant such as
  `fields = BUCKET_FIELDS`, reported at the `fields` value when the list is outside the class);
- at a `SerializerMethodField` in the output whose method (`get_<name>`, or `method_name=`) returns
  `obj.<secret field>`.

A field is a secret when its whole name says so and its class can hold one. Detection is by name, the one thing a
secret column has in common, which is why the rule is in `log`. Names: `[*_]password[s][_hash]` (`passwd`,
`passphrase`), `[*_]secret[s][_key|_access_key|_token|_value]`, `[*_]token[_key|_secret|_value]`,
`[*_]tokens_(key|secret|value)`, `[*_](api|secret|private|signing|encryption)[_]key[s]`,
`[*_](otp|totp|hotp)[_secret|_seed|_key]`, `[*_](mfa|2fa)_(secret|seed|key)`, `[*_]credential[s]`. The plural
`tokens` alone (NLP tokens, stored LLM token data) and `access_key` without `secret` (an object-storage key id, whose
secret is `secret_access_key`) name non-secrets more often than secrets and are not on the list. Booleans, numbers,
dates and times, durations, auto keys and relations are left out, so `password_changed_at`, `token_expires`,
`tokens_used`, `has_password` and a BooleanField `secret_santa` never match. A model deriving from Django's
`AbstractBaseUser`, `AbstractUser` or `User` (and `get_user_model()`, or a module's `User = get_user_model()`) has
Django's `password` hash. A model field class the project defines (`EncryptedTextField`) or another package's
(`AESField`) counts when its name ends in `Field`. Models, model bases and serializer bases resolve through lib/drf's
`drf_cls_q`: across a project's import root (label-studio imports `label_studio/organizations/models.py` as
`organizations.models`) and through package re-exports.

It leaves alone a secret the serializer hides: a declaration of the name (in the serializer or a serializer base it
inherits it from) as `x = None`, a field with `write_only=True`, a `HiddenField` or `SerializerMethodField`, a field
with another `source=`, or a field class that is not rest_framework's own (paperless-ngx's `ObfuscatedPasswordField`);
with no declaration, `Meta.extra_kwargs` giving it `write_only: True` (a dict literal, `dict(...)` or a module
constant); and a serializer with a `to_representation` (its own or a base's, a plain mixin included) whose class, or a
base class, names the field as a string outside its `Meta` (`data.pop("password")`, or label-studio's
`secure_fields = [...]` list that `to_representation` pops in a loop). Plain `Serializer`s, serializers whose model is
outside the run (other than Django's users), and test code are left alone.

**Gaps:** tokens meant to be shown are reported, since no name tells them from credentials: a token returned once by
the endpoint that creates it (plane's `APITokenSerializer`, pretix's device tokens), invite and share-link tokens, an
export job's id named `token`; a serializer only ever used to validate input, never rendered (pretix's
`OrderPositionChangeSerializer`), is reported; a declared plain field next to `extra_kwargs` write_only is reported
(DRF ignores `extra_kwargs` for declared fields, so it is exposed); a secret under a name the list misses (`key`,
`pin`, `salt`) is not; a plain `Serializer` declaring `secret_access_key = CharField()` is not; `fields` built by a
call or a comprehension (plane's `[f.name for f in User._meta.fields if f.name != "password"]`) is not read; a
`to_representation` that drops the field through a helper in another module is reported.

**Corpus** (commits from `MANIFEST.tsv`; runs `drf-fix-sx-<repo>` of the reworked rule on label-studio, plane,
paperless-ngx, netbox, DefectDojo, Tandoor and InvenTree gave the review's matches; pretix's row is the review's run,
its rerun was stopped with the machine's other engine runs; judged as the review judged them):

| Repository | Commit | Matches | Read | Real | Shown by design | Not a secret |
|---|---|--:|--:|--:|--:|--:|
| HumanSignal/label-studio | `2f42caec` | 4 | 4 | 3 | 1 | 0 |
| makeplane/plane | `723bb178` | 4 | 4 | 0 | 3 | 1 |
| paperless-ngx/paperless-ngx | `faa6f09f` | 1 | 1 | 1 | 0 | 0 |
| netbox-community/netbox | `69978099` | 1 | 1 | 1 | 0 | 0 |
| DefectDojo/django-DefectDojo | `cd0a4483` | 2 | 2 | 2 | 0 | 0 |
| pretix/pretix | `40ea9097` | 3 | 3 | 0 | 2 | 1 |
| the other 7 DRF repositories of the review | | 0 | 0 | 0 | 0 | 0 |

Precision 7 of 15 read matches (47%), so the rule is in `log`. Real: label-studio
`label_studio/projects/serializers.py:342` (`ProjectSerializer` lists `task_data_password`, the task storage's
credentials, returned to every project reader) and `webhooks/serializers_for_hooks.py:30` (`ProjectWebhookSerializer`,
`"__all__"`: `task_data_password` and `token`, posted to the webhook's URL); paperless-ngx
`src/documents/serialisers.py:3269` (`WorkflowAction.passwords`, the PDF passwords a workflow tries); netbox
`netbox/extras/api/serializers_/events.py:67` (`Webhook.secret`, the HMAC key); DefectDojo
`dojo/system_settings/api/serializer.py:9` (`"__all__"`: `jira_webhook_secret` and `slack_token`, to superusers).
Shown by design: label-studio's organization invite token, plane's API token (returned once by the create view) and
workspace and project invite tokens, pretix's device `api_token` and `initialization_token`. Not a secret: plane's
`ExporterHistory.token` (an export job's id) and pretix's input-only `OrderPositionChangeSerializer`. No corpus match
depended on the dropped names (`tokens`, `access_key`), and no corpus serializer uses the new method-field or constant
shapes. Of the reviewer's counterexamples, `tokens` and `access_key` are silent; `secret_access_key` under `"__all__"`,
the method field and the constant are reported; the share-link token is still reported (a documented gap).

Silent on purpose: plane's `WebhookSerializer` (`to_representation` pops `secret_key` unless the create view asks for
it), label-studio's S3, GCS and Redis storage serializers (popped in `to_representation`), babybuddy's
`WebhookEndpointSerializer` (`extra_kwargs` write_only), paperless-ngx's user, profile, mail account and settings
serializers (`ObfuscatedPasswordField`).

**Sources:**
- DRF API guide, [Serializers](https://www.django-rest-framework.org/api-guide/serializers/#specifying-which-fields-to-include):
  "It is strongly recommended that you explicitly set all fields that should be serialized using the `fields`
  attribute. This will make it less likely to result in unintentionally exposing data when your models change."
- DRF [3.3 announcement](https://www.django-rest-framework.org/community/3.3-announcement/): `fields` or `exclude`
  became mandatory on ModelSerializer so that new model fields are not exposed implicitly.
- OWASP [Django REST Framework Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Django_REST_Framework_Cheat_Sheet.html):
  "DO NOT use the `exclude` Meta property", and do not use `fields = "__all__"`.
- OWASP API Security Top 10 2023, [API3 Broken Object Property Level Authorization](https://owasp.org/API-Security/editions/2023/en/0xa3-broken-object-property-level-authorization/).
- Overlap: Ruff DJ006/DJ007 check Django `ModelForm` only (and the `python` pack does not port them); no DRF linter
  checks serializer output.

### `drf-practice-list-without-pagination`

**Left the pack on 2026-11-30:** on #1120's benchmark, its only matches on apps it was not tuned on, 1 of 15 judged
matches was real (7%, all 15 in one app), below the 90% bar and under the 2-app floor; on the corpus 7 of 31 are real
(23%). It shipped off, in `log`, until then.

Rerail's own rule, not a port. DRF paginates nothing by default: `DEFAULT_PAGINATION_CLASS` and `PAGE_SIZE` are both
`None`, so a list endpoint with no pagination class serialises every row its queryset holds on every request. The rule
reads the project's `REST_FRAMEWORK` settings in every non-test file of the run (base, production and local settings
alike) and reports:

- when no settings module names a `DEFAULT_PAGINATION_CLASS` (absent, or `None`), at the class name, a concrete list
  view (`ListAPIView`, `ListCreateAPIView`, `ModelViewSet`, `ReadOnlyModelViewSet`, `ListModelMixin`) outside test
  code that assigns no `pagination_class`, itself or through a base view of the run, does not override
  `paginate_queryset()` or `paginator`, hands its `list()`/`get()` to DRF's, and whose rows come from a model table:
  its queryset is a manager chain (`Order.objects.filter(...)`), its serializer's `Meta.model` is a model of the run,
  or its `get_queryset()` returns such a chain. Concrete: no class of the run outside test code derives from it (by
  any name the project imports it under), and its name does not start with `Base` or `Abstract`;
- a pagination class that pages nothing unless the client asks for a page size: DRF's `PageNumberPagination` and
  `CursorPagination` take their page size, and `LimitOffsetPagination` its default limit, from `PAGE_SIZE`, so with
  no `PAGE_SIZE` setting they return every row when the request names none. Reported once at the
  `DEFAULT_PAGINATION_CLASS` value (not at every view it covers), and at a view's `pagination_class = ...` value,
  when it names one of those built-ins or a run class deriving from one that sets no `page_size` (`default_limit`)
  other than `None`, assigns none in `__init__`, and overrides none of `get_page_size()`, `get_limit()` and
  `paginate_queryset()`.

```python
# settings.py: REST_FRAMEWORK = {"PAGE_SIZE": 50}, no DEFAULT_PAGINATION_CLASS
class OrderViewSet(viewsets.ModelViewSet):        # reported: every order in one response
    queryset = Order.objects.select_related("customer")

class CountryList(generics.ListAPIView):          # not reported: unpaginated on purpose
    queryset = Country.objects.all()
    pagination_class = None

REST_FRAMEWORK = {"DEFAULT_PAGINATION_CLASS": "rest_framework.pagination.LimitOffsetPagination"}  # reported: no PAGE_SIZE
```

It leaves alone:

- `pagination_class = None` and any other value, own or inherited, and any class attribute whose name speaks of
  pagination (Tandoor's `pagination_disabled = True`);
- a view (or run base) that overrides `paginate_queryset()` or `paginator`, or whose `list()`, `get()`,
  `get_queryset()` or `filter_queryset()` calls a paginator of its own (label-studio's `paginator(tasks, request)`);
- a view whose own or a run base's `list()`/`get()` calls neither `super().list(...)`, `super().get(...)` nor
  `self.list(...)`;
- a viewset routed only through `as_view({...})` maps that never map a method to `list` and registered with no router.
  The receiver resolves through lib/drf's `drf_cls_q`, so plane's `UserEndpoint`, which `app/urls/user.py` imports as
  `plane.app.views.UserEndpoint` (a package re-export, under the project's import root `apps/api/`), is left alone;
- a sliced queryset (`Order.objects.all()[:50]`) or a `get_queryset()` that slices;
- views whose rows the rule cannot tie to a model, projects that build `REST_FRAMEWORK` from something other than a
  dict literal or `dict(...)`, runs with no `REST_FRAMEWORK` (a reusable app), and test code;
- a pagination class with a page size of its own, or any `PAGE_SIZE` setting other than `None`.

**Gaps:** whether a table grows with use (predictions, comments, uploads) or stays small by nature (a project's
webhooks and storages, one user's tokens, one task's annotations, a singleton configuration row) is not in the code,
so the rule stays in `log`; a list view whose URL is never routed at all is reported; a pagination class set by
a third-party base view or in `__init__` is not seen; an `APIView` or `@api_view` that serialises a whole queryset
itself is not seen; a `PAGE_SIZE` read from configuration is taken as set.

**Corpus** (runs `drf-fix-lwp-<repo>` and `drf-fix-lwp2-<repo>` of the reworked rule, every match read):

| Repository | Commit | Matches (review) | Real | Small by nature |
|---|---|--:|--:|--:|
| HumanSignal/label-studio | `2f42caec` | 20 (11) | 3 | 17 |
| makeplane/plane | `723bb178` | 9 (10) | 3 | 6 |
| paperless-ngx/paperless-ngx | `faa6f09f` | 1 (1) | 0 | 1 |
| inventree/InvenTree | `939df605` | 1 (0) | 1 | 0 |
| wger-project/wger | `f903c66d` | 0 (0) | 0 | 0 |
| babybuddy/babybuddy | `1638cfb0` | 0 (0) | 0 | 0 |

Precision 7 of 31 read matches (23%; the review measured 6 of 22). Real: label-studio
`label_studio/tasks/api.py:1440` (`PredictionAPI`), `users/api.py:128` (`UserAPI`), `data_import/api.py:889`
(`FileUploadListAPI`); plane `apps/api/plane/space/views/issue.py:247`, `:398`, `:603` (a public board's comments,
reactions and votes); and the new clause's InvenTree `src/backend/InvenTree/InvenTree/settings.py:615`:
`LimitOffsetPagination` as the default with no `PAGE_SIZE`, so every InvenTree list returns all rows unless the client
sends `limit`. plane's `UserEndpoint` (the review's wrong match) is gone. label-studio's count grew because its views
now resolve through its import root (`from io_storages.api import ImportStorageListAPI` for
`label_studio/io_storages/api.py`): its ten S3, GCS, Azure, Redis and local-files storage list views are reported in
place of their two base views, all small by nature, as the review judged the bases.

Mode: `log`. At this precision it is an inventory a team reads once, not a check.

**Sources:** DRF API guide, [Pagination](https://www.django-rest-framework.org/api-guide/pagination/) (pagination is
off unless a class and a page size are set; `LimitOffsetPagination`'s `default_limit` is `PAGE_SIZE`); OWASP
[Django REST Framework Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Django_REST_Framework_Cheat_Sheet.html),
`DEFAULT_PAGINATION_CLASS`; OWASP API Security Top 10 2023,
[API4 Unrestricted Resource Consumption](https://owasp.org/API-Security/editions/2023/en/0xa4-unrestricted-resource-consumption/).
DRF's system check W001 is the reverse case (`PAGE_SIZE` without a class).
