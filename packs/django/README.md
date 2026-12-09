# Rerail rule pack: Django

Install it with Rerail ([`@neralabs/rerail`](https://www.npmjs.com/package/@neralabs/rerail)), not with npm: `rerail packs add django`, then add it to a repository in the dashboard. It needs Rerail 0.2.3 or newer.

The 22 `django-practice-*` rules are Rerail's own; none is a port of a linter rule. Each is advice that the Django docs
give, or that Django maintainers give again and again in code review, and that no linter checks. A rule was kept when
at least two independent sources gave the advice, one of them the Django docs or a Django core developer or Fellow;
when public apps held real violations of it; and when no existing lint rule makes the same check. The tools checked
were Ruff (its DJ, DTZ, INT, S and ASYNC rules among them), flake8-django, pylint-django, Bandit, django-upgrade,
django-migration-linter and Django's system checks; the Semgrep registry and orm-lens were read too, and their partial
overlaps are listed in [NOTES-django.md](NOTES-django.md). The first 20 rules were measured on 31 public Django apps;
the two later ones (`bulk_create` and data migrations: [the second table](#the-two-later-rules)) on 10 Django
repositories of a second corpus, listed in their details. Twelve more written with them did not pass the release bar
and are [candidates](candidates/README.md), not shipped.

Each rule reads the repository's Python files through the pack's own library
[`rules/lib/django.rerail`](rules/lib/django.rerail). Most rules read one file at a
time; many also follow names into the repository's other files. The model rules follow a model's bases, so fields,
Meta options and save()/delete()
overrides declared on a base in another module count (fk-id-not-relation, select-related-in-loop, model-init-override,
save-ignores-update-fields). function-decorator-on-method follows view bases; clean-field-returns-value and
modelform-clean-calls-super follow form bases; default-called-once follows the project's field classes derived from
Django's; task-arg-model-instance follows Celery tasks and task classes into the modules that define them;
settings-module-import finds the project's settings modules among all its files; dispatch-in-atomic-request and
select-for-update-outside-atomic read the ATOMIC_REQUESTS setting wherever the project sets it. Three rules follow
calls across files through the call graph of `python/calls`: dispatch-in-atomic-request (from a view to the dispatches
it reaches), select-for-update-outside-atomic (from a lock up to the callers that run it outside a transaction) and
sync-orm-reached-from-async (from an `async def` to the queries it reaches). These three do the most work across files
([what a run costs](#starting-values-and-what-a-run-costs)). Each rule's details below list what it misses.

Each rule is proven three ways: by its cases in `upstream/django-practice/authored/<id>/`, where a line ending in
`# caught` must be reported and no other line may be, run by the rule file's own test (`.test cases exactly`, which
reads the case directory as one repository and expects each `# caught` line; `rerail rules test <file>.rerail`); by a
run on 31 open-source Django apps at pinned commits ([the corpus](#the-corpus)), whose matches were read and judged real
or not (every match where a rule had at most 80, otherwise a spread sample of at least 80 with every matching repository
represented); and by an independent review of each rule that tried counterexamples against it, which were added to its
cases.

| Rule | Mode | Catches | Matches (repos) on 31 apps | Precision of read matches | Unseen apps (benchmark): judged matches real |
|---|---|---|---|---|---|
| `django-practice-exists-for-existence` | Steer | an inline queryset counted, loaded or truth-tested only to learn whether it has rows | 42 (17) | 100% (42 of 42) | 13 of 13 (5 apps) |
| `django-practice-count-not-len` | Steer | `len()` of an inline queryset whose rows are thrown away | 2 (2) | 100% (2 of 2) | no match |
| `django-practice-fk-id-not-relation` | Steer | `<obj>.<fk>.id` or `.pk` where the row already holds `<fk>_id` | 149 (25) | 99.3% (148 of 149) | 15 of 15 (4 apps) |
| `django-practice-select-related-in-loop` | Steer | a loop over an inline queryset that reads a relation of every row | 46 (17) | 100% (46 of 46) | 11 of 11 (2 apps) |
| `django-practice-bulk-not-loop` | Log | one create, save or get query per loop iteration | 1,533 (31) | 98.9% (89 of 90 read, a spread sample) | 29 of 30 (8 apps) |
| `django-practice-atomic-around-caught-db-error` | Steer | a database error caught inside atomic, around queries with no savepoint of their own | 5 (4) | 100% (5 of 5) | no match |
| `django-practice-select-for-update-outside-atomic` | Log | a `select_for_update()` in a function that a caller chain or a framework runs with no transaction open | 2 (2) | 100% (2 of 2) | no match |
| `django-practice-dispatch-in-atomic-request` | Steer | a task enqueued or a mail sent from a view, or code it calls, while ATOMIC_REQUESTS wraps the request in a transaction | 22 (2) | 100% (22 of 22) | 14 of 14 (2 apps) |
| `django-practice-task-arg-model-instance` | Steer | a model instance passed as an argument to a Celery task | 5 (2) | 100% (5 of 5) | no match |
| `django-practice-default-called-once` | Steer | a model field default that calls uuid4, random, now and the like once, at import | 1 (1) | 100% (1 of 1) | no match |
| `django-practice-model-init-override` | Steer | a model `__init__` that reads a field or changes the calling signature | 12 (10) | 100% (12 of 12) | 1 of 1 (1 app) |
| `django-practice-save-ignores-update-fields` | Steer | a model `save()` that sets a field and forwards `**kwargs` without handling `update_fields` | 155 (20) | 100% (155 of 155) | 21 of 23, 91% (7 apps) |
| `django-practice-lazy-translation-at-import` | Steer | non-lazy `gettext` called when the module is imported | 1,699 (14) | 100% (82 of 82 read, a spread sample) | 30 of 30 (6 apps) |
| `django-practice-clean-field-returns-value` | Steer | a form `clean_<field>()` that can end without returning the cleaned value | 21 (6) | 100% (21 of 21) | 3 of 3 (1 app) |
| `django-practice-modelform-clean-calls-super` | Steer | a `clean()` override on a ModelForm or model formset that never calls the parent's `clean()` | 30 (9) | 100% (30 of 30) | no match |
| `django-practice-function-decorator-on-method` | Steer | a view decorator put on a method without `method_decorator` | 8 (2) | 100% (8 of 8) | no match |
| `django-practice-middleware-ignores-streaming` | Steer | middleware reading `response.content` without handling streaming responses | 1 (1) | 100% (1 of 1) | 1 of 1 (1 app) |
| `django-practice-settings-runtime-assignment` | Steer | a runtime write to `django.conf.settings` | 92 (11) | 100% (92 of 92) | 4 of 4 (1 app) |
| `django-practice-settings-module-import` | Steer | an import of the project's settings module instead of `django.conf.settings` | 49 (11) | 100% (49 of 49) | 28 of 28 (3 apps) |
| `django-practice-sync-orm-reached-from-async` | Log | a blocking ORM query in an `async def`, written there or reached through the sync functions it calls | 12 (1) | 100% (12 of 12) | 14 of 14 (1 app) |

Matches are the engine's findings; a line that holds two matched shapes counts once per shape. In distinct lines:
lazy-translation-at-import 1,671, fk-id-not-relation 147, settings-module-import 48, select-related-in-loop 43,
exists-for-existence 41 and task-arg-model-instance 4; every other rule's matches are on distinct lines.

A match is real when the file holds the pattern, even if code elsewhere (a caller, a middleware, a settings wrapper,
a task class) makes it harmless there; a repository that disagrees turns the rule off. A rule steers where nearly
every read match was real in that sense. It logs where many matches do not hold the pattern, or where the pattern
holds but the advised rewrite is often unsafe in ways one file cannot show; each Log rule's details give the reason.
A rule ships, and starts on, only when more than 90% of its judged matches on apps it was not tuned or fixed on are
real, with at least 5 such matches in at least 2 apps; under that floor, only when no false match of it is known. For
the first 20 rules the tuning apps are the 31 of the corpus, and the unseen ones the other repositories of the benchmark
run on #1120's engine, whose matches were judged one by one (`bench/judge/<rule>.tsv` under
`~/rerail-bench/python-arch/`, one row per judged match): the last column above. For the two later rules the tuning
apps are the second corpus's 10 ([the second table](#the-two-later-rules)). The rules below the bar left the pack on
2026-11-30 and are [candidates](candidates/README.md).

Each rule also says what it guards against (its risk, such as data safety or performance), where its code lives
and how badly a violation can go. The Django pack's page in the dashboard filters its rules by risk and shows each
rule's risk and severity ([rule dimensions](../../docs/rule-dimensions.md)).

### The two later rules

Measured on the 10 Django repositories of a second corpus (linkding, healthchecks, paperless-ngx, label-studio, plane,
InvenTree, pretix, addons-server, DefectDojo, saleor), every match read. "Real" is judged per rule, by the
consequence; each rule's details give the criterion and the commits. Five more rules written with them (settings,
settings writes in tests and migrations) left the pack on 2026-11-30, below the release bar on the benchmark's
repositories: they are [candidates](candidates/README.md).

| Rule | Mode | Catches | Matches (repos) on 10 apps | Precision of read matches | Unseen apps (benchmark): judged matches real |
|---|---|---|---|---|---|
| `django-practice-bulk-ignore-conflicts-used` | Steer | objects from `bulk_create(ignore_conflicts=True)` used as the inserted rows, on a model a row can conflict on | 8 (3) | 100% (8 of 8) | no match |
| `django-practice-runpython-live-model` | Steer | RunPython code that reaches live model classes through a helper in another module | 8 (3) | 100% (8 of 8) | no match |

On #1120's engine, a benchmark on more repositories left both unchanged, with no match on its new repositories: still
100%.

## Django REST framework rules

The six `drf-practice-*` rules are Rerail's own Django REST framework rules, from the DRF docs and maintainers' review
advice, for safe serializers, permissions, querysets and pagination. They were the `drf` pack; their rule ids are
unchanged. They read DRF through [`rules/lib/drf.rerail`](rules/lib/drf.rerail), which includes `lib/django`, and stay
silent in a project that does not use DRF.

In reading order, by the harm each prevents. Every rule is on. Precision is the share of read corpus matches a
reviewer would ask to fix, from the re-measured runs in each rule's details. The DRF rules under the release bar left
the `drf` pack on 2026-11-30 and are candidates ([candidates/README.md](candidates/README.md)).

| Rule | Mode | Catches | Precision (read) |
|---|---|---|--:|
| `drf-practice-object-permission-skipped` | Steer | DRF practice: a handler that reads or changes its row itself, skipping the view's object permission | 3 of 3 |
| `drf-practice-view-without-permission` | Steer | DRF practice: a view that sets no permission classes in a project whose default permission is AllowAny | 9 of 9 |
| `drf-practice-declared-field-meta-ignored` | Steer | DRF practice: read_only_fields or extra_kwargs naming a declared serializer field | 8 of 8 |
| `drf-practice-validate-returns-value` | Steer | DRF practice: serializer validate_<field>() or validate() that can end without returning | 5 of 5 |
| `drf-practice-page-size-uncapped` | Steer | DRF practice: pagination that lets the client choose the page size with no upper bound | 6 of 6 |
| `drf-practice-related-field-not-prefetched` | Log | DRF practice: a list view's serializer reads a relation its queryset does not load | 31 of 31 |

## Starting values and what a run costs

All 28 rules start on, in the mode the tables above give them: 24 steer and 4 log. To turn one off, use its switch in
the On/off column of the Django pack's page in the dashboard, or set `on: false` for it with `repository_settings_set`
(`PUT /api/repository/settings`) for a repository or a checkout
([rule scoping](../../docs/rule-scoping.md#management-surfaces)); the same turns a rule back on or changes its mode.

The rules are written in `.rerail`, so they run apart from JSON rules: in the background, once the coding agent's
writes have settled (no write for 10 seconds, or the end of its turn), and in audits and `rerail scan` (internal testing). Each run reads
every Python file of the checkout, so an edit costs a whole run. Measured with the first 27 rules on (seven of them,
one a call-graph rule, are candidates now), on a 32-core machine, 16 threads:

| App | Python files | Time | Peak memory |
|---|--:|--:|--:|
| linkding | 229 | 13 to 15 s | 0.8 GB |
| netbox | 1,298 | 123 s | 4.7 GB |
| edx-platform | 4,459 | 251 s | 7.7 GB |

With fewer threads a run takes longer: by default a run gets half the machine's cores and half its memory, and
5 minutes after an edit or 10 minutes in a scan. So on a machine with less than about 10 GB of memory a run over a mid-size app like netbox is stopped at the
memory limit, and below about 16 GB a run over a large one like edx-platform; so is a run past its time limit. A
stopped run reports each of its rules as not run (`budget-exceeded`, naming the
setting to raise); other rules' results stand. To raise the limits, set `RERAIL_RR_MEMORY_MB`,
`RERAIL_RR_DEADLINE_MS` or `RERAIL_RR_THREADS` for Rerail
([Rules written in .rerail](../../docs/reference.md#rules-written-in-rerail)). How these figures were measured is in
[NOTES-django.md](NOTES-django.md#what-the-pack-costs-a-user).

## Rule details

What each rule matches beyond its one-line description: exact matching, what it leaves alone, gaps and sources.

### `django-practice-exists-for-existence`

Rerail's own rule, not a port. It matches, outside test files, a queryset written inline as a chain from a manager
(`Book.objects…`, `_default_manager`, `_base_manager`, through QuerySet methods that return a queryset), not a `raw()`
one, in three shapes: `<qs>.count()` with no arguments, compared with 0 or 1 as an emptiness test (`> 0`, `!= 0`,
`>= 1`, `== 0`, `< 1`, `<= 0`, and the mirrored `0 < …`, `1 > …`, …) or read for its truth; `len(<qs>)` in the same
positions; and `<qs>` itself read for its truth (`if Book.objects.filter(…):`, a `while` or `assert` test, `not …`,
`bool(…)`, a conditional expression's or comprehension's `if`, an `and`/`or` operand that is itself a test). The
queryset must be Django's: in a file that imports Django or Django REST framework, or starting at a model class of the
run (in a src layout too: `src/inventory/models.py` is the module `inventory.models`). The message names which of the
three shapes it is.

It leaves alone: a real count (`> 5`, `== 1`); chained comparisons (`0 < qs.count() < 10`, a range); querysets in
variables (the docs' "Don't overuse exists()" case: `if books: for b in books`); `if Book.objects:` (a manager is
always true, a different bug); `raw()` querysets (no `exists()`); `qs or other` used as a value; `count(x)` with
arguments; test files; a mongoengine `Document.objects.filter(…)`, the Document a class of the run, in a file that
does not import Django.

**Gaps:** querysets held in a name or returned by a method: a wider probe (any zero-argument `.count()` in a file
importing django) found 130 more matches, e.g. DefectDojo/django-DefectDojo `dojo/jira/views.py:286`
`existing_notes.count() == 0`, inventree/InvenTree `src/backend/InvenTree/order/models.py:1112`
`self.pending_line_items().count() == 0`; some are reused afterwards, so they are not taken. Related managers
(`item.sales_order_allocations.count() > 0`, InvenTree `stock/serializers.py:1562`;
`to_wishlist.lines.filter(…).count() > 0`, django-oscar `customer/wishlists/views.py:427`): about 15 of 40 sampled
were this shape and all were real, but a chain from a manager does not reach them. `first() is None`, and counts
stored in a variable then tested (`server_db_count = len(…)`; mathesar-foundation/mathesar
`mathesar/rpc/databases/configured.py:172`, which count-not-len reports instead). Harmless in context: nine matches
are data migrations on historical models that run once (e.g. inventree/InvenTree
`part/migrations/0144_auto_20251203_1045.py:45`, umap-project/umap `umap/migrations/0003_add_tilelayer.py:9`,
ansible/awx `awx/main/migrations/_galaxy.py:18`). It could match wrongly on a custom manager named `objects` whose
`filter()` returns no queryset; none appeared. A mongoengine `Document` imported from a module the engine cannot
resolve is still taken as Django's. orm-lens DOL001/DOL002 (a VS Code extension, regex) cover the `count()`
comparisons; nothing covers the `len()` or truth shapes.

**Sources:**
- Django docs, [Database access optimization: Use QuerySet.exists()](https://docs.djangoproject.com/en/5.2/topics/db/optimization/#use-queryset-exists): "Use `QuerySet.exists()` …if you only want to find out if at least one result exists, rather than `if queryset`."
- Django docs, [When QuerySets are evaluated](https://docs.djangoproject.com/en/5.2/ref/models/querysets/#when-querysets-are-evaluated): "Note: If you only want to determine if at least one result exists (and don't need the actual objects), it's more efficient to use `exists()`."
- NyanKiyoshi (Saleor maintainer), [saleor#19476](https://github.com/saleor/saleor/pull/19476#discussion_r3578344387), on `assert new_checkout.lines.count() == 0`: "Slightly faster (`COUNT(1)` is more expensive):"
- IKarbowiak (Saleor maintainer), [saleor#11129](https://github.com/saleor/saleor/pull/11129#discussion_r1015280098), on `len(TransactionEvent.objects.filter(...)) == 0`: "You could use `exists` here:"
- jacobtylerwalls (Django Fellow), [pylint-django#382](https://github.com/pylint-dev/pylint-django/issues/382): "it warns not to overuse exists(). So this check would really only be useful if it could tell with confidence that the queryset is not evaluated afterward." (Why only inline chains.)

### `django-practice-count-not-len`

Rerail's own rule, not a port. It matches `len(<qs>)` with one argument, `len` the builtin (not shadowed), and `<qs>`
an inline chain from a manager, not `raw()`, outside test files, unless the `len()` is an emptiness test: compared
with 0 or 1 as in `django-practice-exists-for-existence`, or read for its truth. Those are exists-for-existence's (fix:
`exists()`), so each shape is reported by exactly one rule.

It leaves alone: `len(<name>)` (the rows may be iterated after, where `len()` fills the cache usefully); `len()` of
anything not a manager chain; `raw()` querysets; a shadowed `len`; test files.

**Gaps:** related managers (`len(obj.rel.all())`) and querysets built in helpers. Both corpus matches are real:
mathesar-foundation/mathesar `mathesar/rpc/databases/configured.py:172` (stored, then tested `== 0`; `exists()`
would be better still) and nautobot/nautobot
`nautobot/core/management/commands/generate_performance_test_endpoints.py:88` (`model_class.objects.all()`, a
variable model).

**Sources:**
- Django docs, [Use QuerySet.count()](https://docs.djangoproject.com/en/5.2/topics/db/optimization/#use-queryset-count): "Use `QuerySet.count()` …if you only want the count, rather than doing `len(queryset)`."
- Django docs, [count()](https://docs.djangoproject.com/en/5.2/ref/models/querysets/#count): "A `count()` call performs a `SELECT COUNT(*)` behind the scenes, so you should always use `count()` rather than loading all of the record into Python objects and calling `len()` on the result (unless you need to load the objects into memory anyway, in which case `len()` will be faster)."
- raphaelm (pretix maintainer), [pretix#2003](https://github.com/pretix/pretix/pull/2003#discussion_r626892952), on `return len(ScheduledMail.objects.filter(rule=self))`: "1. Prefer .count() over len(): https://stackoverflow.com/a/14327086"

### `django-practice-fk-id-not-relation`

Rerail's own rule, not a port. It matches `<obj>.<fk>.id` and `<obj>.<fk>.pk`, read (not assigned), outside test
files, where `<fk>` is a ForeignKey, OneToOneField or ParentalKey without `to_field=` that `<obj>`'s model declares,
itself or through a base class of the run. The model is known three ways: `self` in a method of the model (92
matches); a name whose latest assignment in its scope is `M.objects….get|first|last|latest|earliest|create(…)` with M
a model class of the run, when nothing else in that scope binds the name (a `for` or comprehension target,
`with … as`, a tuple target, `except … as`, a walrus or `+=`; parameters are allowed, as they bind before the
assignment); and the target of `for x in M.objects…:` inside the loop body, when the body binds the name in no other
way (57 matches for these two).

It leaves alone: a key read only for its truth or compared with None (`if not self.owner.id:`, `bool(self.author.pk)`,
`self.tax_rule.pk is None`): these ask "is the related object saved yet?", which `<fk>_id` does not answer for an
unsaved object just assigned (healthchecks/healthchecks `hc/api/models.py:1422`, django-oscar/django-oscar
`catalogue/reviews/abstract_models.py:229`, pretix/pretix `base/models/orders.py:2482`); `x.<fk>.pk = None` (a
store); `to_field=` relations; other attributes of the related object; parameters and any object whose model is not
known; non-model classes reusing a field name.

**Gaps:** one wrong match: readthedocs/readthedocs.org `readthedocs/organizations/models.py:239`
`self.stripe_customer.id`: the target, dj-stripe's `Customer`, keeps the Stripe id in `id` and its primary key in
`djstripe_id`, so `stripe_customer_id` is not the same value. The rule assumes `.id` is the target's primary key; for
a target outside the run it cannot check that. The broader form (any `x.<fk>.id|pk` with `<fk>` a FK name of some
model in the run, x not `self`/`request`, fk not `user`) gave 867 more matches in 28 repos; a sample of 30 had about
22 real; the wrong ones are non-model wrappers sharing the attribute name (saleor/saleor
`saleor/checkout/webhooks/calculate_taxes.py:46` `line_info.line.pk`; zulip/zulip `corporate/views/upgrade.py:164`
`billing_session.remote_server.id`; rafalp/Misago `misago/posting/views/start.py:204` `state.thread.id`;
WeblateOrg/weblate `weblate/trans/tasks.py:1711` `project_language.language.id`), so reads in views, serializers and
helpers through parameters stay a gap. Harmless in context: some matches also read other fields of the same related
object, so the row is loaded anyway and `_id` saves nothing there (archesproject/arches
`arches/app/models/models.py:1580`; pretix/pretix `src/pretix/base/models/waitinglist.py:215`); and `select_related`
may have cached it. `_id` is still the right read.

**Sources:**
- Django docs, [Use foreign key values directly](https://docs.djangoproject.com/en/5.2/topics/db/optimization/#use-foreign-key-values-directly): "If you only need a foreign key value, use the foreign key value that is already on the object you've got, rather than getting the whole related object and taking its primary key. i.e. do: `entry.blog_id` instead of: `entry.blog.id`"
- raphaelm (pretix maintainer), [pretix#4735](https://github.com/pretix/pretix/pull/4735#discussion_r1948869482), on `order.customer.id == self.request.customer.id`: "More than a style change: saves us a database query here :)"
- raphaelm, [pretix#2965](https://github.com/pretix/pretix/pull/2965#discussion_r1044466434): "property_id does not require the property object to be loaded from the database. We can save a SQL query here by using property_id and removing the prefetch related :+1:"
- maarcingebala (Saleor), [saleor#11239](https://github.com/saleor/saleor/pull/11239#discussion_r1044302502): "Doesn't `webhook.app.id` make a database query? Could be `webhook.app_id` instead I guess."
- leeandher (Sentry maintainer), [sentry#120908](https://github.com/getsentry/sentry/pull/120908#discussion_r3715820538): "`.organization` does a join via Django. Either way we only use the ID, so switching it with `project.organization_id` avoids this whole thing"

### `django-practice-select-related-in-loop`

Rerail's own rule, not a port. It matches a `for x in <qs>:` statement or a comprehension's `for x in <qs>`, where
`<qs>` is an inline chain from a manager without `values()`, `values_list()` or `raw()`, or `<qs>.iterator(…)` (`<qs>`
may be the manager there), reported at the queryset, when the code run per row (outside nested defs, lambdas and
classes) does one of:
- reads a related manager as `prefetch_related()` would cache it: `x.<rel>.all()` with nothing chained after it
  (iterated, listed), `x.<rel>.count()` or `x.<rel>.exists()`, and the chain has no `prefetch_related` (32 matches).
  When the model is a class of the run, `<rel>` must be one of its many-to-many fields or a name it (and its bases in
  the run) does not define: a field of another kind, or a method or `@property`/`@cached_property` returning a
  queryset, is not prefetchable by that name (`prefetch_related('active_tags')` raises). Over `.iterator()` without
  `chunk_size`, which prefetches nothing (Django 5.0 raises with prefetch_related), this shape is left alone.
- reads `x.<fk>.<attr>` (not `.id`/`.pk`) with `<fk>` a ForeignKey/OneToOneField of the iterated model, which must be
  a model class of the run (`Book.objects…`, declared directly or through a base), and the chain has neither
  `select_related` nor `prefetch_related` (14 matches).

The message names the relation and the fix (`.prefetch_related('<rel>')` / `.select_related('<fk>')`), and says to
leave it when the loop stops after a row or two. Loops over `.iterator()` are matched too: ansible/awx
`awx/main/management/commands/regenerate_secret_key.py:62` reads `credential.credential_type` over
`Credential.objects.iterator()`; rafalp/Misago `misago/users/management/commands/synchronizeusers.py:32` reads
`user.followed_by.count()` and `user.follows.count()` over `User.objects.iterator(chunk_size=50)`.

It leaves alone: `x.<rel>.filter(…)`, `.exclude()`, `.order_by()`, `.all().update()`, `.all().values_list()`: these
query on every call even after a prefetch, so prefetch_related is not their fix (e.g. LibrePhotos/librephotos
`apps/backend/api/albums/auto_albums.py:280` `album_thing.photos.filter(hidden=False).count()`, pretix/pretix
`src/pretix/base/migrations/0069_invoice_prefix.py:11` `e.invoices.all().update(…)`); `x.<fk>_id`, `x.<fk>.pk`,
`x.<fk>.id` (fk-id-not-relation's); querysets in variables (they may be prefetched where built); unknown models for
the FK shape; test files.

**Gaps:** querysets from `get_queryset()`, names or helpers; template and serializer loops; the FK shape when the
model is not a class of the run; any `select_related(…)` in the chain silences the FK shape even if it names another
relation. 18 of the 46 matches are data migrations, where the loop runs once (e.g. pretix/pretix
`src/pretix/base/migrations/0084_questionoption_position.py:10`, saleor/saleor
`saleor/product/migrations/0074_auto_20181010_0730.py:27`); they are real, and Saleor's reviewers ask for bulk work
there too. When the model is not a class of the run (a variable model, a model of another package), a property
returning a queryset cannot be told from a related manager and is reported as one, as is any attribute with a
zero-argument `.exists()`/`.count()`; none appeared. orm-lens DOL007 and `orm-lens nplusone` detect N+1 queries too.

**Sources:**
- Django docs, [Retrieve everything at once if you know you will need it](https://docs.djangoproject.com/en/5.2/topics/db/optimization/#retrieve-everything-at-once-if-you-know-you-will-need-it): "This is particularly important if you have a query that is executed in a loop, and could therefore end up doing many database queries, when only one was needed." Then: "Use `QuerySet.select_related()` and `prefetch_related()`".
- laymonage (Wagtail core), [wagtail#13155](https://github.com/wagtail/wagtail/pull/13155#discussion_r2140588959): "Add `select_related` for `site`? … Otherwise this would add one query for every site and setting that the group has permission for."
- ababic (Wagtail), [wagtail#10850](https://github.com/wagtail/wagtail/pull/10850#discussion_r1399730106), on `[(site.root_page.path, str(site)) for site in Site.objects.all()]`: "Little optimisation opportunity here..."
- sahil839 (Zulip), [zulip#38770](https://github.com/zulip/zulip/pull/38770#discussion_r3039004820), on `for field_value in CustomProfileFieldValue.objects.filter(field=field):`: "This will not be efficient if large number of users have set the field value as this does DB query in a loop."

### `django-practice-bulk-not-loop`

Rerail's own rule, not a port. In the body of a `for` statement or a comprehension (not in a def or lambda nested in
it), it matches three shapes. (1) `<qs>.create(...)` on a manager chain (`X.objects.create`,
`X.objects.using(db).create`) whose result is dropped (a statement of its own) or only passed to `.append(...)` →
`bulk_create()`. (2) `<v>.save(...)` where `<v>` is the loop's own target (alone or in a tuple target) and the call has
no positional argument (Model.save() takes keywords only) → `bulk_update()` or `QuerySet.update()`. (3)
`X.objects.get(...)`, or `.first()`/`.last()` at the end of a manager chain, whose arguments or chain read the loop
variable (keyword names, attribute names, a `.using(alias)` argument and a `**{field: value}` key are not reads; a
`.first()`/`.last()` after `order_by(...)` is left out) → `in_bulk()` or one `filter(..__in=...)` query. The message
names the shape and says that bulk methods skip save() and the pre_save/post_save signals.

It leaves alone: a created row used at once (`book = X.objects.create(...)`); `.save()` on another object or with a
positional argument (Misago's `form.save(state)`); a lookup that does not depend on the loop; a manager whose model is
the loop variable or a name the loop body assigns (`for model in models: model.objects.get(...)`, awx's
`object_cls = apps.get_model(...)`), because each iteration hits another table; chains with `select_for_update()`
(one row lock per iteration is the point: label-studio `next_task.py`, InvenTree `build/tasks.py`, Weblate
`accounts/tasks.py`); a loop over databases (`for alias in connections: X.objects.using(alias).get(pk=pk)`) or over
lookup columns (`filter(**{field: value})`), which no bulk query joins; `filter(k=v).order_by(...).first()` per key,
the newest row per group, which needs a Subquery or window query rather than in_bulk (8 corpus lines, e.g. zulip
`zerver/migrations/0509_fix_emoji_metadata.py`, kiwitcms `tcms/testcases/migrations/0006_merge_text_field_into_testcase_model.py`);
a `.save()` whose loop moves a number field of the target from its old value (`v.hits -= 1`, `v.hits = v.hits + n`,
with a number literal step or a field some model of the run declares numeric): bulk_update would write the
Python-computed values and keep the lost update; the fix is
`update(hits=F("hits") - 1)` (1 corpus line, openedx `lms/djangoapps/lti_provider/signals.py`; a string built on
its old value, `v.name = v.name + suffix`, stays reported); test code (including `test.py`, `testing/` and `unittests/`).

**Gaps:** the commonest bulk_create shape, `book = Book(...); book.save()` (only the loop's own target's save() is
read); loops in helpers, `while` loops, `.update()`/`.delete()` per row, `get_or_create` per row, related-manager
`.create`, and loops written through `map`. It can match wrongly on a custom manager method named `create` with
another signature: the one not-real match read, mozilla/addons-server `src/olympia/addons/serializers.py`
(`ActivityLog.objects.create(amo.LOG.MAX_APPVERSION_UPDATED, …)`). Harmless or deliberate in context (the pattern
holds, but the rewrite would change behaviour): allegro/ralph `src/ralph/networks/models/networks.py`
(`network.save(update_subnetworks_parent=False)`, a custom save), netbox `netbox/dcim/models/racks.py`
(`rack.snapshot(); rack.save()` for the change log), cvat `cvat/apps/dataset_manager/project.py` (commented "We need
label_id here, so we can't use bulk_create here"), umap `umap/management/commands/migrate_to_S3.py`
(`datalayer.save(force_update=True)` writes the file), DefectDojo `dojo/api_v2/views.py` (per-item `create` inside
`try`). 628 of the 1,533 matches are in migrations. The precision is from a spread sample of 90 matches, 2-3 per
repository, every repository represented.

**Sources:**
- Django docs, [Database access optimization: Create in bulk](https://docs.djangoproject.com/en/5.2/topics/db/optimization/#create-in-bulk): "When creating objects, where possible, use the `bulk_create()` method to reduce the number of SQL queries." Same page, Update in bulk: "When updating objects, where possible, use the `bulk_update()` method to reduce the number of SQL queries."
- Django docs, [bulk_create()](https://docs.djangoproject.com/en/5.2/ref/models/querysets/#bulk-create): "The model's `save()` method will not be called, and the `pre_save` and `post_save` signals will not be sent."
- IKarbowiak (Saleor maintainer), [saleor#8851](https://github.com/saleor/saleor/pull/8851#discussion_r787514348): "I'm not sure about this save in the for loop. For big databases, it's gonna take forever. IMO we should prepare the list of stock objects to update and then use `bulk_update` with `batch_size` defined."
- IKarbowiak, [saleor#9526](https://github.com/saleor/saleor/pull/9526#discussion_r923079835): "We could use `bulk_update` instead of saving every line separately."
- jeremystretch (NetBox lead), [netbox#20611](https://github.com/netbox-community/netbox/pull/20611#discussion_r2469425637): "have you considered setting the updated value on each VLANRange instance in the queryset, and then calling `bulk_update()` (with perhaps `batch=100`) to update the database more efficiently?"
- laymonage (Wagtail core), [wagtail#12564](https://github.com/wagtail/wagtail/pull/12564#discussion_r1838085969): "Can we use `bulk_create` here to speed it up".
- felixxm (Django Fellow), [django#18105](https://github.com/django/django/pull/18105#discussion_r1580866309), the caveat: "We have to remember that `bulk_create()` doesn't call `save()` and will not emit signals, so this change can be backward incompatible for some projects. … Not sure it's worth changing."

Why Log: the pattern holds in nearly every match, but the advised rewrite is safe only where save() overrides, signals
and per-row side effects do not matter, which one file cannot tell. Of the 90 read, about one in eight (11) sit on a
custom save, signal-driven change logging, a per-row `try`, or code that needs each new id at once, where a bulk call
would change behaviour; felixxm's caveat says the same. Many loops are also small and bounded (a handful of settings
rows in a migration). The rule records where per-row queries are; a Steer variant could be limited to migrations
using `apps.get_model` (historical models have no custom save()), which hold 628 of the 1,533 matches.

### `django-practice-atomic-around-caught-db-error`

Rerail's own rule, not a port. It matches an `except` clause of a `try` that runs inside an atomic region (a
`with transaction.atomic():` body, `with atomic() as sid:`, or an `@transaction.atomic`/`@atomic(...)` function, with
no nested def, lambda or class between), when the clause catches `DatabaseError`, `IntegrityError`,
`OperationalError`, `DataError`, `ProgrammingError` or `InternalError` from `django.db` or `django.db.utils` (alone, in
a tuple, or `as e`), and the try body (not a nested def) holds a database call outside any `with atomic()` nested in
the try body (an `atomic(savepoint=False)` there does not count: it makes no savepoint): `.save()` on any receiver but
Django's cache, `.delete()` with no positional argument (not `cache.delete(key)`), `.update()` on a queryset chain
(`X.objects.filter(...)`, `obj.rel.filter(...)`; not a dict's update), `.create()`, `.bulk_create()`,
`.bulk_update()`, `.execute()`/`.executemany()` on any receiver, or a queryset method that evaluates (one that returns
no new queryset). The report sits on the `except` line. The message says the try body "runs a database query": it
also fires on read-only try bodies, which break the transaction the same way.

It leaves alone: a try body whose writes sit in their own `with transaction.atomic():` (the docs' fix); handlers whose
every path ends in `raise` (last statement `raise`, or an if/elif/else every branch of which ends in `raise`,
recursively), since the error still leaves the block and rolls it back; handlers that call
`transaction.savepoint_rollback(...)` or `transaction.set_rollback(True)`; `get_or_create`/`update_or_create` (they
wrap their insert in a savepoint), and queryset chain steps like `select_for_update()` (they run nothing);
`except ValueError` and other non-database errors; bare `except:`/`except Exception` (no source covers them, and they
usually log and re-raise); test files. On the corpus this leaves alone archesproject/arches
`arches/app/models/graph.py` (both branches raise) and `arches/app/views/api/workflow.py`
(`select_for_update().update_or_create(...)`).

**Gaps:** `ATOMIC_REQUESTS` and an atomic in a caller, helpers that write, and wrappers such as Saleor's
`traced_atomic_transaction()` (not treated as atomic here).
Handlers that re-raise inside a nested `try`/`with`/`match` count as not re-raising. Matches (all real):
archesproject/arches `arches/management/commands/packages.py` (map layer `save()` in a loop, IntegrityError printed,
loop continues), goauthentik/authentik `authentik/core/api/users.py` (`service_account`: creates inside
`with atomic()`, IntegrityError turned into a 400 response, and the block then exits normally), pretix/pretix
`src/pretix/base/services/cart.py` (`@transaction.atomic(durable=True)` `_perform_operations`:
`op.position.save(force_update=True)` swallowed with `pass` and more queries follow, the exact bug of ticket 21134),
pretix/pretix `src/pretix/base/datasync/datasync.py` (`select_for_update(nowait=True).get()` and `save()`,
`DatabaseError` → `continue`; harmless in context because nothing else runs in that block), saleor/saleor
`saleor/graphql/product/utils.py` (`update_ordered_media`: per-media `save()` in a loop, DatabaseError logged, loop
continues).

**Sources:**
- Django docs, [Controlling transactions explicitly](https://docs.djangoproject.com/en/5.2/topics/db/transactions/#controlling-transactions-explicitly): "If you catch and handle exceptions inside an `atomic` block, you may hide from Django the fact that a problem has happened. This can result in unexpected behavior. This is mostly a concern for `DatabaseError` and its subclasses such as `IntegrityError`. After such an error, the transaction is broken and Django will perform a rollback at the end of the `atomic` block. … The correct way to catch database errors is around an `atomic` block as shown above. If necessary, add an extra `atomic` block for this purpose."
- RichardOfWard, [Django ticket #21134](https://code.djangoproject.com/ticket/21134): "Catching a database error inside transaction.atomic and then subsequently issuing more database commands before the end of the atomic block leads to a silent implicit rollback of the subsequent commands in Atomic's __exit__, even when there is no current exception."
- Anssi Kääriäinen (core), same ticket, comment 3, on `with transaction.atomic(): … try: r2.save(force_insert=True) except IntegrityError: r2.save(force_update=True)`: "The last assert fails."
- Aymeric Augustin (core, author of `atomic`), same ticket, comment 4, giving the inner `with transaction.atomic():` fix: "it's unrealistic to hope that everyone will do that without complaining".

### `django-practice-select-for-update-outside-atomic`

Rerail's own rule, not a port. It matches `<qs>.select_for_update(…)` in a def f outside test files, not inside an
atomic region, when f may run with no transaction open: f is an entry point, or a function that may run with no
transaction open calls f (through the cross-file call graph) at a call outside any atomic region. An entry point is a
def nothing outside tests calls, by a known target, by a call of unknown or unresolved target spelled with its name,
or by being handed as an argument to a function of the run; that has a shape a framework calls (decorated, taking
`request`, a method of a class that is neither a model nor a model's base, or handed to a call outside the run such
as `signal.connect(f)`); and that is not a view of a project with ATOMIC_REQUESTS (dict entry, subscript assignment
or keyword). An atomic region is a `with transaction.atomic()` body; a with-item after an atomic item
(`with transaction.atomic(), self.lock_rows(qs):`); the body of a with whose item calls a wrapper named like atomic
(HumanSignal/label-studio's `conditional_atomic(...)`) or a context manager of the run that yields inside a
transaction (WeblateOrg/weblate's `source_operation(component)`); an `@transaction.atomic` or
`@method_decorator(transaction.atomic)` def, a method of a class decorated
`@method_decorator(transaction.atomic, name="dispatch")` (or its own name), a def under a decorator of the run whose
wrapper calls it in a transaction (Weblate's `@source_operation_method`), or a def decorated with a context manager that
opens one (saleor/saleor's `@traced_atomic_transaction()`). A context manager the call graph cannot resolve (one
imported by a relative import of two or more dots) is matched by name against the run's context managers (saleor's
`transaction_with_commit_on_errors()`). The message says how f is reached
(`` `g` calls it outside a transaction at p:l `` or "no code in the project calls it").

It leaves alone: a lock switched on by a parameter (`if lock: qs = qs.select_for_update()`, zulip's `lock_message`)
or by a test on atomicity (`if self.is_atomic:`, `… if connection.in_atomic_block else …`); a function that exits
early on atomicity first (`if not connection.in_atomic_block: raise RuntimeError(...)`, pretix's `lock_objects`;
netbox's `cache_presave_scope_fields` returns); `qs = qs.select_for_update(…)` that the same function evaluates
inside its own atomic block (goauthentik/authentik's `delete_in_batches`); a def handed to a function of the run
(mozilla/pontoon's `self.run_import(import_uploaded_file, …)`); uncalled plain functions and model methods (helpers
whose callers hold the transaction); `@property`/`@cached_property` defs, which are read, not called (saleor's
`Reordering.ordered_node_map`); callers in test code (TestCase holds a transaction); test files.

**Gaps:** querysets returned by a helper and evaluated by the caller (the caller's call site is not judged); class
attribute querysets; transactions opened through `set_autocommit(False)`; the call graph is context-insensitive, so a
function reached both inside and outside a transaction is reported for the bare path. Both matches are real by that
path and harmless in context: inventree/InvenTree `src/backend/InvenTree/order/api.py:707` (`check_received`, reached
from `CommonBulkDeleteMixin._delete` through `validate_delete`; the one viewset using it wraps `bulk_delete` in
atomic) and WeblateOrg/weblate `weblate/trans/models/component.py:7664` (`update_enforced_checks`, called from
`Component.after_save`, which `save()` runs with no transaction of its own). On SQLite, `select_for_update()` is
ignored.

**Sources:**
- Django docs, [select_for_update()](https://docs.djangoproject.com/en/dev/ref/models/querysets/#select-for-update): "Evaluating a queryset with ``select_for_update()`` in autocommit mode on backends which support ``SELECT ... FOR UPDATE`` is a :exc:`~django.db.transaction.TransactionManagementError` error because the rows are not locked in that case. If allowed, this would facilitate data corruption and could easily be caused by calling code that expects to be run in a transaction outside of one."
- Django docs, same section: "Although ``select_for_update()`` normally fails in autocommit mode, since :class:`~django.test.TestCase` automatically wraps each test in a transaction, calling ``select_for_update()`` in a ``TestCase`` even outside an :func:`~django.db.transaction.atomic` block will (perhaps unexpectedly) pass without raising a ``TransactionManagementError``."
- Aymeric Augustin (core), [ticket #22491](https://code.djangoproject.com/ticket/22491): "Otherwise we'll have to document that code involving select_for_update should be tested in a TransactionTestCase."
- Adam Johnson, [select_for_update and transactions (bad dev UX in a feature)](https://www.mail-archive.com/django-developers%40googlegroups.com/msg56292.html): "FWIW I always recommend enabling ATOMIC_REQUESTS and ensuring transactions are used by default in other code paths such as background tasks."

Why Log: Django raises TransactionManagementError the first time an unguarded path runs on PostgreSQL, so real
projects reach these sites only from transactions the call graph cannot see per path; both corpus matches are of that
kind. Most `select_for_update()` calls written outside a lexical atomic block are locking helpers whose callers hold
the transaction (293 such calls in non-test code of the 32 cloned apps, 155 of them PostHog's); the rule reports only
the ones it can show to run bare, and the bare path it shows may not be one production takes.

### `django-practice-dispatch-in-atomic-request`

Rerail's own rule, not a port. It reports nothing unless a non-test file of the run (in practice a settings module)
turns ATOMIC_REQUESTS on with the literal True: a dict entry `"ATOMIC_REQUESTS": True`,
`DATABASES[...]["ATOMIC_REQUESTS"] = True`, `ATOMIC_REQUESTS=True` as a keyword (`dict(...)`, `.update(...)`), or the
entry's value a parameter whose default is True (mozilla/addons-server's `get_db_config(..., atomic_requests=True)`).
Then it matches a dispatch in a view, or in a function a view reaches through the cross-file call graph (not through
a call in a lambda or def written inside `on_commit(...)`). A view is a def whose first parameter is `request` and that is not a method,
nor the inner `def middleware(request)` of a function-style middleware `def m(get_response)` (Django wraps only the
resolved view in the transaction), or any method of a Django or DRF view class; not an async def, and not a view
marked non-atomic: `@non_atomic_requests` on the def or the class (`method_decorator` included),
`non_atomic_requests(...)` anywhere in the class body (on a method, or allegro/ralph's and addons-server's `as_view`
overrides), or a urls-level `non_atomic_requests(views.f)`. A dispatch is what lib/django's side-effect vocabulary
matches: `.delay()`, `.apply_async()`, `.send_task()`, `.enqueue()`/`.aenqueue()` on a receiver that can be a task,
django-q `async_task()`, `send_mail`/`send_mass_mail`/`mail_admins`/`mail_managers`, and `.send()` on an
`EmailMessage`. The message names the call.

It leaves alone: calls in a lambda or def written inside `transaction.on_commit(...)` or `<connection>.on_commit(...)`
(a call that is the argument itself runs at once and is reported); `.delay_on_commit()`;
calls inside an atomic block; and tasks that already wait for the commit (`@app.task(base=X)` where X's `apply_async`/`delay`
calls `transaction.on_commit`, every send of a run whose app is `Celery(..., task_cls=X)` for such an X, as
addons-server's `AMOTask`), calls in an except handler whose every path re-raises (the request rolls back, so an
on_commit callback would drop the failure mail), `r = t.apply_async(...)` whose result the function reads afterwards,
and `.delay()` on a parameter or local (`client.delay(2.0)`); env-driven settings (`env.bool(...)`); a top-level
`ATOMIC_REQUESTS = True`, which Django never reads (readthedocs' settings class and taigaio/taiga-back set it so, and
run in autocommit); test files.

**Gaps:** views whose first parameter is not named `request`; dispatches reached only through framework code (DRF
calling a serializer's `create` is found only when a view calls it), signals, or calls of unknown target; the
ATOMIC_REQUESTS fact is global to the run, so a monorepo holding an atomic and a non-atomic project applies it to
both. Only 5 of the 31 apps turn it on (ansible/awx, openedx/edx-platform, allegro/ralph, django-oscar,
mozilla/addons-server); ralph, oscar and addons-server have no match. The 22 are ansible/awx (6:
`awx/conf/views.py:133` and `:151` send `reconfigure_rsyslog` right after wrapping the neighbouring send in
`connection.on_commit`; `awx/api/views/__init__.py:551`, `:2565`, `:2591`; `awx/api/serializers.py:2361`, reached
from a view) and openedx/edx-platform (16: grading views' `update_credit_course_requirements.delay`,
`rerun_course_task.delay` after `CourseRerunState.objects.initiated(...)` writes the row the task updates,
`reset_student_course.delay` after `CourseResetAudit.objects.create(...)`, activation and verification mails).
Possibly harmless in context, still real: awx's tasks go through dispatcherd's pg_notify broker; if it publishes on
Django's connection, PostgreSQL delivers the NOTIFY only at commit.

**Sources:**
- Django docs, [Tying transactions to HTTP requests](https://docs.djangoproject.com/en/stable/topics/db/transactions/#tying-transactions-to-http-requests): "It works like this. Before calling a view function, Django starts a transaction. If the response is produced without problems, Django commits the transaction. If the view produces an exception, Django rolls back the transaction."
- Django docs, [Performing actions after commit](https://docs.djangoproject.com/en/stable/topics/db/transactions/#performing-actions-after-commit): "Sometimes you need to perform an action related to the current database transaction, but only if the transaction successfully commits. Examples might include a background task, an email notification, or a cache invalidation."
- Celery docs, [Tasks: Database transactions](https://docs.celeryq.dev/en/stable/userguide/tasks.html#database-transactions): "There is a race condition because transactions are atomic. This means the article object is not persisted to the database until after the view function returns a response. If the asynchronous task starts executing before the transaction is committed, it may attempt to query the article object before it exists."
- TestDriven.io, [Working with Celery and Django Database Transactions](https://testdriven.io/blog/celery-database-transactions/): "Since the task executes immediately, user = User.objects.get(pk=user_pk) fails as the user is not in the database because the transaction in Django has not yet been committed."

### `django-practice-task-arg-model-instance`

Rerail's own rule, not a port. It matches an argument of a Celery send, `t.delay(...)`, `t.s(...)`, `t.si(...)`
(positional and keyword), `t.apply_async((x,))`, `t.apply_async(args=[x])` or `t.apply_async(kwargs={"k": x})`,
where `t` resolves through imports, possibly to another module, to a def decorated `@shared_task`, `@app.task(...)`
or any decorator named `task`, and the argument holds a model instance: `self` in a model's method; `request.user` or
`self.request.user`; a model constructor `M(...)`; `M.objects.get/create/first/last/earliest/latest(...)` not after
`values()`/`values_list()`; `get_object_or_404(...)`; a parameter annotated with a model class; a name the same
function assigns from one of those; the target of `for x in <queryset>:` over a queryset not through
`values()`/`values_list()`; a value the type program proves is a model instance (python/types' `proven_type`:
`x = make_order()` where the helper returns `Order(...)`). Model classes resolve across the run. Test files are skipped.

It leaves alone: `x.pk`, ids and other plain values; `.get()` after `values()`/`values_list()` and loops over them
(dicts and tuples, the shape the rule asks for); sends of plain functions that are not tasks (`send_report.delay(x)`
on an undecorated def); test files.

**Gaps:** instances returned by helpers the type program cannot follow (taiga's `get_object_or_error(...)`), unannotated
parameters (paperless-ngx's signal handler `add_or_update_document_in_llm_index(sender, document)`), related objects
(`order.customer`), instances inside lists. Reading `proven_type` runs the typing program: on DefectDojo 60 s against
21 s without it (it once ran over 60 minutes there: ENGINE-BUGS.md, bug 9). The corpus numbers here were measured
without it; it found no corpus match the syntactic forms miss when it was tried. The 5 matches are in taigaio/taiga-back
(`taiga/export_import/api.py:64`, `:367`, and two on `taiga/export_import/management/commands/dump_project_async.py:66`)
and paperless-ngx/paperless-ngx (`src/documents/tasks.py:800`). Both projects set a pickle serializer (taiga
`CELERY_TASK_SERIALIZER = "pickle"`, paperless `"signed-pickle"`), so the sends work and ship snapshots that may be
stale when the worker runs: the stale-data half of the advice.

**Sources:**
- Celery docs, [Tasks: State](https://docs.celeryq.dev/en/stable/userguide/tasks.html#state): "Another gotcha is Django model objects. They shouldn't be passed on as arguments to tasks. It's almost always better to re-fetch the object from the database when the task is running instead, as using old data may lead to race conditions."
- Celery docs, [Calling Tasks: Serializers](https://docs.celeryq.dev/en/stable/userguide/calling.html#serializers): "The primary disadvantage to JSON is that it limits you to the following data types: strings, Unicode, floats, Boolean, dictionaries, and lists."
- nanorepublica, [Never can pass Django model objects to Celery tasks?](https://forum.djangoproject.com/t/never-can-pass-django-model-objects-to-celery-tasks/43893) (Django Forum): "Typically you pass just the primary key(s) of the model. The first line then does a Model.objects.get(pk=model_pk) … The benefit of this approach is you get the latest version of the model over a potentially stale version passed through memory."
- OddBird, [Serializing Things for Celery](https://www.oddbird.net/2017/03/20/serializing-things/): "Given that the safest way to do so is to use a serialization format that only includes primitive data types, how can we send custom objects around?"

### `django-practice-default-called-once`

Rerail's own rule, not a port. It matches, inside the `default=` or `limit_choices_to=` argument of a Django model
field call (a `…Field` or relation class of `django.db.models`, `django.contrib.postgres.fields`,
`django.contrib.gis.db.models` or `modelcluster.fields`, or a class of the run derived from one, such as
`class ShortUUIDField(models.CharField)`), a call whose callee resolves (through `import uuid`, `from uuid import
uuid4`, aliases) to `uuid.uuid1/4/6/7`, any `secrets.*` or `random.*`, `os.urandom`,
`django.utils.crypto.get_random_string`, `time.time`, `datetime.datetime.now/utcnow/today`, `datetime.date.today` or
`django.utils.timezone.now/localtime/localdate`, anywhere in the value (`str(uuid4())`, `uuid4().hex`,
`timezone.now() + timedelta(days=7)`, `now().isoformat()`, `{"date__lte": date.today()}`) but not inside a lambda. It
reports the varying call, naming it.

It leaves alone: a callable (`default=uuid.uuid4`, a module-level function, a lambda); deterministic calls
(`uuid.uuid5(NAMESPACE, "x")`); the defaults Django's check fields.W161 reports. W161 compares the value with the
current UTC time (±10 s), only on DateField, DateTimeField and TimeField, so the rule leaves alone exactly these whole
defaults: `timezone.now()`, `timezone.localtime()` or `datetime.utcnow()` on a DateTimeField, their `.date()` on a
DateField and `timezone.now().time()`/`utcnow().time()` on a TimeField, and `date.today()`/`timezone.localdate()` on
a DateField. A naive `datetime.now()`/`datetime.today()` is local time, which W161 reports only when TIME_ZONE is UTC
(verified with Django 5.2), so it is reported, as are arithmetic, `.year`, `.isoformat()` and other field classes. It
also leaves alone migrations (a one-off `AddField` default is computed once on purpose), test code, and `default=` of
anything that is not a model field (argparse, pydantic, `dict.get`, cache `get_or_set`).

**Gaps:** third-party field classes outside the modules above; a callee no import resolves
(`__import__("datetime").datetime.now()`); project wrappers (`default=make_token()` where `make_token` returns a
random value); form-field `initial=` and DRF serializer `default=`, which have the same flaw but are not model fields.
On the corpus the only match is HumanSignal/label-studio `label_studio/users/models.py`
(`year = models.IntegerField(..., default=datetime.datetime.now().year)`, a module-level field the process freezes at
the year it started). A text search of the corpus for the same calls in any `default=` found no other model field
outside migrations: the rest are argparse/pydantic defaults and archesproject/arches migrations
(`AddField(... default=datetime.datetime.now(), preserve_default=False)`), which the rule skips.

**Sources:**
- Django docs, [Model field reference: `default`](https://docs.djangoproject.com/en/5.2/ref/models/fields/#default): "The default value for the field. This can be a value or a callable object. If callable it will be called every time a new object is created."
- Django docs, [UUIDField](https://docs.djangoproject.com/en/5.2/ref/models/fields/#uuidfield): "Note that a callable (with the parentheses omitted) is passed to `default`, not an instance of `UUID`."
- Claude Paroz (Django core developer), [ticket #24631 comment 1](https://code.djangoproject.com/ticket/24631#comment:1), to a reporter with `default=uuid.uuid4()`: "Re-read the documentation: https://docs.djangoproject.com/en/1.8/ref/models/fields/#uuidfield Note that a callable (with the parentheses omitted) is passed to default, not an instance of UUID."
- Markus Holtermann (Django core, migrations), [ticket #22571 comment 2](https://code.djangoproject.com/ticket/22571#comment:2): "Your solution is not a solution at all, because your default on the DateTimeField is evaluated only once at model loading. You can use Django's django.utils.timezone.now (w/o the trailing ())."

### `django-practice-model-init-override`

Rerail's own rule, not a port. It matches the name of a `def __init__` written directly in a Django model class (a
`models.Model` subclass through the run's classes, or a class declaring a model field) when its own body (not a
nested def, lambda or class) loads `self.<x>` for a field `x` the model or a model base in the run declares (a foreign
key also as `x_id`), in load context (tuple targets such as `self.a, self.b = …` are writes) or as an
augmented-assignment target (`self.hits += 1` reads first); when the parameter after `self` is a named positional one
before `*args` (`def __init__(self, number, *args, **kwargs)`); or when it takes no `*args` at all
(`def __init__(self, **kwargs)`; an annotated `*args: Any` counts as `*args`): `Model.from_db` calls `cls(*values)`, so
every queryset load fails. The message names the fields read or the signature problem.

It leaves alone: an `__init__` that only sets other attributes or rewrites kwargs before `super().__init__` (about 40
of the 54 overrides on the corpus: oscar's basket `_lines` cache, Weblate's `self.stats = …Stats(self)`), the
documented advice but not the documented hazard; reads of the primary key (never deferred, e.g. archesproject/arches
`CardModel` normalising `self.cardid`); reads through `self.__dict__.get(...)` (WeblateOrg/weblate `Project`,
`Workspace`), the fix Simon Charette gives; field reads in an `__init__` that calls `get_deferred_fields()`
(pretix/pretix `Order`, HumanSignal/label-studio `Project`); query-expression classes (`Func`/`Expression`
subclasses declaring `output_field = models.…Field()`); forms, managers, test and migration code.

**Gaps:** fields read through a helper the `__init__` calls (`self._get_fields_snapshot()` in ansible/awx
`PrimordialModel`, `self.get_old_component_settings()` in WeblateOrg/weblate `Component`); fields of a project field
class (allegro/ralph `Network.address` is a `ralph` `IPNetwork` field, so `self._old_address = self.address` is not
reported); bases outside the run. Harmless in context, still the pattern: WeblateOrg/weblate
`weblate/trans/models/change.py` and django-oscar/django-oscar `src/oscar/apps/payment/abstract_models.py` read fields
only when the instance is new (`not args and self.pk is None`, `self.id is None`); nautobot/nautobot
`dcim/models/devices.py` reads `u_height`/images only `if self.present_in_database`, which still loads deferred
fields of every row a queryset returns. The other matches are the tracking pattern the docs warn about:
HumanSignal/label-studio `ml/models.py` (`__original_title = self.title`), WeblateOrg/weblate `billing/models.py`,
goauthentik/authentik `django_dramatiq_postgres/models.py`, inventree/InvenTree `plugin/models.py`,
mozilla/addons-server `users/models.py`, nautobot/nautobot `ControllerManagedDeviceGroup`, pretix/pretix `SubEvent`,
readthedocs/readthedocs.org `api/v3/models.py`, taigaio/taiga-back `attachments/models.py`. No signature change
appeared in the corpus.

**Sources:**
- Django docs, [Model instance reference: Creating objects](https://docs.djangoproject.com/en/5.2/ref/models/instances/#creating-objects): "You may be tempted to customize the model by overriding the `__init__` method. If you do so, however, take care not to change the calling signature as any change may prevent the model instance from being saved. Additionally, referring to model fields within `__init__` may potentially result in infinite recursion errors in some circumstances. Rather than overriding `__init__`, try using one of these approaches:"
- Simon Charette (Django Steering Council), [ticket #31435 comment 2](https://code.djangoproject.com/ticket/31435#comment:2): "In all cases your code was broken because you are accessing a deferred field in your TimeSeries.__init__ model which is not allowed. You can test it out but on any version of Django doing TimeSeries.objects.defer('frequency') would cause N + 1 queries to be performed where N = TimeSeries.objects.count(). You want to do self._old_frequency = self.__dict__.get('frequency') in there."
- Simon Charette, [ticket #36713 comment 1](https://code.djangoproject.com/ticket/36713#comment:1): "Please refer to the documentation about Model.__init__ and the note about overriding it ... You can refer to #31435 for some discussion on the subject but the TL;DR is that your __init__ override must account for some fields being potentially deferred."
- Tim Graham (Django Fellow), [ticket #22858 comment 1](https://code.djangoproject.com/ticket/22858#comment:1): "If you access a field in __init__(), you should include it in all of your only() calls to avoid hitting the database again for each item in the queryset."

### `django-practice-save-ignores-update-fields`

Rerail's own rule, not a port. It matches the name of a `save` method written directly in a Django model that calls
`super().save(…)` (or `super(C, self).save(…)`) with a `**kwargs` splat, when before that call, in the method's own
body, it assigns (`=` or augmented) `self.<x>` for a field `x` the model or a model base in the run declares, or a
foreign key's `<fk>_id`, and the method never mentions `update_fields` (identifier or string) and never rebinds its
`**kwargs` parameter. The message lists the fields set, and says how to leave a deliberate new-row-only default alone.

It leaves alone: assignments, and forwarding calls, that run only for a new row: in the `elif`/`else` branches of an
`if` testing that the row exists (`if self.pk:`, `if self.pk is not None:`, `if not self._state.adding:`,
`if self.present_in_database:`), after such an `if` whose body returns, and under an `if` or `elif` whose test is true
only for a new row: `not self.pk`/`not self.id`/`not bool(self.pk)`, `self.pk is None`, `self._state.adding`,
`not self.present_in_database` (nautobot), `kwargs.get("force_insert")`, `not self.pk or kwargs.get("force_insert")`,
alone or before `and`, or a local set to one of these (`is_new = not bool(self.pk)` … `if is_new and …`). An insert
writes every field whatever update_fields says; on the corpus these shapes cover django-oscar/django-oscar
`wishlists/abstract_models.py`, mozilla/addons-server `files/models.py:687`, nautobot/nautobot
`device_components.py:2124` and `users/models.py:299`. It also leaves alone a method that rebinds kwargs
(archesproject/arches `kwargs = add_to_update_fields(kwargs, "…")`), a parameter named `update_fields`, assignments
after the write, `save()` without `**kwargs`, non-model classes, tests and migrations.

**Gaps:** fields set in a helper the save calls (`self.set_sla_expiration_date()`, `self._assign_parent()`,
`self.calculate_numeric_value()`), or with `setattr(self, name, value)` (allegro/ralph `assets/models/assets.py` for
`barcode`/`sn`); fields declared through project field classes or in bases outside the run; new-row tests in other
spellings (`if created`, `self._state.db is None`). It can name a field set only when it was empty
(`if not self.slug: self.slug = …`), which in practice runs mostly on insert. These count as real: an update that
clears the field then gives update_fields still skips it. Harmless in context: apps that never pass `update_fields`
or call `update_or_create` on that model; the pattern is still the docs' latent bug. Typical matches: derived values
on every save (django/djangoproject.com `blog/models.py` `summary_html`/`body_html`, makeplane/plane
`description_stripped` in five models, netbox-community/netbox `_abs_weight`/`_abs_distance` mixins,
taigaio/taiga-back `modified_date` in eleven models), normalisation (WeblateOrg/weblate `vcs/github.py` `hostname`,
readthedocs/readthedocs.org `projects/models.py` `domain`), state recomputation (nautobot/nautobot
`extras/models/approvals.py` `current_state`/`decision_date`, mozilla/addons-server `scanners/models.py`
`has_matches`), and a foreign key's key (DefectDojo/django-DefectDojo `dojo/location/models.py`:
`self.test_id = self.finding.test_id`).

**Sources:**
- Django docs, [Overriding predefined model methods](https://docs.djangoproject.com/en/5.2/topics/db/models/#overriding-predefined-model-methods): "If you wish to update a field value in the `save()` method, you may also want to have this field added to the `update_fields` keyword argument. This will ensure the field is saved when `update_fields` is specified."
- Django 4.2 release notes (`docs/releases/4.2.txt`): "`QuerySet.update_or_create` now passes `update_fields` to the `Model.save()` calls. As a consequence, any fields modified in the custom `save()` methods should be added to the `update_fields` keyword argument before calling `super()`."
- Simon Charette, [forum "update_or_create Behavior" #4](https://forum.djangoproject.com/t/update-or-create-behavior/25944/4): "Aren't such derived fields broken by design for any usage of Model.save(update_fields)? Why can't the save method of such models be adapted to augment update_fields with the dependant fields instead?"
- Jacob Walls (Django Fellow), [forum "Hook for extending update_fields in save() overrides" #4](https://forum.djangoproject.com/t/hook-for-extending-update-fields-in-save-overrides/26040/4), labelling this shape "Hypothetical current code": "class MyModel(models.Model): def save(self, *args, **kwargs): if altering_field_one: self.field_one = 1 ... super().save(*args, **kwargs)"

### `django-practice-lazy-translation-at-import`

Rerail's own rule, not a port. It matches a call whose callee resolves to `django.utils.translation.gettext`,
`ngettext`, `pgettext`, `npgettext`, `ugettext` or `ungettext` (bare, through
`from django.utils.translation import gettext as _`, or `translation.gettext(...)`) when no def or lambda holds it: a
module or class body (model field `verbose_name`/`help_text`/`choices`, `class Meta`, form and filter `label=`,
serializer `default_error_messages`, admin `short_description`, management command `help`), a decorator
(`@admin.display(description=_(…))`), a module constant; or when it is a parameter default of a def that is itself
defined at import (`def __init__(self, message=_("…"))` in a class body). A module-level alias in the same file
(`__ = gettext`) is followed.

There are two messages. Where the result is turned into a str at import (an operand of `%` or `+`, the object of a
method call such as `.format()`/`.upper()`, an f-string interpolation, a dict key, inside `str()`/`json.dumps()`),
`gettext_lazy` would be forced there too (and `json.dumps` of a lazy proxy raises TypeError), so the message says to
build the text in the function that uses it or with `format_lazy()`; elsewhere it names the lazy form.

It leaves alone: calls inside def and lambda bodies, which run per call in the active language; a call that is a
statement of its own (`_("Scrum")`, a marker for makemessages whose result nothing reads, e.g. 51 lines of
taigaio/taiga-back `taiga/projects/translations.py`); a class defined inside a function; the lazy forms and
`gettext_noop`; test code and migrations.

**Gaps:** a project re-export of gettext (`from core.i18n import _`), or an alias assigned in another module, which
import resolution does not follow. A lazy string forced at import (`gettext_lazy("x") % y`, `"…" + _lazy("…")`,
f-strings) is not matched; other ways of forcing a non-lazy result (passing it to a function that formats it) get the
lazy-form advice. Matches are real wherever read: zulip/zulip `zerver/lib/typed_endpoint.py` `ERROR_TEMPLATES`
(module-level `_("{var_name} is not an integer")`) is read straight into error responses, so clients get the language
the server started in. The counts are dominated by apps that import `gettext as _` in model, form and filter modules:
netbox-community/netbox 950 (filterset labels, form labels, model `verbose_name`), DefectDojo/django-DefectDojo 537
(model `help_text`/`verbose_name`), openedx/edx-platform 127 (module constants, management command `help`, admin
`short_description`). No match was in a Django settings module or an `apps.py`, where a non-lazy call at import would
raise AppRegistryNotReady (pretix/pretix `src/pretix/base/settings.py` is pretix's own hierarkey defaults, a regular
module). The precision is from a spread sample of 82 matches, 5-12 per repository across files, every matching
repository represented; the 1,699 matches fall on 1,671 lines.

**Sources:**
- Django docs, [Lazy translation](https://docs.djangoproject.com/en/5.2/topics/i18n/translation/#lazy-translation): "This is essential when calls to these functions are located in code paths that are executed at module load time. This is something that can easily happen when defining models, forms and model forms, because Django implements these such that their fields are actually class-level attributes. For that reason, make sure to use lazy translations in the following cases:"
- Mark Walker (django-cms org member, django-filer maintainer), [django-filer#1377 comment](https://github.com/django-cms/django-filer/issues/1377#issuecomment-1625405457): "`gettext_lazy()` should be used for anything loaded at runtime: * `models.py` (fields, `verbose_name`, `help_text`, function `short_description`); * `forms.py` (`labels`, `help_text`, `empty_label`); * `apps.py` (`verbose_name`). `gettext()`should be used for any modules that are executed during the request process, such as `views.py`"
- dchukhin (Lincoln Loop), [wagtail-localize-dashboard#18 review](https://github.com/lincolnloop/wagtail-localize-dashboard/pull/18#discussion_r4527805628), on a view-class attribute using `gettext`: "It looks like this string shows as untranslated for browsers in a non-English language, but using `gettext_lazy` here makes it appear translated."

### `django-practice-clean-field-returns-value`

Rerail's own rule, not a port. It matches a method `clean_<x>(self)` (no other parameter) written directly in a form
class, outside test code: a subclass, through the run's classes in any file, of a django.forms form class or of a
`*Form` class from another package's `forms` module (django.contrib.auth.forms.UserCreationForm, allauth, wagtail). It
reports at the method's name when its body can reach its end, and at each bare `return`. Django's `_clean_fields`
stores the method's return value as `cleaned_data[<x>]`, so either path turns the field's value into None. Return and
raise end a path; if/elif/else, try/except/else/finally and with are followed; a `for` or `while` loop can end unless
it has an `else` that cannot and no `break` reaches it (`while True` ends only by a break); a `match` can end when a
case body can, or when no case catches every value (no `case _:` or bare capture name without a guard).

It leaves alone: `return None`, written on purpose; clean_<x> methods taking more arguments (Django calls them with
none); helpers: a clean_<x> the class or a base in the run calls on `self` (readthedocs' `clean_prevalidation()`,
which its `PrevalidatedForm` base runs itself), or whose x is a method or property of the class (Misago's
`clean_attachments_limit`); classes that are not forms; test code.

**Gaps:** a form whose base is an attribute (`UserAdmin.form`: allegro/ralph `accounts/admin.py`), modelform_factory
forms; a call that never returns (`sys.exit`) as the last statement is reported. Harmless in context: WeblateOrg/weblate
`weblate/accounts/forms.py` (captcha fields whose value nothing reads). Examples: mozilla/addons-server
`src/olympia/devhub/forms.py` (`clean_slug` validates and falls off: the slug becomes None), nautobot/nautobot
`nautobot/ipam/forms.py` (`clean_namespace` pops the key, then Django writes it back as None), django-oscar/django-oscar
`src/oscar/apps/customer/forms.py` (`clean_redirect_url` returns None for a disallowed URL), openedx/edx-platform (4),
pretix/pretix (6). The 21 matches sit in 18 methods; only 8 of them also return a value somewhere, the part Ruff
RET503 and pylint R1710 can see; 10 never return one.

**Sources:**
- Django docs, [Form and field validation](https://docs.djangoproject.com/en/dev/ref/forms/validation/): "If no ``ValidationError`` is raised, the method should return the cleaned (normalized) data as a Python object." and, on `clean_<fieldname>()`: "The return value of this method replaces the existing value in ``cleaned_data``, so it must be the field's value from ``cleaned_data`` (even if this method didn't change it) or a new cleaned value."
- MDN Learn, [Django Tutorial Part 9: Working with forms](https://developer.mozilla.org/en-US/docs/Learn_web_development/Extensions/Server-side/Django/Forms): "# Remember to always return the cleaned data." and "we return this data whether or not we change it at the end of the function."

### `django-practice-modelform-clean-calls-super`

Rerail's own rule, not a port. It matches the name of a `def clean(self)` written directly in a class that derives,
through the run's classes in any file, from `ModelForm`, `BaseModelForm`, `BaseModelFormSet`, `BaseInlineFormSet`,
`BaseGenericInlineFormSet`, auth's `UserCreationForm`/`BaseUserCreationForm`/`UserChangeForm`, flatpages'
`FlatpageForm`, wagtail's `WagtailAdminModelForm`/`WagtailAdminPageForm`, an outside class named `…ModelForm` or
`…ModelFormSet` (i18nfield's `I18nModelForm`, parler's `TranslatableModelForm`), or a `django.…InlineFormSet`
re-export (`django.contrib.admin.options.BaseInlineFormSet`), when its own body (not a def nested in it) has no
`super().clean(...)`, `super(C, self).clean(...)` or `X.clean(self, ...)`. In a formset, `self.validate_unique()`,
all that `BaseModelFormSet.clean()` does, counts as the parent call. The message names what is skipped: the model's
unique, unique_together and constraint validation for a form; the uniqueness check across the forms for a formset.

It leaves alone: plain `Form` and formset classes (no model validation to skip); `clean_<field>()` methods; a parent
call anywhere in clean()'s own body, inside a `try` or a lambda included; test files. In a form,
`self.validate_unique()` alone is still reported: the constraint checks that `ModelForm.clean()` turns on stay off.

**Gaps:** a ModelForm built by `modelform_factory`; a mixin's `clean()` mixed into a ModelForm; third-party bases named
otherwise; a parent call only in a def nested in `clean()`. Reported though the validation runs: a `clean()` that
reaches the parent through a helper method (`return self._parent_clean()`) or sets `self._validate_unique = True`
itself (none in the corpus). Some matched models have no unique field or constraint, which makes the skip harmless
today and not after the next migration. Examples: mozilla/addons-server `src/olympia/devhub/forms.py:1407` (a
`BaseModelFormSet` whose `clean()` only returns on errors, so the formset never checks uniqueness),
django-oscar `src/oscar/apps/customer/forms.py:393` (re-implements a duplicate check with a query instead of calling
super), netbox `netbox/users/forms/model_forms.py:262`, DefectDojo (6), pretix (6, one on an i18nfield
`I18nModelForm`), allegro/ralph `src/ralph/reports/forms.py:9` (through the admin re-export of `BaseInlineFormSet`).

**Sources:**
- Django docs, [Overriding the clean() method](https://docs.djangoproject.com/en/dev/topics/forms/modelforms/#overriding-the-clean-method): "The ``ModelForm.clean()`` method sets flags that make the model validation step validate the uniqueness of model fields that are marked as ``unique``, ``unique_together`` or ``unique_for_date|month|year``, as well as constraints. If you would like to override the ``clean()`` method and maintain this validation, you must call the parent class's ``clean()`` method."
- Django docs, [Overriding clean() on a ModelFormSet](https://docs.djangoproject.com/en/dev/topics/forms/modelforms/#overriding-clean-on-a-modelformset): "If you want to override the ``clean()`` method on a ``ModelFormSet`` and maintain this validation, you must call the parent class's ``clean`` method"
- Yuji 'Tomita' Tomita, accepted answer to [Django unique model fields validation in form](https://stackoverflow.com/questions/31150929/django-unique-model-fields-validation-in-form): "Running the superclass `clean` method should take care of model uniqueness checks given a `ModelForm`."

### `django-practice-function-decorator-on-method`

Rerail's own rule, not a port. It matches, on a method (first parameter `self`) defined directly in a class body, a
decorator that resolves by import to one of: `login_required`, `permission_required`, `user_passes_test`,
`staff_member_required`; `require_http_methods`, `require_GET`, `require_POST`, `require_safe`, `condition`, `etag`,
`last_modified`; `csrf_protect`, `ensure_csrf_cookie`, `requires_csrf_token`; `cache_page`; `never_cache`,
`cache_control`, `sensitive_post_parameters` (these fail on every request: they take `self` for the request), and
`gzip_page` (fails on every response it would compress; GZipMiddleware returns early for short or already-encoded
responses), bare or called. `csrf_exempt`, `login_not_required` and `no_append_slash` only mark the function, and
`as_view()` copies the marks from `dispatch()` alone, so those three are matched only on a method other than
`dispatch()` of a class-based view (Django or DRF). On a Django REST framework view (a run class deriving from a
`rest_framework.*` view), `csrf_exempt` gets its own message: it is redundant, since DRF's `as_view()` already exempts
the view and DRF's CSRF check comes from `SessionAuthentication`; the fix is to remove it (or use other authentication
classes), not to wrap it. Every other case says how it fails and gives the `method_decorator` form.

It leaves alone: `@method_decorator(...)`; `csrf_exempt`/`login_not_required` on `dispatch()`;
`csrf_exempt`/`login_not_required` on methods of non-view classes, where a bound method passed as a view carries the
mark (edx-platform `common/djangoapps/third_party_auth/admin.py`, `admin_view(self.upload_csv)`; zulip
`zerver/lib/integrations.py`, `Integration.view`, which even asserts the mark); functions without `self` (arches
`arches/app/views/auth.py` `ExternalOauth.callback(request)`, used as a plain function in urls.py);
`staticmethod`/`classmethod`; harmless decorators (`vary_on_*`, `xframe_options_*`, `sensitive_variables`); test
files.

**Gaps:** project decorators wrapping these (`course_author_access_required` and the like); aliases re-exported from
another module outside the run. A view class that defines its own `.user` or `.method` would hide the crash (still
wrong). All 8 matches are `@csrf_exempt` on DRF view methods (ansible/awx `awx/api/views/webhooks.py`;
openedx/edx-platform `cms/djangoapps/contentstore/rest_api/v0/views/{assets,authoring_videos,transcripts,xblock}.py`):
dead code that suggests the view is exempt, reported with the "remove it" message.

**Sources:**
- Django docs, [Decorating the class](https://docs.djangoproject.com/en/5.2/topics/class-based-views/intro/#decorating-the-class): "A method on a class isn't quite the same as a standalone function, so you can't just apply a function decorator to the method – you need to transform it into a method decorator first. The `method_decorator` decorator transforms a function decorator into a method decorator so that it can be used on an instance method."
- Luke Plant (core developer), [ticket #15794](https://code.djangoproject.com/ticket/15794#comment:1): "I agree that we should fix the documentation to say that you should decorate the dispatch method. In some cases, it may be possible to decorate the get/post/etc methods etc. but that depends on the nature of the decorator."
- Django fix commit [16056] for that ticket: "Corrected an error in the docs which indicated applying decorators to any of the view-like methods would work when it will only work reliably with dispatch."

### `django-practice-middleware-ignores-streaming`

Rerail's own rule, not a port. It matches `<r>.content` where r is the response of a middleware's response phase: the
third parameter of a `process_response` method, or a name the function assigns from `get_response(…)` /
`self.get_response(…)` (awaited or not); one finding per function, at its first such read.

It leaves alone: functions that mention `.streaming` or `.streaming_content`, name `StreamingHttpResponse` or
`FileResponse`, call `isinstance(r, …)`, or call `hasattr`/`getattr(r, "content"|"streaming"|"streaming_content")`;
a read inside a `try` whose handler catches `AttributeError`, `Exception` or `BaseException` (streamed responses are
handled there; a handler for another error guards nothing); `.content` of other objects; test files. The guards keep
two corpus middlewares quiet that handle streaming correctly: label-studio `label_studio/core/middleware.py`
(`hasattr(response, 'content')`) and zulip `zerver/middleware.py` (`isinstance(response, HttpResponse)`). An
`hasattr(r, "data")` is no guard.

**Gaps:** helpers that receive the response (the debug-toolbar bug was in a panel helper); responses reached another
way (`super().__call__`, `process_template_response`); a guard on Content-Type only, or a guard that tests a different
object, still silences nothing and is matched (none in the corpus). The one match, pretix
`src/pretix/api/middleware.py:84`, is an idempotency middleware that stores `resp.content` (seven reads,
`isinstance(resp.content, …)`) for any successful API call: a streamed or file response there raises AttributeError.
It steers on a small sample: the one function matched holds the pattern, and the guards cover every correct
middleware in the corpus.

**Sources:**
- Django docs, [Dealing with streaming responses](https://docs.djangoproject.com/en/5.2/topics/http/middleware/#dealing-with-streaming-responses): "Unlike HttpResponse, StreamingHttpResponse does not have a content attribute. As a result, middleware can no longer assume that all responses will have a content attribute. If they need access to the content, they must test for streaming responses and adjust their behavior accordingly".
- Matthias Kestenholz (django-debug-toolbar maintainer), [django-debug-toolbar#1945](https://github.com/django-commons/django-debug-toolbar/issues/1945): "Thanks for the report. The new alerts panel should have a check for streaming responses."
- Anders Kaseorg (Zulip maintainer), [zulip#26047](https://github.com/zulip/zulip/pull/26047): "`streaming_content` is an iterator. Consuming it within middleware prevents it from being sent to the browser."

### `django-practice-settings-runtime-assignment`

Rerail's own rule, not a port. It matches, outside test code, an assignment, augmented assignment or `del` whose
target is an upper-case attribute of django.conf.settings (resolved through imports, so
`from django.conf import settings as s` and `django.conf.settings.X` count), or an item of one at any depth
(`settings.CACHES["default"]["LOCATION"] = …`), and `setattr`/`delattr(settings, "X", …)` with a string literal name.

It leaves alone: reads; lower-case attributes (`settings._wrapped`: Django's own machinery, not a setting); `setattr`
with a computed name; a `settings` that is a parameter (pytest-django's `settings` fixture, Open edX's
`plugin_settings(settings)` hooks, which build the settings module); test code (tests/, test_*.py, conftest.py, which
also covers `pytest_configure` hooks).

**Gaps:** in-place mutation through a method (`settings.INSTALLED_APPS.append(x)`, `settings.FEATURES.update(…)`); a
settings object reached through another name (`s = settings; s.X = 1`); e2e helpers and build scripts outside test
directories are matched (paperless-ngx/paperless-ngx `src-ui/e2e/backend.py`, pretix/pretix `src/pretix/_build.py`):
the pattern is there, the harm is small. Harmless in context: ansible/awx (40 of the matches, e.g.
`awx/api/views/root.py`, `awx/main/utils/candlepin/__init__.py`) replaces django.conf.settings with
`awx.conf.settings.SettingsWrapper`, whose `__setattr__` saves registered settings to the database; the message says
to leave such deliberate wrappers alone. goauthentik/authentik `authentik/enterprise/audit/apps.py` and label-studio
`core/middleware.py` rewrite `MIDDLEWARE` while the app loads.

**Sources:**
- Django docs, [Settings: Altering settings at runtime](https://docs.djangoproject.com/en/5.2/topics/settings/#altering-settings-at-runtime): "You shouldn't alter settings in your applications at runtime. For example, don't do this in a view: ... `settings.DEBUG = True  # Don't do this!` The only place you should assign to settings is in a settings file."
- Adam Johnson (Django contributor), [Django settings patterns to avoid: Avoid direct setting changes](https://adamj.eu/tech/2022/11/24/django-settings-patterns-to-avoid/): "it's possible to change a setting at runtime by directly setting it. But you should avoid doing so, since this does not trigger the django.test.signals.setting_changed signal, and any signal receivers will not be notified. Django's documentation warns against this pattern. For example, tests should not directly change settings"; and "making direct changes to pytest-django's settings fixture is okay."

### `django-practice-settings-module-import`

Rerail's own rule, not a port. It recognises the project settings modules from the run's files: a module that assigns
`INSTALLED_APPS` at module level (`=` or `+=`), a module that `DJANGO_SETTINGS_MODULE` names
(`os.environ.setdefault("DJANGO_SETTINGS_MODULE", "x")` or `os.environ["DJANGO_SETTINGS_MODULE"] = "x"`, in
manage.py/wsgi.py/asgi.py or anywhere), and, closed under `from … import *`, a module that star-imports a settings
module (`settings/__init__.py: from .base import *`, `production_settings.py`) or that a settings module star-imports
(`from .local import *`). Imported module names are matched under the importing file's source root, because the
engine names modules from the repository root (`netbox/netbox/settings.py` is `netbox.netbox.settings`, which
`netbox/utilities/x.py` imports as `netbox.settings`): the name resolves to a run module `r.n` where `r` is a package
prefix of the importer's own module name. It then matches, per imported name: an upper-case name from a settings
module (`from pontoon.settings.base import SITE_URL`, relative `from ...settings import WEBHOOK_SYNC_TIMEOUT`), or the
settings module itself as a module object (`from pydis_site import settings`, `from . import settings`,
`from pontoon.settings import base`, `import x.settings [as y]`).

It leaves alone: `django.conf.settings`; app defaults modules that happen to be named `settings.py`
(`rest_framework.settings`, `common.settings`, `chunked_upload.settings`, `pretix.base.settings`): no INSTALLED_APPS,
not named by DJANGO_SETTINGS_MODULE; lower-case names (helpers such as `env_bool`, `get_global_setting`,
`_parse_caches`) and CapWords classes (`plane.settings.storage.S3Storage`); files that are themselves settings
modules, any file under a `settings` directory or named `*settings*.py`, manage.py, wsgi.py, asgi.py; test code (Adam
Johnson's exception: tests of the settings module). `global_settings` imports are not matched (see
[NOTES-django.md](NOTES-django.md)).

**Gaps:** settings modules outside the run, and project settings that neither assign INSTALLED_APPS, nor are named by
a DJANGO_SETTINGS_MODULE literal, nor are star-linked to one (a settings object built by a class, as readthedocs's
`CommunityBaseSettings`); `import settings` resolved through `sys.path` games when the run has several `settings`
modules at different roots (any of them can match). Harmless-in-context matches: zulip/zulip
`scripts/setup/generate_secrets.py` (three imports of `zproject.settings` in a setup script that runs before Django is
configured), django/djangoproject.com `scripts/sync_stripe_products.py` and label-studio
`label_studio/core/argparser.py` (CLI code before setup); archesproject/arches
`arches/app/models/migrations/8838_descriptors_update.py` reads the module in a migration. Most matches are pontoon
(23 of 49: `pontoon/insights/utils.py` imports 13 settings from `pontoon.settings.base`). The 49 matches are 48 lines:
netbox `netbox/utilities/templatetags/helpers.py:11` imports two settings on one line and is reported once per name.

**Sources:**
- Django docs, [Settings: Using settings in Python code](https://docs.djangoproject.com/en/5.2/topics/settings/#using-settings-in-python-code): "Also note that your code should *not* import from either `global_settings` or your own settings file. `django.conf.settings` abstracts the concepts of default settings and site-specific settings; it presents a single interface. It also decouples the code that uses settings from the location of your settings."
- Adam Johnson, [Django settings patterns to avoid: Don't import your project settings module](https://adamj.eu/tech/2022/11/24/django-settings-patterns-to-avoid/): "It's possible to directly import your settings module and read from it directly, bypassing Django's settings machinery ... You should avoid doing so though. If settings are loaded from a different place, or overridden with override_settings etc., they won't be reflected in the original module. You should always import and use Django's settings object"; "It can occasionally be legitimate to import your settings modules directly, such as when testing them".

### `django-practice-sync-orm-reached-from-async`

Rerail's own rule, not a port. It reports, in an `async def`'s own frame (not a nested def or lambda) and outside test
code: (1) a blocking query written there: a blocking QuerySet method (`get`, `create`, `count`, `exists`, `first`,
`update`, `delete`, `iterator`, … on a chain from a manager), a sync `for` over a queryset, `with transaction.atomic`,
or `save()`/`delete()`/`refresh_from_db()` on a model instance (`self` in a model method, a name assigned a
fetched or constructed instance, or a receiver the type program proves is a model); (2) a call the cross-file call
graph resolves, with no unknown target, to a sync function of the run that runs such a query in its own frame or
reaches one through further sync functions. A call written in a nested def or lambda of those functions runs later
and is not followed. Where the call graph has no target for `obj.m()` on a model instance whose class the rule knows,
it follows the model's method `m`. `self.m()` in a class goes to that class's `m`; a subclass whose override queries
is reported at `class Sub` (inherited `async def`). The message names the callee as written
(`request.user.has_perm`), so `sync_to_async(...)` wraps something callable.

It leaves alone: `await sync_to_async(f)()`, `asyncio.to_thread(f)`, `loop.run_in_executor(None, f)`; defs decorated
`@sync_to_async`/`@database_sync_to_async`; chains through an async def (calling one only makes a coroutine); calls
of unknown target; the async ORM (`aget()`, `acount()`, `async for`, `asave()`); test files.

**Gaps:** chains with a link of unknown target (receivers of unknown type, getattr dispatch); querysets from custom
managers' methods and related managers; the chain is followed through every branch, so a call is reported when any
branch of the reached code queries. All 12 matches are WeblateOrg/weblate permission checks after
`await user.aprepare_permissions()` (`weblate/trans/views/labels.py:84`, `weblate/utils/views.py:459`, `:467`,
`:471`, `:572`, `weblate/vcs/views.py:109`, `:196`, `:443`, `weblate/accounts/views.py:2417`, …): `has_perm` reaches
`Project.objects.in_bulk(...)` (`weblate/auth/permissions.py:192`) on the language-scope branch of
`check_permission`, which these calls (on a Project, Component or Workspace) do not take, and the rest reads caches
the coroutine primes first. Real in the sense above, harmless in context. No async def in the corpus writes a sync
query itself.

**Sources:**
- Django docs, [Async safety](https://docs.djangoproject.com/en/stable/topics/async/#async-safety): "Note that you don't have to be inside an async function directly to have this error occur. If you have called a sync function directly from an async function, without using :func:`sync_to_async` or similar, then it can also occur. This is because your code is still running in a thread with an active event loop, even though it may not be declared as async code."
- Channels docs, [Database Access](https://channels.readthedocs.io/en/latest/topics/databases.html): "If you are writing asynchronous code, however, you will need to call database methods in a safe, synchronous context, using ``database_sync_to_async`` or by using the asynchronous methods prefixed with ``a`` like ``Model.objects.aget()``."

Why Log: the call graph follows every branch of the reached code, and every corpus match reaches its query only on a
branch its arguments do not take, behind caches the coroutine fills first (Weblate's `aprepare_permissions`); one rule
cannot tell a cached path from a querying one, so offloading is often unneeded there.

### `django-practice-bulk-ignore-conflicts-used`

Rerail's own rule, not a port. `bulk_create(objs, ignore_conflicts=True)` (and `abulk_create`) sets no primary key on
the objects and skips the objects that conflict without saying which. With a serial key the objects keep `pk=None`.
With a UUID default key they carry a key that may name no row. A skipped object's other values may differ from the
stored row's (plane mails an invitation token the database never stored). That matters only where a row can conflict
on something other than a key the code gave, so the rule first resolves the model the call inserts and what is unique
on it.

It matches a `bulk_create`/`abulk_create` call passing `ignore_conflicts=True` on a Django queryset or manager
(`M.objects`, `M.tags.through.objects`), on a manager of a model of the run by any name (`Issue.issue_objects`), or in a
file that imports Django. It then follows the objects in the same def: the call itself (`for o in
M.objects.bulk_create(...)`), a name assigned its result (awaited or not), and the name of its input list. A read of one
of these names counts when it comes after the call, with no rebinding of the name in between and not in an except
handler of a try around the call. A def that returns the objects hands them to its callers through the run's call graph
(python/calls), one level deep. It reports the read when the objects are used as the inserted rows:

- a primary key read on an element, `o.pk` or `o.id`, where `o` is `objs[k]` or a `for` or comprehension variable over
  the objects or a copy, reordering or slice of them (`list`, `sorted`, `reversed`, `objs[a:b]`), the second target
  over `enumerate(...)`, or the target at their position in `zip(...)`;
- an element passed to a model class of the run (`IssueSequence(issue=issue)`), to a queryset's `create`,
  `get_or_create` or `update_or_create`, or to a related manager's `add`; or the objects to `x.rel.add(*objs)` or
  `x.rel.set(objs)`;
- an element assigned to an attribute that a class of the run declares as a ForeignKey, OneToOneField or ParentalKey
  (`line.invite = inv`);
- an element passed to a signal send (`post_save.send(sender=M, instance=o, created=True)`, any `Signal`'s `send` or
  `send_robust` with `sender=`);
- an element read in the arguments of a task dispatch (`.delay()`, `.apply_async()`, `.send_task()`, `.enqueue()`) or
  of a mail call (`send_mail`, `EmailMessage.send()`, as lib/django's `dj_side_effect`);
- the objects handed to a serializer (`XSerializer(objs, many=True)`, `django.core.serializers.serialize`);
- `len()` of the call's result read as a number (not only tested for being 0), with its own message: it counts the
  objects, not the rows inserted.

The model is resolved through imports, aliases and re-exports, from the receiver or from the objects' constructor
(`[M(...) for ...]`, `objs.append(M(...))`), so `self.model.objects` resolves too. Its fields and Meta are read in its
body and in every class of the run among its bases, in any file, and a field by its arguments, whatever its class. It
leaves alone:

- **keyed objects** (uses; `len()` is still reported): the key is a Django field the code fills
  (`name = CharField(primary_key=True)`, `OneToOneField(primary_key=True)`), or the def gives the key (`Event(id=k)`,
  `pk=`, the key field's name, `event.pk = k`). A conflict on that key means the row with that key exists, so the
  object names the stored row either way.
- **models no row can conflict on**: the key is generated (an auto id, an AutoField, a key with `default=` or
  `db_default=`), no other field is `unique=` or a OneToOneField, no Meta (the model's or a base's) has
  `unique_together`, a UniqueConstraint or `constraints` given by a name, and every base is a class of the run or
  Django's `Model`. Plane's `Page` and `Issue` (`BaseModel`'s UUID key, nothing else unique) and its
  `ProjectMemberInvite` are such models: `ignore_conflicts` there is dead and the objects are the stored rows.

It also leaves alone: a re-fetch of the stored rows by the conflicting fields (label-studio's `filter(label_id__in=...)`
after the call, plane `project/member.py`'s rebinding to a `filter()`); reads before the call; reads after the name is
rebound (DefectDojo's `batch = []` loops); values the code set itself (`{ref.location_id for ref in refs}`); `len()` of
the input list (`created += len(batch)` in DefectDojo `migrate_cwe.py` counts objects processed); `update_conflicts=True`,
which sets keys on PostgreSQL; `ignore_conflicts=False`; a truth test (`if created:`); a def returning the objects that
no caller reads; reads in an except handler of a try around the call; test code; a `bulk_create` of a non-Django class
in a file that does not import Django.

**Gaps:** objects passed to a helper of the run are not followed into it (saleor's
`update_line_info_cached_discounts(lines_info, new_line_discounts, ...)`); a loop over a combined list (`objs + others`,
`chain(objs, others)`) or a nested target (`for i, (a, b) in enumerate(zip(...))`) yields no element; a caller's caller
is not followed; a read in a branch that excludes the call's branch still counts as after it; a model the rule cannot
resolve (a through table, objects built by a helper) and a model with a third-party key class
(`ShortUUIDField(primary_key=True)`) are never left alone; a unique index made only in a migration (RunSQL, or an
AddConstraint with no Meta twin) is not seen, so its model counts as one no row can conflict on; the constructor or key
assignment that marks objects keyed is any of the model's in the def, not followed into the list.

**Sources:**
- Django docs, [QuerySet API: `bulk_create`](https://docs.djangoproject.com/en/5.2/ref/models/querysets/#bulk-create):
  "Enabling the ignore_conflicts parameter disables setting the primary key on each model instance (if the database
  normally supports it)."
- Django Forum, [Get count of rows actually inserted using bulk_create with ignore_conflicts](https://forum.djangoproject.com/t/get-count-of-rows-actually-inserted-using-bulk-create-with-ignore-conflicts/38435):
  the returned list is the input list, not the inserted rows.
- Django ticket [#34698](https://code.djangoproject.com/ticket/34698): primary keys are returned for
  `update_conflicts`, not for `ignore_conflicts`.
- Code comments that work around it: plane `apps/api/plane/api/views/issue.py:2762` ("bulk_create with
  ignore_conflicts=True may not return PKs"), label-studio `label_studio/labels_manager/serializers.py:76` ("bulk_create
  with ignore_conflicts doesn't return ids, reloading links"), DefectDojo `dojo/vulnerability/manager.py:50`.

**Overlap:** none in Ruff, Bandit, pylint-django or django-upgrade. The rule resolves the model and its constraints
across files and follows the objects after the call, and across a returning def into its callers.

**Corpus:** every match read. The review's measurement (`review-django-six-<repo>`) was 13 matches, 9 real (69%); the
rework's runs are `django-fix-bulk-ignore-conflicts-used-<repo>-2` (DefectDojo and pretix: `-3`) under
`~/rerail-bench/python-arch/runs/`.

| Repository | Commit | Matches | Real |
|---|---|--:|--:|
| makeplane/plane | `723bb178` | 6 | 6 |
| mozilla/addons-server | `7e3374fe` | 1 | 1 |
| DefectDojo/django-DefectDojo | `cd0a4483` | 1 | 1 |
| HumanSignal/label-studio | `2f42caec` | 0 | |
| pretix/pretix | `40ea9097` | 0 | |
| TandoorRecipes/recipes | `22b5841a` | 2 | 2 |

The review's other Django repositories (linkding, healthchecks, paperless-ngx, InvenTree, saleor) had 0 matches before
the rework; the rework only removes matches on model grounds and adds uses, and was not re-run on them.

Real matches:
- plane `apps/api/plane/app/views/workspace/invite.py:120`: each returned invitation is mailed with its token, though a
  conflicting invitation (`WorkspaceMemberInvite`: `unique_together` and a UniqueConstraint on email and workspace) was
  not stored and the database keeps its old token.
- plane `apps/api/plane/app/views/issue/label.py:115`, `app/views/issue/relation.py:307,312`,
  `api/views/cycle.py:1059`, `api/views/module.py:780`: the response or the activity payload serializes the objects,
  ids included, as the created rows; `Label`, `IssueRelation`, `CycleIssue` and `ModuleIssue` have UniqueConstraints,
  so a conflicting object's id names no row.
- DefectDojo `dojo/tags/utils.py:161`: `len(actually_created)` is added to the tag's count as the rows created.
- addons-server `src/olympia/users/tasks.py:274`: logs `len(created_objects)` "of" `len(batch)`, always the same
  number (`DisposableEmailDomainRestriction` is unique on domain and restriction type).
- Tandoor `cookbook/integration/mealie1.py:294`: links each returned `Property` (UniqueConstraint on space, property
  type and slug) to its recipe by `p.pk`, unset for a serial key; `cookbook/helper/open_data_importer.py:523`: reports
  `len(objs_created)` to the user as rows created.

No longer matched, by the model check: plane `bgtasks/dummy_data_task.py:244,334,351,372` (`Page`, `Issue`: only the
generated UUID key is unique; the review's 4 not-real matches) and `app/views/project/invite.py:120`
(`ProjectMemberInvite` has no unique constraint in its model or its migrations, so no invitation can conflict and the
mailed tokens are stored; the review counted it real under the old reading).

Precision: 10 of 10 read matches are real (100%), so the rule is `steer` and on.

**On #1120's engine (benchmark).** The 8 findings on the measured repositories it ran on are unchanged, and the
benchmark's new repositories have no match: still 100%.

### `django-practice-runpython-live-model`

Rerail's own rule, not a port. A `RunPython` function receives `apps`, whose `get_model()` returns each model as it
stood at that migration. Django's migration docs ("Historical models"): "If you import models directly rather than
using the historical models, your migrations may work initially but will fail in the future." The live class has
today's fields: once a later migration adds a column, a fresh database (a new install, CI from an empty database, a
teammate's database) runs this old migration with a model that selects or inserts a column that does not exist yet,
and the migration fails. label-studio's `tasks/functions.py` says so in a comment on the helper its migrations call:
"Don't load full Organization objects bc some columns ... aren't created until after a migration calls this code".

The rule follows a migration's RunPython code (its `code` and its `reverse_code`, and the migration-file defs they
call) out of the migration and through the cross-file call graph. It reports the call that leaves the migration's
code for a def in another, non-migration module (or the `RunPython(helper)` argument itself, when the helper is the
code), when that def or a def it reaches uses a model class of the run in its own frame:

- its manager: `M.objects…`, `M._default_manager…`, `M._base_manager…`;
- a saved instance: `M(...).save()`, or `m = M(...)` and `m.save()` in the same function.

M must resolve to the class (an import, a local import inside the function, a module attribute such as
`common.tasks.rebuild_attachment`), not to a parameter. A def of the run passed as an argument
(`start_job_async_or_sync(fill_counts)`, a job runner that calls what it is given) counts as called, unless the call
connects a signal receiver (`post_migrate.connect(fill)`, which saleor uses to run its search backfills once
`migrate` has finished, on the full schema). Imports written relative to an import root inside the repository
(`from tasks.functions import x` for `label_studio/tasks/functions.py`) resolve by the end of the qualified name
when the call graph has no target. The message names the helper the migration calls, the model, and the file and
line of the use.

It leaves alone:

- the live model written in the migration file itself (`from shop.models import Book` and `Book.objects` in the
  RunPython function): django-migration-linter's `RUNPYTHON_MODEL_IMPORT` reports that shape from the function's own
  source; this rule adds what it cannot see, the helper in another module;
- helpers that use only their parameters (`normalize_url(url)` in linkding's
  `bookmarks/migrations/0047_populate_url_normalized_field.py`), and helpers that receive the historical model
  (`fill(apps.get_model("shop", "Book"))`, plane's `migrate_models_filters_to_rich_filters(models_to_migrate, ...)`)
  and use nothing else (DefectDojo's `clean_hosts_run(apps, ...)` uses the models it is given but calls
  `endpoint_filter`, which queries the live `Endpoint`, and is reported);
- a model class used only for `isinstance`, a constant or its exceptions (`Book.STATUS_DONE`, `Book.DoesNotExist`),
  and an unsaved instance (DefectDojo's `Endpoint.from_uri()` builds an `Endpoint(...)` to parse a URL);
- a query that runs only when the caller leaves a parameter out: a call or use in an `if p is None:` body, `p` a
  parameter of its function, is not followed when the call into that function passes `p` (not `None`), by keyword or
  by position, counted after `self`/`cls` for a method called on an object (addons-server's `get_review_due_date`
  passes `target_per_day=1` so the staggering generator skips its `Config` lookup). The walk is kept per call out of
  the migration, so one call's arguments never stand in for another's;
- raw SQL (DefectDojo's `dojo.vulnerability.backfill.run_backfill`), a task dispatched with `.delay()` (it runs later,
  in a worker, on the current schema), models outside the run (`django.contrib.auth`'s `User`), helpers in test code
  and migrations under a test directory.

**Gaps:** a call the call graph cannot resolve (`getattr`, a method on an instance, a callable from a registry), a
management command run with `call_command`, operations a factory builds at import (label-studio's
`make_sql_migration(...)`), the global `django.apps.apps.get_model`, and related managers or instance methods reached
from a row are not followed. A None test written other than `p is None` (`if not p:`, `p or …`) is not read. The
use the message names is the first one in the helper's chain; it can be a narrow one (label-studio's
`Organization.objects…values_list("id")`) while a wider one sits further down the same chain.

**Sources:** Django documentation, "Migrations" → "Historical models", and the `RunPython` operation reference (the
function receives `apps` with historical models); django-migration-linter's `RUNPYTHON_MODEL_IMPORT` check (the
single-file form).

**Corpus** (10 Django repositories of the BRIEF corpus, at the commits in `MANIFEST.tsv`; re-run after the per-exit
walk and the positional None guard as `django-fix-fin-<repo>` and `django-fix-mig4-<repo>`, the same 8 matches as the
review's run; every match read). "Real" means the code runs today's model inside an old migration.

| Repository | Commit | Matches | Real |
|---|---|--:|--:|
| sissbruecker/linkding | `27b7303b` | 0 | |
| healthchecks/healthchecks | `c1039ad2` | 0 | |
| paperless-ngx/paperless-ngx | `faa6f09f` | 0 | |
| HumanSignal/label-studio | `2f42caec` | 5 | 5 |
| makeplane/plane | `723bb178` | 0 | |
| inventree/InvenTree | `939df605` | 2 | 2 |
| pretix/pretix | `40ea9097` | 0 | |
| mozilla/addons-server | `7e3374fe` | 0 | |
| DefectDojo/django-DefectDojo | `cd0a4483` | 1 | 1 |
| saleor/saleor | `e1ccf4d5` | 0 | |

8 matches, 8 real (100%), so the rule starts in `steer`. The matches:

- label-studio `data_manager/migrations/0008_manual_counters_update.py:27` and
  `tasks/migrations/0024_manual_migrate_counters_again.py:27` (`calculate_stats_all_orgs` → `Organization.objects`,
  then `Project.objects…values(...)`), `tasks/migrations/0030_auto_20221102_1118.py:8` (`fill_annotations_project`),
  `0042_auto_20230810_2304.py:7` and `0043_auto_20230825.py:7` (`fill_predictions_project`, whose
  `AsyncMigrationStatus.objects.create(...)` inserts every column today's model has). Three of these queries name
  only columns that exist at that migration, so they work today and the finding is latent; the `create(...)` and
  full-row loads can fail now.
- InvenTree `common/migrations/0043_auto_20260518_1206.py:47` (`common.tasks.rebuild_attachment` loads and saves the
  live `Attachment`) and `0041_auto_20251203_1244.py:18` (`convert_physical_value` → `CustomUnit.objects.all()`
  inside `try/except Exception`; on PostgreSQL a failed query aborts the migration's transaction, so the `except`
  does not save it).
- DefectDojo `dojo/db_migrations/0105_endpoint_host_migration.py:7`: `clean_hosts_run(apps=apps, …)` calls
  `endpoint_filter` (`dojo/endpoint/utils.py`), which queries the live `Endpoint.objects`.

**On #1120's engine (benchmark).** The 7 findings on the measured repositories it ran on are unchanged, and the
benchmark's new repositories have no match: still 100%.

### `drf-practice-object-permission-skipped`

Rerail's own rule, not a port. Django REST framework runs a permission class's `has_object_permission` only inside
`get_object()` and `check_object_permissions(request, obj)`. A handler that fetches the row it acts on itself
(`get_object_or_404(Book, pk=pk)`, `Book.objects.get(pk=pk)`) and calls neither lets any user who passes the
view-level `has_permission` (usually: any signed-in user) read, change or delete any row by its id: OWASP API1,
broken object level authorization.

It reports, in a handler whose permission classes check objects, a single-row fetch and a write without a fetch:

- **The handler's permission classes check objects.** A permission class checks objects when its
  `has_object_permission` (its own or a base's) reads its `obj` argument, or it is (derives from)
  `DjangoObjectPermissions`. The classes are the view's `permission_classes`, its own or a base view's in another
  module (also `api_settings.DEFAULT_PERMISSION_CLASSES + [...]`), a `get_permissions()` with one return of a list of
  instances (`return [IsOwner()]`), else the settings' `DEFAULT_PERMISSION_CLASSES`, which may name the class by a
  dotted string. `@action(permission_classes=[...])` replaces them for its handler. An `@api_view` function uses its
  `@permission_classes([...])`, else the settings default. Classes resolve through lib/drf's `drf_cls_q`: across the
  project's import root and package re-exports.
- **The handler acts on one row:** `get`, `put`, `patch`, `delete`, `retrieve`, `update`, `partial_update`,
  `destroy`, an `@action(detail=True)`, or an `@api_view` function.
- **A fetch reads one of the view's rows:** `get_object_or_404(M, …)`, `get_object_or_404(<queryset>, …)`,
  `<queryset>.get(…)`, or a filtered chain ended by `.get()`, `.first()`, `.last()`, `.latest(…)`, `.earliest(…)` or
  `[0]`. Or **a write skips the fetch:** `<queryset>.filter(<URL kwarg>).delete()` or `.update(…)`. Querysets are the
  view's model's (`M.objects`, `_default_manager`, a manager the model declares, `QS.as_manager()`), `self.queryset`,
  `self.get_queryset()`, `self.filter_queryset(…)`, any chain from one, and a local name bound to one. In a view
  without a model and in a function view: any model's, when the lookup reads a URL kwarg (a handler parameter other
  than `self`, `request` and `format`, `self.kwargs`, `kwargs[...]`, or a local bound to one).
- **Nothing checks the row:** neither the handler nor a method of the view it calls through `self.<name>(…)` calls
  `get_object()`, `check_object_permissions()`, `has_object_permission()`, a DRF detail handler of the view
  (`super().update()`, `self.retrieve()` of a mixin, which call `get_object()`), or a permission function given the
  requester (`project.has_permission(request.user)`, `request.user.has_perm("change_book", book)`,
  `has_perms_owner_aware(user, …, doc)` with `user = request.user`), and the handler does not refuse requests itself
  (raises `PermissionDenied`, answers 403 or `HttpResponseForbidden`).

The messages lead with `self.check_object_permissions(request, obj)`, which never changes behaviour for an allowed
user (`get_object()` also applies `filter_queryset()` and `lookup_field`, so swapping a lookup for it can change the row
found). A function view gets its own message: DRF never runs `has_object_permission` for one, so the fix is comparing
the row's owner to `request.user`, or filtering by it.

```python
class NoteDetail(APIView):
    permission_classes = [IsOwner]
    def delete(self, request, pk):
        Note.objects.filter(pk=pk).delete()                 # reported: deletes any user's note

class NoteReader(APIView):
    permission_classes = [IsOwnerOrReadOnly]                # True for SAFE_METHODS before reading obj
    def get(self, request, pk):
        note = get_object_or_404(Note, pk=pk)               # not reported: the skipped check allows every GET
```

It leaves alone: lookups that pass `request.user`, an attribute of it (`organization=request.user.active_organization`)
or a name bound to one (in a write: in the filter chain, not in the new values); views whose `get_queryset()` reads
`request.user`, or a method of which (NetBox's `initial()`) sets `self.queryset` from an expression reading it; list
and create handlers; a handler that serves only safe methods (`get`, `head`, `options`, `retrieve`, a GET-only
`@action` or `@api_view`) when every object permission on it answers `True` for safe methods first: its
`has_object_permission` (own or inherited) starts with `if request.method in SAFE_METHODS: return True` or
`return request.method in SAFE_METHODS or …`, `SAFE_METHODS` by any alias, a literal list or a constant. That is read
from the body, never from the class name, and `DjangoObjectPermissions` counts as read-open unless a subclass sets
`perms_map`. Also left alone: views whose permission classes check no objects, or whose `has_object_permission`
never reads the object (Tandoor's `CustomIsGuest`); plain Django views; test files.

**Gaps:** a fetch of another model than the view's in a view with a model (a project row fetched to authorise a task
row) is not reported; a lookup in a helper the handler calls is not reported (only the handler's own body is read);
a check in a module-level helper is seen only when its name says permission (`perm`, `access`, `allow`, `authori`)
and it is given the requester; a `get_permissions()` with several returns (branching on `self.action`) and a
`permission_classes` property are not read; reads that stop at the queryset (`.values()`, `.exists()`) are not
reported; managers inherited from abstract bases are not seen; a lookup scoped by tenant (`space=request.space`)
counts as unscoped.

**Sources:** DRF API guide, [Permissions](https://www.django-rest-framework.org/api-guide/permissions/) ("Object
level permissions are run by REST framework's generic views when `.get_object()` is called"; "the view code should
explicitly call `.check_object_permissions(request, obj)` … Function-based views will need to check object
permissions explicitly"); TestDriven.io, [Permissions in Django REST Framework](https://testdriven.io/blog/drf-permissions/)
(the `get_object_or_404` + `check_object_permissions` example); OWASP API Security Top 10 2023,
[API1 Broken Object Level Authorization](https://owasp.org/API-Security/editions/2023/en/0xa1-broken-object-level-authorization/);
Stack Overflow, [has_object_permission not called](https://stackoverflow.com/questions/54783424/has-object-permission-not-called).
No linter models DRF permissions; the django pack has no permission rule.

**Corpus** (`~/rerail-bench/python-arch/corpus`, commits from `MANIFEST.tsv`; the review's runs of 2026-11-25, and runs
`drf-fix-ops-<repo>` of the reworked rule on Tandoor, label-studio and paperless-ngx, which gave the same numbers):

| Repository | Commit | Matches | Read | Real |
|---|---|--:|--:|--:|
| `babybuddy__babybuddy` | `1638cfb02e` | 0 | 0 | 0 |
| `TandoorRecipes__recipes` | `22b5841a78` | 3 | 3 | 3 |
| `paperless-ngx__paperless-ngx` | `faa6f09f28` | 0 | 0 | 0 |
| `inventree__InvenTree` | `939df605f4` | 0 | 0 | 0 |
| `wger-project__wger` | `f903c66d3c` | 0 | 0 | 0 |
| `HumanSignal__label-studio` | `2f42caecbf` | 0 | 0 | 0 |
| `makeplane__plane` | `723bb178f9` | 0 | 0 | 0 |
| `netbox-community__netbox` | `6997809981` | 0 | 0 | 0 |
| `mozilla__addons-server` | `7e3374fe53` | 0 | 0 | 0 |
| `DefectDojo__django-DefectDojo` | `cd0a4483a2` | 0 | 0 | 0 |
| **Total** | | **3** | **3** | **3** (100%) |

The three matches are one mixin, Tandoor's `DeleteRelationMixing` (`cookbook/views/api.py:577`, `:607`, `:639`: the
`protecting`, `cascading` and `nulling` detail actions). Each fetches `self.queryset.filter(pk=pk,
space=request.space).first()` and never runs the view's object permission; `RecipeBookViewSet` (`CustomIsOwner |
(CustomIsShared & IsReadOnlyDRF)`) and `RecipeViewSet` (`CustomRecipePermission`) mix it in, so any member of a space
can list the objects that protect, cascade from or point to another member's private recipe book or recipe, by id.

A diagnostic copy of the rule, run through `corpus-run` on four repositories, reported each fetch the rule reaches
and why it stays silent: label-studio 89 views with an object permission, 4 fetches silenced by a check
(`tasks/api.py:571` and `:754` call `task.project.has_permission(request.user)`, `ml/api.py:420`,
`organizations/api.py:311`) and 11 that fetch rows other than the view's (mostly projects looked up from a query
parameter, followed by `check_object_permissions`); paperless-ngx 20 views, 7 fetches silenced by
`has_perms_owner_aware(request.user, …)` with `HttpResponseForbidden`, 3 by another model; Tandoor 22 views, its three
`@api_view` functions that call `CustomRecipePermission().has_object_permission(...)` themselves, `UserSpaceViewSet.destroy`
(`super().destroy()`); wger 43 views and no fetch of a row in their handlers. NetBox's API viewsets fetch from
`self.queryset`, which `BaseViewSet.initial()` restricts by `request.user`; `DataSourceViewSet.sync` checks
`request.user.has_perm(...)`.

The write shape is rare in mature code: a search of label-studio, paperless-ngx, netbox, wger and babybuddy for
`.filter(pk|id=…).delete()/.update()` found one hit, a netbox signal helper, not a handler. The reviewer's
counterexample repository gives 5 findings on the reworked rule: the `IsOwnerOrReadOnly` GET is silent, and the
`filter().delete()`, `filter().update()`, `filter()[0]` and `get_permissions()` shapes are reported.

Mode: `steer`, on (3 of 3 read matches real). The sample is small: the corpus apps mostly use `get_object()`, which is
the point of the rule; it is meant to catch new handlers that do not.

### `drf-practice-view-without-permission`

Rerail's own rule, not a port. DRF's `DEFAULT_PERMISSION_CLASSES` defaults to `AllowAny`, and a view's
`permission_classes` replaces the default, so in a project whose settings never set a default (or set `AllowAny`
only) a view that names no permission classes is open to anonymous users. The rule reads the project's
`REST_FRAMEWORK` settings in every non-test file of the run (a dict literal, `dict(...)`, `REST_FRAMEWORK["k"] = v`,
`REST_FRAMEWORK.update(...)`, across `settings/base.py`, `settings/production.py` and the rest) and, when they leave the
default open, reports at the name of:

- a concrete DRF view class (APIView, generic view, viewset; a subscripted base such as `GenericAPIView[Any]`
  counts) that neither assigns `permission_classes` nor defines `get_permissions()`, itself or through a base view or
  mixin of the run in any module. Concrete: no class of the run derives from it and its name does not start with
  `Base` or `Abstract`; a base view is reported through its subclasses;
- an `@api_view` function without a `@permission_classes(...)` decorator.

It leaves alone: views that set `permission_classes` to anything (`[AllowAny]` and `()` are a deliberate public
endpoint, not this rule) or define `get_permissions()`; views whose (inherited) `authentication_classes` is empty (no
request is ever authenticated: public on purpose, as addons-server's `TagListView`); a viewset whose only handlers are
`@action(permission_classes=[...])`s and whose DRF bases route nothing else (addons-server's `AddonReviewerViewSet`);
views with a base class outside the run that is not a rest_framework class, directly or through a run base
(dj-rest-auth's `LoginView`, drf-spectacular's `SpectacularAPIView`, oauth2_provider's views, Django's
`LoginRequiredMixin`: their package decides); every view of a project whose settings set a default other than
`AllowAny` in any non-test settings module (dev/prod splits count as set), or one the rule cannot read (a variable,
a concatenation, an `env.list(...)` call, a `{**BASE}` splice); runs with no `REST_FRAMEWORK` assignment; test code.

**Gaps:** a reusable app (no `REST_FRAMEWORK` in the run) is never reported, though its views inherit whatever the
host project sets; a view that checks `request.user` by hand or overrides `check_permissions()`/`initial()` is
reported; a third-party view class that itself sets no permissions hides the view; a function view wrapped by a
project decorator that calls `api_view` itself (addons-server's `bigquery_api_view`) is not seen.

**Corpus** (commits from `MANIFEST.tsv`; runs `drf-fix-vwp-paperless` and `drf-fix-vwp-addons` of the final rule gave
the same 2 and 7 matches):

| Repository | Commit | Default permission | Matches | Read | Real |
|---|---|---|--:|--:|--:|
| paperless-ngx/paperless-ngx | `faa6f09f` | unset | 2 | 2 | 2 |
| mozilla/addons-server | `7e3374fe` | unset | 7 | 7 | 7 |
| sissbruecker/linkding | `27b7303b` | IsAuthenticated | 0 | 0 | 0 |
| babybuddy/babybuddy | `1638cfb0` | BabyBuddyDjangoModelPermissions | 0 | 0 | 0 |
| TandoorRecipes/recipes | `22b5841a` | IsAuthenticated | 0 | 0 | 0 |
| HumanSignal/label-studio | `2f42caec` | set (list) | 0 | 0 | 0 |

Precision 9 of 9 read matches: each view names no permission classes in a project that sets no default, so
anonymous callers reach it. Examples: paperless-ngx `src/documents/views.py` `RemoteVersionView` and
`ReleaseNotesView`: every other API view of paperless-ngx names `IsAuthenticated` itself; these two do not, so
anonymous callers reach `/api/remote_version/` and `/api/release_notes/`, which fetch from api.github.com on their
behalf. addons-server `src/olympia/accounts/views.py` (`LoginStartView`, `AuthenticateView`),
`src/olympia/hero/views.py` (3), `src/olympia/blocklist/views.py` (`BlockViewSet`), `src/olympia/addons/views.py`
(`CompatOverrideView`): public catalog and login endpoints, open on purpose but saying so nowhere; the fix there is
the explicit `permission_classes = [AllowAny]` the message names. paperless-ngx's two look unintended; the 7 of
addons-server are public by design: the rule's value there is making public endpoints explicit, so that every new view
in such a project gets a decision. A hand listing of addons-server (Python `ast`) also has `TagListView`,
`ReplacementAddonView`, `AddonBrowserMappingView` (`authentication_classes = []`: public by design) and
`AddonReviewerViewSet` (every action names `AllowAnyKindOfReviewer`); the rule leaves both shapes alone, and both are
cases.

Mode: `steer`, on.

**Sources:**
- DRF API guide, [Permissions](https://www.django-rest-framework.org/api-guide/permissions/): "If not specified,
  this setting defaults to allowing unrestricted access: `'rest_framework.permissions.AllowAny'`".
- DRF API guide, [Settings](https://www.django-rest-framework.org/api-guide/settings/): `DEFAULT_PERMISSION_CLASSES`
  defaults to `AllowAny`.
- OWASP [Django REST Framework Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Django_REST_Framework_Cheat_Sheet.html):
  "unless the default permission class is changed, everybody can access every view by default"; change the default.
- OWASP API Security Top 10 2023, [API5 Broken Function Level Authorization](https://owasp.org/API-Security/editions/2023/en/0xa5-broken-function-level-authorization/).

### `drf-practice-declared-field-meta-ignored`

Rerail's own rule, not a port. ModelSerializer applies `Meta.read_only_fields` and `Meta.extra_kwargs` only to the
fields it builds from the model. A field the serializer declares itself (`username = serializers.CharField()`), in its
own body or in a base serializer, ignores both options, and DRF says nothing. A field listed read-only stays writable,
so any client can set it (OWASP API3, mass assignment). `extra_kwargs = {"password": {"write_only": True}}` on a
declared `password` leaves the password in every response.

The rule matches a serializer outside test code (ModelSerializer, HyperlinkedModelSerializer, or a plain Serializer,
which ignores its whole Meta) when all of these hold:

- it declares field `x` as a field call: a rest_framework field or a subclass, a nested serializer of the run, or a
  `…Field`/`…Serializer` class from another package. The declaration is its own, or the nearest base serializer's in
  any module of the run, when no class in between reassigns `x` (`x = None` removes the field). Classes resolve
  through lib/drf's `drf_cls_q`: across the project's import root and package re-exports.
- its Meta names `x`. The Meta can be its own, inherited through `class Meta(Base.Meta)`, or its base's when it has
  no Meta of its own. The name counts in `read_only_fields` (a list or tuple, `+`, `*splat`, a module constant here
  or imported, or `Other.Meta.read_only_fields`) or as a key of `extra_kwargs` (a dict literal, `dict(...)` or a
  module constant).

Each serializer and field is reported once:

- at the name in the Meta option when the name is written in the serializer's own Meta;
- otherwise at the field's declaration when the serializer declares the field;
- otherwise (both inherited) at the class name, unless a base serializer already has the same name and declaration.
  That base is reported, and its subclasses are not.

The fix starts at the reported place. For `read_only_fields` there are two messages. When a serializer that carries
the entry (the serializer, a run base whose Meta lists the field, or a run subclass with the same entry) writes the
field on purpose, the message says to drop the entry: a `validate_<x>` method, a `create`, `update`, `validate`, `save`
or `to_internal_value` that reads `x` from its input (`validated_data["x"]`, `.get`, `.pop`, `self.validated_data`),
or a declared field class of the run that parses input (its own `to_internal_value`). Otherwise the message offers
both: `read_only=True` on the declared field if clients must not write it, else drop the entry; it never tells an
agent to set `read_only=True` unconditionally, which would break a serializer that writes the field (linkding's
`tag_names`). A plain Serializer gets its own message. The message for `extra_kwargs` says to pass those arguments to
the declared field.

It leaves alone:

- `read_only_fields` entries for fields that are read-only anyway: `read_only=True` written out or through `**RO` (a
  module-level dict, here or imported), a SerializerMethodField, ReadOnlyField, HiddenField, HyperlinkedIdentityField,
  StringRelatedField or a subclass of one; an `__init__` or `get_fields` of the serializer or a run base that sets
  `self.fields["x"].read_only = True` (directly or in a loop over literal names): the entry is dead but harmless;
- `extra_kwargs` entries whose every option the declared call already passes with the same text. `read_only: True` on
  a read-only field also counts as passed, and so does `required: False` on a field with a `default=` (label-studio's
  `created_by`). An empty entry is left alone too;
- a serializer whose own or a run base's `__init__` or `get_fields` reads the option by name. Such a mixin applies the
  option to declared fields itself (addons-server's version serializer sets `fields[name].read_only` from
  `Meta.read_only_fields`);
- for `read_only_fields`, a serializer that refuses all input: its own or a run base's `validate`,
  `to_internal_value` or `run_validation` raises unconditionally, as pretix's `OrderPositionSerializer` does;
- a run class that is not a DRF field (InvenTree's `OptionalField` placeholder), names a plain Serializer's
  `read_only_fields` lists that it does not declare, fields named in a ModelSerializer's Meta but not declared (DRF
  honours both options for those), and test code.

A field named in both options is reported for `read_only_fields` only.

**Gaps:**

- With a diamond of base serializers, the rule takes the nearest declaration along each path instead of DRF's MRO.
- A project field class whose own `__init__` forces `read_only` is reported.
- `extra_kwargs` built by a call other than `dict()` or by a comprehension is not read.
- Writes made outside the serializer (a view's `perform_update` reading `serializer.validated_data["x"]`) or through a
  helper are not seen, so such a field gets the two-option message; an `__init__` loop over a constant is not read.

**Corpus** (commits from `MANIFEST.tsv`; the review's runs of 2026-11-25 over 13 repositories, and runs
`drf-fix-dfm-<repo>` of the reworked rule on InvenTree, Tandoor, linkding, paperless-ngx and netbox, which gave the
same 8 matches):

| Repository | Commit | Matches | Read | Real | Message |
|---|---|--:|--:|--:|---|
| inventree/InvenTree | `939df605` | 6 | 6 | 6 | 5 two-option, 1 written on purpose |
| TandoorRecipes/recipes | `22b5841a` | 1 | 1 | 1 | two-option |
| sissbruecker/linkding | `27b7303b` | 1 | 1 | 1 | written on purpose |
| the other 10 DRF repositories of the review | | 0 | 0 | 0 | |

Precision 8 of 8 read matches (100%): each is a dead Meta entry a reviewer would ask to fix, and 5 are bugs today.
The two writes-intended matches the review named are handled: linkding's `tag_names` (popped in `create()` and
`update()`) and InvenTree's `email` (validated by `ExtendedUserSerializer.validate_email`) get "drop the entry";
InvenTree's `username` has no write evidence in the run and gets the two-option message. Of the reviewer's
counterexamples, `SlugField(**RO)` and the `__init__` that sets `read_only` are silent; the plain Serializer, the
`READONLY` constant, the `extra_kwargs` `max_length` and the `CurrentUserDefault` author are reported.

Examples of real matches:

- InvenTree `src/backend/InvenTree/users/serializers.py:607`: `UserCreateSerializer` lists `is_staff` and
  `is_superuser` in its read_only_fields to "prevent creation of users with superuser or staff permissions". Both are
  writable BooleanFields declared on `ExtendedUserSerializer`, so `is_staff` is writable on create; `is_superuser` is
  still guarded by `validate_is_superuser`. Two matches.
- InvenTree `users/serializers.py:214`: `UserSerializer` lists `username` and `email` read-only and declares both as
  writable fields; the staff user-edit view's `ExtendedUserSerializer` inherits the entry and edits both, so the fix
  there is dropping the entry.
- InvenTree `part/serializers.py:577`: `creation_user` is a writable `PrimaryKeyRelatedField`, listed read-only;
  `create()` sets it from `request.user`, but an update accepts any user. InvenTree `common/serializers.py:860`
  declares `filename` with `source='basename'`, a read-only property, so an update that sends it fails on save.
- Tandoor `cookbook/serializer.py:843`: `RecipeImportSerializer` (WritableNestedModelSerializer) lists `storage`
  read-only, and `storage` is a writable nested `StorageSerializer`, so a client can create or change storage backends
  through a recipe import.
- linkding `bookmarks/api/serializers.py:90`: `tag_names` is listed read-only, but `create()`/`update()` read it from
  `validated_data`. The entry is dead and misleading; the message says to drop it.

Mode: `steer`, on.

**Sources:**
- DRF API guide, [Serializers](https://www.django-rest-framework.org/api-guide/serializers/): "if a field has already
  been explicitly declared on the serializer class (or a parent class), then the read_only_fields option will not apply
  to that field. Set read_only=True on the field itself instead"; "if the field has already been explicitly declared on
  the serializer class, then the extra_kwargs option will be ignored".
- DRF issue [#3533](https://github.com/encode/django-rest-framework/issues/3533), closed as intended, and
  [#3460](https://github.com/encode/django-rest-framework/issues/3460), answered with the docs note.
- Stack Overflow, [read_only_fields not working properly](https://stackoverflow.com/questions/68946823/django-drf-read-only-fields-not-working-properly).
- OWASP API Security Top 10 2023, [API3 Broken Object Property Level Authorization](https://owasp.org/API-Security/editions/2023/en/0xa3-broken-object-property-level-authorization/)
  (mass assignment).

### `drf-practice-validate-returns-value`

Rerail's own rule, not a port. `Serializer.to_internal_value` stores whatever a field hook `validate_<field>(value)`
returns as the field's validated value. A path that falls off the end of the hook, or a bare `return`, turns the value
into None, and `save()` writes None. DRF raises no error. `Serializer.run_validation` asserts that `validate(attrs)`
returned something (".validate() should return the validated data"). A `validate()` that can end without a value
fails every request that takes that path with an AssertionError, a 500.

The rule matches a method in a class that derives from a rest_framework serializer, through the run's classes in any
file, outside test code:

- `validate_<x>(self, value)`, with exactly two positional parameters, when DRF runs it for `x`. That holds when the
  serializer declares `x`, itself or in a base serializer of the run, when its Meta.fields names `x` (its own Meta or
  an inherited one), or when `fields = "__all__"` and `x` is a field of its Meta.model in the run. A field of a run
  serializer deriving from the class counts too: a base serializer's `validate_slug` runs for the subclass that
  declares `slug`.
- `validate(self, attrs)`, with exactly two positional parameters.

It reports the method's name when a path can reach the end of the body, each bare `return`, and each `return None` in
`validate()` (DRF's `assert value is not None` rejects it every time). The flow analysis is the one of the django
pack's `django-practice-clean-field-returns-value`: `if`/`elif`/`else`, `try`/`except`/`else`/`finally`, `with`,
loops with `else` and `break`, `while True`, and `match` with or without a catch-all case. A statement that only calls
something that always raises ends its path: `self.fail("key")` (DRF's `Field.fail` raises `ValidationError`, unless
the class or a run base defines its own `fail`), and a call of a function or method of the run whose every path raises
(`reject("bad")` imported from another module, `self._reject()`), resolved through imports and the class's methods.

It leaves alone:

- a method whose every path returns or raises, a body that only raises (`raise NotImplementedError`), a path that
  ends in `self.fail(...)` or in a call of a run function that always raises;
- `return None` written out in a `validate_<x>`, as a value chosen on purpose;
- a `validate_<x>` for an `x` that is not a field of the serializer. DRF never calls it, so it is a helper:
  paperless-ngx's `validate_parameters_remove_password`, DefectDojo's `validate_findings_not_accepted_elsewhere`,
  addons-server's `validate_name_for_scanner`;
- a `validate_<x>` that the class or one of its run bases calls itself (`self.validate_x(...)`);
- in a drf-writable-nested serializer, the hook of a `many=True` nested serializer field. That library pops the field
  from `validated_data` and saves the related rows from the request's initial data, so the hook's return value is never
  used (Tandoor's `RecipeSerializer.validate_steps`). A single nested field stays reported: a None there is saved;
- `validate_<x>` with any other signature, classes that are not serializers (a field's `validate_empty_values`), and
  test code.

**Gaps:**

- Fields added at run time (`self.fields["x"] = ...` in `__init__`), fields that come from `Meta.exclude`, and
  `"__all__"` with a model outside the run are not read, so their hooks are not checked.
- A serializer whose `to_internal_value` or `run_validation` skips the hooks is still checked.
- A helper that raises only through another helper, or only on some paths, does not end the caller's path.
- A hook on a mixin class that does not itself derive from a serializer is not checked.

**Overlap:** none in the DRF ecosystem. Ruff's RET503 (implicit return) is not among the python pack's ports
(`packs/python/pack.json` ports RET501, RET502 and RET505-RET508). RET503 would flag every function that returns a
value on some path, without knowing which methods DRF reads the value of. RET502 (in the python pack) flags a bare
`return` only in a function that also returns a value elsewhere, and says nothing about a hook that falls off the end.

**Corpus** (commits from `MANIFEST.tsv`; the review's runs of 2026-11-25 over 13 repositories, and runs
`drf-fix-vrv-<repo>` of the final rule on escriptorium, label-studio, paperless-ngx, Tandoor and InvenTree, which gave
the same matches):

| Repository | Commit | Matches | Read | Real |
|---|---|--:|--:|--:|
| UB-Mannheim/escriptorium | `7e06bd31` | 3 | 3 | 3 |
| HumanSignal/label-studio | `2f42caec` | 1 | 1 | 1 |
| paperless-ngx/paperless-ngx | `faa6f09f` | 1 | 1 | 1 |
| the other 10 DRF repositories of the review | | 0 | 0 | 0 |

Precision 5 of 5 read matches (100%); 1 is a bug today, 4 are latent. The fix (`return value`) cannot break working
code: the field keeps the value it arrived with. No corpus serializer has `return None` in `validate()` or ends a
hook in `self.fail(...)`; the reviewer's counterexamples (`reject("bad")`, `self.fail("invalid")`) are now silent.

Examples of real matches:

- label-studio `label_studio/projects/serializers.py:583`: `GetFieldsSerializer.validate_filter` returns the value only
  when it is one of `all`, `pinned_only` or `exclude_pinned`, and falls off the end otherwise. An unknown filter value
  becomes None instead of a 400, and the projects list is served as if no filter had been given.
- paperless-ngx `src/documents/serialisers.py:2407`: `PostDocumentSerializer.validate_created` returns
  `created.date()` only when the value is a datetime, and None otherwise. The field is a DateTimeField, so today only
  a null value takes that path, and None stays None. Any other value would be dropped silently: latent, but the
  pattern the rule names.
- escriptorium `app/apps/api/serializers.py:1181`, `:1189`, `:1199`: `validate_iiif_uri`, `validate_mets_uri` and
  `validate_upload_file` never return; they set `self.file`, and the three fields become None in `validated_data`,
  which `validate()` and `process()` only test with `'x' in data`: latent.

Mode: `steer`, on.

The first Tandoor run (before the drf-writable-nested exemption) reported `cookbook/serializer.py:1243`
(`StepSerializer.validate_ingredients`) and `:1417` (`RecipeSerializer.validate_steps`). Both hooks fall off the end,
but both fields are `many=True` nested serializers of a WritableNestedModelSerializer, which saves them from
`get_initial()`, so the None never reaches the database. The rule now leaves that shape alone.

A hand probe (Python `ast`, under Python 3.9, which cannot parse every file) listed every `validate`/`validate_<x>`
method with two parameters in a class with a `…Serializer` base that can fall off its end or has a bare `return`, in
the twelve repositories. Outside the two real matches above, it found only the helpers the rule leaves alone
(paperless-ngx, addons-server, DefectDojo). The probe candidates in plane (`app/serializers/page.py:205`) and
addons-server (`accounts/serializers.py:169`) return or raise on every path.

**Sources:**
- DRF API guide, [Serializers](https://www.django-rest-framework.org/api-guide/serializers/#field-level-validation):
  "Your `validate_<field_name>` methods should return the validated value or raise a `serializers.ValidationError`";
  object-level `validate()` "should return the validated values".
- DRF source, [`rest_framework/serializers.py`](https://github.com/encode/django-rest-framework/blob/master/rest_framework/serializers.py):
  `to_internal_value` sets each field to `validate_method(validated_value)`; `run_validation` asserts
  `value is not None, '.validate() should return the validated data'`.
- TestDriven.io, [Effectively Using Django REST Framework Serializers](https://testdriven.io/blog/drf-serializers/).
- Stack Overflow, [65420838](https://stackoverflow.com/questions/65420838).
- drf-writable-nested, [`mixins.py`](https://github.com/beda-software/drf-writable-nested/blob/master/drf_writable_nested/mixins.py):
  `_extract_relations` pops nested list fields from `validated_data`; `update_or_create_reverse_relations` reads
  `get_initial()`.

### `drf-practice-page-size-uncapped`

Rerail's own rule, not a port. DRF's paginators take the page size from the query string when the class names a
parameter for it, and cap it only by `max_limit` (`LimitOffsetPagination`) or `max_page_size`
(`PageNumberPagination`, `CursorPagination`). Both default to `None`, so `?limit=100000000` or
`?page_size=100000000` makes one request load and serialise every row of the table. The rule reads the project's
`REST_FRAMEWORK` settings, its views and its pagination classes across files and reports, outside test code:

- the built-in `rest_framework.pagination.LimitOffsetPagination` named as `DEFAULT_PAGINATION_CLASS` (a dotted
  string or a class reference, reported at the value), as a pagination class: a class body's
  `pagination_class = ...`, `self.pagination_class = ...`, `@action(pagination_class=...)` (reported at the value), or
  instantiated in code (`paginator = LimitOffsetPagination()` in an `@api_view`, reported at the call);
- a project class deriving from `LimitOffsetPagination`, directly or through the run's classes in any module, with
  no `max_limit` of its own or of a run base (`max_limit = None` counts as none) and no capping `get_limit()`
  (reported at the class name);
- a project class deriving from `PageNumberPagination` or `CursorPagination` whose own or inherited
  `page_size_query_param` is a string, with no `max_page_size` and no capping `get_page_size()` (reported at the
  class name).

It leaves alone: a `max_limit`/`max_page_size` set to any value other than `None`, however large, assigned in
`__init__` (`self.max_limit = ...`) or defined as a property; a `get_limit()`/`get_page_size()` override, its own or a
run base's (netbox's `NetBoxPagination` caps in `get_limit()`), unless it hands the client's value back unchecked: a
`return super().get_page_size(request)` in a method that neither raises nor calls `min()`; a `paginate_queryset()`
override, its own or a run base's, that calls `min()` or raises (it clamps the size itself:
`self.limit = min(self.get_limit(request) or 50, 500)`);
`limit_query_param = None` and `page_size_query_param = None`; `PageNumberPagination` and `CursorPagination` without
`page_size_query_param` (the client cannot change the size), built-in or subclassed; a setting or `pagination_class`
that names a project class (the class is judged where it is written); a project class used only as a base (a run class
derives from it, and no setting, `pagination_class` or call names it), whose subclasses are judged instead; test code.

**Gaps:** a cap read from configuration (`max_page_size = settings.TASK_API_PAGE_SIZE_MAX`) is trusted even when the
configured value is `None` or huge; a cap far above any real page is left alone (paperless-ngx's `StandardPagination`
has `max_page_size = 100000`); `page_size_query_param` set in `__init__` is not seen; an override that clamps through a
helper but also returns `super().get_page_size(...)` unchanged on some path is reported, and so is a
`paginate_queryset()` that clamps through a helper without `min()`; pagination classes of third-party packages are
not followed.

**Corpus** (commits from `MANIFEST.tsv`; runs `drf-fix-psu-<repo>` of the final rule on linkding, babybuddy,
label-studio, netbox, InvenTree, Tandoor and paperless-ngx gave the same matches; DefectDojo's row is the review's run,
its rerun was stopped with the machine's other engine runs):

| Repository | Commit | Matches | Read | Real |
|---|---|--:|--:|--:|
| sissbruecker/linkding | `27b7303b` | 1 | 1 | 1 |
| babybuddy/babybuddy | `1638cfb0` | 1 | 1 | 1 |
| TandoorRecipes/recipes | `22b5841a` | 0 | 0 | 0 |
| paperless-ngx/paperless-ngx | `faa6f09f` | 0 | 0 | 0 |
| inventree/InvenTree | `939df605` | 1 | 1 | 1 |
| wger-project/wger | `f903c66d` | 0 | 0 | 0 |
| HumanSignal/label-studio | `2f42caec` | 1 | 1 | 1 |
| pretix/pretix | `40ea9097` | 0 | 0 | 0 |
| mozilla/addons-server | `7e3374fe` | 0 | 0 | 0 |
| netbox-community/netbox | `69978099` | 1 | 1 | 1 |
| DefectDojo/django-DefectDojo | `cd0a4483` | 1 | 1 | 1 |

Precision 6 of 6 read matches. Examples: linkding `bookmarks/settings/base.py:151`, babybuddy
`babybuddy/settings/base.py:362`, InvenTree `src/backend/InvenTree/InvenTree/settings.py:615` and DefectDojo
`dojo/settings/settings.dist.py:856` set the built-in `LimitOffsetPagination` as the default for every list endpoint,
so an authenticated `?limit=100000000` serialises a whole table (bookmarks, child events, parts, findings).
label-studio `label_studio/organizations/api.py:86` (`OrganizationMemberListPagination`) takes `page_size` from the
client with no `max_page_size`; its `get_page_size()` turns `-1` into 1000000 and otherwise returns
`super().get_page_size(request)` unchanged. netbox `netbox/netbox/api/pagination.py:200`
(`LimitOffsetListPagination`, instantiated by the superuser-only background-task list views) has no `max_limit`;
its list is already in memory, so the cost is serialising all of it: real, low impact. The corpus's capped shapes
stay silent, and each shape is a case: wger's `WgerLimitOffsetPagination` (`max_limit = 999`, named by dotted string
in its settings) and `IngredientCursorPagination` (`max_page_size = 1000`), pretix's and addons-server's capped
`PageNumberPagination` subclasses, Tandoor's `DefaultPagination` (`max_page_size = 200`), label-studio's
`TaskPagination` (`max_page_size = settings.TASK_API_PAGE_SIZE_MAX`) and netbox's `NetBoxPagination` and
`StripCountAnnotationsPaginator` (capped in `get_limit()`). Of the reviewer's counterexamples, the class that clamps in
`paginate_queryset()` is silent and the built-in class instantiated in an `@api_view` is reported; `max_limit = 10 ** 9`
stays silent by design.

Mode: `steer`, on.

**Sources:**
- DRF API guide, [Pagination](https://www.django-rest-framework.org/api-guide/pagination/): `max_limit` is "the
  maximum allowable limit that may be requested by the client. Defaults to `None`"; `max_page_size` is "the maximum
  allowable requested page size", "only valid if `page_size_query_param` is also set".
- OWASP [Django REST Framework Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Django_REST_Framework_Cheat_Sheet.html),
  `DEFAULT_PAGINATION_CLASS`: "Without proper pagination, Denial of Service (DoS) problems or attacks could occur if
  there's a lot of data."
- OWASP API Security Top 10 2023, [API4 Unrestricted Resource Consumption](https://owasp.org/API-Security/editions/2023/en/0xa4-unrestricted-resource-consumption/):
  an API is vulnerable when it sets no limit on the "Number of records per page to return in a single
  request-response".

### `drf-practice-related-field-not-prefetched`

Rerail's own rule, not a port. A list view serialises every row of its queryset; a serializer field that reads a
related object (or collection) of the row runs one query per row unless the queryset loaded it. The view, the
serializer and the model usually sit in three modules, which no single-file check joins.

It matches a DRF list view (`ListAPIView`, `ListCreateAPIView`, `ModelViewSet`, `ReadOnlyModelViewSet`,
`ListModelMixin`, or a viewset's own `list`) outside test code whose (inherited) `serializer_class` is a ModelSerializer
of the run with model `mc`, when a field of that serializer reads relation `r` of `mc` for each row:

- a declared nested serializer on `r` (by its name or `source="r"`), or a declared field with a dotted `source="r.x"`;
- a declared field that renders the related object (`StringRelatedField`, `SlugRelatedField`, `CharField(source="r")`):
  every rest_framework field but `PrimaryKeyRelatedField` and `HyperlinkedRelatedField`, which read the key;
- any field on a many relation (a ManyToManyField, a reverse ForeignKey), `PrimaryKeyRelatedField(many=True)` included;
- a ManyToManyField or reverse relation named in `Meta.fields`, or any forward relation with `Meta.depth >= 1`.

The queryset must be one the rule can read: the view's (inherited) `queryset`, and every `get_queryset()` it runs,
return chains from `mc.objects`, `self.model.objects` (the view's `model = mc`), `self.queryset`,
`super().get_queryset()` or `self.filter_queryset(...)` of one; and no `select_related(...)`/`prefetch_related(...)`
of the view or its run bases loads `r` (a lookup `r` or `r__…`, `Prefetch("r")`, a string of a module-level list
splatted in, or `select_related()` for a forward one-row relation).

It reports once per view and serializer, listing every relation the view misses as the call that loads them, where
the fix goes: the view's own `get_queryset()`, else its `queryset =`, else its `serializer_class =`, else the class
name (unless a run base view listing with the same serializer is reported instead).

```python
class BookSerializer(serializers.ModelSerializer):
    author = AuthorSerializer(read_only=True)
    class Meta:
        model = Book
        fields = ["id", "author", "tags"]        # tags: ManyToManyField

class BookViewSet(viewsets.ModelViewSet):
    queryset = Book.objects.all()                # reported once: select_related("author") and prefetch_related("tags")
    serializer_class = BookSerializer
```

It leaves alone:

- a plain ForeignKey in `Meta.fields` (`PrimaryKeyRelatedField` reads `author_id`), write-only fields;
- a list that is not the serializer's: a `list()` of the view or a run base that never calls `self.get_serializer(...)`
  or `super().list(...)` (`return Response(BookLiteSerializer(qs, many=True).data)`), and a `get_serializer_class()` or
  `get_serializer()` of the view or a run base;
- relations loaded elsewhere: `prefetch_related_objects(...)` (Django's, by import) in the view's or a run base's
  `list()`, `paginate_queryset()`, `get_queryset()` or `filter_queryset()`; a `select_related`/`prefetch_related`
  argument the rule cannot read (a variable, `*self.related`);
- a list of one row: the queryset filters a field of `mc` that is a OneToOneField (any `…OneToOneField`), `unique=True`
  or `primary_key=True`, or `pk`/`id` (`UserPreference.objects.filter(user=self.request.user)`);
- querysets the rule cannot see (a helper, a custom manager or QuerySet method, a related manager, a manager of the run
  with its own `get_queryset`, another root model), serializers with their own or a run base's `to_representation`,
  detail-only views and test code.

**Gaps:** `SerializerMethodField` bodies are not read, so `get_author_name(self, obj): return obj.author.name` is a
miss, and no rule of this pack covers it; a `list()` serialising `BookSerializer(self.get_queryset(), many=True)`
directly is left alone; one unique-field filter on any path counts as one row; `prefetch_related_objects` counts as
loading every relation; only a source's first step is checked (`source="author.country.name"` is satisfied by
loading `author`); a `Prefetch("r", to_attr="x")` counts as loading `r`; nested serializers' own relations are not
followed; a string relation target resolves by class name. plane gives no match: most of its viewsets import their
base through `from .. import BaseViewSet` in directories without `__init__.py`, which the core name resolution does
not place, and the rest serialise with request-dependent serializers (`DynamicBaseSerializer`, own
`to_representation`), which the rule leaves alone by design.

**Corpus** (runs `drf-fix-rnp-<repo>` of the reworked rule, and `drf-final-<repo>` of the whole pack on the Junction
fleet for the repositories under 1,000 files; every match read against its view, serializer and queryset; "before" is
the review's per-field count):

| Repository | Matches (before) | Real |
|---|--:|--:|
| TandoorRecipes/recipes | 15 (45) | 15 |
| paperless-ngx/paperless-ngx | 2 (21) | 2 |
| inventree/InvenTree | 4 (7) | 4 |
| DefectDojo/django-DefectDojo | 2 (5) | 2 |
| wger-project/wger | 2 (2) | 2 |
| UB-Mannheim/escriptorium | 6 (0) | 6 |
| makeplane/plane | 0 (0) | 0 |
| HumanSignal/label-studio | 0 (0) | 0 |

Precision 31 of 31 read matches (100%), one finding per view. escriptorium's 6 are new: its views import their models
and serializers through its import root (`app/apps/core/models.py` as `core.models`), which `drf_cls_q` now resolves; each is a real
per-row query (`DocumentMetadataViewSet` and `PartMetadataViewSet` nest `key`, `ImageAnnotationViewSet` and
`TextAnnotationViewSet` nest `components` many, `TextualWitnessViewSet` and `VirtualCollectionViewSet` read
`owner.username`). The review's 7 false positives (Tandoor's
`UserPreferenceViewSet` and `SearchPreferenceViewSet`, one row per user through an `AutoOneToOneField`) are gone.
Examples: Tandoor `cookbook/views/api.py:705` `SpaceViewSet` (12 forward relations and an M2M), `:1690` `StepViewSet`;
paperless-ngx `src/documents/views.py:5236` `WorkflowActionViewSet` prefetches the `assign_*` M2Ms but not the
`remove_*` ones, `email` or `webhook`; DefectDojo `dojo/notes/api/views.py:30` (`author`, `editor`, `note_type`,
`history`). Of the reviewer's counterexamples only the plain `Book.objects.all()` is reported; the splat, lighter
`list()` and `prefetch_related_objects` shapes are silent.

Mode: `log`, on. Precision is high, but a steer would pull agents into querysets on unrelated edits.

**Sources:** DRF API guide, [Generic views](https://www.django-rest-framework.org/api-guide/generic-views/)
(`get_queryset`, "Avoiding N+1 Queries"); Haki Benita,
[Improve Serialization Performance in Django Rest Framework](https://hakibenita.com/django-rest-framework-slow);
Django, [`select_related` and `prefetch_related`](https://docs.djangoproject.com/en/stable/ref/models/querysets/#prefetch-related).
No static linter joins view, serializer and model; nplusone and django-zen-queries catch it at run time in tests. The
django pack's `select-related-in-loop` covers explicit loops only.

## The corpus

31 open-source Django apps, cloned shallow at these commits. The numbers below were measured with two exclusions the
engine of the time needed, which it no longer does ([ENGINE-BUGS.md](ENGINE-BUGS.md), bugs 2 and 6): PostHog/posthog
(`37c895112cd9830ba6161037c34c431a2a6d7d0c`, MIT, 29,885 Python files) was left out, as no run finished; with later engine
fixes the whole pack finishes on it in 100 minutes (1,264 findings, not read). In netbox-community/netbox,
`netbox/extras/data/un_locode.py` (6.2 MB, one tuple of about 111k string pairs, no Django code) was removed from the
working tree; main runs the whole pack over netbox with it in 164 s.

| Repository | Commit | Licence |
|---|---|---|
| [allegro/ralph](https://github.com/allegro/ralph) | `b80ca56bf00302a6a5afc7e83e6b3a11155eba37` | Apache-2.0 |
| [ansible/awx](https://github.com/ansible/awx) | `b970bf20255b6782fc4daccf81e7ee6d4a4dd174` | Apache-2.0 |
| [archesproject/arches](https://github.com/archesproject/arches) | `95805146622eb9ed957cd614390b67c6bb9c6aab` | AGPL-3.0 |
| [cvat-ai/cvat](https://github.com/cvat-ai/cvat) | `873008dead495e215a51dbea5c705bc19b61016d` | MIT |
| [DefectDojo/django-DefectDojo](https://github.com/DefectDojo/django-DefectDojo) | `4b6bac70af552f0d09c5285377c1d6c03b051568` | BSD-3-Clause |
| [django-oscar/django-oscar](https://github.com/django-oscar/django-oscar) | `a5ed3c9c17d4cf6ee18aa9795b493172416ab68b` | BSD-3-Clause |
| [django/djangoproject.com](https://github.com/django/djangoproject.com) | `83a027bb6aac5bb36b9ef48dad8cb4ff45a2e84f` | BSD-3-Clause |
| [goauthentik/authentik](https://github.com/goauthentik/authentik) | `937d44569da711539555bc1090c6d368a6acbc69` | MIT (authentik/enterprise/ under a separate EE licence; website/ CC BY-SA 4.0) |
| [healthchecks/healthchecks](https://github.com/healthchecks/healthchecks) | `255075ce65ee0997fd9d3b8dd04e4829a87fad5d` | BSD-3-Clause |
| [HumanSignal/label-studio](https://github.com/HumanSignal/label-studio) | `0d5ecf589ce57dc9bccb30b8afb9f26a02efee60` | Apache-2.0 |
| [inventree/InvenTree](https://github.com/inventree/InvenTree) | `7e57196d76f4560caebbff9508ea5e230341fc08` | MIT |
| [kiwitcms/Kiwi](https://github.com/kiwitcms/Kiwi) | `3728b829ba6c2ce5bd926b860133d54b5d1edb5b` | GPL-2.0 |
| [LibrePhotos/librephotos](https://github.com/LibrePhotos/librephotos) | `5a81eb3d66ea3b552e5325ced4e1e17b8b5b4267` | MIT |
| [makeplane/plane](https://github.com/makeplane/plane) | `9cefae892c4c28ee60400abca12e4ababe74cf96` | AGPL-3.0 |
| [mathesar-foundation/mathesar](https://github.com/mathesar-foundation/mathesar) | `3833c3ae5714f164dd6870f4d28865e78d60a4cc` | GPL-3.0 |
| [mozilla/addons-server](https://github.com/mozilla/addons-server) | `bba7d9c89ecba317bc465c3dadd82ec964d3c1e9` | BSD-3-Clause |
| [mozilla/pontoon](https://github.com/mozilla/pontoon) | `3370f51ed39cd3822b921838b98baea7035b07fc` | BSD-3-Clause |
| [nautobot/nautobot](https://github.com/nautobot/nautobot) | `7dd9ae667ce569bf6bbf4443962b244abf1ecf3c` | Apache-2.0 |
| [netbox-community/netbox](https://github.com/netbox-community/netbox) | `cf6d3f0319fade2fa0f1c51155f1c11330e58ff3` | Apache-2.0 |
| [openedx/edx-platform](https://github.com/openedx/edx-platform) | `d3a86602dcf70bbf4f7925727bcc50ff10e51109` | AGPL-3.0 |
| [paperless-ngx/paperless-ngx](https://github.com/paperless-ngx/paperless-ngx) | `a1d76f3a19c9bf7067491de6f0a12672676ae9f1` | GPL-3.0 |
| [pretix/pretix](https://github.com/pretix/pretix) | `137059dd4e7a7f4643199323b69a85824bffc28e` | AGPL-3.0 (with additional terms) |
| [python-discord/site](https://github.com/python-discord/site) | `d513a424afe47a30be0828ee9d3e865e4d88ebc5` | MIT |
| [rafalp/Misago](https://github.com/rafalp/Misago) | `4a37d19d3d9f74064c75cdda6856350b2daea5df` | GPL-2.0 |
| [readthedocs/readthedocs.org](https://github.com/readthedocs/readthedocs.org) | `516881b08da007391b560db8f2f64d79f8c3e00c` | MIT |
| [saleor/saleor](https://github.com/saleor/saleor) | `6f714faf25f3dbdd6ee2cbc2427b40cc890990c5` | BSD-3-Clause |
| [sissbruecker/linkding](https://github.com/sissbruecker/linkding) | `27b7303baf41bb28babc610ac8eaa486e1ddfab5` | MIT |
| [taigaio/taiga-back](https://github.com/taigaio/taiga-back) | `8ab6a4e3b5f6fbbfcbf108a6449011f07b7308aa` | MPL-2.0 |
| [umap-project/umap](https://github.com/umap-project/umap) | `8c20f55ba00e0d63bd46a013e46e7f812a44e9ca` | AGPL-3.0 |
| [WeblateOrg/weblate](https://github.com/WeblateOrg/weblate) | `0c855eecb8f9a43cec69d0f52b452f1192f17714` | GPL-3.0 |
| [zulip/zulip](https://github.com/zulip/zulip) | `39bd5f2f40a647af06b1cc0267cddd34f88ed2e9` | Apache-2.0 |

## Files

| Path | What it is |
|---|---|
| `rules/django-practice-<id>.rerail` | The 22 rules, written by hand. Each opens with a comment on what it matches and leaves alone, with an example of each |
| `rules/drf-practice-<id>.rerail` | The six Django REST framework rules, written by hand |
| [`rules/lib/drf.rerail`](rules/lib/drf.rerail) | `lib/drf`, DRF's views, serializers, permissions, pagination and settings, over `lib/django` |
| [`rules/lib/django.rerail`](rules/lib/django.rerail) | `lib/django`, the shared vocabulary: models and their fields, querysets, transactions, views, test and migration files, migration history (a field's definition at a point, through renames and squashes; a relation's key type), one-row tables, settings |
| `upstream/django-practice/authored/<id>/`, `upstream/drf-practice/authored/<id>/` | Each rule's cases, a small repository: a line ending in `# caught` must be reported, no other line may be (the rule file's `.test cases`). Pack test data in S3 (`npm run fixtures:pull -- --pack django`), not in git |
| [`candidates/`](candidates/README.md) | Rules below the release bar, not published and not in `pack.json`: their rule files, copies of `lib/django` and `lib/drf`, and `lib/django_tests`, which only they read |
| [`NOTES-django.md`](NOTES-django.md) | The batch notes of the first 27 rules (seven of them candidates now): dropped candidates, open library proposals, overlaps with other tools |
| [`NOTES-django-stack.md`](NOTES-django-stack.md) | The notes of the six later rules: the two the pack ships and four of the candidates |
| [`REVIEW-django-stack.md`](REVIEW-django-stack.md) | The independent review of the six later rules, and what was applied |
| [`NOTES-drf.md`](NOTES-drf.md), [`REVIEW-drf.md`](REVIEW-drf.md) | The sources and verdicts of the Django REST framework rules, and their independent review |
| [`ENGINE-BUGS.md`](ENGINE-BUGS.md) | Engine and library bugs found while writing and measuring these rules |

