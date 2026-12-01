# Rerail rule packs

Rule packs for Rerail. Each published pack is its own npm package, versioned and released separately from the core
package at the repository root. Packs that port a linter are
[linter-equivalent](../docs/rule-packs.md#linter-equivalent) to it.

> Status: pre-release (below 1.0.0). Every pack here is published to npm, public like core, except a private one
> (`"private": true` in its `package.json`; today `rerail`), which is never published, is left out of core's pack
> list, and is installed from a checkout with `rerail packs add packs/<id>`. Core ships none of them: set-up and
> `rerail packs add` install them into `$RERAIL_HOME/packs`. The packs here: `python`, `python-practice`,
> `python-security`, `php`, `blade`, `rust`, `typescript`, `javascript`, `react`, `vue`, `node`, `next`,
> `tanstack-query`, `prisma`, `postgres-migrations`, `django`, `drf`, `fastapi`, `pydantic`, `sqlalchemy`, `alembic`,
> `celery`, `pytest`, `sql`, `complexity` and `rerail`. Every rule
> document Rerail ships lives in a pack; core has no rules of its own, and lists the published packs by name only
> (`src/engine/catalog/pack-list.generated.ts`).

- [docs/pack-format.md](../docs/pack-format.md): the layout and the validation contract every pack here passes.
- [conformance/README.md](../conformance/README.md#the-gate): the conformance check (`npm run test:conformance`), the gate every
  shipped ported rule must pass; candidates run through it and are only reported.
- [docs/upstream.md](../docs/upstream.md): upstream snapshots, the packs' test data and samples, and how new data is
  published; [docs/pack-format.md](../docs/pack-format.md#pack-data) for the files and locks.
- [docs/language-packs.md](../docs/language-packs.md#start-a-pack): how to start a pack, for a supported language, a
  planned one, or one that ports another tool's rules.

```sh
npm run fixtures:pull                                               # the packs' test data and samples, from S3
npx vitest run test/engine/catalog/packs                            # every pack: checks 1 to 8 and each rule's status
npx vitest run test/engine/catalog/packs -t "pack python"           # one pack
npm run test:conformance                                            # the conformance check
```

A pull request that changes a published pack adds a changeset (`npx changeset`, then a file name opening with its change
type); a private pack takes none, and CI refuses a changeset naming one; see
[versioning](../docs/pack-format.md#versioning-and-release). Pack versions and changelogs are never edited by hand.
A pull request that adds or changes pack data stages it into the tool-pack's tracked `upstream/<tool>/publish/`
directory (`npm run fixtures:stage -- --pack <id> --tool <tool>`); a maintainer runs the publish workflow
(`pack-data-publish.yml`) for it, a code owner approves the upload, and the workflow commits the new locks and removes
`publish/` ([CONTRIBUTING.md](../CONTRIBUTING.md#pack-test-data)). Derived test data is made from the pins by
`npm run fixtures:derive` ([docs/upstream.md](../docs/upstream.md#take-a-new-snapshot)).

## Pack layout

Each pack lives in `packs/<id>/`. A private pack publishes none of it:

| Path | Contents | Published |
| --- | --- | --- |
| `package.json` | npm package `@neralabs/rerail-pack-<id>`; core version range as a peer dependency; no dependencies | yes |
| `pack.json` | The pack (`rerail.rule-pack/v1`): match, and each rule's document, title, group, mode and examples | yes |
| `rules/<id>.rerail`, `rules/<id>.<part>.rerail`, `rules/lib/` | Rules written in `.rerail`, each named for its rule id, a rule's other documents (its `parts`), and library files only the pack's rules include ([rules written in .rerail](../docs/pack-format.md#rules-written-in-rerail)). Every pack here ships its rules so; the JSON rules the packs shipped before are kept, for the translation suite, in `docs/rule-syntax/packs/<id>/originals/` | yes |
| `rules/<id>.json` | Rule documents, each named for its rule id ([rule ids](../docs/pack-format.md#packjson)): code rules (`rerail.policy/v1`) or [conversation rules](../docs/pack-format.md#packjson); the format a candidate is written in | yes |
| `cases/<id>/` | Fixtures a `.rerail` rule's tests read | no |
| `upstream/<tool>/authored/<id>/` | The cases a `.rerail` rule's tests read: pack test data, not in git, one archive per tool in S3 that `upstream/<tool>/test-data.lock` names and `npm run fixtures:pull` fetches | no |
| `LICENSE`, `NOTICE`, `README.md` | The pack's licence, notice and description | yes |
| `licenses/<project>/` | Upstream licence, verbatim, and `UPSTREAM.md`: per upstream repository, its source, the patterns of the files taken and how, and what is not copied ([format](../docs/pack-format.md#upstreammd)) | yes |
| `conformance.json`, `divergences.json`, `upstream/`, `candidates/` | For ported rules: the ports, declared divergences, ports under evaluation (scored and reported, never gated) with `candidates/README.md`, what each candidate is waiting on and its rule details, which `README.md` leaves out, and per tool `upstream/<tool>/` with its generator, `gates.yaml` and the locks of its pack data. The tool's copied tests, expected findings and samples are not in git: one archive each in S3, which `test-data.lock` and `samples.lock` name and `npm run fixtures:pull` fetches ([pack data](../docs/pack-format.md#pack-data)) | no |

A pack is data only: it never imports the core engine. Core runs its rules, and the repository's tests validate
every pack against the contract. A pack may hold rules for a language core lists as `planned`: they are stored
inactive and reported as `not supported yet` until core reads the language.

## Third-party material

Packs derived from upstream rule sets keep the upstream licence under `packs/<id>/licenses/<project>/`, with an
`UPSTREAM.md` per upstream repository; pack check 6 checks the pulled test data against its patterns, and the publish
refuses any file whose licence the repository's allowlist (`scripts/check/licence-allowlist.json`) does not take. The
rule documents are annotated in `REUSE.toml`, and `reuse lint` must pass ([licensing](../docs/pack-format.md#licensing)).
