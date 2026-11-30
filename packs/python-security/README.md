# Rerail rule pack: Python security

Rerail's own Python security rules, from OWASP and the frameworks' security docs, for request data run as code (eval, pickle, unsafe YAML, template source) and JWTs trusted without verification.

It ships two rules, both on, in steer mode: `python-security-code-injection` and `python-security-jwt-unverified`.
Its rules for request data in SQL, shell commands, file paths, outgoing URLs and ORM lookups are candidates under the
bar, in [candidates/](candidates/README.md). Each rule's details give its numbers.

## Rules

Listed by worst outcome. A rule ships, and starts on, only when more than 90% of its judged matches on apps it was not
tuned or fixed on are real, with at least 5 such matches judged in at least 2 apps; under that floor it ships only if
no false match of it is known anywhere. Rules below the bar are [candidates](candidates/README.md), not shipped.

| Rule | Mode | Catches |
|---|---|---|
| `python-security-code-injection` | Steer | Don't run request data as code: eval, pickle, unsafe YAML or template source |
| `python-security-jwt-unverified` | Steer | Don't trust a JWT you didn't verify |

Both rules read the request through the pack's shared library, `rules/lib/security.rerail`: Django, DRF, Flask and
Starlette request attributes, FastAPI and Flask route parameters, Django URL
kwargs captured as text, followed through assignments, string building, byte decoders and the project's own functions
across files. A value the framework already validated into a number, a date, a UUID or a fixed choice carries no
client text. A check is a call whose name starts with a checking verb (`is_`, `validate`, `check_`, …) or an
allow-list `in` test; a function that itself reaches the rule's sink, a format-only validator and a block list are
not checks.

## Rule details

### `python-security-code-injection`

Rerail's own rule, not a port. It reports a call that turns client request data into code the server runs, when the
value comes from a request in the same function or through the project's own helpers in other files (the pack's
`lib/security` taint: Django and DRF request attributes and uploaded files, Flask's `request`, Starlette's request,
FastAPI and Flask route parameters, Django URL kwargs captured as text, followed through assignments, string building,
byte decoders and the call graph). One rule, a message per sink family; the message names the source and its file and
line.

- **Interpreters:** builtins `eval`, `exec`, `compile`; `importlib.import_module` and `__import__` with a tainted
  name (an f-string around it counts: `import_module(f"app.exporters.{fmt}")`).
- **Deserializers:** `pickle`/`_pickle`/`cPickle`/`pickle5` `loads`/`load`/`Unpickler`, `cloudpickle` and `dill`
  `loads`/`load`, `joblib.load`, `pandas.read_pickle`, `marshal.loads`/`load`, `shelve.open`'s path,
  `jsonpickle.decode`/`loads`, `numpy.load(…, allow_pickle=True)`, `torch.load(…, weights_only=False)`,
  `yaml.unsafe_load(_all)`, `yaml.full_load(_all)`, and `yaml.load(_all)` whose `Loader` (keyword or second
  positional) is missing or not a safe one. Safe: `SafeLoader`, `CSafeLoader`, `BaseLoader`, `CBaseLoader`, a class of
  the run deriving from one, or an expression whose text names one (`getattr(yaml, "CSafeLoader", yaml.SafeLoader)`).
  `FullLoader`, `UnsafeLoader`, `Loader` and a missing loader are reported (a missing loader means `FullLoader` on
  PyYAML 5.1 to 5.4, and a `TypeError` from 6.0). The payload is followed through byte decoders, so
  `pickle.loads(zlib.decompress(request.body))`, `pickle.loads(bytes.fromhex(request.COOKIES["state"]))` and
  `pickle.load(io.BytesIO(request.body))` are reported (`base64`, `binascii`, `codecs.decode`, `zlib`/`gzip`/`bz2`/
  `lzma` decompression, `io.BytesIO`/`StringIO`).
- **Template source:** `flask`/`quart` `render_template_string`, `jinja2.Template`, `mako.template.Template` (first
  positional, or `source=`/`template_string=`/`text=`), and `<env>.from_string(src)` where `<env>` is a
  `jinja2.Environment` (or `NativeEnvironment`, or a subclass of the run), a name bound to one (locally, or at the top
  of the run's module it is imported from), or a receiver named like an environment (`app.jinja_env`, `self.env`,
  `templates.engine`). The message says a client can run code: Jinja2 and Mako templates can reach Python objects.
- **Django template source:** `django.template.Template(src)` and `from_string(src)` on a Django `Engine(...)`,
  `Engine.get_default()` or `engines["django"]` get their own message: the Django template language cannot call
  arbitrary code, but a client template reads whatever its context reaches (settings, related objects, the user).

Only the source argument of a template counts: render context is data.

```python
def restore(request):
    state = pickle.loads(request.body)                                   # reported
    page = render_template_string("<p>" + request.GET["n"] + "</p>")     # reported
    page = render_template_string("<p>{{ n }}</p>", n=request.GET["n"])  # not reported: context, not source
    conf = yaml.load(request.body, Loader=yaml.SafeLoader)               # not reported
```

Cross-file: a view passes `request.body` to `codec.decode(blob)` in another module, which calls `pickle.loads(blob)`
(reported in the codec, naming `request.body` in the view); a FastAPI route's `template: str` body field reaches
`_env.from_string(template)` in a service module.

It leaves alone: `json.loads`, `yaml.safe_load`, safe `Loader`s, `ast.literal_eval`, `django.core.signing.loads` and
itsdangerous `loads` (signed JSON; a library call ends the taint), a length or checksum of the payload, `eval` of a
constant, pickle of data the server wrote (cache, Redis, Celery results: no request source),
`SandboxedEnvironment`/`ImmutableSandboxedEnvironment` (and subclasses of the run, also when imported from another
module), an environment receiver it cannot resolve in a file that builds a sandbox, `MakoTemplate(filename=…)`,
`torch.load` without `weights_only=False` (its default is `True` from torch 2.6; the `python` pack's bandit-b614 flags
every call), `numpy.load` without `allow_pickle=True`, and test files. Sanitisers it trusts: the pack's
`sec_checked_expr` (the value, or a name it is built from, passes an allow-list `in` test or a call whose name starts
with a checking verb in its function: `if fmt not in ALLOWED: …` then `import_module(f"pkg.{fmt}")`; a function that
itself evaluates, such as `validate_expr(e)` running `eval`, is no check, and `safe_eval(e)` is no check by name), and,
for deserializers, a payload the same function also passes to an `hmac` call (`hmac.new(key, blob, …)`).

**Gaps:** a jinja2 sandbox stays a mitigation, not a fix (Jinja's sandbox docs; GHSA-cpwx-vrp4-4pq7 is a sandbox
escape), yet sandboxed environments are not reported; values stored on objects or in the database and read back later
are not followed (the changedetection.io and fides advisories were stored templates, and `request.session` is not a
source); an hmac check after the load is still trusted (the pgAdmin advisory's order); ruamel.yaml's unsafe `typ` and
Flask-Session's pickle backends are not matched; a DRF serializer's `validate(data)` and a form's own
`self.cleaned_data` inside `clean()` are not sources.

**Overlap:** Ruff S301/S506/S307 and Bandit B301/B506/B307 flag every pickle, unsafe YAML and `eval` call whatever the
source, and miss `cloudpickle`; the `python` pack ports B301, B302, B307, B102, B614 and B702, which do the same.
Pylint W0123/W0122 flag every `eval`/`exec`. Nothing in Ruff, Bandit or pylint covers template injection (S701/B701
are about autoescape). This rule adds the request source (so it stays quiet on the server's own pickles) and the
template sinks.

**Sources:** [pickle docs](https://docs.python.org/3/library/pickle.html) ("Never unpickle data that could have come
from an untrusted source"); [PyYAML docs](https://pyyaml.org/wiki/PyYAMLDocumentation) ("yaml.load is as powerful as
pickle.load"); [jsonpickle docs](https://jsonpickle.github.io/);
[OWASP Deserialization Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Deserialization_Cheat_Sheet.html);
[PortSwigger SSTI](https://portswigger.net/web-security/server-side-template-injection);
[Django templates](https://docs.djangoproject.com/en/5.1/topics/templates/) ("isn't safe against untrusted template
authors"); [Flask API](https://flask.palletsprojects.com/en/stable/api/) (`render_template_string`'s source is
template code); [Jinja sandbox](https://jinja.palletsprojects.com/en/stable/sandbox/). Advisories:
[fugue GHSA-xv5p-fjw5-vrj6](https://github.com/advisories/GHSA-xv5p-fjw5-vrj6) (`cloudpickle.loads` of a request
body), [docling-core GHSA-vqxf-v2gg-x3hc](https://github.com/advisories/GHSA-vqxf-v2gg-x3hc) (`FullLoader`),
[litellm GHSA-6wvf-77m9-58rm](https://github.com/advisories/GHSA-6wvf-77m9-58rm) (a request's Jinja template),
[changedetection.io GHSA-4r7v-whpg-8rx3](https://github.com/advisories/GHSA-4r7v-whpg-8rx3) (`from_string`),
[fides GHSA-c34r-238x-f7qx](https://github.com/advisories/GHSA-c34r-238x-f7qx).

**Corpus:** re-measured after the rework, the three injection rules and ssrf run together at the commits of
`~/rerail-bench/python-arch/corpus/MANIFEST.tsv`: 0 matches on rachelos/we-mp-rss `8fe5bf93` (FastAPI),
sissbruecker/linkding `27b7303b` (Django), lookit/lookit-api `78562b50` (Django) and open-webui/open-webui
`0666e59d` (FastAPI). The review measured 0 on 23 web repositories with the rule before the rework. With no match,
precision has no denominator: the rule ships on its cases and sources, and is silent in mature code, which is what a
team wants from an insurance rule. The other repositories of the review were not re-run: the machine's local engine
runs were stopped during this fix.

**On #1120's engine (benchmark).** No matches on the benchmark's repositories either, so no precision yet. It stays on
(Steer).

### `python-security-jwt-unverified`

Rerail's own rule, not a port. It reads PyJWT (`jwt.decode`, `jwt.decode_complete`) and python-jose
(`jose.jwt.decode`, `get_unverified_claims`) calls, resolved through imports, so `from jose import jwt` is python-jose
and `authlib.jose` or a module of the project named `jwt` is neither. Outside test files it reports three shapes, a
message each.

- **Unverified claims that are trusted.** Claims read without checking the signature
  (`options={"verify_signature": False}` as a dict literal or a name bound to one, `dict(verify_signature=False)`,
  PyJWT 1's `verify=False`, python-jose `get_unverified_claims`) when the code trusts them: the function is an
  authentication hook and reads them (a method named `authenticate`, as in DRF authentication classes and Django
  authentication backends; a function a FastAPI `Depends(...)`/`Security(...)` names; a name like `get_current_user`,
  `authenticate`, `user_from_token`, `verify_token`, `login_required`); they reach a lookup (a callee naming a user,
  account, member, principal, identity or customer, a Django manager, a `get`/`filter`/`where` on a session, `db`,
  query or repository, `repo.get(claims["sub"])` included); they are assigned to an identity (`request.user`,
  `g.current_user`, `request.state.claims`, `session[...]`); or they are returned from a function nothing in the
  project calls. A function of the project that returns unverified claims is followed to its callers, across files,
  and each call is judged the same way, so a `peek_claims(token)` helper is reported where a view looks a user up with
  its result, not where it routes or logs.
- **`algorithms` from the token's header.** `algorithms=` (or the third positional argument) holds the `alg` of a
  header read without verification: `jwt.get_unverified_header(token)`, `json.loads` of a base64 decode of the first
  segment, a function of the project returning one (Lemur's `fetch_token_header`), or a parameter a caller passes
  one to. The sender then chooses the algorithm (`none`, or HS256 keyed with the public key).
- **Open algorithm lists.** A decode that pins no algorithm where the library then trusts the token's `alg`:
  python-jose `jwt.decode` without `algorithms` (or `algorithms=None`), and PyJWT 1 `jwt.decode(token, key)` when the
  project is on PyJWT 1 (it calls `.decode()` on what `jwt.encode` returns, bytes only in PyJWT 1, or `setup.py` pins
  PyJWT below 2); `algorithms` that list `"none"` or take `get_default_algorithms()` (CVE-2022-29217); and a list
  mixing HMAC (`HS*`) with public-key algorithms (`RS*`, `ES*`, `PS*`, `EdDSA`), where the token's `alg` picks how the
  key is used. The message asks for a pin and promises no exploit: python-jose's own key-type checks refuse some
  swaps.

```python
class BearerAuthentication(BaseAuthentication):
    def authenticate(self, request):
        payload = jwt.decode(token, options={"verify_signature": False})     # reported
        return User.objects.get(pk=payload["user_id"]), token

def validate_id_token(id_token, secret):
    header = jwt.get_unverified_header(id_token)
    return jwt.decode(id_token, secret, algorithms=[header["alg"]])          # reported

def is_jwt_formatted(token):
    try:
        jwt.decode(token, options={"verify_signature": False})               # not reported: a format sniff
    except jwt.PyJWTError:
        return False
    return True
```

It leaves alone a function that also verifies the token, so reading `iss` or `kid` first to pick the key is fine.
Verifying means: any decode with the signature on in the same function, whatever expression holds the token
(`token = creds.credentials` peeked, then `jwt.decode(creds.credentials, key, algorithms=["RS256"])`);
`super().authenticate(request)` or `Base.authenticate(self, request)` with `Base` a base of the class (DRF's
`JWTAuthentication`); simplejwt's `get_validated_token`; the issuer's userinfo or introspection endpoint; or, given the
same token (the decode's argument, or a name bound to it), a call named `verify*`/`validat*` or a function of the run
that verifies, directly or through its callees. It also leaves alone claims only logged, compared or truth-tested
(`return payload.get("owner") == "service"`), or turned into something else (an expiry time); a header `alg` tested
with `in`, `==` or `!=`, or passed to a check call, before use; PyJWT 2 `jwt.decode` without `algorithms` (it raises);
`verify_exp: False` and the other claim options alone; pinned lists from settings (`algorithms=[settings.JWT_ALGORITHM]`);
test files.

**Cost:** the rule includes only `python/ast` and `python/calls` and its own copies of the few helpers it needs, and
every relation starts from a decode, a header read or a value already found. The review's runs filled the engine's
content store on open-webui, freqtrade, pretix, netbox and addons-server: one clause paired every two nodes of a
function (167 million rows on Netflix/dispatch). It now finishes on open-webui in 46 s of CPU (798 s before) and on
freqtrade in 49 s.

**Gaps:** options built from a non-literal (`{"verify_signature": verify}`, as in taiga) or merged at runtime are not
read; claims stored on an object and read back later are not followed; PyJWT pins in `requirements*.txt`,
`pyproject.toml` and `setup.cfg` are not read (a Python rule gets no text of those files), only the code signal and
`setup.py`; a function that verifies one token and trusts the unverified claims of another (an access token verified,
an ID token peeked for its email) is silent; a check of a header `alg` inside a function the `alg` is passed to is not
read; `jose.jws.verify` and authlib are not read; the userinfo exception trusts any call so named in the function.

**Overlap:** nothing in Ruff or Bandit. Semgrep's `unverified-jwt-decode` flags every `verify_signature: False`
(including format sniffs and read-then-verify), and `jwt-python-none-alg` a literal `"none"`; neither reads where
the claims go, the header's `alg` reaching `algorithms`, python-jose without `algorithms`, or helpers across files.

**Sources:** [PyJWT usage](https://pyjwt.readthedocs.io/en/stable/usage.html) ("Reading the Claimset without
Validation … generally ill-advised"); [PyJWT changelog](https://pyjwt.readthedocs.io/en/stable/changelog.html)
(2.0 requires `algorithms`; `verify` removed in favour of `options={"verify_signature": False}`);
[python-jose `jws.py`](https://raw.githubusercontent.com/mpdavis/python-jose/master/jose/jws.py) (with `algorithms`
omitted, any header `alg` is accepted); [Auth0, Critical vulnerabilities in JSON Web Token
libraries](https://auth0.com/blog/critical-vulnerabilities-in-json-web-token-libraries/);
[PortSwigger, algorithm confusion](https://portswigger.net/web-security/jwt/algorithm-confusion). Advisories:
[CVE-2022-29217 / GHSA-ffqj-6fqr-9h24](https://github.com/jpadilla/pyjwt/security/advisories/GHSA-ffqj-6fqr-9h24)
(PyJWT, `get_default_algorithms()`), [CVE-2024-33663](https://github.com/advisories/GHSA-6c5p-j8vq-pqhj)
(python-jose algorithm confusion), [GHSA-r9gp-7f88-9r54](https://github.com/advisories/GHSA-r9gp-7f88-9r54)
(Netflix Lemur, `algorithms=[header_data["alg"]]`), [GHSA-mcgx-2gcr-p3hp](https://github.com/advisories/GHSA-mcgx-2gcr-p3hp)
(jupyterhub-ltiauthenticator, signatures not validated).

**Corpus:** re-measured after the rework, the rule alone:

| Repository | Commit | Stack | Matches | Real |
|---|---|---|--:|--:|
| Netflix/lemur | `3a3c2c20` | Flask | 1 | 1 |
| Netflix/dispatch | `dd2837e8` | FastAPI | 3 | 3 |
| open-webui/open-webui | `0666e59d` | FastAPI | 0 | |
| freqtrade/freqtrade | `7fcb509a` | FastAPI | 0 | |
| fastapi-users/fastapi-users | `e9c57ff7` | FastAPI | 0 | |
| HumanSignal/label-studio | `2f42caec` | Django, DRF | 0 | |

4 of 4 read matches are real (100%), the review's same four. Lemur `lemur/auth/views.py:132` (HeaderAlgorithm:
`jwt.decode(id_token, secret, algorithms=[algo])` with `algo` from `fetch_token_header`) is the code of
GHSA-r9gp-7f88-9r54 at the pinned commit. Dispatch `src/dispatch/plugins/dispatch_core/plugin.py:92`, `:140`, `:142`
(OpenAlgorithms: python-jose without `algorithms`) are real as missing pins. Silent where it should be: label-studio's
`token_format.py` format sniff and open-webui's three unverified decodes (after the provider's userinfo accepted the
token; reading `exp` only; peeking `iss` to pick the provider whose JWKS then verifies the token). pretix/pretix,
netbox-community/netbox and mozilla/addons-server (over 1,000 files) were not re-run: their runs were stopped with
every local engine run on this machine.

**On #1120's engine (benchmark).** Findings unchanged: 4 of 4 real (100%), including Lemur's published advisory
(GHSA-r9gp-7f88-9r54); no new repository had matches. It stays on (Steer).
