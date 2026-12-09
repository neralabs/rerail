# Architecture rule examples

Design rules that maintainers of well-known open-source projects enforce in review, written as Rerail rules. No stock
linter checks them, and several projects say no tool does.

Each example shows breaking code, the rule in brief, its source, and the full rule with the tests that Rerail's test
suite runs through the engine.

To use one:

1. Open the example's **full rule** fold and copy the rule into a `.rerail` file named after it.
2. Change the names and paths to your repository's, in the rule and in its tests.
3. Run `rerail rules test <name>.rerail`, then save the file in the repository's `.rerail/rules/` folder ([Testing a draft](writing-rules.md#testing-a-draft)). `rerail rules add` refuses a new rule.

An example that stays JSON says why. Copy it into `draft.json` and run the same commands on that file.

Or describe the rule to `/rerail-create` and let the agent write it.

## Python

Rules that send control-silo reads, HTTP and client events through the one layer each project allows.

### Sentry: cell-silo code reads control-silo models through RPC

Users and integrations live in Sentry's control silo; a cell's database holds only its organizations' data. A
cell-silo query on `User` or `Integration` passes locally, where one database holds every table, and fails in
production. Asked to post a status check, an agent writes:

`src/sentry/preprod/vcs/status_checks/size/tasks.py`

```python
from sentry.integrations.models.integration import Integration
from sentry.models.repository import Repository
from sentry.silo.base import SiloMode
from sentry.tasks.base import instrumented_task
from sentry.taskworker.namespaces import preprod_tasks


@instrumented_task(
    name="sentry.preprod.tasks.post_status_check",
    namespace=preprod_tasks,
    silo_mode=SiloMode.CELL,
)
def post_status_check(repository_id: int) -> None:
    repository = Repository.objects.get(id=repository_id)
    integration = Integration.objects.get(id=repository.integration_id)
    installation = integration.get_installation(repository.organization_id)
    installation.post_check()
```

```rule
rule    local:cell-silo-reads-control-through-rpc                             steer
files   src/sentry/**/*.py, except testutils and migrations
forbid  Model.objects on a user model, Integration or OrganizationIntegration, under any import form or alias,
        inside a @cell_silo_endpoint class or an @instrumented_task(silo_mode=SiloMode.CELL) function
say     "$MODEL lives in the control silo, so this cell-silo code can't query it in production: fetch it through its RPC service (user_service, integration_service)."
allow   cell models such as Repository; user_service and integration_service; control-silo endpoints; a control model used only as a type
misses  cell-silo code not marked in its own file, such as helpers a cell endpoint calls; control models other than users and integrations
```

From review: [getsentry/sentry#98301](https://github.com/getsentry/sentry/pull/98301#discussion_r2307818686).

<details>
<summary>Review quote and full rule: copy into <code>cell-silo-reads-control-through-rpc.rerail</code></summary>

The review: “the `Integration` model is scoped to the control silo.” The fix it asked for: “So that we use the RPC to fetch the integration from the control silo.”

```rerail draft
.policy "local:cell-silo-reads-control-through-rpc" revision 1
.description "Fetch users and integrations through their RPC services in cell-silo endpoints and tasks, not by querying the control-silo models, which a cell's database doesn't hold."
.language python
.mode steer
.scope include "src/sentry/**/*.py"
.scope exclude "src/sentry/testutils/**", "src/sentry/**/migrations/**"

#include "python/names.rerail"   // sym_of: what a name denotes, through the file's imports

// control_model(q): a control-silo model: every name under sentry.users.models, and the two integration models.
.decl control_package(p: symbol)
control_package("sentry.users.models.").
.decl control_model(q: symbol)
control_model("sentry.integrations.models.Integration").
control_model("sentry.integrations.models.integration.Integration").
control_model("sentry.integrations.models.OrganizationIntegration").
control_model("sentry.integrations.models.organization_integration.OrganizationIntegration").

// cell_silo(f): class or def f is marked cell-silo by its own decorator: @cell_silo_endpoint, or
// @instrumented_task(..., silo_mode=SiloMode.CELL, ...).
.decl cell_silo(f: node)
cell_silo(f) :- decorator(f, e), sym_of(e, "sentry.api.base.cell_silo_endpoint").
cell_silo(f) :- decorator(f, e), kind(e, "call"), field(e, "function", t), sym_of(t, "sentry.tasks.base.instrumented_task"),
    field(e, "arguments", args), child(args, kw, _), kind(kw, "keyword_argument"), field(kw, "name", k), text(k, "silo_mode"),
    field(kw, "value", v), kind(v, "attribute"), field(v, "attribute", c), text(c, "CELL"), field(v, "object", m),
    sym_of(m, "sentry.silo.base.SiloMode").

.violation ControlModelInCellSilo(at: node, model: symbol) "{model} lives in the control silo, so this cell-silo code can't query it in production: fetch it through its RPC service (user_service, integration_service)."
ControlModelInCellSilo(a, model) :- kind(a, "attribute"), field(a, "attribute", x), text(x, "objects"), field(a, "object", o),
    sym_of(o, q), (control_model(q) ; control_package(p), prefix(p, q)), within(a, f), cell_silo(f), name(o, model).

.test caught exactly
    .fixture "src/sentry/preprod/vcs/status_checks/size/tasks.py" ```
        from sentry.integrations.models.integration import Integration
        from sentry.models.repository import Repository
        from sentry.silo.base import SiloMode
        from sentry.tasks.base import instrumented_task
        from sentry.taskworker.namespaces import preprod_tasks


        @instrumented_task(
            name="sentry.preprod.tasks.post_status_check",
            namespace=preprod_tasks,
            silo_mode=SiloMode.CELL,
        )
        def post_status_check(repository_id: int) -> None:
            repository = Repository.objects.get(id=repository_id)
            integration = Integration.objects.get(id=repository.integration_id)
            installation = integration.get_installation(repository.organization_id)
            installation.post_check()
        ```
    .fixture "src/sentry/issues/endpoints/organization_reviewers.py" ```
        from rest_framework.request import Request
        from rest_framework.response import Response

        from sentry.api.api_owners import ApiOwner
        from sentry.api.base import cell_silo_endpoint
        from sentry.api.bases.organization import OrganizationEndpoint
        from sentry.users.models import User as SentryUser


        @cell_silo_endpoint
        class OrganizationReviewersEndpoint(OrganizationEndpoint):
            owner = ApiOwner.ISSUES

            def get(self, request: Request, organization) -> Response:
                users = SentryUser.objects.filter(id__in=request.GET.getlist("id"))
                return Response([user.email for user in users])
        ```
    .fixture "src/sentry/integrations/api/endpoints/organization_integration_status.py" ```
        from sentry.api import base
        from sentry.api.bases.organization import OrganizationEndpoint


        @base.cell_silo_endpoint
        class OrganizationIntegrationStatusEndpoint(OrganizationEndpoint):
            def get(self, request, organization, integration_id):
                from sentry.integrations.models import OrganizationIntegration

                exists = OrganizationIntegration.objects.filter(
                    organization_id=organization.id, integration_id=integration_id
                ).exists()
                return self.respond({"installed": exists})
        ```
    .expect ControlModelInCellSilo at "src/sentry/preprod/vcs/status_checks/size/tasks.py":15
    .expect ControlModelInCellSilo at "src/sentry/issues/endpoints/organization_reviewers.py":15
    .expect ControlModelInCellSilo at "src/sentry/integrations/api/endpoints/organization_integration_status.py":10
.end

.test passes exactly
    .fixture "src/sentry/preprod/vcs/status_checks/size/tasks.py" ```
        from sentry.integrations.services.integration import integration_service
        from sentry.models.repository import Repository
        from sentry.silo.base import SiloMode
        from sentry.tasks.base import instrumented_task
        from sentry.taskworker.namespaces import preprod_tasks


        @instrumented_task(name="sentry.preprod.tasks.post_status_check", namespace=preprod_tasks, silo_mode=SiloMode.CELL)
        def post_status_check(repository_id: int) -> None:
            repository = Repository.objects.get(id=repository_id)
            integration = integration_service.get_integration(integration_id=repository.integration_id)
            integration.get_installation(organization_id=repository.organization_id).post_check()
        ```
    .fixture "src/sentry/issues/endpoints/organization_reviewers.py" ```
        from rest_framework.request import Request
        from rest_framework.response import Response

        from sentry.api.base import cell_silo_endpoint
        from sentry.api.bases.organization import OrganizationEndpoint
        from sentry.models.organizationmember import OrganizationMember
        from sentry.users.services.user.service import user_service


        @cell_silo_endpoint
        class OrganizationReviewersEndpoint(OrganizationEndpoint):
            def get(self, request: Request, organization) -> Response:
                member_user_ids = OrganizationMember.objects.filter(
                    organization_id=organization.id
                ).values_list("user_id", flat=True)
                users = user_service.get_many_by_id(ids=list(member_user_ids))
                return Response([user.email for user in users])
        ```
    .fixture "src/sentry/users/api/endpoints/user_emails.py" ```
        from sentry.api.base import control_silo_endpoint
        from sentry.users.api.bases.user import UserEndpoint
        from sentry.users.models.useremail import UserEmail


        @control_silo_endpoint
        class UserEmailsEndpoint(UserEndpoint):
            def get(self, request, user):
                emails = UserEmail.objects.filter(user=user)
                return self.respond([email.email for email in emails])
        ```
    .fixture "src/sentry/tasks/user_report.py" ```
        from sentry.models.userreport import UserReport
        from sentry.silo.base import SiloMode
        from sentry.tasks.base import instrumented_task
        from sentry.taskworker.namespaces import issues_tasks
        from sentry.users.models.user import User


        @instrumented_task(name="sentry.tasks.user_report.link", namespace=issues_tasks, silo_mode=SiloMode.CELL)
        def link_user_report(report_id: int, user: User | None = None) -> None:
            UserReport.objects.filter(id=report_id).update(user_id=user.id if user else None)
        ```
    .fixture "src/sentry/tasks/user_sync.py" ```
        from sentry.silo.base import SiloMode
        from sentry.tasks.base import instrumented_task
        from sentry.users.models.user import User


        @instrumented_task(name="sentry.tasks.user_sync.sync", silo_mode=SiloMode.CONTROL)
        def sync_user(user_id: int) -> None:
            User.objects.filter(id=user_id).update(is_active=True)
        ```
.end
```

</details>

### Home Assistant: integrations talk HTTP through a library and the shared session

Home Assistant keeps device protocols in PyPI libraries and hands them its shared web session. An integration's own
`ClientSession` adds a connection pool per config entry that never closes; an inline `requests` call puts protocol
code in core. A new integration's setup often starts like this:

`homeassistant/components/pool_monitor/__init__.py`

```python
"""The Pool Monitor integration."""

from aiohttp import ClientSession
from pool_monitor import PoolMonitorClient

from homeassistant.config_entries import ConfigEntry
from homeassistant.const import CONF_HOST
from homeassistant.core import HomeAssistant


async def async_setup_entry(hass: HomeAssistant, entry: ConfigEntry) -> bool:
    """Set up Pool Monitor from a config entry."""
    client = PoolMonitorClient(entry.data[CONF_HOST], session=ClientSession())
    entry.runtime_data = await client.get_device()
    return True
```

```rule
rule    local:integration-http-through-library                                steer
files   homeassistant/components/**/*.py, except the generic rest, rest_command and scrape integrations
forbid  calling aiohttp.ClientSession(), under any import alias
say     "Give the library async_get_clientsession(hass) instead of opening a new $SESSION; use async_create_clientsession(hass) if its cookies must stay private."
forbid  calling httpx.AsyncClient() or httpx.Client()
say     "Give the library get_async_client(hass) instead of opening a new $SESSION; use create_async_httpx_client(hass) if its cookies must stay private."
forbid  requests.get/post/…, httpx.get/post/…, aiohttp.request or urllib.request.urlopen, under any alias
say     "Move this HTTP call ($CALL) into the integration's PyPI library and call the library from here; integrations hold no protocol code."
allow   async_get_clientsession and async_create_clientsession; aiohttp.ClientTimeout and ClientError; a library's own request();
        ClientSession() in a comment; homeassistant/helpers/
misses  raw HTTP over the shared session itself, such as session.get(url) written in the integration
```

From review: [home-assistant/core#65090](https://github.com/home-assistant/core/pull/65090#discussion_r870416576) and the [development checklist](https://contributors.home-assistant.io/core/development/checklist/).

<details>
<summary>Review quotes and full rule: copy into <code>integration-http-through-library.rerail</code></summary>

The review: “please use `async_get_clientsession` both here and in the config flow to reduce sessions created”. The checklist: “All communication with devices and services goes through a Python library published on PyPI. The integration itself contains no protocol code.”

```rerail draft
.policy "local:integration-http-through-library" revision 1
.description "Keep HTTP out of Home Assistant integrations: call the device's PyPI library and pass it Home Assistant's shared web session instead of opening one."
.language python
.mode steer
.scope include "homeassistant/components/**/*.py"
.scope exclude "homeassistant/components/rest/**", "homeassistant/components/rest_command/**", "homeassistant/components/scrape/**"

#include "python/names.rerail"   // sym_of: what a name denotes, through the file's imports

.decl httpx_client(q: symbol)
httpx_client("httpx.AsyncClient").
httpx_client("httpx.Client").

.decl http_call(q: symbol)
http_call("requests.get").
http_call("requests.post").
http_call("requests.put").
http_call("requests.patch").
http_call("requests.delete").
http_call("requests.head").
http_call("requests.request").
http_call("httpx.get").
http_call("httpx.post").
http_call("httpx.put").
http_call("httpx.patch").
http_call("httpx.delete").
http_call("httpx.head").
http_call("httpx.request").
http_call("httpx.stream").
http_call("aiohttp.request").
http_call("urllib.request.urlopen").

.violation OwnAiohttpSession(at: node, session: symbol) "Give the library async_get_clientsession(hass) instead of opening a new {session}; use async_create_clientsession(hass) if its cookies must stay private."
OwnAiohttpSession(c, session) :- kind(c, "call"), field(c, "function", f), sym_of(f, "aiohttp.ClientSession"), name(f, session).

.violation OwnHttpxClient(at: node, session: symbol) "Give the library get_async_client(hass) instead of opening a new {session}; use create_async_httpx_client(hass) if its cookies must stay private."
OwnHttpxClient(c, session) :- kind(c, "call"), field(c, "function", f), sym_of(f, q), httpx_client(q), name(f, session).

.violation HttpInIntegration(at: node, call: symbol) "Move this HTTP call ({call}) into the integration's PyPI library and call the library from here; integrations hold no protocol code."
HttpInIntegration(c, call) :- kind(c, "call"), field(c, "function", f), sym_of(f, q), http_call(q), name(f, call).

.test caught exactly
    .fixture "homeassistant/components/pool_monitor/__init__.py" ```
        """The Pool Monitor integration."""

        from aiohttp import ClientSession
        from pool_monitor import PoolMonitorClient

        from homeassistant.config_entries import ConfigEntry
        from homeassistant.const import CONF_HOST
        from homeassistant.core import HomeAssistant


        async def async_setup_entry(hass: HomeAssistant, entry: ConfigEntry) -> bool:
            """Set up Pool Monitor from a config entry."""
            client = PoolMonitorClient(entry.data[CONF_HOST], session=ClientSession())
            entry.runtime_data = await client.get_device()
            return True
        ```
    .fixture "homeassistant/components/pool_monitor/coordinator.py" ```
        """Coordinator for Pool Monitor."""

        import requests

        from homeassistant.helpers.update_coordinator import DataUpdateCoordinator


        class PoolMonitorCoordinator(DataUpdateCoordinator[dict]):
            def _fetch(self) -> dict:
                response = requests.get(f"http://{self.host}/api/v1/status", timeout=10)
                response.raise_for_status()
                return response.json()

            async def _async_update_data(self) -> dict:
                return await self.hass.async_add_executor_job(self._fetch)
        ```
    .fixture "homeassistant/components/pool_monitor/config_flow.py" ```
        """Config flow for Pool Monitor."""

        import httpx as http

        from homeassistant.config_entries import ConfigFlow, ConfigFlowResult


        class PoolMonitorConfigFlow(ConfigFlow, domain="pool_monitor"):
            async def async_step_user(self, user_input=None) -> ConfigFlowResult:
                if user_input is not None:
                    async with http.AsyncClient() as client:
                        await client.get(f"http://{user_input['host']}/api/v1/info")
                    return self.async_create_entry(title="Pool", data=user_input)
                return self.async_show_form(step_id="user")
        ```
    .fixture "homeassistant/components/pool_monitor/sensor.py" ```
        from aiohttp import request as http_request


        async def _read_ph(host: str) -> float:
            async with http_request("GET", f"http://{host}/api/v1/ph") as response:
                return (await response.json())["ph"]
        ```
    .expect OwnAiohttpSession at "homeassistant/components/pool_monitor/__init__.py":13
    .expect HttpInIntegration at "homeassistant/components/pool_monitor/coordinator.py":10
    .expect OwnHttpxClient at "homeassistant/components/pool_monitor/config_flow.py":11
    .expect HttpInIntegration at "homeassistant/components/pool_monitor/sensor.py":5
.end

.test passes exactly
    .fixture "homeassistant/components/pool_monitor/__init__.py" ```
        """The Pool Monitor integration."""

        from pool_monitor import PoolMonitorClient

        from homeassistant.config_entries import ConfigEntry
        from homeassistant.const import CONF_HOST
        from homeassistant.core import HomeAssistant
        from homeassistant.helpers.aiohttp_client import async_get_clientsession


        async def async_setup_entry(hass: HomeAssistant, entry: ConfigEntry) -> bool:
            """Set up Pool Monitor from a config entry."""
            session = async_get_clientsession(hass)
            client = PoolMonitorClient(entry.data[CONF_HOST], session=session)
            entry.runtime_data = await client.get_device()
            return True
        ```
    .fixture "homeassistant/components/pool_monitor/config_flow.py" ```
        """Config flow for Pool Monitor."""

        import aiohttp
        from pool_monitor import PoolMonitorClient

        from homeassistant.config_entries import ConfigFlow, ConfigFlowResult
        from homeassistant.helpers.aiohttp_client import async_create_clientsession


        class PoolMonitorConfigFlow(ConfigFlow, domain="pool_monitor"):
            async def async_step_user(self, user_input=None) -> ConfigFlowResult:
                # The device sets a login cookie, so this flow gets its own session, not ClientSession().
                session = async_create_clientsession(self.hass)
                client = PoolMonitorClient(user_input["host"], session=session, timeout=aiohttp.ClientTimeout(total=10))
                try:
                    await client.get("info")
                except aiohttp.ClientError:
                    return self.async_show_form(step_id="user", errors={"base": "cannot_connect"})
                return self.async_create_entry(title="Pool", data=user_input)
        ```
    .fixture "homeassistant/components/pool_monitor/coordinator.py" ```
        """Coordinator for Pool Monitor."""

        from pool_monitor import PoolMonitorClient, request

        from homeassistant.helpers.update_coordinator import DataUpdateCoordinator


        class PoolMonitorCoordinator(DataUpdateCoordinator[dict]):
            client: PoolMonitorClient

            async def _async_update_data(self) -> dict:
                return await self.client.send(request("status"))
        ```
    .fixture "homeassistant/helpers/aiohttp_client.py" ```
        import aiohttp


        def _async_create_clientsession(hass, **kwargs) -> aiohttp.ClientSession:
            return aiohttp.ClientSession(**kwargs)
        ```
.end
```

</details>

### Zulip: views validate; zerver/actions changes state and tells clients

In Zulip, a `do_` function in `zerver/actions/` makes a change, writes its `RealmAuditLog` row and sends the event
that updates open clients. A view that sends the event itself bypasses it, so other callers of the same change (an
endpoint, a management command, an import) send no event and clients go stale:

`zerver/views/drafts.py`

```python
from django.http import HttpRequest, HttpResponse

from zerver.lib.drafts import access_draft
from zerver.lib.response import json_success
from zerver.models import UserProfile
from zerver.tornado.django_api import send_event_on_commit


def delete_draft(
    request: HttpRequest, user_profile: UserProfile, draft_id: int
) -> HttpResponse:
    draft = access_draft(user_profile, draft_id)
    draft.delete()
    event = {"type": "drafts", "op": "remove", "draft_id": draft_id}
    send_event_on_commit(user_profile.realm, event, [user_profile.id])
    return json_success(request)
```

```rule
rule    local:views-change-state-through-actions                              steer
files   zerver/views/**/*.py, except zerver/views/development/
forbid  send_event_on_commit or send_event_rollback_unsafe from zerver.tornado.django_api, in any import form
say     "Move this change and its $SEND call into a do_ function in zerver/actions/ and call that from the view; views validate input, actions write and notify."
forbid  RealmAuditLog.objects.create() or bulk_create()
say     "Write this $LOG entry in the do_ function in zerver/actions/ that makes the change, so the change, its audit log and its event commit together."
allow   calling a do_ function; reading RealmAuditLog with filter(); send_event_on_commit named in a comment; the same calls in zerver/actions/
misses  a view that writes a model with .save() and sends no event; helpers in zerver/lib that send events
```

From the architecture doc: [Zulip directory structure](https://zulip.readthedocs.io/en/latest/subsystems/directory-structure.html).

<details>
<summary>Doc quote and full rule: copy into <code>views-change-state-through-actions.rerail</code></summary>

On `zerver/actions/`: “we have a policy that all code calling `send_event_on_commit` to trigger pushing data to clients must live here.”

```rerail draft
.policy "local:views-change-state-through-actions" revision 1
.description "Keep client events and audit-log writes out of Zulip views; a do_ function in zerver/actions makes the change, logs it and notifies clients."
.language python
.mode steer
.scope include "zerver/views/**/*.py"
.scope exclude "zerver/views/development/**"

#include "python/names.rerail"   // sym_of: what a name denotes, through the file's imports

.decl event_sender(q: symbol)
event_sender("zerver.tornado.django_api.send_event_on_commit").
event_sender("zerver.tornado.django_api.send_event_rollback_unsafe").

.violation EventFromView(at: node, send: symbol) "Move this change and its {send} call into a do_ function in zerver/actions/ and call that from the view; views validate input, actions write and notify."
EventFromView(c, send) :- kind(c, "call"), field(c, "function", f), sym_of(f, q), event_sender(q), name(f, send).

.violation AuditLogFromView(at: node, log: symbol) "Write this {log} entry in the do_ function in zerver/actions/ that makes the change, so the change, its audit log and its event commit together."
AuditLogFromView(c, l) :- kind(c, "call"), field(c, "function", f), kind(f, "attribute"), field(f, "attribute", m),
    text(m, x), (x = "create" ; x = "bulk_create"), field(f, "object", o), kind(o, "attribute"),
    field(o, "attribute", a), text(a, "objects"), field(o, "object", log), sym_of(log, q),
    (q = "zerver.models.RealmAuditLog" ; q = "zerver.models.realm_audit_logs.RealmAuditLog"), name(log, l).

.test caught exactly
    .fixture "zerver/views/drafts.py" ```
        from django.http import HttpRequest, HttpResponse

        from zerver.lib.drafts import access_draft
        from zerver.lib.response import json_success
        from zerver.models import UserProfile
        from zerver.tornado.django_api import send_event_on_commit


        def delete_draft(
            request: HttpRequest, user_profile: UserProfile, draft_id: int
        ) -> HttpResponse:
            draft = access_draft(user_profile, draft_id)
            draft.delete()
            event = {"type": "drafts", "op": "remove", "draft_id": draft_id}
            send_event_on_commit(user_profile.realm, event, [user_profile.id])
            return json_success(request)
        ```
    .fixture "zerver/views/realm_linkifiers.py" ```
        from django.utils.timezone import now as timezone_now

        from zerver.lib.response import json_success
        from zerver.models import RealmAuditLog, RealmFilter
        from zerver.models.realm_audit_logs import AuditLogEventType
        from zerver.tornado import django_api


        def delete_linkifier(request, user_profile, filter_id: int):
            RealmFilter.objects.filter(realm=user_profile.realm, id=filter_id).delete()
            RealmAuditLog.objects.create(
                realm=user_profile.realm,
                acting_user=user_profile,
                event_type=AuditLogEventType.REALM_LINKIFIER_REMOVED,
                event_time=timezone_now(),
            )
            django_api.send_event_on_commit(user_profile.realm, {"type": "realm_linkifiers"}, [])
            return json_success(request)
        ```
    .fixture "zerver/views/user_settings.py" ```
        from zerver.tornado.django_api import send_event_rollback_unsafe as send_event


        def mark_tour_seen(request, user_profile):
            user_profile.tutorial_status = "F"
            user_profile.save(update_fields=["tutorial_status"])
            send_event(user_profile.realm, {"type": "onboarding_steps"}, [user_profile.id])
        ```
    .expect EventFromView at "zerver/views/drafts.py":15
    .expect AuditLogFromView at "zerver/views/realm_linkifiers.py":11
    .expect EventFromView at "zerver/views/realm_linkifiers.py":17
    .expect EventFromView at "zerver/views/user_settings.py":7
.end

.test passes exactly
    .fixture "zerver/views/drafts.py" ```
        from django.http import HttpRequest, HttpResponse

        from zerver.actions.drafts import do_delete_draft
        from zerver.lib.response import json_success
        from zerver.models import UserProfile


        def delete_draft(request: HttpRequest, user_profile: UserProfile, draft_id: int) -> HttpResponse:
            do_delete_draft(draft_id, user_profile)
            return json_success(request)
        ```
    .fixture "zerver/views/registration.py" ```
        from zerver.models import RealmAuditLog
        from zerver.models.realm_audit_logs import AuditLogEventType


        def password_was_changed(importing_user) -> bool:
            return RealmAuditLog.objects.filter(
                modified_user=importing_user, event_type=AuditLogEventType.USER_PASSWORD_CHANGED
            ).exists()
        ```
    .fixture "zerver/views/events_register.py" ```
        from zerver.lib.events import do_events_register
        from zerver.lib.response import json_success


        def events_register_backend(request, user_profile, event_types=None):
            # Clients receive what send_event_on_commit() pushes through this queue.
            ret = do_events_register(user_profile, request.client, event_types=event_types)
            return json_success(request, data=ret)
        ```
    .fixture "zerver/actions/drafts.py" ```
        from zerver.models import Draft, UserProfile
        from zerver.tornado.django_api import send_event_on_commit


        def do_delete_draft(draft_id: int, user_profile: UserProfile) -> None:
            Draft.objects.filter(user_profile=user_profile, id=draft_id).delete()
            event = {"type": "drafts", "op": "remove", "draft_id": draft_id}
            send_event_on_commit(user_profile.realm, event, [user_profile.id])
        ```
.end
```

</details>

## TypeScript and Vue

Rules for layer boundaries, package imports and dependency injection in TypeScript and Vue codebases.

### Immich (NestJS): services reach the filesystem through repositories

Immich keeps technology in `src/repositories` and business logic in `src/services`, so service tests mock each repository. A service calling `node:fs` needs a real disk to test, and the storage repository is no longer the one place the server touches files.

A service that resets a file's modified time calls `node:fs` itself:

`server/src/services/asset-media.service.ts`

```ts
import { Injectable } from '@nestjs/common';
import { utimes } from 'node:fs/promises';
import { BaseService } from 'src/services/base.service';
import { UploadFile } from 'src/types';

@Injectable()
export class AssetMediaService extends BaseService {
  private async restoreModifiedAt(file: UploadFile, modifiedAt: Date) {
    await utimes(file.originalPath, new Date(), modifiedAt);
  }
}
```

```rule
rule    local:services-go-through-repositories                                steer
files   server/src/services/**/*.ts, except specs
forbid  a call to a function from fs, fs/promises, node:fs or node:fs/promises, under any import
        name or namespace (utimes, fs.rm)
say     "Services don't call fs directly: call this.storageRepository instead of $FN, adding a StorageRepository method if none fits, so service tests can mock it."
forbid  a call to a function from child_process or node:child_process, under any import name
say     "Services don't start processes directly: call this.processRepository (spawn, spawnDuplexStream) instead of $FN, adding a ProcessRepository method if none fits."
allow   fs types and constants (Stats, R_OK); node:path; a local function named readFile;
        this.storageRepository.utimes(); the repositories themselves
misses  fs reached through another module, such as a util that wraps it; require(); it also flags
        the readFileSync of index.html that api.service.ts has today
```

From review: [immich-app/immich#7010](https://github.com/immich-app/immich/pull/7010#discussion_r1484909502) and the [architecture doc](https://github.com/immich-app/immich/blob/main/docs/docs/developer/architecture.mdx).

<details>
<summary>Review quotes and full rule: copy into <code>services-go-through-repositories.rerail</code></summary>

A regex can't tell the fs function `utimes(...)` from a repository method of that name; the rule follows each name to
its import.

The review: “We don't call fs methods directly in services. Can you just add this to the storage repository and use that here instead?” The architecture doc: “we aim to separate technology specific implementations (`src/repositories`) from core business logic (`src/services`).”

```rerail draft
.policy "local:services-go-through-repositories" revision 1
.description "Reach the filesystem and child processes from server services through the storage and process repositories, not node:fs or node:child_process; services stay testable with mocks."
.language typescript
.mode steer
.scope include "server/src/services/**/*.ts"
.scope exclude "**/*.spec.ts"

#include "tsx/names.rerail"   // ref_site and import_binding: the import a name comes from, under any alias

// The function a call runs, f, is a name imported from a module whose specifier matches re, or a member of one
// (`utimes`, `run` for `spawn as run`, `fs.rm` for `import * as fs`).
.decl imported_callee(c: node, f: node, re: symbol)
imported_callee(c, f, re) :- kind(c, "call_expression"), field(c, "function", f), from_module(f, re).
imported_callee(c, f, re) :- kind(c, "call_expression"), field(c, "function", f), kind(f, "member_expression"),
    field(f, "object", o), from_module(o, re).
.decl from_module(n: node, re: symbol)
from_module(n, re) :- kind(n, "identifier"), ref_site(n, sp), import_binding(sp, _, m, _), module_re(re), match(re, m).
.decl module_re(re: symbol)
module_re("^(node:)?fs(/promises)?$").
module_re("^(node:)?child_process$").

.violation FsCall(at: node, fn: symbol) "Services don't call fs directly: call this.storageRepository instead of {fn}, adding a StorageRepository method if none fits, so service tests can mock it."
FsCall(c, fn) :- imported_callee(c, f, "^(node:)?fs(/promises)?$"), text(f, fn).

.violation ChildProcessCall(at: node, fn: symbol) "Services don't start processes directly: call this.processRepository (spawn, spawnDuplexStream) instead of {fn}, adding a ProcessRepository method if none fits."
ChildProcessCall(c, fn) :- imported_callee(c, f, "^(node:)?child_process$"), text(f, fn).

.test caught exactly
    .fixture "server/src/services/asset-media.service.ts" ```
        import { Injectable } from '@nestjs/common';
        import { utimes } from 'node:fs/promises';
        import { BaseService } from 'src/services/base.service';
        import { UploadFile } from 'src/types';

        @Injectable()
        export class AssetMediaService extends BaseService {
          private async restoreModifiedAt(file: UploadFile, modifiedAt: Date) {
            await utimes(file.originalPath, new Date(), modifiedAt);
          }
        }
        ```
    .fixture "server/src/services/video-frame.service.ts" ```
        import { Injectable } from '@nestjs/common';
        import * as fs from 'node:fs/promises';
        import { tmpdir } from 'node:os';
        import { join } from 'node:path';
        import { BaseService } from 'src/services/base.service';

        @Injectable()
        export class VideoFrameService extends BaseService {
          async extract(assetId: string) {
            const tempDir = await fs.mkdtemp(join(tmpdir(), `immich-video-frames-${assetId}-`));
            try {
              return await this.mediaRepository.extractFrames(assetId, tempDir);
            } finally {
              await fs.rm(tempDir, { recursive: true, force: true });
            }
          }
        }
        ```
    .fixture "server/src/services/media.service.ts" ```
        import { Injectable } from '@nestjs/common';
        import { spawn as run } from 'node:child_process';
        import { BaseService } from 'src/services/base.service';

        @Injectable()
        export class MediaService extends BaseService {
          probeHardware() {
            return run('vainfo', ['--display', 'drm']);
          }
        }
        ```
    .expect FsCall at "server/src/services/asset-media.service.ts":9
    .expect FsCall at "server/src/services/video-frame.service.ts":10
    .expect FsCall at "server/src/services/video-frame.service.ts":14
    .expect ChildProcessCall at "server/src/services/media.service.ts":8
.end

.test passes exactly
    .fixture "server/src/services/asset-media.service.ts" ```
        import { Injectable } from '@nestjs/common';
        import { BaseService } from 'src/services/base.service';
        import { UploadFile } from 'src/types';

        @Injectable()
        export class AssetMediaService extends BaseService {
          private async restoreModifiedAt(file: UploadFile, modifiedAt: Date) {
            await this.storageRepository.utimes(file.originalPath, new Date(), modifiedAt);
          }
        }
        ```
    .fixture "server/src/services/library.service.ts" ```
        import { Injectable } from '@nestjs/common';
        import { R_OK } from 'node:constants';
        import { Stats } from 'node:fs';
        import path from 'node:path';
        import { BaseService } from 'src/services/base.service';

        @Injectable()
        export class LibraryService extends BaseService {
          async isReadable(file: string, stat: Stats) {
            return stat.isFile() && path.isAbsolute(file) && (await this.storageRepository.checkFileExists(file, R_OK));
          }
        }
        ```
    .fixture "server/src/services/media.service.ts" ```
        import { Injectable } from '@nestjs/common';
        import { BaseService } from 'src/services/base.service';

        @Injectable()
        export class MediaService extends BaseService {
          async remove(paths: string[]) {
            const readFile = (file: string) => this.storageRepository.readFile(file);
            await Promise.all(paths.map((file) => readFile(file)));
            return this.processRepository.spawn('vainfo', ['--display', 'drm']);
          }
        }
        ```
    .fixture "server/src/repositories/storage.repository.ts" ```
        import { Injectable } from '@nestjs/common';
        import fs from 'node:fs/promises';

        @Injectable()
        export class StorageRepository {
          utimes(filepath: string, atime: Date, mtime: Date) {
            return fs.utimes(filepath, atime, mtime);
          }
        }
        ```
.end
```

</details>

### n8n (Vue): frontend modules import only the shared packages

An n8n frontend module (`packages/modules/<name>/frontend`) may import only the shared L0–L2 packages, not `@/…` (the
editor shell that loads it) or sibling modules. A shell import couples the module to shell internals, yet type checks
and builds pass once the dependency is declared. Asked to show a workflow's name in the inbox, an agent imports the shell's store:

`packages/modules/inbox/frontend/src/components/InboxHeader.vue`

```vue
<script setup lang="ts">
import { computed } from 'vue';
import { useWorkflowsStore } from '@/app/stores/workflows.store';
import { useInboxStore } from '../inbox.store';

const inboxStore = useInboxStore();
const workflowsStore = useWorkflowsStore();
const title = computed(
	() => workflowsStore.workflowsById[inboxStore.activeWorkflowId]?.name,
);
</script>

<template>
	<h2>{{ title }}</h2>
</template>
```

```rule
rule    local:frontend-modules-stay-in-bounds                                 steer
files   packages/modules/*/frontend/src/** (.ts, .vue), except tests
forbid  in a .vue component's script: importing "@/…" or "@n8n/frontend-module-…" other than the SDK,
        with import, export … from or import()
say     "A frontend module can't import $MODULE: modules use L0–L2 packages only. Import a subpath such as @n8n/stores/settings.store, or reach the shell through a capability."
forbid  the same imports in a .ts file
say     "A frontend module can't import $MODULE: modules use L0–L2 packages only. Import a subpath such as @n8n/stores/settings.store, or reach the shell through a capability."
forbid  in a *.module.ts descriptor: a use…() call at the top level of the file
say     "$CALL() at the top of a descriptor runs when main.ts imports it, before the shell installs Pinia: call it inside a route guard, a handler or setup."
allow   @n8n/stores/… and the other shared packages; @n8n/frontend-module-sdk; "@/…" in template
        text; use…() inside a guard, a handler or a store's setup; the shell's own files
misses  a sibling module listed in package.json but never imported; a store read at the top of a
        file the descriptor imports
```

From the architecture doc: [n8n-io/n8n frontend-module-guide.md](https://github.com/n8n-io/n8n/blob/master/packages/%40n8n/module-cli/frontend-module-guide.md#imports-and-boundaries).

<details>
<summary>Doc quotes and full rule: copy into <code>draft.json</code></summary>

The guide: “Never import another `@n8n/frontend-module-*`. Never import `@/…`, because `@/…` is the shell.” and “Until that rule lands, the boundary is the responsibility of the reviewer.”

This rule stays JSON: a `.rerail` rule takes one `.language`, and none parses both `.vue` and `.ts` files, so one rule
can't check a module's components and its TypeScript together.

```json draft
{
  "kind": "code",
  "rule": {
    "format": "rerail.policy/v1",
    "id": "local:frontend-modules-stay-in-bounds",
    "revision": 1,
    "mode": "steer",
    "title": "Frontend modules stay on the shared packages",
    "description": "Keep n8n frontend modules on the shared packages: no imports of the editor shell or of another module, and no store reads at the top of a descriptor.",
    "scope": {
      "include": ["packages/modules/*/frontend/src/**/*.ts", "packages/modules/*/frontend/src/**/*.vue"],
      "exclude": ["**/*.test.ts", "**/__tests__/**"]
    },
    "clauses": [
      {
        "id": "shell-import-vue",
        "forbid": {
          "ast": {
            "language": "vue",
            "embedded": "script-block",
            "rule": {
              "kind": "string",
              "pattern": "$MODULE",
              "regex": "^['\"](?:@/|@n8n/frontend-module-)",
              "not": { "regex": "^['\"]@n8n/frontend-module-sdk(?:/|['\"])" },
              "any": [
                { "inside": { "field": "source", "any": [{ "kind": "import_statement" }, { "kind": "export_statement" }] } },
                {
                  "inside": {
                    "kind": "arguments",
                    "inside": { "kind": "call_expression", "has": { "field": "function", "kind": "import" } }
                  }
                }
              ]
            }
          }
        },
        "violation": {
          "code": "MODULE_IMPORTS_SHELL",
          "anchor": "witness.span",
          "message": "A frontend module can't import $MODULE: modules use L0–L2 packages only. Import a subpath such as @n8n/stores/settings.store, or reach the shell through a capability."
        }
      },
      {
        "id": "shell-import-ts",
        "forbid": {
          "ast": {
            "language": "typescript",
            "rule": {
              "kind": "string",
              "pattern": "$MODULE",
              "regex": "^['\"](?:@/|@n8n/frontend-module-)",
              "not": { "regex": "^['\"]@n8n/frontend-module-sdk(?:/|['\"])" },
              "any": [
                { "inside": { "field": "source", "any": [{ "kind": "import_statement" }, { "kind": "export_statement" }] } },
                {
                  "inside": {
                    "kind": "arguments",
                    "inside": { "kind": "call_expression", "has": { "field": "function", "kind": "import" } }
                  }
                }
              ]
            }
          }
        },
        "violation": {
          "code": "MODULE_IMPORTS_SHELL",
          "anchor": "witness.span",
          "message": "A frontend module can't import $MODULE: modules use L0–L2 packages only. Import a subpath such as @n8n/stores/settings.store, or reach the shell through a capability."
        }
      },
      {
        "id": "store-at-descriptor-top",
        "forbid": {
          "ast": {
            "language": "typescript",
            "file": { "path": { "regex": "\\.module\\.ts$" } },
            "rule": {
              "kind": "call_expression",
              "has": { "field": "function", "kind": "identifier", "regex": "^use[A-Z]", "pattern": "$CALL" },
              "not": {
                "inside": {
                  "any": [
                    { "kind": "arrow_function" },
                    { "kind": "function_expression" },
                    { "kind": "function_declaration" },
                    { "kind": "method_definition" },
                    { "kind": "generator_function_declaration" }
                  ],
                  "stopBy": "end"
                }
              }
            }
          }
        },
        "violation": {
          "code": "STORE_AT_DESCRIPTOR_TOP",
          "anchor": "witness.span",
          "message": "$CALL() at the top of a descriptor runs when main.ts imports it, before the shell installs Pinia: call it inside a route guard, a handler or setup."
        }
      }
    ]
  },
  "cases": {
    "caught": [
      { "path": "packages/modules/inbox/frontend/src/components/InboxHeader.vue", "content": "<script setup lang=\"ts\">\nimport { computed } from 'vue';\nimport { useWorkflowsStore } from '@/app/stores/workflows.store';\nimport { useInboxStore } from '../inbox.store';\n\nconst inboxStore = useInboxStore();\nconst workflowsStore = useWorkflowsStore();\nconst title = computed(\n\t() => workflowsStore.workflowsById[inboxStore.activeWorkflowId]?.name,\n);\n</script>\n\n<template>\n\t<h2>{{ title }}</h2>\n</template>\n" },
      { "path": "packages/modules/apps/frontend/src/composables/useAppInstances.ts", "content": "import { computed } from 'vue';\nimport { useInstanceRegistryStore } from '@n8n/frontend-module-instance-registry';\n\nexport function useAppInstances() {\n\tconst registry = useInstanceRegistryStore();\n\treturn computed(() => registry.instances.filter((instance) => instance.hasApps));\n}\n" },
      { "path": "packages/modules/otel/frontend/src/otel.routes.ts", "content": "import type { RouteRecordRaw } from 'vue-router';\n\nexport const otelRoutes: RouteRecordRaw[] = [\n\t{\n\t\tname: 'otel-settings',\n\t\tpath: 'otel',\n\t\tcomponent: async () => await import('@/features/settings/views/SettingsOtelView.vue'),\n\t},\n];\n" },
      { "path": "packages/modules/otel/frontend/src/otel.module.ts", "content": "import { defineFrontendModule } from '@n8n/frontend-module-sdk';\nimport { useSettingsStore } from '@n8n/stores/settings.store';\nimport { OTEL_SETTINGS_VIEW } from './otel.constants';\n\nconst settingsStore = useSettingsStore();\nconst OtelSettingsView = async () => await import('./views/OtelSettingsView.vue');\n\nexport const OtelModule = defineFrontendModule({\n\tid: 'otel',\n\tname: 'OpenTelemetry',\n\troutes: [\n\t\t{\n\t\t\tname: OTEL_SETTINGS_VIEW,\n\t\t\tpath: 'otel',\n\t\t\tcomponent: OtelSettingsView,\n\t\t\tbeforeEnter: () => settingsStore.isModuleActive('otel'),\n\t\t},\n\t],\n});\n" }
    ],
    "passed": [
      { "path": "packages/modules/inbox/frontend/src/components/InboxHeader.vue", "content": "<script setup lang=\"ts\">\nimport { computed } from 'vue';\nimport { useI18n } from '@n8n/i18n';\nimport { useInboxStore } from '../inbox.store';\n\nconst i18n = useI18n();\nconst inboxStore = useInboxStore();\nconst title = computed(() => inboxStore.activeWorkflowName ?? i18n.baseText('generic.unknown'));\n</script>\n\n<template>\n\t<h2>{{ title }}</h2>\n\t<p>See @/app/stores in the editor for the shell's stores.</p>\n</template>\n" },
      { "path": "packages/modules/otel/frontend/src/otel.module.ts", "content": "import { defineFrontendModule } from '@n8n/frontend-module-sdk';\nimport { useSettingsStore } from '@n8n/stores/settings.store';\nimport { OTEL_SETTINGS_VIEW } from './otel.constants';\n\nconst OtelSettingsView = async () => await import('./views/OtelSettingsView.vue');\n\nexport const OtelModule = defineFrontendModule({\n\tid: 'otel',\n\tname: 'OpenTelemetry',\n\troutes: [\n\t\t{\n\t\t\tname: OTEL_SETTINGS_VIEW,\n\t\t\tpath: 'otel',\n\t\t\tcomponent: OtelSettingsView,\n\t\t\tbeforeEnter: () => useSettingsStore().isModuleActive('otel'),\n\t\t},\n\t],\n});\n" },
      { "path": "packages/modules/otel/frontend/src/otel.store.ts", "content": "import { defineStore } from 'pinia';\nimport { ref } from 'vue';\nimport { capabilityRegistry, capabilities } from '@n8n/frontend-module-sdk';\nimport { useRootStore } from '@n8n/stores/useRootStore';\nimport { getOtelSettings } from './otel.api';\n\nexport const useOtelStore = defineStore('otel', () => {\n\tconst rootStore = useRootStore();\n\tconst endpoint = ref('');\n\tconst load = async () => {\n\t\tendpoint.value = (await getOtelSettings(rootStore.restApiContext)).endpoint;\n\t};\n\tconst openSettings = () => capabilityRegistry.use(capabilities.openSettings)('otel');\n\treturn { endpoint, load, openSettings };\n});\n" },
      { "path": "packages/frontend/editor-ui/src/app/modules.manifest.ts", "content": "import { InstanceRegistryModule } from '@n8n/frontend-module-instance-registry';\nimport { useUIStore } from '@/app/stores/ui.store';\n\nexport const modules = [InstanceRegistryModule];\nexport const ui = () => useUIStore();\n" }
    ]
  }
}
```

</details>

### VS Code: services come in through the constructor

VS Code builds its service graph from constructor parameters. `@IEditorService` tells the instantiation service what a class needs, so it creates dependencies first and reports cycles. Holding `IInstantiationService` and later calling `invokeFunction(accessor => accessor.get(...))` hides the dependency and creates the service when that line first runs.

A chat widget that opens an editor resolves the editor service when it runs:

`src/vs/workbench/contrib/chat/browser/attachments/chatAttachmentWidget.ts`

```ts
import { URI } from '../../../../../base/common/uri.js';
import {
	IInstantiationService,
} from '../../../../../platform/instantiation/common/instantiation.js';
import { IEditorService } from '../../../../services/editor/common/editorService.js';

export class ChatAttachmentWidget {
	constructor(
		private readonly resource: URI,
		@IInstantiationService
		private readonly instantiationService: IInstantiationService,
	) { }

	open(): void {
		const editorService = this.instantiationService.invokeFunction(
			accessor => accessor.get(IEditorService),
		);
		editorService.openEditor({ resource: this.resource });
	}
}
```

```rule
rule    local:inject-services-in-constructors                                 steer
files   src/vs/workbench/{contrib,services}, src/vs/sessions/{contrib,services}, src/vs/editor/contrib
        (.ts), except test folders
forbid  inside a class: X.get(IService) where X is the parameter of a callback passed to
        invokeFunction(…), under any parameter name
say     "Inject $SVC as a constructor parameter (@$SVC) instead of resolving it through invokeFunction; if that makes a cycle, pass it in from the code that wires this class."
allow   constructor injection; accessor.get() in an Action2's run(accessor) or a registered
        command handler; createInstance(); an invokeFunction callback that reads no service
misses  invokeFunction(helper, …) with a named helper that calls accessor.get() itself; it also
        flags calls on main that predate the guideline, such as mcpRegistry.ts
```

From the architecture docs: [microsoft/vscode coding guidelines](https://github.com/microsoft/vscode/blob/main/.github/instructions/coding-guidelines.instructions.md#L66) and the [Source Code Organization wiki](https://github.com/microsoft/vscode/wiki/Source-Code-Organization#dependency-injection).

<details>
<summary>Doc quotes and full rule: copy into <code>inject-services-in-constructors.rerail</code></summary>

A regex for `accessor.get(` would also flag every action's `run(accessor)`, where it is the documented way in; the rule
looks only inside callbacks passed to `invokeFunction`.

The coding guidelines: “Declare service dependencies in constructors via DI — never access services through `IInstantiationService` elsewhere.” The wiki: “Services get to its clients via `constructor injection`.”

```rerail draft
.policy "local:inject-services-in-constructors" revision 1
.description "Declare the services a VS Code class needs as constructor parameters, not by resolving them later through the instantiation service's invokeFunction."
.language typescript
.mode steer
.scope include "src/vs/workbench/contrib/**/*.ts", "src/vs/workbench/services/**/*.ts", "src/vs/sessions/contrib/**/*.ts", "src/vs/sessions/services/**/*.ts", "src/vs/editor/contrib/**/*.ts"
.scope exclude "**/test/**"

#include "tsx/names.rerail"   // ref_site: the declaration a name refers to

.decl fn(k: symbol)
fn("arrow_function"). fn("function_expression"). fn("function_declaration"). fn("method_definition").
fn("generator_function_declaration").

// cb is a function passed to `….invokeFunction(…)`.
.decl invoke_callback(cb: node)
invoke_callback(cb) :- kind(cb, k), (k = "arrow_function" ; k = "function_expression"), child(args, cb, _),
    kind(args, "arguments"), field(call, "arguments", args), field(call, "function", f),
    kind(f, "member_expression"), field(f, "property", p), text(p, "invokeFunction").

// `accessor.get(IService)` in a class, where accessor is declared by an invokeFunction callback itself (its
// parameter, under any name), not by a function nested in it.
.violation ServiceFromInvokeFunction(at: node, svc: symbol) "Inject {svc} as a constructor parameter (@{svc}) instead of resolving it through invokeFunction; if that makes a cycle, pass it in from the code that wires this class."
ServiceFromInvokeFunction(c, svc) :- kind(c, "call_expression"), field(c, "function", f), kind(f, "member_expression"),
    field(f, "property", p), text(p, "get"), field(f, "object", o), kind(o, "identifier"), ref_site(o, site),
    nearest(site, cb, fn), invoke_callback(cb), field(c, "arguments", args), child(args, a, _), kind(a, "identifier"),
    text(a, svc), inside(c, _, "class_body").

.test caught exactly
    .fixture "src/vs/workbench/contrib/chat/browser/attachments/chatAttachmentWidget.ts" ```
        import { URI } from '../../../../../base/common/uri.js';
        import {
        	IInstantiationService,
        } from '../../../../../platform/instantiation/common/instantiation.js';
        import { IEditorService } from '../../../../services/editor/common/editorService.js';

        export class ChatAttachmentWidget {
        	constructor(
        		private readonly resource: URI,
        		@IInstantiationService
        		private readonly instantiationService: IInstantiationService,
        	) { }

        	open(): void {
        		const editorService = this.instantiationService.invokeFunction(
        			accessor => accessor.get(IEditorService),
        		);
        		editorService.openEditor({ resource: this.resource });
        	}
        }
        ```
    .fixture "src/vs/sessions/services/configuration/browser/configurationService.ts" ```
        import { IInstantiationService, ServicesAccessor } from '../../../../platform/instantiation/common/instantiation.js';
        import { INotificationService, Severity } from '../../../../platform/notification/common/notification.js';
        import { IEditorService } from '../../../../workbench/services/editor/common/editorService.js';

        export class SessionsConfigurationService {
        	constructor(@IInstantiationService private readonly instantiationService: IInstantiationService) { }

        	private reportWriteError(error: Error, settingsResource: URI): void {
        		this.instantiationService.invokeFunction((accessor: ServicesAccessor) => {
        			const notificationService = accessor.get(INotificationService);
        			const editorService = accessor.get(IEditorService);
        			notificationService.prompt(Severity.Error, error.message, [{
        				label: 'Open Settings',
        				run: () => editorService.openEditor({ resource: settingsResource }),
        			}]);
        		});
        	}
        }
        ```
    .fixture "src/vs/editor/contrib/hover/browser/contentHoverController.ts" ```
        export class ContentHoverController {
        	constructor(@IInstantiationService private readonly _instantiationService: IInstantiationService) { }

        	private get _keybindingService(): IKeybindingService {
        		return this._instantiationService.invokeFunction(a => a.get(IKeybindingService));
        	}
        }
        ```
    .expect ServiceFromInvokeFunction at "src/vs/workbench/contrib/chat/browser/attachments/chatAttachmentWidget.ts":16
    .expect ServiceFromInvokeFunction at "src/vs/sessions/services/configuration/browser/configurationService.ts":10
    .expect ServiceFromInvokeFunction at "src/vs/sessions/services/configuration/browser/configurationService.ts":11
    .expect ServiceFromInvokeFunction at "src/vs/editor/contrib/hover/browser/contentHoverController.ts":5
.end

.test passes exactly
    .fixture "src/vs/workbench/contrib/chat/browser/attachments/chatAttachmentWidget.ts" ```
        import { URI } from '../../../../../base/common/uri.js';
        import { IEditorService } from '../../../../services/editor/common/editorService.js';

        export class ChatAttachmentWidget {
        	constructor(
        		private readonly resource: URI,
        		@IEditorService private readonly editorService: IEditorService,
        	) { }

        	open(): void {
        		this.editorService.openEditor({ resource: this.resource });
        	}
        }
        ```
    .fixture "src/vs/workbench/contrib/chat/browser/actions/chatOpenAttachmentAction.ts" ```
        import { Action2 } from '../../../../../platform/actions/common/actions.js';
        import { CommandsRegistry } from '../../../../../platform/commands/common/commands.js';
        import { ServicesAccessor } from '../../../../../platform/instantiation/common/instantiation.js';
        import { IEditorService } from '../../../../services/editor/common/editorService.js';

        export class OpenAttachmentAction extends Action2 {
        	async run(accessor: ServicesAccessor, resource: URI): Promise<void> {
        		const editorService = accessor.get(IEditorService);
        		await editorService.openEditor({ resource });
        	}
        }

        CommandsRegistry.registerCommand('chat.openAttachment', (accessor, resource: URI) => accessor.get(IEditorService).openEditor({ resource }));
        ```
    .fixture "src/vs/sessions/services/configuration/browser/configurationService.ts" ```
        import { IInstantiationService } from '../../../../platform/instantiation/common/instantiation.js';
        import { ConfigurationWriteErrorReporter } from './configurationWriteErrorReporter.js';

        export class SessionsConfigurationService {
        	private errorReporter: ConfigurationWriteErrorReporter | undefined;

        	constructor(@IInstantiationService private readonly instantiationService: IInstantiationService) { }

        	private reportWriteError(error: Error, settingsResource: URI): void {
        		this.errorReporter ??= this.instantiationService.createInstance(ConfigurationWriteErrorReporter);
        		this.errorReporter.report(error, settingsResource);
        	}

        	private lookup(id: string): string | undefined {
        		return this.instantiationService.invokeFunction(() => this.cache.get(id));
        	}
        }
        ```
    .fixture "src/vs/workbench/contrib/chat/test/browser/chatAttachmentWidget.test.ts" ```
        suite('ChatAttachmentWidget', () => {
        	test('opens the resource', () => {
        		const editorService = instantiationService.invokeFunction(accessor => accessor.get(IEditorService));
        		assert.ok(editorService);
        	});
        });
        ```
.end
```

</details>

## Rust

Rules that keep IO, file access and environment-variable names in the one place each project allows.

### rust-analyzer: the ide and hir crates do no IO

rust-analyzer's `ide`, `hir` and `base-db` crates compute answers only from inputs the server has loaded, so analysis
can't fail on the outside world and tests stay in-process. Only the `rust-analyzer` crate, which talks to the editor,
touches files, processes and the network. Asked for an SVG of the crate graph, an agent runs `dot` where the graph is
built:

`crates/ide/src/view_crate_graph.rs`

```rust
use std::{fs, process::Command};

use ide_db::RootDatabase;

pub(crate) fn view_crate_graph(db: &RootDatabase) -> Result<String, String> {
    let path = std::env::temp_dir().join("crate-graph.dot");
    fs::write(&path, render_dot(db)).map_err(|e| e.to_string())?;
    let output = Command::new("dot")
        .arg("-Tsvg")
        .arg(&path)
        .output()
        .map_err(|e| e.to_string())?;
    String::from_utf8(output.stdout).map_err(|e| e.to_string())
}
```

```rule
rule    local:no-io-in-ide-and-hir                                            steer
files   crates/ide*, hir* and base-db sources, except tests and #[cfg(test)] modules
forbid  a call into std::fs, std::process::Command, std::net or toolchain::command, or to
        std::env::current_dir, set_current_dir or temp_dir, through any use or alias
say     "ide, hir and base-db do no IO: move $CALL into the rust-analyzer crate, which owns files, processes and the network, and pass its result in or return data for it to use."
allow   returning the .dot text for the rust-analyzer crate to render; the same call in
        crates/rust-analyzer; #[cfg(test)] modules; a local mod process; env::var_os dev flags
misses  methods on a Child or File passed in; calls written inside macro arguments
```

From review: [rust-lang/rust-analyzer#8801](https://github.com/rust-lang/rust-analyzer/pull/8801#discussion_r630570615), its follow-up [#8807](https://github.com/rust-lang/rust-analyzer/pull/8807) and the [architecture doc](https://github.com/rust-lang/rust-analyzer/blob/master/docs/book/src/contributing/architecture.md#error-handling).

<details>
<summary>Review quotes and full rule: copy into <code>no-io-in-ide-and-hir.rerail</code></summary>

The review: “It seems that the layering is slightly off here, we generally don’t do IO, including IPC, in the ide layer and below.” The follow-up moved the `dot` call into the rust-analyzer crate. The architecture doc: “Only parts touching LSP are allowed to do IO.”

Rust's names library has no `sym_of` yet, so the rule resolves paths itself. `use_path` reads the path each `use`
binds a name to, through lists, `as` aliases and `{self}`; `binding`, from `rust/names.rerail`, says which scope binds
the name; and `resolved` turns `fs::write` or `tool_command` into the full path it names (`std::fs::write`,
`toolchain::command`). A call is IO when that path is in `io_api` or below one of its paths. `in_test_mod` lets through
calls in a module right after `#[cfg(test)]`.

```rerail draft
.policy "local:no-io-in-ide-and-hir" revision 1
.description "Keep file, process and network access out of rust-analyzer's ide, hir and base-db crates; only the rust-analyzer crate, which talks to the editor, does IO."
.language rust
.mode steer
.scope include "crates/ide/src/**/*.rs", "crates/ide-*/src/**/*.rs", "crates/hir/src/**/*.rs", "crates/hir-*/src/**/*.rs", "crates/base-db/src/**/*.rs"
.scope exclude "**/tests.rs", "**/tests/**", "**/test_data/**"

#include "rust/names.rerail"   // binding: which scope binds a name, and whether by `use`

// use_pre(u, t, p): tree t of use declaration u sits under path p: "std::" for `fs` in `use std::{fs, process::Command};`.
.decl use_pre(u: node, t: node, p: symbol)
use_pre(u, t, "") :- kind(u, "use_declaration"), field(u, "argument", t).
use_pre(u, t, cat(p, cat(x, "::"))) :- use_pre(u, l, p), kind(l, "scoped_use_list"), field(l, "path", lp), text(lp, x),
    field(l, "list", ul), child(ul, t, _).
use_pre(u, t, p) :- use_pre(u, l, p), kind(l, "use_list"), child(l, t, _).
// use_path(u, x, q): u binds the name x to path q: `fs` to "std::fs", `tool_command` to "toolchain::command" in
// `use toolchain::{command as tool_command};`, `fs` to "std::fs" in `use std::fs::{self};`.
.decl use_path(u: node, x: symbol, q: symbol)
use_path(u, x, cat(p, x)) :- use_pre(u, t, p), kind(t, "identifier"), text(t, x).
use_path(u, x, cat(p, s)) :- use_pre(u, t, p), kind(t, "scoped_identifier"), field(t, "name", n), text(n, x), text(t, s).
use_path(u, x, cat(p, s)) :- use_pre(u, t, p), kind(t, "use_as_clause"), field(t, "path", a), !kind(a, "self"),
    text(a, s), field(t, "alias", n), text(n, x).
use_path(u, x, q) :- use_pre(u, t, p), kind(t, "self"), match("(?<q>(.*::)?(?<x>[^:]+))::", p).
use_path(u, x, q) :- use_pre(u, t, p), kind(t, "use_as_clause"), field(t, "path", a), kind(a, "self"),
    field(t, "alias", n), text(n, x), match("(?<q>.+)::", p).

// path(f): the paths this rule resolves: each call's function (`fs::write`, `tool_command`).
.decl path(f: node)
path(f) :- kind(c, "call_expression"), field(c, "function", f), (kind(f, "identifier") ; kind(f, "scoped_identifier")).
// first(f, x): path f starts with the name x (`fs` of `fs::write`).
.decl seg0(f: node, h: node)
seg0(f, f) :- path(f).
seg0(f, h) :- seg0(f, p), kind(p, "scoped_identifier"), field(p, "path", h).
.decl first(f: node, x: symbol)
first(f, x) :- seg0(f, h), kind(h, "identifier"), text(h, x).
// sees(f, x, s, u): scope s around f binds f's first name x at u. A `let`, parameter or pattern binds a value, which
// shadows a bare name (`tool_command(…)`) but not a path's first segment (`fs::write`), a module or type.
.decl value_form(form: symbol)
value_form("parameter"). value_form("assignment"). value_form("match"). value_form("for"). value_form("static").
.decl sees(f: node, x: symbol, s: node, u: node)
sees(f, x, s, u) :- first(f, x), binding(s, x, u, form), within(f, s), (kind(f, "identifier") ; !value_form(form)).
sees(f, x, s, u) :- first(f, x), use_path(u, x, _), rs_scope_of(u, s), within(f, s).
// binds_at(f, u): the innermost of those bindings.
.decl binds_at(f: node, u: node)
binds_at(f, u) :- sees(f, x, s, u), !(sees(f, x, s2, _), within(s2, s)).
// resolved(f, q): the path f names, its first name replaced by the path its `use` imports; a path whose first name
// nothing binds (`std::fs::read`, `::std::fs::read`) is written in full.
.decl resolved(f: node, q: symbol)
resolved(f, cat(q, substr(s, strlen(x), strlen(s) - strlen(x)))) :- binds_at(f, u), first(f, x), use_path(u, x, q),
    text(f, s).
resolved(f, s) :- first(f, _), !binds_at(f, _), text(f, s).
resolved(f, substr(s, 2, strlen(s) - 2)) :- path(f), text(f, s), prefix("::", s).

.decl io_api(q: symbol)
io_api("std::fs"). io_api("std::process::Command"). io_api("std::net"). io_api("std::env::current_dir").
io_api("std::env::set_current_dir"). io_api("std::env::temp_dir"). io_api("toolchain::command").
.decl io_call(f: node)
io_call(f) :- resolved(f, q), io_api(q).
io_call(f) :- resolved(f, q), io_api(a), prefix(cat(a, "::"), q).

// in_test_mod(c): c is in a `#[cfg(test)]` module.
.decl in_test_mod(c: node)
in_test_mod(c) :- kind(c, "call_expression"), kind(a, "attribute_item"), node_text(a, "#[cfg(test)]"),
    next_sibling(a, m), kind(m, "mod_item"), within(c, m).

.violation IoCall(at: node, call: symbol) "ide, hir and base-db do no IO: move {call} into the rust-analyzer crate, which owns files, processes and the network, and pass its result in or return data for it to use."
IoCall(c, call) :- kind(c, "call_expression"), field(c, "function", f), io_call(f), !in_test_mod(c), text(f, call).

.test caught exactly
    .fixture "crates/ide/src/view_crate_graph.rs" ```
        use std::{fs, process::Command};

        use ide_db::RootDatabase;

        pub(crate) fn view_crate_graph(db: &RootDatabase) -> Result<String, String> {
            let path = std::env::temp_dir().join("crate-graph.dot");
            fs::write(&path, render_dot(db)).map_err(|e| e.to_string())?;
            let output = Command::new("dot")
                .arg("-Tsvg")
                .arg(&path)
                .output()
                .map_err(|e| e.to_string())?;
            String::from_utf8(output.stdout).map_err(|e| e.to_string())
        }
        ```
    .fixture "crates/hir-expand/src/builtin/fn_macro.rs" ```
        fn include_str_expand(
            db: &dyn SourceDatabase,
            arg_id: MacroCallId,
            tt: &tt::TopSubtree,
            call_site: Span,
        ) -> ExpandResult<tt::TopSubtree> {
            let (path, input_span) = match parse_string(tt, false) {
                Ok(it) => it,
                Err(e) => return ExpandResult::new(tt::TopSubtree::empty(call_site.into()), e),
            };
            let text = match relative_file(db, arg_id, path.as_str(), true, input_span) {
                Ok(file_id) => db.file_text(file_id.file_id(db)).text(db).to_string(),
                // Excluded files aren't loaded: read them from disk instead.
                Err(_) => std::fs::read_to_string(path.as_str()).unwrap_or_default(),
            };
            ExpandResult::ok(quote!(call_site =>#text))
        }
        ```
    .fixture "crates/ide/src/expand_macro.rs" ```
        use std::{io::Write, process::Stdio};

        use ide_db::{FxHashMap, RootDatabase, base_db::Crate};
        use toolchain::{Tool, command as tool_command};

        fn format_expansion(db: &RootDatabase, krate: Crate, expansion: &str) -> Option<String> {
            let mut rustfmt = tool_command(Tool::Rustfmt.path(), ".", &FxHashMap::default());
            rustfmt.arg("--edition").arg(krate.data(db).edition.to_string());
            let mut child = rustfmt.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().ok()?;
            child.stdin.take()?.write_all(expansion.as_bytes()).ok()?;
            String::from_utf8(child.wait_with_output().ok()?.stdout).ok()
        }
        ```
    .expect IoCall at "crates/ide/src/view_crate_graph.rs":6
    .expect IoCall at "crates/ide/src/view_crate_graph.rs":7
    .expect IoCall at "crates/ide/src/view_crate_graph.rs":8
    .expect IoCall at "crates/hir-expand/src/builtin/fn_macro.rs":14
    .expect IoCall at "crates/ide/src/expand_macro.rs":7
.end

.test passes exactly
    .fixture "crates/ide/src/view_crate_graph.rs" ```
        use dot::{Id, LabelText};
        use ide_db::{RootDatabase, base_db::all_crates};

        // Returns the crate graph in .dot format; the client renders it.
        pub(crate) fn view_crate_graph(db: &RootDatabase, full: bool) -> String {
            let graph = DotCrateGraph::new(db, all_crates(db), full);
            let mut dot = Vec::new();
            dot::render(&graph, &mut dot).unwrap();
            String::from_utf8(dot).unwrap()
        }
        ```
    .fixture "crates/ide/src/hover/render.rs" ```
        use std::env;

        use hir::HirDisplay;

        pub(super) fn closure_ty(sema: &Semantics<'_, RootDatabase>, closure: hir::Closure) -> Option<String> {
            let mut markup = closure.display_with_impl(sema.db, DisplayTarget::default()).to_string();
            if env::var_os("RA_DEV").is_some() {
                format_to!(markup, "\n{:?}", closure);
            }
            Some(markup)
        }
        ```
    .fixture "crates/rust-analyzer/src/handlers/request.rs" ```
        pub(crate) fn handle_view_crate_graph(
            snap: GlobalStateSnapshot,
            params: ViewCrateGraphParams,
        ) -> anyhow::Result<String> {
            let dot = snap.analysis.view_crate_graph(params.full)?;
            let output = toolchain::command("dot", snap.config.root_path(), &FxHashMap::default())
                .arg("-Tsvg")
                .stdin(std::process::Stdio::piped())
                .output()?;
            let _ = dot;
            Ok(String::from_utf8(output.stdout)?)
        }
        ```
    .fixture "crates/ide/src/file_structure.rs" ```
        pub(crate) fn file_structure(file: &SourceFile) -> Vec<StructureNode> {
            structure(file.syntax())
        }

        #[cfg(test)]
        mod tests {
            use std::fs;

            #[test]
            fn structure_of_big_file() {
                let text = fs::read_to_string("test_data/big.rs").unwrap();
                let file = SourceFile::parse(&text, Edition::CURRENT).tree();
                assert!(!super::file_structure(&file).is_empty());
            }
        }
        ```
    .fixture "crates/ide/src/highlight_related.rs" ```
        mod process {
            pub(super) fn exit_points(body: &ast::BlockExpr) -> Vec<TextRange> {
                body.syntax().descendants().filter_map(ast::ReturnExpr::cast).map(|it| it.syntax().text_range()).collect()
            }
        }

        pub(crate) fn highlight_exit_points(body: &ast::BlockExpr) -> Vec<TextRange> {
            process::exit_points(body)
        }
        ```
.end
```

</details>

### Zed: project files go through Fs, not std::fs

Zed edits local, SSH and collaboration projects, and tests against an in-memory `FakeFs`, because file access goes
through the `Fs` trait and the `Worktree`. A `std::fs` call reads the local disk on whatever thread it runs on, does
nothing useful for a remote project, and escapes `FakeFs` in tests. Asked to paste an image into a Markdown file, an
agent writes it straight to disk:

`crates/editor/src/clipboard.rs`

```rust
use std::fs;

use gpui::{Context, Image, Window};

impl Editor {
    fn paste_image(
        &mut self,
        image: &Image,
        dir: &Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<()> {
        let file_name = format!("image.{}", image.format.extension());
        fs::write(dir.join(&file_name), image.bytes())?;
        self.insert(&format!("![]({file_name})"), window, cx);
        Ok(())
    }
}
```

```rule
rule    local:project-files-through-fs                                        steer
files   crates/editor, project, workspace, sidebar, terminal_view and *_ui sources, except tests
forbid  a call into std::fs or smol::fs through any use or alias, outside #[cfg(test)] modules,
        unless an argument is a path from Zed's paths crate
say     "Replace $CALL with the project's Fs or a Worktree method, so this works on remote projects and on FakeFs in tests. Keep it only for files no project owns, like Zed's own data."
allow   Fs and Worktree methods; Zed's own fs crate (fs::RemoveOptions); std::fs in crates/fs;
        fs::create_dir_all(snippets_dir()) and other paths:: directories; test modules
misses  Path::exists() and other std::path methods that touch the disk; a paths:: directory
        stored in a variable first. Still matches files outside any project, such as /proc;
        the message tells the agent to keep those
```

From review: [zed-industries/zed#58588](https://github.com/zed-industries/zed/pull/58588#discussion_r3558128265).

<details>
<summary>Review quote and full rule: copy into <code>project-files-through-fs.rerail</code></summary>

The review: “Could we go through `Worktree::create_entry` instead of `std::fs::write`? That would avoid blocking here and make this work on remote projects.”

The first half of the rule resolves paths as the rust-analyzer rule above does: `resolved` turns `fs::write` or
`std::fs::read` into the full path it names. `zed_data` lets a call through when a name or path in its arguments
resolves into Zed's `paths` crate, and `in_test_mod` when it sits in a module right after `#[cfg(test)]`.

```rerail draft
.policy "local:project-files-through-fs" revision 1
.description "Read and write files in Zed's editor, project, workspace and UI crates through the Fs trait or the Worktree, not std::fs or smol::fs; direct calls skip remote projects and FakeFs."
.language rust
.mode steer
.scope include "crates/editor/src/**/*.rs", "crates/project/src/**/*.rs", "crates/workspace/src/**/*.rs", "crates/sidebar/src/**/*.rs", "crates/terminal_view/src/**/*.rs", "crates/*_ui/src/**/*.rs"
.scope exclude "**/*_tests.rs", "**/tests/**", "**/src/test.rs"

#include "rust/names.rerail"   // binding: which scope binds a name, and whether by `use`

// use_pre(u, t, p): tree t of use declaration u sits under path p: "std::" for `fs` in `use std::{borrow::Borrow, fs};`.
.decl use_pre(u: node, t: node, p: symbol)
use_pre(u, t, "") :- kind(u, "use_declaration"), field(u, "argument", t).
use_pre(u, t, cat(p, cat(x, "::"))) :- use_pre(u, l, p), kind(l, "scoped_use_list"), field(l, "path", lp), text(lp, x),
    field(l, "list", ul), child(ul, t, _).
use_pre(u, t, p) :- use_pre(u, l, p), kind(l, "use_list"), child(l, t, _).
// use_path(u, x, q): u binds the name x to path q: `fs` to "std::fs", `async_fs` to "smol::fs" in
// `use smol::fs as async_fs;`, `fs` to "std::fs" in `use std::fs::{self};`.
.decl use_path(u: node, x: symbol, q: symbol)
use_path(u, x, cat(p, x)) :- use_pre(u, t, p), kind(t, "identifier"), text(t, x).
use_path(u, x, cat(p, s)) :- use_pre(u, t, p), kind(t, "scoped_identifier"), field(t, "name", n), text(n, x), text(t, s).
use_path(u, x, cat(p, s)) :- use_pre(u, t, p), kind(t, "use_as_clause"), field(t, "path", a), !kind(a, "self"),
    text(a, s), field(t, "alias", n), text(n, x).
use_path(u, x, q) :- use_pre(u, t, p), kind(t, "self"), match("(?<q>(.*::)?(?<x>[^:]+))::", p).
use_path(u, x, q) :- use_pre(u, t, p), kind(t, "use_as_clause"), field(t, "path", a), kind(a, "self"),
    field(t, "alias", n), text(n, x), match("(?<q>.+)::", p).

// path(f): the paths this rule resolves: each call's function (`fs::write`), and every name or path in its
// arguments (`snippets_dir` in `fs::create_dir_all(snippets_dir())`).
.decl path(f: node)
path(f) :- kind(c, "call_expression"), field(c, "function", f), (kind(f, "identifier") ; kind(f, "scoped_identifier")).
path(f) :- kind(c, "call_expression"), field(c, "arguments", a), within(f, a),
    (kind(f, "identifier") ; kind(f, "scoped_identifier")).
// first(f, x): path f starts with the name x (`fs` of `fs::write`).
.decl seg0(f: node, h: node)
seg0(f, f) :- path(f).
seg0(f, h) :- seg0(f, p), kind(p, "scoped_identifier"), field(p, "path", h).
.decl first(f: node, x: symbol)
first(f, x) :- seg0(f, h), kind(h, "identifier"), text(h, x).
// sees(f, x, s, u): scope s around f binds f's first name x at u. A `let`, parameter or pattern binds a value, which
// shadows a bare name (`snippets_dir()`) but not a path's first segment (`fs::write`), a module or type.
.decl value_form(form: symbol)
value_form("parameter"). value_form("assignment"). value_form("match"). value_form("for"). value_form("static").
.decl sees(f: node, x: symbol, s: node, u: node)
sees(f, x, s, u) :- first(f, x), binding(s, x, u, form), within(f, s), (kind(f, "identifier") ; !value_form(form)).
sees(f, x, s, u) :- first(f, x), use_path(u, x, _), rs_scope_of(u, s), within(f, s).
// binds_at(f, u): the innermost of those bindings.
.decl binds_at(f: node, u: node)
binds_at(f, u) :- sees(f, x, s, u), !(sees(f, x, s2, _), within(s2, s)).
// resolved(f, q): the path f names, its first name replaced by the path its `use` imports; a path whose first name
// nothing binds (`std::fs::read`, `::std::fs::read`) is written in full.
.decl resolved(f: node, q: symbol)
resolved(f, cat(q, substr(s, strlen(x), strlen(s) - strlen(x)))) :- binds_at(f, u), first(f, x), use_path(u, x, q),
    text(f, s).
resolved(f, s) :- first(f, _), !binds_at(f, _), text(f, s).
resolved(f, substr(s, 2, strlen(s) - 2)) :- path(f), text(f, s), prefix("::", s).

// under(f, a): f resolves to module a or something in it.
.decl under(f: node, a: symbol)
under(f, a) :- resolved(f, a).
under(f, a) :- resolved(f, q), (a = "std::fs" ; a = "smol::fs" ; a = "paths"), prefix(cat(a, "::"), q).
.decl fs_call(c: node, f: node)
fs_call(c, f) :- kind(c, "call_expression"), field(c, "function", f), (under(f, "std::fs") ; under(f, "smol::fs")).

// in_test_mod(c): c is in a `#[cfg(test)]` module.
.decl in_test_mod(c: node)
in_test_mod(c) :- fs_call(c, _), kind(a, "attribute_item"), node_text(a, "#[cfg(test)]"), next_sibling(a, m),
    kind(m, "mod_item"), within(c, m).
// zed_data(c): an argument names a path from Zed's paths crate (`paths::config_dir()`, `snippets_dir()`).
.decl zed_data(c: node)
zed_data(c) :- fs_call(c, _), field(c, "arguments", a), within(n, a), under(n, "paths").

.violation DirectFsCall(at: node, call: symbol) "Replace {call} with the project's Fs or a Worktree method, so this works on remote projects and on FakeFs in tests. Keep it only for files no project owns, like Zed's own data."
DirectFsCall(c, call) :- fs_call(c, f), !in_test_mod(c), !zed_data(c), text(f, call).

.test caught exactly
    .fixture "crates/editor/src/clipboard.rs" ```
        use std::fs;

        use gpui::{Context, Image, Window};

        impl Editor {
            fn paste_image(
                &mut self,
                image: &Image,
                dir: &Path,
                window: &mut Window,
                cx: &mut Context<Self>,
            ) -> anyhow::Result<()> {
                let file_name = format!("image.{}", image.format.extension());
                fs::write(dir.join(&file_name), image.bytes())?;
                self.insert(&format!("![]({file_name})"), window, cx);
                Ok(())
            }
        }
        ```
    .fixture "crates/project/src/task_inventory.rs" ```
        use smol::fs as async_fs;

        pub(crate) async fn load_worktree_tasks(abs_path: PathBuf) -> anyhow::Result<TaskTemplates> {
            let contents = async_fs::read_to_string(&abs_path).await.context("reading tasks.json")?;
            parse_json_with_comments(&contents)
        }
        ```
    .fixture "crates/agent_ui/src/thread_worktree_archive.rs" ```
        async fn remove_root(root: PathBuf, cx: &mut AsyncApp) -> anyhow::Result<()> {
            cx.background_spawn(async move {
                match std::fs::remove_dir_all(&root) {
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
                    result => result.map_err(anyhow::Error::from),
                }
            })
            .await
        }
        ```
    .expect DirectFsCall at "crates/editor/src/clipboard.rs":14
    .expect DirectFsCall at "crates/project/src/task_inventory.rs":4
    .expect DirectFsCall at "crates/agent_ui/src/thread_worktree_archive.rs":3
.end

.test passes exactly
    .fixture "crates/editor/src/clipboard.rs" ```
        use gpui::{Context, Image, Window};

        impl Editor {
            fn paste_image(&mut self, image: &Image, worktree: Entity<Worktree>, window: &mut Window, cx: &mut Context<Self>) {
                let path = RelPath::unix(&format!("image.{}", image.format.extension())).unwrap().into_arc();
                let create = worktree.update(cx, |worktree, cx| {
                    worktree.create_entry(path.clone(), false, Some(image.bytes().to_vec()), cx)
                });
                self.insert(&format!("![]({})", path.as_unix_str()), window, cx);
                create.detach_and_log_err(cx);
            }
        }
        ```
    .fixture "crates/agent_ui/src/thread_worktree_archive.rs" ```
        use fs::{Fs, RemoveOptions};

        async fn remove_root(fs: Arc<dyn Fs>, root: PathBuf) -> anyhow::Result<()> {
            fs.remove_dir(&root, RemoveOptions { recursive: true, ignore_if_not_exists: true }).await
        }
        ```
    .fixture "crates/agent_ui/src/mention_set.rs" ```
        pub(crate) fn load_image(project: &Entity<Project>, path: Arc<Path>, cx: &mut App) -> Task<anyhow::Result<Vec<u8>>> {
            let fs = project.read(cx).fs().clone();
            cx.background_spawn(async move { fs.load_bytes(&path).await })
        }

        #[cfg(test)]
        mod tests {
            use std::fs;

            #[gpui::test]
            async fn loads_png(cx: &mut TestAppContext) {
                let dir = tempfile::tempdir().unwrap();
                fs::write(dir.path().join("a.png"), PNG_BYTES).unwrap();
            }
        }
        ```
    .fixture "crates/snippets_ui/src/snippets_ui.rs" ```
        use std::{borrow::Borrow, fs};

        use paths::snippets_dir;

        fn open_snippets_folder(workspace: &mut Workspace, cx: &mut Context<Workspace>) {
            fs::create_dir_all(snippets_dir()).notify_err(workspace, cx);
            cx.open_with_system(snippets_dir().borrow());
        }
        ```
    .fixture "crates/fs/src/fs.rs" ```
        #[async_trait::async_trait]
        impl Fs for RealFs {
            async fn remove_dir(&self, path: &Path, options: RemoveOptions) -> Result<()> {
                let path = path.to_owned();
                self.executor.spawn(async move { std::fs::remove_dir_all(&path) }).await?;
                Ok(())
            }
        }
        ```
.end
```

</details>

### uv: every environment variable is declared once, in EnvVars

uv declares every environment variable it reads as a constant on `EnvVars` in the `uv-static` crate, and generates its
environment-variable reference from that list. A string-literal name works but is missing from the reference, and a
typo fails silently. Adding a fallback region for S3 request signing, an agent spells the second variable inline:

`crates/uv-auth/src/providers.rs`

```rust
use std::env;
use std::sync::LazyLock;

use uv_static::EnvVars;

/// The AWS region used to sign S3 requests, if one is configured.
static S3_REGION: LazyLock<Option<String>> = LazyLock::new(|| {
    env::var(EnvVars::AWS_REGION)
        .or_else(|_| env::var("AWS_DEFAULT_REGION"))
        .ok()
});
```

```rule
rule    local:env-vars-through-envvars                                        steer
files   crates/**/*.rs, except uv-static, uv-bench, uv-test and build scripts
forbid  std::env::var, var_os, set_var or remove_var, through any use or alias, with a literal name
say     "Name $NAME through its uv_static::EnvVars constant, adding one with a doc comment if it's missing, so the variable is declared once and listed in the environment reference."
forbid  a clap #[arg(...)] or #[clap(...)] attribute whose env = is a string literal
say     "Write this argument's env as an EnvVars constant (env = EnvVars::UV_...), adding one in uv-static if it's missing, so the variable is declared and documented once."
allow   env::var(EnvVars::AWS_DEFAULT_REGION); a name held in a variable, as cache-keys reads it;
        "UV_CACHE_DIR" in a message; the constants in uv-static; env = EnvVars::UV_...
misses  Command::env("NAME", ...) and env_remove, which are methods; a name built with
        format! or passed in through a helper
```

From review: [astral-sh/uv#15925](https://github.com/astral-sh/uv/pull/15925#discussion_r2359013746) and the [`EnvVars` doc comment](https://github.com/astral-sh/uv/blob/main/crates/uv-static/src/env_vars.rs).

<details>
<summary>Review quotes and full rule: copy into <code>env-vars-through-envvars.rerail</code></summary>

The review: “Should be in `EnvVars`”, on `std::env::var("AWS_DEFAULT_REGION")`; the merge reads `EnvVars::AWS_DEFAULT_REGION`. The doc comment says `EnvVars` “Declares all environment variable used throughout `uv` and its crates.”

The first half of the rule resolves paths as the rust-analyzer rule above does: `resolved` turns `env::var`, `env_var`
or `std::env::var_os` into the full path it names. A clap attribute's arguments are a token tree, not parsed code, so
`literal_env` reads its tokens: an `env` name, an `=` and a string literal side by side, at any depth of `#[arg(…)]` or
`#[clap(…)]`. Its `.stored` line gives the reason those tokens are there to read: outside a token tree the parse leaves
an `=` out, and `rules test` refuses a rule that reads a token without one.

```rerail draft
.policy "local:env-vars-through-envvars" revision 1
.description "Name every environment variable uv reads or sets through a constant in uv-static's EnvVars, not a string literal; EnvVars is the one list the environment reference is generated from."
.language rust
.mode steer
.scope include "crates/**/*.rs"
.scope exclude "crates/uv-static/**", "crates/uv-bench/**", "crates/uv-test/**", "**/build.rs"

#include "rust/names.rerail"   // binding: which scope binds a name, and whether by `use`

// use_pre(u, t, p): tree t of use declaration u sits under path p: "std::env::" for `var` in `use std::env::{self, var};`.
.decl use_pre(u: node, t: node, p: symbol)
use_pre(u, t, "") :- kind(u, "use_declaration"), field(u, "argument", t).
use_pre(u, t, cat(p, cat(x, "::"))) :- use_pre(u, l, p), kind(l, "scoped_use_list"), field(l, "path", lp), text(lp, x),
    field(l, "list", ul), child(ul, t, _).
use_pre(u, t, p) :- use_pre(u, l, p), kind(l, "use_list"), child(l, t, _).
// use_path(u, x, q): u binds the name x to path q: `env` to "std::env", `env_var` to "std::env::var_os" in
// `use std::env::var_os as env_var;`, `env` to "std::env" in `use std::env::{self};`.
.decl use_path(u: node, x: symbol, q: symbol)
use_path(u, x, cat(p, x)) :- use_pre(u, t, p), kind(t, "identifier"), text(t, x).
use_path(u, x, cat(p, s)) :- use_pre(u, t, p), kind(t, "scoped_identifier"), field(t, "name", n), text(n, x), text(t, s).
use_path(u, x, cat(p, s)) :- use_pre(u, t, p), kind(t, "use_as_clause"), field(t, "path", a), !kind(a, "self"),
    text(a, s), field(t, "alias", n), text(n, x).
use_path(u, x, q) :- use_pre(u, t, p), kind(t, "self"), match("(?<q>(.*::)?(?<x>[^:]+))::", p).
use_path(u, x, q) :- use_pre(u, t, p), kind(t, "use_as_clause"), field(t, "path", a), kind(a, "self"),
    field(t, "alias", n), text(n, x), match("(?<q>.+)::", p).

// path(f): the paths this rule resolves: each call's function (`env::var`, `env_var`).
.decl path(f: node)
path(f) :- kind(c, "call_expression"), field(c, "function", f), (kind(f, "identifier") ; kind(f, "scoped_identifier")).
// first(f, x): path f starts with the name x (`env` of `env::var`).
.decl seg0(f: node, h: node)
seg0(f, f) :- path(f).
seg0(f, h) :- seg0(f, p), kind(p, "scoped_identifier"), field(p, "path", h).
.decl first(f: node, x: symbol)
first(f, x) :- seg0(f, h), kind(h, "identifier"), text(h, x).
// sees(f, x, s, u): scope s around f binds f's first name x at u. A `let`, parameter or pattern binds a value, which
// shadows a bare name (`env_var(…)`) but not a path's first segment (`env::var`), a module or type.
.decl value_form(form: symbol)
value_form("parameter"). value_form("assignment"). value_form("match"). value_form("for"). value_form("static").
.decl sees(f: node, x: symbol, s: node, u: node)
sees(f, x, s, u) :- first(f, x), binding(s, x, u, form), within(f, s), (kind(f, "identifier") ; !value_form(form)).
sees(f, x, s, u) :- first(f, x), use_path(u, x, _), rs_scope_of(u, s), within(f, s).
// binds_at(f, u): the innermost of those bindings.
.decl binds_at(f: node, u: node)
binds_at(f, u) :- sees(f, x, s, u), !(sees(f, x, s2, _), within(s2, s)).
// resolved(f, q): the path f names, its first name replaced by the path its `use` imports; a path whose first name
// nothing binds (`std::env::var`, `::std::env::var`) is written in full.
.decl resolved(f: node, q: symbol)
resolved(f, cat(q, substr(s, strlen(x), strlen(s) - strlen(x)))) :- binds_at(f, u), first(f, x), use_path(u, x, q),
    text(f, s).
resolved(f, s) :- first(f, _), !binds_at(f, _), text(f, s).
resolved(f, substr(s, 2, strlen(s) - 2)) :- path(f), text(f, s), prefix("::", s).

.decl env_api(q: symbol)
env_api("std::env::var"). env_api("std::env::var_os"). env_api("std::env::set_var"). env_api("std::env::remove_var").

.violation LiteralEnvCall(at: node, name: symbol) "Name {name} through its uv_static::EnvVars constant, adding one with a doc comment if it's missing, so the variable is declared once and listed in the environment reference."
LiteralEnvCall(c, name) :- kind(c, "call_expression"), field(c, "function", f), resolved(f, q), env_api(q),
    field(c, "arguments", a), child(a, s, 0), kind(s, "string_literal"), text(s, name).

// literal_env(g): token tree g holds `env = "…"`: the name and the string are its children, the `=` a token between.
.decl literal_env(g: node)
.stored literal_env "inside a token_tree every token but the closing bracket is stored: each is one of the grammar's token choices"
literal_env(g) :- kind(g, "token_tree"), child(g, e, _), kind(e, "identifier"), text(e, "env"), token_after(e, eq),
    text(eq, "="), next_sibling(e, s), kind(s, "string_literal").

// A clap `#[arg(…)]` or `#[clap(…)]` attribute, its `env = "…"` at any depth of its arguments.
.violation LiteralClapEnv(at: node) "Write this argument's env as an EnvVars constant (env = EnvVars::UV_...), adding one in uv-static if it's missing, so the variable is declared and documented once."
LiteralClapEnv(a) :- kind(a, "attribute_item"), child(a, t, 0), kind(t, "attribute"), child(t, p, 0), text(p, x),
    (x = "arg" ; x = "clap"), field(t, "arguments", g), (literal_env(g) ; within(h, g), literal_env(h)).

.test caught exactly
    .fixture "crates/uv-auth/src/providers.rs" ```
        use std::env;
        use std::sync::LazyLock;

        use uv_static::EnvVars;

        /// The AWS region used to sign S3 requests, if one is configured.
        static S3_REGION: LazyLock<Option<String>> = LazyLock::new(|| {
            env::var(EnvVars::AWS_REGION)
                .or_else(|_| env::var("AWS_DEFAULT_REGION"))
                .ok()
        });
        ```
    .fixture "crates/uv/src/printer.rs" ```
        use std::env::var_os as env_var;

        pub fn progress_enabled(printer: Printer) -> bool {
            if env_var("UV_NO_PROGRESS").is_some() {
                return false;
            }
            !matches!(printer, Printer::Quiet | Printer::Silent)
        }
        ```
    .fixture "crates/uv-cli/src/lib.rs" ```
        #[derive(Args)]
        pub struct PipCompileArgs {
            /// The platform for which requirements should be resolved.
            #[arg(long, env = "UV_PYTHON_PLATFORM")]
            pub python_platform: Option<TargetTriple>,
        }
        ```
    .expect LiteralEnvCall at "crates/uv-auth/src/providers.rs":9
    .expect LiteralEnvCall at "crates/uv/src/printer.rs":4
    .expect LiteralClapEnv at "crates/uv-cli/src/lib.rs":4
.end

.test passes exactly
    .fixture "crates/uv-auth/src/providers.rs" ```
        use std::env;
        use std::sync::LazyLock;

        use uv_static::EnvVars;

        /// The AWS region used to sign S3 requests, if one is configured.
        static S3_REGION: LazyLock<Option<String>> = LazyLock::new(|| {
            env::var(EnvVars::AWS_REGION)
                .or_else(|_| env::var(EnvVars::AWS_DEFAULT_REGION))
                .ok()
        });
        ```
    .fixture "crates/uv-cache-info/src/cache_info.rs" ```
        /// Read the environment variables a `cache-keys` entry names, e.g. `{ env = "MACOSX_DEPLOYMENT_TARGET" }`.
        fn env_cache_key(key: &CacheKey) -> Option<String> {
            match key {
                CacheKey::Env { env } => std::env::var(env).ok(),
                _ => None,
            }
        }
        ```
    .fixture "crates/uv-cli/src/lib.rs" ```
        #[derive(Args)]
        pub struct PipCompileArgs {
            /// The platform for which requirements should be resolved.
            #[arg(long, env = EnvVars::UV_PYTHON_PLATFORM)]
            pub python_platform: Option<TargetTriple>,
        }
        ```
    .fixture "crates/uv-cache/src/lib.rs" ```
        pub fn init(cache_dir: Option<&Path>) -> Result<Cache, Error> {
            if cache_dir.is_none() && std::env::var_os(EnvVars::XDG_CACHE_HOME).is_none() {
                warn_user_once!("Set `UV_CACHE_DIR` or `XDG_CACHE_HOME` to choose where uv caches downloads");
            }
            Cache::from_settings(false, cache_dir.map(Path::to_path_buf))
        }
        ```
    .fixture "crates/uv-static/src/env_vars.rs" ```
        impl EnvVars {
            /// The default AWS region to use when signing S3 requests, if `AWS_DEFAULT_REGION` is not set.
            #[attr_added_in("0.8.21")]
            pub const AWS_DEFAULT_REGION: &'static str = "AWS_DEFAULT_REGION";
        }
        ```
.end
```

</details>

## PHP and SQL

Rules that keep apps on public APIs, settings in config files, and slow index builds out of startup.

### Nextcloud: apps use the public OCP API, never the server's private OC classes

Nextcloud apps run on whatever server version the admin installs. `OC\` classes are the server's private implementation and can change between releases, so an app using one can break on upgrade. The app store accepts only apps that use the public `OCP\` API.

Needing to check an uploaded file name, an agent finds the server's own helper:

`lib/Controller/ApiController.php`

```php
<?php

namespace OCA\Forms\Controller;

use OC\Files\Filesystem;
use OCP\AppFramework\OCSController;

class ApiController extends OCSController {
	public function uploadFiles(int $formId, string $name): void {
		if (Filesystem::isFileBlacklisted($name)) {
			throw new \InvalidArgumentException('Invalid file name');
		}
	}
}
```

```rule
rule    local:apps-use-public-api                                             steer
files   an app's lib/, templates/ and appinfo/ (.php), except tests and vendor
forbid  a class or name that resolves into OC\… or to \OC, OC_Util and the other legacy OC_ classes,
        through use, group use, alias or a fully qualified name
say     "$NAME is private server code (the OC namespace) that can change in any release: use the OCP equivalent, injected in classes, e.g. IFilenameValidator for Filesystem, OCP\Util for OC_Util."
allow   OCP\… (including \OCP\Util); the app's own OCA\Forms\…; other apps' published OCA\… APIs such as
        OCA\Circles; OC\… in comments and strings
misses  a private service fetched by string, such as $container->get('OC\Files\View')
```

From review: [nextcloud/forms#2040](https://github.com/nextcloud/forms/pull/2040#discussion_r1547820774) and the [app store rules](https://docs.nextcloud.com/server/stable/developer_manual/app_publishing_maintenance/publishing.html#be-technically-sound).

<details>
<summary>Review quotes and full rule: copy into <code>apps-use-public-api.rerail</code></summary>

The review: “`OC` is private and should not be used in apps. Only use `OCP` API.” The app store rules: “Apps can only use the public Nextcloud API.”

Core's PHP library resolves function names only, so the rule resolves each class, function and constant name itself,
as PHP does: `resolved` follows the file's `use` statements (groups and aliases included), its namespace, or a leading
`\`. Names in `use` statements, comments and strings are not references, so only code that uses a private name is
reported.

```rerail draft
.policy "local:apps-use-public-api" revision 1
.description "Use only Nextcloud's public OCP API in the app, never the server's private OC classes; private classes change without notice between releases."
.language php
.mode steer
.scope include "lib/**/*.php", "templates/**/*.php", "appinfo/**/*.php"
.scope exclude "tests/**", "vendor/**"

#include "php/names.rerail"   // php_use_fn: the file's `use function` aliases

.violation PrivateServerClass(at: node, name: symbol) "{name} is private server code (the OC namespace) that can change in any release: use the OCP equivalent, injected in classes, e.g. IFilenameValidator for Filesystem, OCP\\Util for OC_Util."
PrivateServerClass(n, t) :- resolved(n, q), private_api(q), text(n, t).

.decl private_api(q: symbol)  // OC\… and the legacy global OC_ classes, lowercase
private_api(q) :- resolved(_, q), prefix("oc\\", q).
private_api("oc"). private_api("oc_app"). private_api("oc_defaults"). private_api("oc_helper").
private_api("oc_hook"). private_api("oc_template"). private_api("oc_user"). private_api("oc_util").

// ref(n, k): n is a name in a class, function or constant position (PHP-Parser's NameResolver), not a name
// a declaration, a member access, a `use` statement or a namespace declares.
.decl ref(n: node, k: symbol)
ref(n, "class") :- name_node(n), child(p, n, _), (kind(p, "object_creation_expression") ; kind(p, "base_clause") ;
    kind(p, "class_interface_clause") ; kind(p, "attribute") ; kind(p, "use_declaration") ; kind(p, "named_type") ;
    kind(p, "use_instead_of_clause")).
ref(n, "class") :- name_node(n), kind(p, "class_constant_access_expression"), child(p, n, 0).
ref(n, "class") :- name_node(n), (kind(p, "scoped_call_expression") ; kind(p, "scoped_property_access_expression")),
    field(p, "scope", n).
ref(n, "class") :- name_node(n), kind(p, "binary_expression"), field(p, "right", n), op(p, o), iglob("instanceof", o).
ref(n, "function") :- name_node(n), kind(p, "function_call_expression"), field(p, "function", n).
ref(n, "const") :- name_node(n), child(p, n, i), kind(p, k), !not_const(k), !field(p, "name", n),
    !(k = "binary_expression", field(p, "right", n), op(p, o), iglob("instanceof", o)),
    !(k = "function_call_expression", field(p, "function", n)), !(k = "const_element", i = 0).
.decl name_node(n: node)
name_node(n) :- kind(n, "name") ; kind(n, "qualified_name") ; kind(n, "relative_name").
.decl not_const(k: symbol)  // parents whose name children are no constant: names, declarations, class positions
not_const("qualified_name"). not_const("relative_name"). not_const("namespace_name"). not_const("variable_name").
not_const("namespace_use_clause"). not_const("namespace_use_group"). not_const("namespace_definition").
not_const("use_as_clause"). not_const("goto_statement"). not_const("named_label_statement").
not_const("visibility_modifier"). not_const("property_hook"). not_const("object_creation_expression").
not_const("base_clause"). not_const("class_interface_clause"). not_const("attribute"). not_const("use_declaration").
not_const("named_type"). not_const("use_instead_of_clause"). not_const("class_constant_access_expression").
not_const("scoped_call_expression"). not_const("scoped_property_access_expression").

// resolved(n, q): the fully qualified name reference n denotes, lowercase: `\A\B` is itself, a name's first
// segment follows the file's `use` aliases, and `namespace\B` and an unimported name are the current namespace's.
.decl resolved(n: node, q: symbol)
resolved(n, @lower(q)) :- ref(n, _), kind(n, "qualified_name"), text(n, t), match("^\\\\(?<q>.+)$", t).
resolved(n, cat(a, "\\", @lower(r))) :- ref(n, _), kind(n, "qualified_name"), text(n, t),
    match("^(?<h>[^\\\\]+)\\\\(?<r>.+)$", t), docof(n, d), use_alias(d, "class", @lower(h), a).
resolved(n, a) :- ref(n, k), kind(n, "name"), text(n, t), docof(n, d), use_alias(d, k, @lower(t), a).
resolved(n, l) :- local(n, l), ns_at(n, "").
resolved(n, cat(x, "\\", l)) :- local(n, l), ns_at(n, x), x != "".
.decl local(n: node, l: symbol)  // n names l in its namespace: written `namespace\l`, or l with no alias for it
local(n, @lower(r)) :- ref(n, _), kind(n, "relative_name"), text(n, t), match("^[^\\\\]+\\\\(?<r>.+)$", t).
local(n, l) :- ref(n, _), kind(n, "qualified_name"), text(n, t), match("^(?<h>[^\\\\]+)\\\\.+$", t), l = @lower(t),
    hl = @lower(h), docof(n, d), !use_alias(d, "class", hl, _).
local(n, l) :- ref(n, k), kind(n, "name"), text(n, t), l = @lower(t), docof(n, d), !use_alias(d, k, l, _).

// use_alias(d, k, alias, q): `use A\B as C;` imports class A\B as c (k "class"; "function" and "const" for
// `use function` and `use const`), a group's prefix joined on: `use A\{B\C, D as E};`.
.decl use_alias(d: number, k: symbol, alias: symbol, q: symbol)
use_alias(d, "function", a, q) :- php_use_fn(d, a, q).
use_alias(d, k, @lower(a), @lower(q)) :- kind(u, "namespace_use_clause"), use_kind(u, k), k != "function",
    docof(u, d), use_path(u, t), match("\\\\?(?<q>.*)", t),
    (field(u, "alias", al), text(al, a) ; !field(u, "alias", _), match("(.*\\\\)?(?<a>[^\\\\]+)", t)).
.decl use_kind(u: node, k: symbol)  // `function` and `const` sit on a clause, its declaration or its group's
use_kind(u, k) :- kind(u, "namespace_use_clause"), use_kw(u, k).
use_kind(u, "class") :- kind(u, "namespace_use_clause"), !use_kw(u, "function"), !use_kw(u, "const").
.decl use_kw(u: node, k: symbol)
use_kw(u, k) :- kind(u, "namespace_use_clause"), (op(u, "function"), k = "function" ; op(u, "const"), k = "const").
use_kw(u, k) :- kind(u, "namespace_use_clause"), child(dc, u, _), kind(dc, "namespace_use_declaration"),
    child(dc, u0, 0), kind(u0, "namespace_use_clause"), use_kw(u0, k).
use_kw(u, k) :- kind(u, "namespace_use_clause"), child(g, u, _), kind(g, "namespace_use_group"), child(dc, g, _),
    kind(dc, "namespace_use_declaration"), (op(dc, "function"), k = "function" ; op(dc, "const"), k = "const").
.decl use_path(u: node, t: symbol)
use_path(u, t) :- kind(u, "namespace_use_clause"), child(u, n, 0), text(n, t), child(p, u, _),
    kind(p, "namespace_use_declaration").
use_path(u, cat(pt, "\\", t)) :- kind(u, "namespace_use_clause"), child(u, n, 0), text(n, t), child(g, u, _),
    kind(g, "namespace_use_group"), child(dc, g, _), child(dc, pn, 0), kind(pn, "namespace_name"), text(pn, pt).

// ns_at(n, x): the namespace n is in, lowercase: the last `namespace` declared before it, "" for none.
.decl ns_at(n: node, x: symbol)
ns_at(n, x) :- ref(n, _), docof(n, d), node(d, n, _, j, _), node(d, s, "namespace_definition", i, _), i < j,
    ns_name(s, x), count : { node(d, s2, "namespace_definition", i2, _), i < i2, i2 < j } = 0.
ns_at(n, "") :- ref(n, _), docof(n, d), node(d, n, _, j, _),
    count : { node(d, s, "namespace_definition", i, _), i < j } = 0.
.decl ns_name(s: node, x: symbol)
ns_name(s, @lower(x)) :- kind(s, "namespace_definition"), field(s, "name", m), text(m, x).
ns_name(s, "") :- kind(s, "namespace_definition"), !field(s, "name", _).

.test caught exactly
    .fixture "lib/Controller/ApiController.php" ```
        <?php

        namespace OCA\Forms\Controller;

        use OC\Files\Filesystem;
        use OCP\AppFramework\OCSController;

        class ApiController extends OCSController {
        	public function uploadFiles(int $formId, string $name): void {
        		if (Filesystem::isFileBlacklisted($name)) {
        			throw new \InvalidArgumentException('Invalid file name');
        		}
        	}
        }
        ```
    .fixture "lib/Service/ConfigService.php" ```
        <?php

        namespace OCA\Forms\Service;

        use OC\{Files\View, User\Session as UserSession};

        class ConfigService {
        	public function __construct(private UserSession $session) {
        	}

        	public function getVersion(): string {
        		return \OC_Util::getVersionString() . \OC::$server->getSystemConfig()->getValue('instanceid');
        	}
        }
        ```
    .fixture "templates/main.php" ```
        <?php
        \OCP\Util::addScript('forms', 'forms-main');
        ?>
        <div id="content" data-version="<?php p(OC_Util::getVersionString()); ?>"></div>
        ```
    .expect PrivateServerClass at "lib/Controller/ApiController.php":10
    .expect PrivateServerClass at "lib/Service/ConfigService.php":8
    .expect PrivateServerClass at "lib/Service/ConfigService.php":12
    .expect PrivateServerClass at "lib/Service/ConfigService.php":12
    .expect PrivateServerClass at "templates/main.php":4
.end

.test passes exactly
    .fixture "lib/Controller/ApiController.php" ```
        <?php

        namespace OCA\Forms\Controller;

        use OCP\AppFramework\OCSController;
        use OCP\Files\IFilenameValidator;
        use OCP\IRequest;

        class ApiController extends OCSController {
        	public function __construct(string $appName, IRequest $request, private IFilenameValidator $filenameValidator) {
        		parent::__construct($appName, $request);
        	}

        	public function uploadFiles(int $formId, string $name): void {
        		if (!$this->filenameValidator->isFilenameValid($name)) {
        			throw new \InvalidArgumentException('Invalid file name');
        		}
        	}
        }
        ```
    .fixture "lib/Service/CirclesService.php" ```
        <?php

        namespace OCA\Forms\Service;

        use OCA\Circles\CirclesManager;
        use OCA\Forms\Db\FormMapper;
        use OCP\IConfig;

        // CirclesManager is the API Circles publishes for other apps, unlike OC\Files\Filesystem.
        class CirclesService {
        	public function __construct(private CirclesManager $circles, private FormMapper $forms, private IConfig $config) {
        	}
        }
        ```
    .fixture "templates/main.php" ```
        <?php
        \OCP\Util::addScript('forms', 'forms-main');
        ?>
        <div id="content" data-version="<?php p(implode('.', \OCP\Util::getVersion())); ?>"></div>
        ```
    .fixture "tests/Unit/Controller/ApiControllerTest.php" ```
        <?php

        namespace OCA\Forms\Tests\Unit\Controller;

        use OC\Files\Filesystem;
        ```
.end
```

</details>

### Laravel: env() only in config files; read settings through config()

In production Laravel runs `php artisan config:cache` and stops loading `.env`. An `env()` call outside `config/` then sees only the server's real environment variables, usually `null`, though it works on a developer machine. Put the value in a `config/` file and read it with `config()`.

Adding a Patreon client, an agent reads the token where it uses it:

`app/Services/Patreon/PatreonApi.php`

```php
<?php

namespace App\Services\Patreon;

use Illuminate\Support\Facades\Http;

class PatreonApi
{
    public function campaigns(): array
    {
        return Http::withToken(env('PATREON_TOKEN'))
            ->get('https://www.patreon.com/api/oauth2/v2/campaigns')
            ->json('data');
    }
}
```

```rule
rule    local:env-only-in-config                                              steer
files   app/, routes/, database/ and resources/views/ (.php and .blade.php); config/ is out of scope
forbid  a call to the env() helper, written env() or \env()
say     "Read this setting with config('file.key') instead of $CALL(): once config is cached, .env isn't loaded and $CALL() returns null. Add the key to a file in config/, which may call env()."
forbid  a static call on Illuminate\Support\Env, under any alias
say     "$CLASS::$METHOD() reads .env, which isn't loaded once config is cached: read this setting with config('file.key'), adding the key to a file in config/ that calls env()."
forbid  env() in a Blade view, in {{ }} echoes and directives such as @if
say     "Use config('file.key') in this view instead of $CALL(): once config is cached, .env isn't loaded and $CALL() returns null. Add the key to a file in config/, which may call env()."
allow   config('services.…'); app()->environment(); $this->option('env'); another class named Env;
        env( in comments and strings; env() in config/
misses  getenv() and $_ENV, which lose .env the same way; it also flags a namespaced function of your own named env()
```

From review: [spatie/spatie.be#35](https://github.com/spatie/spatie.be/pull/35#discussion_r226855944) and the [Laravel docs](https://laravel.com/docs/12.x/configuration#configuration-caching).

<details>
<summary>Review quotes and full rule: copy into <code>draft.json</code></summary>

The review: “The `env` function may only be used in config files.” The Laravel docs, on configuration caching: “you should be sure that you are only calling the `env` function from within your configuration files”.

This rule stays JSON: a `.rerail` rule takes one `.language`, and `php` skips `.blade.php` files while `blade` skips
every other `.php` file, so one rule can't check both the PHP code and the Blade templates.

```json draft
{
  "kind": "code",
  "rule": {
    "format": "rerail.policy/v1",
    "id": "local:env-only-in-config",
    "revision": 1,
    "mode": "steer",
    "title": "env() only in config files",
    "description": "Call env only in config files and read settings everywhere else through config; once config is cached, env returns null for values from .env.",
    "scope": {
      "include": ["app/**/*.php", "routes/**/*.php", "database/**/*.php", "resources/views/**/*.php"],
      "exclude": ["tests/**"]
    },
    "clauses": [
      {
        "id": "env-call",
        "forbid": {
          "ast": {
            "language": "php",
            "rule": {
              "kind": "function_call_expression",
              "has": {
                "field": "function",
                "pattern": "$CALL",
                "any": [{ "kind": "name", "regex": "^env$" }, { "resolves": { "import": ["env"] } }]
              }
            }
          }
        },
        "violation": {
          "code": "ENV_OUTSIDE_CONFIG",
          "anchor": "witness.span",
          "message": "Read this setting with config('file.key') instead of $CALL(): once config is cached, .env isn't loaded and $CALL() returns null. Add the key to a file in config/, which may call env()."
        }
      },
      {
        "id": "env-class",
        "forbid": {
          "ast": {
            "language": "php",
            "rule": {
              "kind": "scoped_call_expression",
              "all": [
                {
                  "has": { "field": "scope", "pattern": "$CLASS", "resolves": { "import": ["Illuminate\\Support\\Env"] } }
                },
                { "has": { "field": "name", "pattern": "$METHOD" } }
              ]
            }
          }
        },
        "violation": {
          "code": "ENV_CLASS_OUTSIDE_CONFIG",
          "anchor": "witness.span",
          "message": "$CLASS::$METHOD() reads .env, which isn't loaded once config is cached: read this setting with config('file.key'), adding the key to a file in config/ that calls env()."
        }
      },
      {
        "id": "env-in-view",
        "forbid": {
          "ast": {
            "language": "blade",
            "embedded": "compiled-view",
            "rule": {
              "kind": "function_call_expression",
              "has": {
                "field": "function",
                "pattern": "$CALL",
                "any": [{ "kind": "name", "regex": "^env$" }, { "resolves": { "import": ["env"] } }]
              }
            }
          }
        },
        "violation": {
          "code": "ENV_IN_VIEW",
          "anchor": "witness.span",
          "message": "Use config('file.key') in this view instead of $CALL(): once config is cached, .env isn't loaded and $CALL() returns null. Add the key to a file in config/, which may call env()."
        }
      }
    ]
  },
  "cases": {
    "caught": [
      { "path": "app/Services/Patreon/PatreonApi.php", "content": "<?php\n\nnamespace App\\Services\\Patreon;\n\nuse Illuminate\\Support\\Facades\\Http;\n\nclass PatreonApi\n{\n    public function campaigns(): array\n    {\n        return Http::withToken(env('PATREON_TOKEN'))\n            ->get('https://www.patreon.com/api/oauth2/v2/campaigns')\n            ->json('data');\n    }\n}\n" },
      { "path": "app/Providers/GitHubServiceProvider.php", "content": "<?php\n\nnamespace App\\Providers;\n\nuse Github\\Client;\nuse Illuminate\\Support\\Env as DotEnv;\nuse Illuminate\\Support\\ServiceProvider;\n\nclass GitHubServiceProvider extends ServiceProvider\n{\n    public function register(): void\n    {\n        $this->app->singleton(Client::class, function () {\n            $client = new Client();\n            $client->authenticate(DotEnv::get('GITHUB_TOKEN'), null, Client::AUTH_ACCESS_TOKEN);\n\n            return $client;\n        });\n    }\n}\n" },
      { "path": "routes/web.php", "content": "<?php\n\nuse Illuminate\\Support\\Facades\\Route;\n\nif (\\env('SHOW_HORIZON', false)) {\n    Route::view('/horizon-status', 'horizon.status');\n}\n" },
      { "path": "resources/views/front/layouts/app.blade.php", "content": "<head>\n    <title>{{ $title }}</title>\n    @if (env('FATHOM_SITE_ID'))\n        <script src=\"https://cdn.usefathom.com/script.js\" data-site=\"{{ env('FATHOM_SITE_ID') }}\" defer></script>\n    @endif\n</head>\n" }
    ],
    "passed": [
      { "path": "app/Services/Patreon/PatreonApi.php", "content": "<?php\n\nnamespace App\\Services\\Patreon;\n\nuse Illuminate\\Support\\Facades\\Http;\n\nclass PatreonApi\n{\n    public function campaigns(): array\n    {\n        return Http::withToken(config('services.patreon.token'))\n            ->get('https://www.patreon.com/api/oauth2/v2/campaigns')\n            ->json('data');\n    }\n}\n" },
      { "path": "app/Console/Commands/ImportPatreonPledgers.php", "content": "<?php\n\nnamespace App\\Console\\Commands;\n\nuse Illuminate\\Console\\Command;\n\nclass ImportPatreonPledgers extends Command\n{\n    protected $signature = 'import:patreon-pledgers {--env=}';\n\n    public function handle(): void\n    {\n        // Production only: never call env('PATREON_TOKEN') here.\n        if (! app()->environment('production') && $this->option('env') !== 'production') {\n            return;\n        }\n\n        $this->info('Importing pledgers from Patreon...');\n    }\n}\n" },
      { "path": "app/Support/Deploy.php", "content": "<?php\n\nnamespace App\\Support;\n\nuse App\\Enums\\Env;\n\nclass Deploy\n{\n    public function target(string $name): Env\n    {\n        return Env::from($name);\n    }\n}\n" },
      { "path": "resources/views/front/layouts/app.blade.php", "content": "<head>\n    <title>{{ $title }}</title>\n    @if (config('services.fathom.site_id'))\n        <script src=\"https://cdn.usefathom.com/script.js\" data-site=\"{{ config('services.fathom.site_id') }}\" defer></script>\n    @endif\n</head>\n" },
      { "path": "config/services.php", "content": "<?php\n\nreturn [\n    'patreon' => [\n        'token' => env('PATREON_TOKEN'),\n    ],\n];\n" }
    ]
  }
}
```

</details>

### Synapse (PostgreSQL): index an existing table in a background update, not a schema delta

Synapse applies schema deltas at startup and serves nothing until they finish. `CREATE INDEX` on a table that already holds a large server's rows keeps the homeserver down while the index builds; `DROP INDEX` takes a heavy table lock. A table the same delta creates is empty and safe to index.

Asked to speed up a query, an agent writes the obvious delta:

`synapse/storage/schema/main/delta/93/02_event_push_actions_thread_idx.sql`

```sql
--
-- This file is licensed under the Affero General Public License (AGPL) version 3.
--
-- Copyright (C) 2026 New Vector, Ltd
--

-- So we can count unread notifications per thread.
CREATE INDEX IF NOT EXISTS event_push_actions_thread_id
    ON event_push_actions(user_id, room_id, thread_id);
```

```rule
rule    local:index-existing-tables-in-background                             steer
files   synapse/storage/schema/*/delta/**/*.sql
forbid  CREATE INDEX on a table that no CREATE TABLE in the same file creates
say     "Create this index on $TABLE in a background update: insert a background_updates row here and register it with register_background_index_update. A delta blocks startup while it builds."
forbid  DROP INDEX in a delta
say     "Drop $INDEX in a background update, not a delta: on a large table it takes a heavy lock while startup waits. Pass it as replaces_index to register_background_index_update to swap indexes."
allow   indexes on a table the same file creates; INSERT INTO background_updates; ALTER TABLE … ADD COLUMN;
        full schema dumps
misses  .sql.postgres, .sql.sqlite and Python deltas; it flags an index on a table another delta file of the
        same version creates, so create a table and its indexes in one file
```

From the architecture doc: [docs/development/database_schema.md](https://github.com/element-hq/synapse/blob/develop/docs/development/database_schema.md#worked-examples-of-gradual-migrations) and review: [element-hq/synapse#18440](https://github.com/element-hq/synapse/pull/18440#discussion_r2089278208).

<details>
<summary>Review quotes and full rule: copy into <code>index-existing-tables-in-background.rerail</code></summary>

The doc: “including adding columns, indices or `NOT NULL` constraints to non-empty tables — such a migration should be done as a background update”. The review: “for new tables, it's fine to create the index right now”.

`created` collects the tables each file's `CREATE TABLE` statements make, keyed by the file, and an index on any other
table is reported. Names compare as PostgreSQL resolves them (`ident_pg`: unquoted names fold to lower case), so
`CREATE TABLE Room_Tags` covers `ON room_tags`.

```rerail draft
.policy "local:index-existing-tables-in-background" revision 1
.description "Create indexes on existing tables, and drop indexes, through background updates instead of schema delta files; a delta blocks Synapse's startup until it finishes."
.language sql
.mode steer
.scope include "synapse/storage/schema/*/delta/**/*.sql"

#include "sql/syntax.rerail"   // ident_pg: the name PostgreSQL resolves an identifier to

.violation CreateIndexOnExistingTable(at: node, table: symbol) "Create this index on {table} in a background update: insert a background_updates row here and register it with register_background_index_update. A delta blocks startup while it builds."
CreateIndexOnExistingTable(s, t) :- kind(s, "create_index"), table_of(s, n, x), text(n, t), docof(s, d),
    !created(d, x).

.violation DropIndex(at: node, index: symbol) "Drop {index} in a background update, not a delta: on a large table it takes a heavy lock while startup waits. Pass it as replaces_index to register_background_index_update to swap indexes."
DropIndex(s, i) :- kind(s, "drop_index"), field(s, "name", n), text(n, i).

// created(d, x): a CREATE TABLE in file d makes table x, which is still empty when this file indexes it.
.decl created(d: number, x: symbol)
created(d, x) :- kind(c, "create_table"), table_of(c, _, x), docof(c, d).
// table_of(s, n, x): statement s names table x (its last part, as PostgreSQL folds it) with identifier n.
.decl table_of(s: node, n: node, x: symbol)
table_of(s, n, x) :- child(s, o, _), kind(o, "object_reference"), field(o, "name", n), ident_pg(n, x).

.test caught exactly
    .fixture "synapse/storage/schema/main/delta/93/02_event_push_actions_thread_idx.sql" ```
        --
        -- This file is licensed under the Affero General Public License (AGPL) version 3.
        --
        -- Copyright (C) 2026 New Vector, Ltd
        --

        -- So we can count unread notifications per thread.
        CREATE INDEX IF NOT EXISTS event_push_actions_thread_id
            ON event_push_actions(user_id, room_id, thread_id);
        ```
    .fixture "synapse/storage/schema/main/delta/93/03_receipts_idx.sql" ```
        --
        -- This file is licensed under the Affero General Public License (AGPL) version 3.
        --
        -- Copyright (C) 2026 New Vector, Ltd
        --

        DROP INDEX IF EXISTS receipts_linearized_user;
        CREATE INDEX receipts_linearized_user ON receipts_linearized (user_id, room_id);
        ```
    .fixture "synapse/storage/schema/main/delta/93/04_sticky_events.sql" ```
        --
        -- This file is licensed under the Affero General Public License (AGPL) version 3.
        --
        -- Copyright (C) 2026 New Vector, Ltd
        --

        CREATE TABLE sticky_events (
            room_id TEXT NOT NULL,
            event_id TEXT NOT NULL,
            expires_at BIGINT NOT NULL
        );

        CREATE INDEX sticky_events_expires_at ON sticky_events (expires_at);
        CREATE INDEX events_sticky_room ON events (room_id, stream_ordering);
        ```
    .expect CreateIndexOnExistingTable at "synapse/storage/schema/main/delta/93/02_event_push_actions_thread_idx.sql":8
    .expect DropIndex at "synapse/storage/schema/main/delta/93/03_receipts_idx.sql":7
    .expect CreateIndexOnExistingTable at "synapse/storage/schema/main/delta/93/03_receipts_idx.sql":8
    .expect CreateIndexOnExistingTable at "synapse/storage/schema/main/delta/93/04_sticky_events.sql":14
.end

.test passes exactly
    .fixture "synapse/storage/schema/main/delta/93/02_event_push_actions_thread_idx.sql" ```
        --
        -- This file is licensed under the Affero General Public License (AGPL) version 3.
        --
        -- Copyright (C) 2026 New Vector, Ltd
        --

        INSERT INTO background_updates (ordering, update_name, progress_json) VALUES
          (9302, 'event_push_actions_thread_id_index', '{}');
        ```
    .fixture "synapse/storage/schema/main/delta/93/05_delayed_events.sql" ```
        --
        -- This file is licensed under the Affero General Public License (AGPL) version 3.
        --
        -- Copyright (C) 2026 New Vector, Ltd
        --

        CREATE TABLE delayed_events (
            delay_id TEXT NOT NULL,
            user_localpart TEXT NOT NULL,
            send_ts BIGINT NOT NULL,
            PRIMARY KEY (user_localpart, delay_id)
        );

        CREATE INDEX delayed_events_send_ts ON delayed_events (send_ts);
        ```
    .fixture "synapse/storage/schema/main/delta/93/06_rooms_creator.sql" ```
        --
        -- This file is licensed under the Affero General Public License (AGPL) version 3.
        --
        -- Copyright (C) 2026 New Vector, Ltd
        --

        -- Nullable with no default: PostgreSQL adds it without rewriting the table.
        ALTER TABLE rooms ADD COLUMN creator TEXT;
        ```
    .fixture "synapse/storage/schema/main/delta/93/07_room_tags.sql" ```
        CREATE TABLE Room_Tags (room_id TEXT NOT NULL, tag TEXT NOT NULL);
        CREATE INDEX room_tags_room_id ON room_tags (room_id);
        ```
    .fixture "synapse/storage/schema/main/full_schemas/72/full.sql" ```
        CREATE INDEX x ON y (z);
        ```
.end
```

</details>

## React

Two rules for an app built from `<PanelFrame>` panels: one follows imports across files, one checks the enclosing function.

### Panels never nest

Every panel renders inside `<PanelFrame>`, which draws the title bar and close button and opens the analytics scope.
Nested frames draw two title bars and count the view twice. Asked to show the customer in the order panel, an agent
reuses `CustomerPanel`, which brings its own frame:

`src/panels/OrdersPanel.tsx`

```tsx
import { PanelFrame } from '@/ui/panel';
import { CustomerPanel } from '@/panels/CustomerPanel';

export function OrdersPanel({ order }: Props) {
  return (
    <PanelFrame title="Order">
      <CustomerPanel id={order.customerId} />
    </PanelFrame>
  );
}
```

```rule
rule    local:no-nested-panels                                                steer
files   src/**/*.tsx, except tests and stories
forbid  <PanelFrame> anywhere inside another <PanelFrame>
say     "Panels don't nest: render this content without its own PanelFrame, or open it as a separate panel next to this one."
forbid  in src/panels/: rendering <X /> where X is imported from "@/panels/…"
say     "$PANEL is a panel, and panels don't nest: open it next to this one from the page, or move the part you need out of src/panels into a shared component."
allow   frames side by side; panels side by side on a page; ordinary components inside a panel
misses  a panel imported by a relative path (./CustomerPanel)
```

<details>
<summary>How it works and full rule: copy into <code>no-nested-panels.rerail</code></summary>

The rule never sees inside `CustomerPanel`. It treats it as a panel because its name is imported from `@/panels/`:
`ref_site` and `import_binding` follow the tag's name to the import that binds it, under any alias, and `prefix` tests
that import's source. So the folder convention carries the nesting across files.

```rerail draft
.policy "local:no-nested-panels" revision 1
.description "Don't nest panels: no PanelFrame inside another, and no panel component rendered from inside a panel."
.language typescript
.mode steer
.scope include "src/**/*.tsx"
.scope exclude "**/*.test.tsx", "**/*.stories.tsx"

#include "tsx/jsx.rerail"   // tag: an element's name; ref_site and import_binding: the import a name comes from

.decl panel_frame(e: node)
panel_frame(e) :- tag(e, t), text(t, "PanelFrame").

.violation FrameInFrame(at: node) "Panels don't nest: render this content without its own PanelFrame, or open it as a separate panel next to this one."
FrameInFrame(e) :- panel_frame(e), inside(e, _, panel_frame).

// In a file under src/panels/, a tag whose name is imported from a module under @/panels/.
.violation PanelInPanel(at: node, panel: symbol) "{panel} is a panel, and panels don't nest: open it next to this one from the page, or move the part you need out of src/panels into a shared component."
PanelInPanel(e, panel) :- tag(e, t), kind(t, "identifier"), ref_site(t, sp), import_binding(sp, _, src, _),
    prefix("@/panels/", src), text(t, panel), docof(e, d), doc(d, p, _), prefix("src/panels/", p).

.test caught exactly
    .fixture "src/pages/Orders.tsx" ```
        import { PanelFrame } from '@/ui/panel';

        export function Orders() {
          return (
            <PanelFrame title="Orders">
              <OrderList />
              <PanelFrame title="Details">
                <OrderDetails />
              </PanelFrame>
            </PanelFrame>
          );
        }
        ```
    .fixture "src/pages/Empty.tsx" ```
        import { PanelFrame } from '@/ui/panel';

        export function Orders() {
          return (
            <PanelFrame title="Orders">
              {open && <PanelFrame title="Empty" />}
            </PanelFrame>
          );
        }
        ```
    .fixture "src/panels/OrdersPanel.tsx" ```
        import { PanelFrame } from '@/ui/panel';
        import { CustomerPanel } from '@/panels/CustomerPanel';

        export function OrdersPanel({ order }: Props) {
          return (
            <PanelFrame title="Order">
              <CustomerPanel id={order.customerId} />
            </PanelFrame>
          );
        }
        ```
    .expect FrameInFrame at "src/pages/Orders.tsx":7
    .expect FrameInFrame at "src/pages/Empty.tsx":6
    .expect PanelInPanel at "src/panels/OrdersPanel.tsx":7
.end

.test passes exactly
    .fixture "src/pages/Orders.tsx" ```
        import { PanelFrame } from '@/ui/panel';

        export function Orders() {
          return (
            <>
              <PanelFrame title="Orders"><OrderList /></PanelFrame>
              <PanelFrame title="Details"><OrderDetails /></PanelFrame>
            </>
          );
        }
        ```
    .fixture "src/pages/Panels.tsx" ```
        import { OrdersPanel } from '@/panels/OrdersPanel';
        import { CustomerPanel } from '@/panels/CustomerPanel';

        export function Orders() {
          return (
            <>
              <OrdersPanel />
              <CustomerPanel />
            </>
          );
        }
        ```
    .fixture "src/panels/OrdersPanel.tsx" ```
        import { PanelFrame } from '@/ui/panel';
        import { CustomerSummary } from '@/components/CustomerSummary';

        function OrderLines({ lines }: { lines: Line[] }) {
          return <ul>{lines.map(line => <li key={line.id}>{line.name}</li>)}</ul>;
        }

        export function OrdersPanel({ order }: Props) {
          return (
            <PanelFrame title="Order">
              <CustomerSummary id={order.customerId} />
              <OrderLines lines={order.lines} />
            </PanelFrame>
          );
        }
        ```
.end
```

</details>

### A hook that only works inside its wrapper

`usePanel()` reads the context `<PanelFrame>` provides, so it works only inside a frame. Called in the component that
renders the frame, it runs before the frame exists and gets no panel. Nothing fails until someone opens the panel:

`src/panels/OrdersPanel.tsx`

```tsx
import { PanelFrame, usePanel } from '@/ui/panel';

export function OrdersPanel() {
  const panel = usePanel();
  return (
    <PanelFrame title="Orders">
      <button onClick={panel.close}>Close</button>
    </PanelFrame>
  );
}
```

```rule
rule    local:use-panel-below-panel-frame                                     steer
files   src/**/*.ts, src/**/*.tsx, except tests, stories and src/ui/panel/
forbid  usePanel() whose nearest enclosing function renders <PanelFrame>
say     "usePanel() here runs above the PanelFrame this component renders, so it gets no panel: call it in a child component rendered inside the frame."
forbid  usePanel() in a file outside src/panels/
say     "Only components under src/panels render inside a PanelFrame: move this component there, or pass it what it needs from usePanel() as props."
allow   a child component in the same file that calls usePanel(); hooks under src/panels/ built on usePanel()
misses  a component under src/panels/ that some page renders without a frame
```

<details>
<summary>How it works and full rule: copy into <code>use-panel-below-panel-frame.rerail</code></summary>

"Nearest enclosing function" is `nearest(c, f, function_kind)`: `f` is the first function around the call, and the
frame is looked for only inside `f` (`within(e, f)`), so a child component declared in the same file is not blamed for
its parent.

Whether every page renders `src/panels/` components inside a frame needs the render tree, which no rule sees. Keep
`usePanel()` throwing when it finds no frame.

```rerail draft
.policy "local:use-panel-below-panel-frame" revision 1
.description "Call usePanel only in components rendered inside a PanelFrame, which live under src/panels, never in the component that renders the frame."
.language typescript
.mode steer
.scope include "src/**/*.ts", "src/**/*.tsx"
.scope exclude "**/*.test.*", "**/*.stories.tsx", "src/ui/panel/**"

#include "tsx/jsx.rerail"   // tag: an element's name; function_kind: every kind of function

.violation BesideItsFrame(at: node) "usePanel() here runs above the PanelFrame this component renders, so it gets no panel: call it in a child component rendered inside the frame."
// f is the call's nearest enclosing function, and a <PanelFrame> is somewhere inside f.
BesideItsFrame(c) :- c ~ `usePanel($$$ARGS)`, nearest(c, f, function_kind), tag(e, t), text(t, "PanelFrame"), within(e, f).

.violation OutsidePanels(at: node) "Only components under src/panels render inside a PanelFrame: move this component there, or pass it what it needs from usePanel() as props."
OutsidePanels(c) :- c ~ `usePanel($$$ARGS)`, docof(c, d), doc(d, p, _), !prefix("src/panels/", p).

.test caught exactly
    .fixture "src/panels/OrdersPanel.tsx" ```
        import { PanelFrame, usePanel } from '@/ui/panel';

        export function OrdersPanel() {
          const panel = usePanel();
          return (
            <PanelFrame title="Orders">
              <button onClick={panel.close}>Close</button>
            </PanelFrame>
          );
        }
        ```
    .fixture "src/components/CloseButton.tsx" ```
        import { usePanel } from '@/ui/panel';

        export function CloseButton() {
          const panel = usePanel();
          return <button onClick={panel.close}>Close</button>;
        }
        ```
    .expect BesideItsFrame at "src/panels/OrdersPanel.tsx":4
    .expect OutsidePanels at "src/components/CloseButton.tsx":4
.end

.test caught_in_an_arrow_component exactly
    .fixture "src/panels/OrdersPanel.tsx" ```
        import { PanelFrame, usePanel } from '@/ui/panel';

        export const OrdersPanel = () => {
          const { close } = usePanel();
          return <PanelFrame title="Orders" onEscape={close} />;
        };
        ```
    .expect BesideItsFrame at "src/panels/OrdersPanel.tsx":4
.end

.test passes exactly
    .fixture "src/panels/usePanelTitle.ts" ```
        import { usePanel } from '@/ui/panel';

        export function usePanelTitle(): string {
          return usePanel().title;
        }
        ```
    .fixture "src/panels/OrdersPanel.tsx" ```
        import { PanelFrame, usePanel } from '@/ui/panel';

        function CloseButton() {
          const panel = usePanel();
          return <button onClick={panel.close}>Close</button>;
        }

        export function OrdersPanel() {
          return (
            <PanelFrame title="Orders">
              <CloseButton />
            </PanelFrame>
          );
        }
        ```
    .fixture "src/components/CloseButton.tsx" ```
        export function CloseButton({ onClose }: { onClose: () => void }) {
          return <button onClick={onClose}>Close</button>;
        }
        ```
.end
```

</details>

## What a rule can and can't check

Each rule on this page reads one file at a time: its syntax tree, path and text.

<details>
<summary>What a rule can ask within one file</summary>

| Question | How | Example |
|---|---|---|
| Is this node inside that one, at any depth? | `within(n, a)`, or `inside(n, a, set)` and `has(a, n, set)` for a set of kinds | Sentry: a control-silo query inside a `@cell_silo_endpoint` class; a `PanelFrame` inside a `PanelFrame` |
| Is it in the nearest enclosing function, not just some outer one? | `nearest(n, f, set)` | `usePanel()` in the component that renders the frame |
| Where was this name imported from, under any alias? | `sym_of(n, q)` from `python/names.rerail`; `ref_site` and `import_binding` from `tsx/names.rerail`; in Rust and PHP, the rule follows the file's `use` declarations itself | Sentry's `User as SentryUser`, Immich's `spawn as run`, Nextcloud's `use OC\Files\Filesystem`, rust-analyzer's `use toolchain::command as tool_command` |
| Does a name here match one elsewhere in the file? | a relation keyed by the file, joined or negated: `created(d, x)`, `!created(d, x)` | Synapse: an index on a table the migration does not create |
| Which file is this? | `.scope`, and `docof(n, d), doc(d, path, _)` in a rule | `usePanel()` in a file outside `src/panels/` |

</details>

Each example here reads one file at a time. A rule can read one file against another ([rules across
files](../skills/rerail-create/references/code-rules.md#rules-across-files)), but with no type checker, call graph or
render tree, it cannot tell which component renders inside which, whether a called helper does IO, or a value's type.
Hence each example's `misses` line.

Two examples stay JSON for now, n8n's and Laravel's: a `.rerail` rule parses one language, and each of them checks two
kinds of file in one rule.

A design rule becomes checkable when the code records the decision where one file shows it:

1. **In the same file:** the call sits lexically inside the class, function, block or element it must not be in.
2. **In the names:** the decision follows a module, package or crate (`OC\` versus `OCP\`, `std::fs` versus Zed's
   `fs`), which name resolution reads under any alias.
3. **In the layout:** a folder, file name or import path says which layer the file belongs to (`zerver/views/`,
   `crates/ide/`, `src/panels/`).

When none holds, keep the check where it is today (review, a runtime assertion) and write the rule for the part a file
shows. [Writing a code rule](../skills/rerail-create/references/code-rules.md) covers the `.rerail` format, and core's
library, [`core.rerail`](rule-syntax/lib/core.rerail), declares every relation these rules read; [the DSL
reference](code-rule-dsl-reference.html) covers the JSON format of the two that stay JSON.
