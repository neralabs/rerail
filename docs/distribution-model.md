# Distribution model

## Decision

Rerail ships as one customer-neutral local runtime; a signed activation profile configures it per customer.

The sole channel is npmjs: the package `@neralabs/rerail` and, for each platform, the engine package it depends on
([Registry](#registry)).

<details>
<summary>What the profile supplies and what runs where</summary>

The profile supplies customer identity, control-plane location, policy trust, release channel and entitlement; none of it is compiled into the package.

The engine and latency-sensitive evaluation run on the customer's machine. Network services only distribute, activate, renew entitlements and deliver signed policy; they are not in the evaluation path.

A customer download portal may be added later without changing the runtime artifact or activation model.

</details>

## System shape

All coding agents feed one local runtime, which talks to a customer control plane.

```text
Coding agents                    Customer environment              Nera infrastructure
-------------                    --------------------              -------------------
OMP / Pi -----------\
Claude Code ---------+---------> local Rerail runtime <-----------> customer control plane
Codex ---------------+           local engine                      (shared or dedicated)
Cursor --------------/                    ^
                                           |
                                           +----------------------- signed software updates
```

Adapters normalize native lifecycle events for that runtime. Customer-specific behavior lives in signed policy and configuration, never adapter forks.

## Distribution artifact

One immutable version serves every customer and platform: the core package and six engine packages, all at that
version. Customer-specific builds are prohibited by default.

```text
@neralabs/rerail@<version>                    core: the runtime, the same on every platform
@neralabs/rerail-engine-<suffix>@<version>    the native engine for one operating system and processor; six of them
```

<details>
<summary>Package contents and why there are no customer builds</summary>

The core package contains:

- OMP and Pi extensions.
- Transport-neutral lifecycle adapters for Claude Code, Codex, and Cursor.
- The persistent Rerail event stream.
- The local model and generic runtime assets.

It holds no native binary. Each engine package holds one: the engine for one operating system and processor, and
nothing to import. Core names the six as optional dependencies at its own exact version, and loads the one for the
machine it runs on ([release.md](release.md#engine-packages); [the six names](installation.md#registry-access)). One
tarball holding all six engines is larger than npm's registry accepts.

Customer-specific packages, branches and native builds are prohibited by default. Customer identity and leak attribution go in signed entitlements and policy bundles. Releases stay reproducible, and one security update serves every deployment.

</details>

### Registry

npmjs is the registry of record; no other registry, mirror or feed carries Rerail. `.github/workflows/release.yml` publishes each tagged version via npm trusted publishing (OIDC from a protected GitHub environment, no long-lived publish token). It publishes the version's six engine packages first, reads each back from npm, and publishes core last, so core is never on npm without the engines it pins ([release.md](release.md#publish-order)).

The packages are public, like the Apache-2.0 source; no npm account needed:

```sh
npx @neralabs/rerail setup
```

### Release channels

Each version is built once and published under one npm dist-tag, its channel; a version's engine packages take the
same dist-tag as its core:

```text
canary  automatic build from main on every core-changing merge
next    staging / promotable release candidate, opt-in
beta    designated customer preview
latest  stable customer release
```

Channels progress `canary` → `next` → `latest` without colliding. Every push to `main` that changes what core ships automatically publishes a `<next>-canary.<N>` build of core, its six engine packages, and its eleven GPU kernels packages to `canary` via `.github/workflows/release-canary.yml`, and a published rule pack whose contents changed and has a pending changeset gets a `<next pack version>-canary.<N>` build there too (publish-only `release-canary` environment; [release](release.md#automatic-canary-builds)). Merging the **Release** pull request publishes a plain version of core and rule packs to `next`. That plain version is the promotable release candidate: once it is tested, a person approves its promotion to `latest` in the protected `release` environment, which `release.yml` waits for ([release](release.md#promoting)). Manual previews come from a hand-pushed `v<version>-next.N` or `-beta.N` tag.

**A repository picks its channel** in `.rerail/rerail.json` (`"channel": "latest" | "next" | "canary"`, `latest` when
it names none; decision 0807). `core` stays the range of versions the repository admits, and the channel picks one
inside it. `rerail config resolve` gives the exact core and pack versions: the channel's dist-tag version when the
range admits it, otherwise the newest version the channel carries that the range admits. `canary` carries
prereleases, while `next` and `latest` carry releases only. A pack listed without a `version` follows the channel at
the newest version whose own core range admits that core. `rerail config install [--prefix <dir>]` installs exactly
those versions. Every machine that scans a repository installs through it: a developer's machine, the review action
and a hosted scanner. A machine without Rerail starts with `npx -y @neralabs/rerail@canary config install` until
0.3.3 or later is on `latest`, then with `@latest`. The bootstrap's tag only has to name a Rerail that has the
installer. The core it installs runs the scan. Moving a repository between channels is a one-line change to its file
([checking the configuration](repository-packs.md#checking-the-configuration)).

<details>
<summary>How a release runs</summary>

Core (`0.1.0`, `0.1.1`, …) and rule packs publish plain versions to `next`, and a person promotes them to `latest`:

1. `.github/workflows/release-pr.yml` keeps the **Release** pull request current with `main`. It bumps core's patch version if anything core ships changed since its last `v<version>` tag, beside the packs' changeset bumps.
2. Merging it is the release: the workflow tags core's new version.
3. `release.yml` builds and publishes core and its engine packages to `next`; `release-packs.yml` publishes packs to `next`. Each publish waits for a reviewer to approve the `release` environment. Each run then checks `next` is the version it published ([release](release.md#release), [pack-format.md](pack-format.md#release)).
4. Each release run ends with its promotion, waiting for a person to approve it once the release is tested on `next`: core's, then the packs'. Each promotion moves the dist-tag, so `latest` gets the tested bytes; core's moves its engine packages' with it, and the packs' promotion refuses a pack the core on `latest` can't load ([release](release.md#promoting)).

**GitHub Releases:** every released version, core's and each pack's, gets one on its tag, which comes first: neither the tag nor the Release waits on npm, and a failed publish is re-run for the same tagged version. Its notes are that version's section of its `CHANGELOG.md`: notes are written once, in the changelog, for the people who upgrade. A Release is a pre-release while its version is on `next` or `beta`; promoted, core's becomes the repository's latest release ([release](release.md#release)).

</details>

<details>
<summary>Dist-tag rules, rollback and provenance</summary>

**`next` never trails `latest`,** so whoever follows `next` gets every stable release too:

- A promotion, core's or a pack's, also raises that package's `next`, unless `next` holds a newer version (`scripts/release/raise-next.mjs`; `promotePacks`).
- Each run's dist-tag check fails if a package it released under `next`, or promoted to `latest`, has a `next` unset or older than its `latest`.
- A core version older than `latest` is refused before it is built.
- Previews leave `latest` alone; putting a version back leaves `next` where it is.

**Promotion and rollback** move only the dist-tag; bytes are never rebuilt between channels. `workflow_dispatch` with `latest` set on `release.yml` (core and its engine packages) points `latest` at a released version, newer to promote it or earlier to put it back; `release-packs.yml` with no inputs promotes the packs, and with a pack and an earlier version puts it back and holds it there. Both use npm trusted publishing, so no npm login is needed.

**Provenance:** every publish from CI carries an npm provenance attestation. Both workflows pass `--provenance`, so a publish npm cannot attest fails instead of going out without one.

</details>

## npm-backed explicit updates

Updates travel over npm and run only when a person asks.

Rerail uses the machine's npm configuration and authentication. Agents call the stable `rerail` launcher, which runs the active version under `~/.rerail/`.

```sh
rerail update check
rerail update
rerail update status
rerail events          # internal testing; experimental: needs RERAIL_EXPERIMENTAL_EVENT_STREAM=1
```

Hooks and `rerail events` never contact a registry. The daemon of an installed Rerail asks npm once a day for the version under `latest`, only to say an update is out (`update-check.json`; `RERAIL_UPDATE_CHECK=0` turns it off). A new version arrives only via `rerail update`, and applies to newly started sessions.

<details>
<summary>Rerail home layout and rule packs</summary>

```text
~/.rerail/
|- update-state.json
|- update-check.json
|- current -> versions/<active>/node_modules/@neralabs/rerail
|- bin/rerail
|- daemon.json
|- claude-status-lines/<session id>
|- packs/node_modules/@neralabs/rerail-pack-<id>/
|- packs/node_modules/[@<scope>/]rerail-pack-<id>/
`- versions/
   |- 0.2.1/node_modules/@neralabs/rerail/
   `- 0.2.2/node_modules/
      |- @neralabs/rerail/
      `- @neralabs/rerail-engine-<suffix>/
```

- **npm** is the authenticated artifact transport. Rerail never copies, logs or sends npm credentials to a control plane.
- **The engine** of a version is its engine package, installed beside core in that version's `node_modules`. A version installed by a Rerail older than 0.2.1, or by plain npm, has its engine packages inside core's own `node_modules` instead; Rerail finds the engine in either place.
- **Rule packs** are npm packages: Rerail's under `@neralabs`, a third party's as `rerail-pack-<id>` or `@<scope>/rerail-pack-<id>` ([rule packs](rule-packs.md#third-parties-packs)). They install with the same npm configuration into `packs/`, beside the versions, so `rerail update` keeps them.
- **Pack compatibility** is `peerDependencies["@neralabs/rerail"]`. After an update, packs whose range excludes the new version leave the catalog, reported by `rerail packs list`, until a newer pack is installed.
- **`update-state.json`** is the active-version pointer: selected dist-tag, current and previous known-good installs, last explicit check. It is written via a temporary file and atomic rename.
- **`update-check.json`** is the daemon's daily update check: the channel asked about (`latest`), the version npm last named under it and when, and when the daemon last asked. It is written the same way, and only ever read to say an update is out.

</details>

<details>
<summary>What an update does</summary>

**Explicit only.** `rerail events` ([internal testing](../README.md#internal-testing)), hooks and the daemon run the active version. Versions arrive via `rerail update`, `/rerail-update` (OMP, Pi, Claude Code, Cursor) or `$rerail-update` (Codex). Auto-updating a machine's global package without consent is out of scope.

**New sessions only.** A running event-loop process keeps its original version but evaluates nothing itself. Like every managed client, it sends events to the machine's one main daemon, which the new version's first hook or session replaces ([One main instance](how-setup-works.md#one-main-instance)).

An update:

1. Copies the database to `$RERAIL_HOME/rerail.sqlite.pre-update`, so every rule and repository's history can be restored by hand if the update changed the file ([Database compatibility](how-setup-works.md#database-compatibility)).
2. Resolves the exact version behind the configured dist-tag.
3. Compares it with the active semantic version.
4. Takes a machine-wide update lock.
5. Installs that exact version, and this machine's engine package of the same version, into a staging directory: production dependencies only, and no other optional dependency.
6. Confirms package name and version, and that the engine package installed has the integrity core's shrinkwrap pins for it.
7. Loads the native module and requires a successful health response.
8. Moves staging into its immutable version directory.
9. Atomically marks the old version previous and activates the new; the old stays in `versions/`.
10. Runs `rerail install --refresh` as the new CLI for every connected agent: commands, skills and hooks it ships arrive, retired ones go. It rewrites the launcher; hooks, status line and launcher then name the Node the update ran on.
    - Runs even with no newer version.
    - An agent that cannot be registered again fails alone; the update exits non-zero with the new version active.
    - Agents whose configuration cannot be read to tell whether they are connected are named and left alone.
    - The update that introduces this step runs the previous version's updater, which lacks it: run `rerail install --refresh` once after it.
    - After an update run by a release before 0.2.1, whose updater does not run step 11, it names the installed packs the new core leaves out and says to run `rerail packs update`.
11. Runs `rerail packs update` as the new CLI, once the refresh succeeds: each installed rule pack moves to the newest version on the channel that the new core accepts, checked by the new core's engine.
    - Runs even with no newer core: packs are released without one.
    - A pack that does not install or load is put back alone; the update exits non-zero with the new version active.
    - The update that introduces this step runs the previous version's updater, which only lists the newer packs: run `rerail packs update` once after it.

**Health gate:** the native entrypoint and a real `RERAIL-EVENTS/1` session-start exchange must pass, or the update is discarded without changing the active version.

**Safe failure:** failed resolution, authentication, installation or health checks leave the current version unchanged, so revoked npm access blocks only future updates. Concurrent updates share the lock and cannot race activation.

**Channels** are dist-tags (`latest` stable; `canary`, `beta`, `next` opt-in). Production activation profiles will eventually constrain the channel; until activation is implemented, local update state selects it.

</details>

## Activation

Activation binds an install to one customer deployment via a signed entitlement.

Internal testing: activation profiles (`rerail activate`, `rerail activation request`, `rerail profile` and `--profile`) are not part of Rerail's latest release. They are experimental: `activate`, `activation request`, `profile select` and `--profile` refuse unless `RERAIL_EXPERIMENTAL_ACTIVATION_PROFILES=1`. `profile status` and `profile remove` work either way, and a profile stored earlier is enforced as below whether or not it is set. See [Internal testing](internal-testing.md).

Package access authorizes download; the entitlement authorizes execution.

Online activation:

```sh
rerail --profile acme activate \
  --code <one-use-code> \
  --activation-url https://activation.example.com \
  --trust-root ./activation-roots.json
```

Offline activation:

```sh
rerail --profile acme activation request \
  --deployment acme-airgap \
  --output activation-request.json

rerail --profile acme activate \
  --file acme-profile.jws \
  --trust-root ./activation-roots.json
```

The trust-root file must arrive over an authenticated channel independent of the profile.

<details>
<summary>Trust root, returned items and device binding</summary>

**Trust root:** public but security-critical. It must arrive through the authenticated installer, customer portal or another authenticated channel; one delivered beside an untrusted profile proves nothing. Once production keys exist, a release may embed the same public roots and drop the command-line requirement.

A short-lived, one-use code returns:

- A flattened JWS customer profile.
- A unique device credential.
- The selected control-plane endpoint.
- The delegated policy-signing public key.
- Product features and npm release channel.
- Entitlement and offline-grace expiration.

**Device binding:** the device generates an Ed25519 key pair. Its private key and the device credential live only in macOS Keychain, Linux Secret Service or Windows Credential Manager. They never go in npm config, agent manifests, profiles, logs or the package. The profile carries the public key's RFC 7638 thumbprint, so copied to another device it fails verification.

</details>

Inspect, select and remove profiles with `rerail profile status`, `rerail --profile <name> profile select` and `rerail --profile <name> profile remove`. Removal also deletes public activation state and the credential-store entry.

Agent configuration calls only the launcher:

```json
{
  "command": "rerail",
  "args": ["events", "--profile", "acme"]
}
```

<details>
<summary>What the launcher checks</summary>

The launcher verifies the selected profile before starting:

- The `local-policy-kernel` feature authorizes local execution.
- The signed `updateChannel` is authoritative; a local `--channel` request cannot escape it.
- `automaticUpdates` is carried for compatibility but drives nothing; no code path installs a version unattended.
- Without an activated profile, the machine keeps the unbound local development mode.

</details>

## Signed customer profile

A profile is an Ed25519-signed JWS binding configuration to one customer, deployment and device.

```json
{
  "schemaVersion": 1,
  "issuer": "https://activation.example.com",
  "audience": "rerail-customer-profile",
  "profileId": "prof_acme_01",
  "sequence": 7,
  "customerId": "acme",
  "deploymentId": "acme-us-prod",
  "deviceId": "dev_01",
  "deviceKeyThumbprint": "sha256:...",
  "controlPlane": {
    "url": "https://acme.rerail.example.com",
    "audience": "rerail-acme"
  },
  "policyTrust": {
    "keyId": "acme-policy-2026-01",
    "algorithm": "Ed25519",
    "publicKey": {"kty": "OKP", "crv": "Ed25519", "x": "..."}
  },
  "entitlement": {
    "features": ["local-policy-kernel", "managed-policies"],
    "automaticUpdates": true,
    "updateChannel": "latest",
    "offlineUntil": "2026-12-01T00:00:00Z"
  },
  "notBefore": "2026-09-01T00:00:00Z",
  "expiresAt": "2026-10-01T00:00:00Z"
}
```

<details>
<summary>Format and verification</summary>

**Format:** flattened JWS, `alg: EdDSA`, required media type `rerail-profile+jws`. The signature covers the encoded payload bytes. Rerail verifies it before parsing or trusting any profile field.

**Verification** checks a trusted `kid`, `EdDSA`, the Rerail JWS media type, a valid signature, exact issuer and audience, the local device-key thumbprint and the validity window.

**Refreshes** cannot change customer or deployment identity or lower the monotonic `sequence`. Public activation state is written atomically with mode `0600`; the previous signed state is kept.

</details>

## Control-plane deployment modes

Four modes share one versioned control-plane interface.

### Shared multi-tenant

The default. Tenant identity comes from the authenticated device credential, never a client-supplied ID. Data, policy keys, audit records and admin access are tenant-isolated.

### Dedicated managed instance

The same release with separate compute, storage and keys, for contractual isolation, data residency, network allowlisting or dedicated capacity. A deployment configuration, not a code fork.

### Customer-hosted

The customer runs Nera's signed image or deployment chart in its own network. Clients keep the same activation, authentication and policy-verification protocol.

### Air-gapped

Nera's signed runtime, entitlement and policy bundle arrive by the customer's approved transfer process. Evaluation stays local; updates are imported explicitly.

## Trust separation

Each key grants one power, limiting what a compromise can do.

```text
Nera release root
|- software update signing key
|- activation profile signing key
`- policy delegation root
   |- Acme policy key
   |- Contoso policy key
   `- Globex policy key
```

Policy servers cannot sign executable updates; one customer's compromised policy key cannot sign another's policies.

The software update signing key is planned, not built; today `rerail update` relies on npm's signatures ([installation.md](installation.md#registry-access)).

<details>
<summary>What `rerail update` verifies today</summary>

No Rerail code verifies a Nera signature on an update today. Before it runs a staged version, `rerail update` checks the registry signatures and provenance attestations of everything it installed, the engine package included, with `npm audit signatures`, and compares the engine package's integrity with the one core's shrinkwrap pins. It installs with no install scripts. Those attestations come from Nera's trusted-publisher release workflow, so they bind a version to that workflow, not to a key Nera holds offline.

</details>

## Local operation

Policy is verified ahead of time, so evaluation needs no network round trip.

<details>
<summary>Policy activation and outages</summary>

The runtime downloads a signed policy manifest. It checks customer and deployment identity, runtime compatibility, bundle digest and signature, and the complete policy schema, then activates atomically. The prior known-good bundle is kept for rollback.

During an outage the runtime uses its active bundle until the signed offline entitlement expires. A failed download or validation of a replacement never destroys the last-known-good state.

</details>

## Multiple profiles on one machine

Customer data is never combined implicitly: profiles never share credentials, policy caches, sessions or diagnostics.

```text
~/.rerail/profiles/<customer>/<deployment>/
```

A managed coding-agent binding may select one explicitly:

```sh
rerail --profile acme events
```

Otherwise exactly one active profile must exist, or startup fails explaining how to select one.

## Security limits

Signatures and access controls protect integrity, not secrecy.

<details>
<summary>What each control does and does not protect</summary>

- **Restricted distribution** before launch limits who downloads built releases; it does not make code secret. The source is public under Apache-2.0.
- **Administrators** can always inspect the runtime and its decrypted memory.
- **Device-bound credentials and signed assets** protect integrity and attribute activations; they are not confidentiality controls.
- **Policy and model encryption at rest** stops casual file copying but cannot hide assets while the authorized runtime evaluates them.

Rerail is licensed under Apache-2.0. Restricted npm access does not limit the rights the licence grants recipients.

</details>

## Evolution

The public npm packages are the distribution channel. Any future portal or registry must ship the same signed, immutable artifacts, with no customer-specific forks.
