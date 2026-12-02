# Rerail rule pack: Django REST framework, candidates

Rules of Rerail's own for Django REST framework that left the pack on 2026-11-30 and have not passed the bar since.
Nothing here is published or listed in `pack.json`; the pack's [README](../README.md) covers the rules it ships, and
[NOTES-drf.md](../NOTES-drf.md) the sources and verdicts for every rule, candidates included.

| Path | What |
|---|---|
| `rules/<id>.rerail` | A candidate rule, as it was when it left the pack; its `.fixture` lines read its cases from the pack's test data, `../../upstream/drf-practice/authored/<id>/`, so `rerail rules test candidates/rules/<id>.rerail` runs its cases from here |
| `rules/lib/` | Copies of the pack's `rules/lib/drf.rerail` and `rules/lib/django.rerail` (itself a copy of the django pack's library), which the candidates include: a rule includes only files beside it. Each is the shipped file, unchanged below a two-line header; keep them identical |

## Candidates

A rule ships, and starts on, only when more than 90% of its judged matches on apps it was not tuned or fixed on are
real, with at least 5 such matches judged in at least 2 apps; under that floor it ships only when no false match of it
is known anywhere, on unseen apps or the tuning corpus. The rules were tuned on the corpus repositories each rule's
details name (`~/rerail-bench/python-arch/corpus`, commits from `MANIFEST.tsv`) and then run, on #1120's engine, on
the benchmark's other repositories, which nobody used to write or tune them. Both rules below shipped off, in `log`,
until 2026-11-30, when the pack stopped shipping a rule under the bar. Each keeps the mode its rule file sets; its
`pack.json` entry (title, dimensions, examples) is in git history and goes back with it.

| Rule | Mode | Catches | Corpus (tuning) | Benchmark (unseen apps) |
|---|---|---|---|---|
| `drf-practice-serializer-exposes-secret-field` | Log | a ModelSerializer that returns a password, token or API key | 15 (6), 7 real (47%) | 0 |
| `drf-practice-list-without-pagination` | Log | a list endpoint with no pagination, or a pagination class with no page size | 31 (4), 7 real (23%) | 15 (1), 1 real (7%) |

Matches are the engine's findings, with the number of apps in parentheses; each rule's details below list the corpus
matches read, with their verdicts.

## Rule details

What each candidate matches beyond its one-line description: exact matching, edge cases and gaps, with its sources and
corpus numbers. Each moves to the pack's README when the rule ships.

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
