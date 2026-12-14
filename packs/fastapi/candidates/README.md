# Rerail rule pack: FastAPI, candidates

Rules of Rerail's own for FastAPI that left the pack on 2026-11-30 and have not passed the bar since. Nothing here is
published or listed in `pack.json`; the pack's [README](../README.md) covers the rules it ships, and
[NOTES-fastapi.md](../NOTES-fastapi.md) the sources and verdicts for every rule, candidates included.

| Path | What |
|---|---|
| `rules/<id>.rerail` | A candidate rule, as it was when it left the pack; its `.fixture` lines read its cases from the pack's test data, `../../upstream/fastapi-practice/authored/<id>/`, so `rerail rules test candidates/rules/<id>.rerail` runs its cases from here |
| `rules/lib/` | A copy of the pack's `rules/lib/fastapi.rerail`, which the candidates include: a rule includes only files beside it. It is the shipped file, unchanged below a two-line header; keep them identical |

## Candidates

A rule ships, and starts on, only when more than 90% of its judged matches on apps it was not tuned or fixed on are
real, with at least 5 such matches judged in at least 2 apps; under that floor it ships only when no false match of it
is known anywhere, on unseen apps or the tuning corpus. The rules were tuned on the corpus repositories each rule's
details name (commits from `MANIFEST.tsv`) and then run, on #1120's engine, on the benchmark's other repositories,
which nobody used to write or tune them. Both rules below shipped off, in `log`, until 2026-11-30, when the pack
stopped shipping a rule under the bar. Each keeps the mode its rule file sets (response-exposes-secret-field's says
`steer`; the pack shipped it in `log`); its `pack.json` entry (title, dimensions, `mode`, examples) is in git history
and goes back with it.

| Rule | Mode (shipped) | Catches | Corpus (tuning) | Benchmark (unseen apps) |
|---|---|---|---|---|
| `fastapi-practice-response-exposes-secret-field` | Log | a route's response sends a password hash, key or secret field to clients | 0 (12 repositories) | 1 (1), none real |
| `fastapi-practice-route-missing-sibling-auth` | Log | one route of a router leaves out the auth dependency every other route requires | 0 (21 repositories) | 2 (2), 1 real (50%) |

Matches are the engine's findings, with the number of apps in parentheses; each rule's details below name every
match read, with its verdict.

## Rule details

What each candidate matches beyond its one-line description: exact matching, edge cases and gaps, with its sources and
corpus numbers. Each moves to the pack's README when the rule ships.

### `fastapi-practice-response-exposes-secret-field`

**Left the pack on 2026-11-30:** its one match on an app it was not tuned on (#1120's benchmark, movie-api) is not
real (0 of 1), under the 5-match floor with a known false match; it has no corpus match. It shipped off, in `log`,
until then.

Rerail's own rule, not a port. FastAPI's response model is its output filter: what a route returns is validated into
the model and serialized with the model's fields only. The rule reports a route whose response can carry a password
hash or a stored secret to the client:

1. **Its response model declares one** (reported at the model): `response_model=X`, else the return annotation,
   names a class that declares such a field, also inside `List[X]`, `list[X]`, `Page[X]`, `Optional[X]`, `X | None`,
   `Annotated[X, ...]` and module aliases (`UserList = list[UserInDB]`). Routes are `@router.<verb>(...)` on an app or
   router of the run and `add_api_route(...)`.
2. **It has no response model and returns a row that declares one** (reported at the `return`): no `response_model=`
   and no return annotation, `-> Any`, or `response_model=None`, returning `db.get(User, id)` (awaited too),
   `db.query(User)....first()/one()/one_or_none()/all()/get()`, `session.exec(select(User)).first()`,
   `session.scalars(select(User)).all()`, `.scalars().all()` on a name assigned `await session.execute(select(User))`,
   `User(...)`, a parameter a dependency fills (`current_user: CurrentUser`, the alias in another module), a call of a
   function of the run annotated to return an ORM model (`-> Optional[User]`), or a local name whose last assignment
   before the `return` is one of those.

A class declares a field when its body or a base class's in the run (mixins, `SQLModel` bases in a third module)
assigns or annotates the name: SQLAlchemy `Column(...)`, `mapped_column(...)`, `Mapped[...]`, SQLModel and pydantic
fields. Python has no type for "a secret", so names are read as words (the one name list the rule keeps), and a field
typed `bool` (`Mapped[bool]`, a `Boolean` column, a `True`/`False` default) is a flag, never a value:

- a password or its hash, in any model: `password`, `passwd`, or a password word (`password`, `passwd`, `pwd`, `pw`)
  joined to a hash word (`hash`, `hashed`, `digest`) in either order, with any prefix: `hashed_password`,
  `password_digest`, `hashed_pw`, `user_pwd_hash`;
- a stored key, secret, token or plain password, only on an ORM model (`table=True`, `__tablename__`, a
  `Column`/`mapped_column`/`Mapped` field, a subclass of `DeclarativeBase` or of a `declarative_base()` result), that
  is, the stored row sent as it is: `secret`, `api_key`, `apikey`, `secret_key`, `private_key`, `access_token`,
  `refresh_token`, and names ending in `_secret`, `_api_key`, `_secret_key`, `_private_key`, `_password` or `_passwd`
  (`client_secret`, `webhook_secret`, `openai_api_key`, `smtp_password`).

The message says to declare a response model without the field, and to leave it only when the route exists to show
that value to its owner (a device's Wi-Fi password the owner asked to see).

It leaves alone: a response model without the field (`response_model=UserPublic`, the idiom of the FastAPI template);
a response model given beside a return annotation that names the table model (the response model wins); pydantic
schemas written to carry a key or token (a login route's `Token`, a new API key shown once, a TOTP enrolment secret,
Stripe's `client_secret`, which the browser needs); what pydantic never sends as is, resolved through imports (aliases
included, another library's look-alike decorator excluded): fields typed `SecretStr`/`SecretBytes` or `ClassVar`, a
`PlainSerializer`/`WrapSerializer` in the field's `Annotated` metadata, `Field(exclude=True)`, a field a
`@field_serializer` of the class or a base names, every field of a class with a `@model_serializer`;
`response_model_exclude` naming the field, `response_model_include` leaving it out, and either one given as a variable;
names that only contain a secret word (`password_changed_at`, `password_reset_required`, `secret_name`); bool fields
(`has_password: bool`, `is_secret = Column(Boolean)`); request bodies, also when a route
echoes one back; hand-built `Response`/`JSONResponse` objects; `select(User.email)` and multi-entity rows
(`query(User, Hero)`); helpers that are not routes; test files.

**Gaps:** secret fields of nested models (`owner: User` inside the response model); dicts and lists built around a
row (`{"user": user}`) and `jsonable_encoder(row)`; untyped helpers (`crud.get_account(db, id)` without
`-> Account`); generic CRUD helpers whose return type is a TypeVar, and methods called on instances
(`Users.get_user_by_id(...)` on a module-level table object); a field whose column name differs from the attribute
(`_password = Column("password")`); pydantic v1 `Config.fields` exclusions; a field named for a token in general
(open-webui's `OAuthSession.token`, a JSON blob with the provider's access and refresh tokens, is returned by the admin
route `routers/users.py:817` through a pydantic model the rule cannot see from the route: neither the name nor the
call is matched). Pydantic response schemas that declare a key name on purpose are left alone by design, so a schema
that mirrors a stored key without meaning to is missed.

**Corpus:** no match in the 12 FastAPI repositories, all at the commits in `MANIFEST.tsv` (re-run after the rework,
which widened the names read and narrowed what counts as sent):

| Repository | Commit | Matches |
|---|---|--:|
| `fastapi/full-stack-fastapi-template` | `77e550a73bb4` | 0 |
| `Buuntu/fastapi-react` | `af17f2d422d0` | 0 |
| `fastapi-users/fastapi-users` | `e9c57ff7ff2f` | 0 |
| `open-webui/open-webui` | `0666e59d26a4` | 0 |
| `mealie-recipes/mealie` | `8dbb92808d5a` | 0 |
| `Netflix/dispatch` | `dd2837e82a0b` | 0 |
| `letta-ai/letta` | `1131535716e8` | 0 |
| `zenml-io/zenml` | `61569b1e08e7` | 0 |
| `freqtrade/freqtrade` | `7fcb509a434c` | 0 |
| `polarsource/polar` | `872272fbfc6e` | 0 |
| `khoj-ai/khoj` | `ae229ca894c0` | 0 |
| `rachelos/we-mp-rss` | `8fe5bf938743` | 0 |

Every repository already follows the advice: the template returns its `User` table model (which declares
`hashed_password`) only through `UserPublic`/`UsersPublic`, dispatch returns `DispatchUser` (a `password` column)
through `UserRead`, mealie returns `PrivateUser` (a `password` field) through `UserOut`, Buuntu returns `schemas.User`
rather than `UserCreate`. A first draft that counted key names on any model matched 36 routes, none real: polar's 31
(`Checkout`/`CheckoutPublic`/`CheckoutLink` and payment schemas carrying Stripe's `client_secret` for the browser,
`WebhookEndpoint.secret` shown to the endpoint's owner, `TOTPEnrollment.secret` for the QR code) and letta's 5
(`routers/v1/providers.py:17`, `:54`, `:67`, `:88`, `:147`: `Provider.api_key` is deprecated and the provider manager
sets it to `None` before every return). Key names now count only on ORM models, which removed all 36. To check recall
on real code, a copy of the template with two routes changed back to the unsafe shapes (`/me` with
`response_model=User`, `/{user_id}` with no response model returning `session.get(User, user_id)`) gives 3 matches,
all expected: `backend/app/api/routes/users.py:124`, `:171`, `:179`, through the `CurrentUser` alias in `deps.py` and
the table model in `models.py`.

**On #1120's engine (benchmark).** 1 new match, not real (0/1). movie-api `routers/user.py:9` declares
`response_model=UserCreationDto` (the login route's own body type, with `password`) on a route that always returns a
hand-built `JSONResponse`, so FastAPI never applies the model: case 1 does not check that the response model is
applied. It shipped off (Log) until it left the pack: below 90%; it is worth running where routes return their rows
through FastAPI's response model rather than hand-built responses.

**Sources:**
- FastAPI docs, [Response Model - Return Type](https://fastapi.tiangolo.com/tutorial/response-model/): "Now, whenever a browser is creating a user with a password, the API will return the same password in the response. … we could be sending our user's passwords to every client."
- FastAPI docs, [Extra Models](https://fastapi.tiangolo.com/tutorial/extra-models/): "The output model should not have a password."
- FastAPI docs, [SQL (Relational) Databases](https://fastapi.tiangolo.com/tutorial/sql-databases/): the `Hero` table model is returned through `HeroPublic`, which leaves out `secret_name`.
- OWASP API Security Top 10 2023, [API3 Broken Object Property Level Authorization](https://owasp.org/API-Security/editions/2023/en/0xa3-broken-object-property-level-authorization/): an API that returns an object's sensitive properties to a client that should not read them.

### `fastapi-practice-route-missing-sibling-auth`

**Left the pack on 2026-11-30:** of its 2 matches on apps it was not tuned on (#1120's benchmark, 2 apps), 1 is real
(50%), below the 90% bar and under the 5-match floor with a known false match; it has no corpus match. It shipped off,
in `log`, until then.

Rerail's own rule, not a port. FastAPI runs a route's dependencies before the route, and authorization is one of
them, written per route: `user: CurrentUser`, `Depends(get_current_user)`, `Security(...)`, or the decorator's
`dependencies=[...]`. A write route that leaves it out while its neighbours carry it is published without
authorization (OWASP API5, Broken Function Level Authorization).

The rule reports, outside test code, a POST, PUT, PATCH or DELETE route (a decorator's verb, or `methods=` of
`api_route`/`add_api_route`) on an app or router when at least 3 other routes of that router require an auth
dependency and no other route of the router goes without one (public routes aside). A route requires auth when a
dependency FastAPI runs for it, at any depth (its parameters', its decorator's, and theirs), is:

- a `Security(...)` call;
- a `fastapi.security` scheme instance (`OAuth2PasswordBearer`, `HTTPBearer`, `APIKeyHeader`, `HTTPBasic`, ..., or a
  subclass), named by `Depends(scheme)` or built in place;
- a dependency whose name says it authenticates: `get_current_user`, `get_verified_user`, `current_active_user`,
  `get_*_user`, `require_*`, `*_required`, `*auth*` (not `author`), `*permission*`, `*token*`, `*jwt*`, `*bearer*`,
  `*api_key*`, `*superuser*`, `*admin*`, `*login*`, role and scope checkers. The name is the one the `Depends` call
  gives (a function, a variable such as fastapi-users' `current_active_user`, an instance's class), the factory
  that builds the instance a variable holds (polar's `_CustomerWrite = Authenticator(...)`), or the def it runs.

A router whose constructor (`APIRouter(dependencies=[...])`, `FastAPI(dependencies=[...])`) or an
`include_router(router, dependencies=[...])` of it, or of a router that includes it, lists an auth dependency is
covered: none of its routes is reported. Includes are followed across modules, also from routers in directories
without `__init__.py` (dispatch's `api.py` includes `dispatch/case_cost/views.py`'s router that way).

It leaves alone:

- routes whose name or path says they are public: login, logout, signin, signup, register, token, refresh, oauth,
  oidc, callback, sso, saml, authorize, mfa, otp, challenge, webhook, health, ready, live, ping, docs, openapi,
  public, verify, confirm, reset, forgot, recover, invite, unsubscribe, jwks, `.well-known`, magic links, captcha;
- routes that read credentials themselves: a `Header(...)` parameter named for auth, a token, a key, a signature, a
  secret or the client IP (`x_forwarded_for`), any `Cookie(...)` parameter, `request.headers` / `request.cookies` in
  the body, a call in the body of a helper named for auth, verification or an IP allowlist
  (`get_current_user(request)`, `verify_signature(...)`, `decode_token(...)`, `check_ips(...)`), a parameter not
  filled by a dependency named for a token, secret, code, password or API key (`token: str` in the query), or a body
  model, or a base of it, with such a field (polar's `SeatClaim.invitation_token`; `country_code` and the like do not
  count);
- routers with fewer than 3 other authenticated routes, or with a second unauthenticated, non-public route (a router
  that mixes public and private routes on purpose);
- GET routes (they count as siblings, but are not reported), HEAD, OPTIONS and websocket routes;
- test files.

**Why writes only.** On the corpus, every GET outlier of a mostly authenticated router was a public read: open-webui's
`get_app_version`, `get_app_changelog`, `get_manifest_json`, `get_opensearch_xml`, `healthcheck`, the SCIM discovery
documents (`routers/scim.py:421`, `:443`, `:473`) and ollama's `get_status` (`routers/ollama.py:225`). Their names
are open-ended, so a GET outlier cannot be told from a public read by name; a write outlier can.

**Gaps:** auth that FastAPI does not run as a dependency (middleware, a project decorator, a check in a helper whose
name does not say so); a dependency that authenticates under a neutral name; an unprotected GET (we-mp-rss's
`apis/tools.py:321` `download_export_file`, whose `Depends(get_current_user)` is commented out, is missed); a
write whose body carries a token, key or password it stores rather than checks (saving a provider's API key,
changing a password) is left alone; a public write named for nothing in the list (a contact form) beside three
authenticated routes is reported; routes are grouped by the router they are declared on; a router included both with
and without auth counts as covered.

**Corpus:** no match in the FastAPI repositories, at the commits in `MANIFEST.tsv`, after tuning:

| Repository | Commit | Matches |
|---|---|--:|
| `fastapi/full-stack-fastapi-template` | `77e550a73bb4` | 0 |
| `Buuntu/fastapi-react` | `af17f2d422d0` | 0 |
| `fastapi-users/fastapi-users` | `e9c57ff7ff2f` | 0 |
| `open-webui/open-webui` | `0666e59d26a4` | 0 |
| `Netflix/dispatch` | `dd2837e82a0b` | 0 |
| `mealie-recipes/mealie` | `8dbb92808d5a` | 0 |
| `letta-ai/letta` | `1131535716e8` | 0 |
| `freqtrade/freqtrade` | `7fcb509a434c` | 0 |
| `polarsource/polar` | `872272fbfc6e` | 0 |
| `zenml-io/zenml` | `61569b1e08e7` | 0 |
| `rachelos/we-mp-rss` | `8fe5bf938743` | 0 |
| `khoj-ai/khoj` | `ae229ca894c0` | 0 |
| 9 FastAPI apps of `_wild-pydantic-dump` (remnawave-admin, notify-server, Phoenix-Agent, AgentCapture, themecp-backend-v2, tomata, MemoLite, ToolOrchestra, speaches) | `MANIFEST.tsv` | 0 |

Every write route without auth on a mostly authenticated router was public by design, and each draft match was one
of them, now left alone: open-webui's MFA enrollment step (`routers/mfa.py:130`, a challenge token in the form) and
device-login request (`routers/sessions.py:158`), which the words `mfa` and `authorization` now cover; dispatch's
`case_cost/views.py:27`, `case_cost_type/views.py:27`, `email_templates/views.py:35`, `forms/type/views.py:30`, all
covered by `api.py`'s `include_router(..., dependencies=[Depends(get_current_user)])` of routers in directories
without `__init__.py` (the include is now followed there); notify-server's `app/api/services.py:96`, a machine
endpoint behind an IP allowlist (`check_ips(x_forwarded_for)`); polar's `customer_seat/endpoints.py:332`
`claim_seat`, whose body's `invitation_token` is the credential. The other unauthenticated writes beside 3+
authenticated siblings (open-webui's signin, signup, signout, oauth callbacks, webhook; remnawave-admin's 11 login,
OAuth, refresh and password-reset routes; we-mp-rss's login, token and password reset; the template's
`register_user`) are public by name. Precision cannot be measured on zero matches here; the benchmark below measures
it.

Recall, on copies with an outlier put back: the template with `current_user: CurrentUser` taken out of
`delete_item` gives 1 match (`backend/app/api/routes/items.py:100`); open-webui with `user=Depends(...)` taken out of
`sessions.py`'s `revoke` and `knowledge.py`'s `delete_knowledge_by_id` gives 2 (`routers/sessions.py:311`,
`routers/knowledge.py:1789`).

**On #1120's engine (benchmark).** 2 new matches, 1 real (1/2). Real: Pulsar `app/api/chats.py:61`,
`DELETE /abort/{message_id}` without the `Depends(get_current_user)` its 6 siblings take. Not real: eve
`eve/api/api.py:418`, a Mailgun inbound-email webhook whose handler (`eve/api/handlers.py:1281`) checks the HMAC
signature itself; `inbound` is not a public word and the handler's name does not say it verifies. It shipped off (Log)
until it left the pack: below 90%; it is worth running where public write routes, webhooks included, are named for it
or check their credential in a dependency.

**Sources:**
- OWASP API Security Top 10 2023, [API5 Broken Function Level Authorization](https://owasp.org/API-Security/editions/2023/en/0xa5-broken-function-level-authorization/): asks "Can a user perform sensitive actions (e.g. creation, modification, or deletion) that they should not have access to …?", and prevents it with an enforcement that should "deny all access by default, requiring explicit grants to specific roles for access to every function."
- FastAPI docs, [Bigger Applications](https://fastapi.tiangolo.com/tutorial/bigger-applications/): dependencies given to `APIRouter(dependencies=[...])` or `include_router(..., dependencies=[...])` run for every route of the router.
- FastAPI docs, [Global Dependencies](https://fastapi.tiangolo.com/tutorial/dependencies/global-dependencies/) and [Dependencies in path operation decorators](https://fastapi.tiangolo.com/tutorial/dependencies/dependencies-in-path-operation-decorators/): `FastAPI(dependencies=[...])` and the decorator's `dependencies=[...]`, the places a route's auth can come from besides its signature.
