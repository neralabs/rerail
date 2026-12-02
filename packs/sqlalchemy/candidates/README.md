# Rerail rule pack: SQLAlchemy, candidates

Rules of Rerail's own for SQLAlchemy that left the pack on 2026-11-30, below the release bar. Nothing here is
published or listed in `pack.json`; the pack's [README](../README.md) covers the rules it ships, and
[NOTES-sqlalchemy.md](../NOTES-sqlalchemy.md) how every rule, candidates included, was chosen.

| Path | What |
|---|---|
| `rules/<id>.rerail` | A candidate rule, as it was when it left the pack; its `.test cases exactly` reads `../../upstream/sqlalchemy-practice/authored/<id>/`, so `rerail rules test candidates/rules/<id>.rerail` runs its cases from here |
| `rules/lib/sqlalchemy.rerail`, `rules/lib/sqlalchemy_loops.rerail` | Copies of the pack's `rules/lib/` files the candidates include: a rule includes only files beside it |

## Candidates

A rule ships, and starts on, only when more than 90% of its judged matches on apps it was not tuned or fixed on are
real, with at least 5 such judged matches in at least 2 apps; a rule under that floor ships only when no false match
of it is known anywhere, unseen apps and the tuning corpus alike. No rule ships switched off. The tuning apps are the
corpus repositories the independent review measured each rule on before the benchmark, plus any it was fixed on
afterwards; the unseen apps are the benchmark's other repositories. How the corpus runs were made is in the pack's
[README](../README.md#rules). Both rules below are under the bar; each keeps the mode its rule file sets, and its
`pack.json` entry (title, mode, `on`, examples) is in git history and goes back with it.

| Rule | Mode | Catches | Corpus (tuning) | Unseen benchmark apps |
|---|---|---|---|---|
| `sqlalchemy-practice-bulk-write-skips-hooks` | Log (off in the pack) | a bulk UPDATE, DELETE or INSERT on a model whose mapper events, attribute events or validators it skips | 9 in 3 apps, 6 real (67%); the review's run 12, 6 real | 0 |
| `sqlalchemy-practice-lazy-many-to-one-in-loop` | Log (off in the pack) | a loop over ORM rows that reads a lazily loaded many-to-one relationship of every row | 0 (mealie, open-webui, full-stack-fastapi-template, jupyterhub) | 17, 12 real (71%; 1 app, Netflix/dispatch) |

Every match read is in the rule's section below. bulk-write-skips-hooks has no unseen match and 3 false ones on the
corpus; lazy-many-to-one-in-loop's false matches are loops over rows that share a handful of parents, which is data
the rule cannot see.

## Rule details

Each rule's `.test cases exactly` block reads a small Python repository,
`upstream/sqlalchemy-practice/authored/<id>/` in the pack: pack test data in S3, not in git. Each section moves back
to the pack's README when its rule ships.

### `sqlalchemy-practice-bulk-write-skips-hooks`

**Left the pack on 2026-11-30:** no match on an unseen app, so under the floor, and 3 of its 9 corpus matches are
false (6 real, 67%). It shipped in Log, off.

Rerail's own rule, not a port. SQLAlchemy's ORM-enabled UPDATE, DELETE and INSERT statements, the legacy
`Query.update()`/`Query.delete()` and the `bulk_*` session methods write rows without the unit of work: no mapper
event (`before_`/`after_` `insert`, `update`, `delete`) fires, and neither do attribute `set` events nor
`@validates` methods. A model's audit rows, cache invalidation, timestamps and derived fields are then silently left
stale. It is the twin of `django-practice-bulk-write-skips-hooks`.

It matches, outside test code and Alembic revisions:

- `session.execute(update(M)…)`, `session.execute(delete(M)…)`, `session.execute(insert(M)…)` and
  `session.execute(insert(M), rows)`, on any receiver (`connection.execute(...)` skips the hooks the same way), with
  the statement written inline, bound to a name first (`stmt = update(M).where(...).values(...)`;
  `session.execute(stmt)`), or returned by a function of the run (`session.execute(build_update(new))`, across
  files, through further names and calls);
- the same on the model's own table, `update(M.__table__)`, `delete(M.__table__)`, `insert(M.__table__)`: a Core
  write on the mapped table skips the same hooks;
- `update(self.model)` in a repository class that binds `model = M`, or whose subclasses do (one finding per model);
- `session.query(M)….update({...})`, `….delete()` and Flask-SQLAlchemy's `M.query.filter(...).delete()`;
- `session.bulk_insert_mappings(M, rows)`, `session.bulk_update_mappings(M, rows)`, and
  `session.bulk_save_objects([...])` when the objects are a list or list comprehension of `M(...)`;

when model M has a hook for that operation in any non-test file of the run:

- a mapper event for the operation (`before_update`/`after_update` for an update, and so on), registered with
  `@event.listens_for(M, "...")` or `event.listen(M, "...", fn)`; on a base class of M in the run when it passes
  `propagate=True`; or `event.listen(cls, ...)` inside `__declare_last__`/`__declare_first__` of M or a base of M (it
  runs once for every mapped subclass, as Netflix/dispatch's `TimeStampMixin` registers its `updated_at` bump);
- for an update or insert, a `set` event on `M.<col>` (`propagate=True` for a base's column) or a `@validates("<col>")`
  method of M or a base class (a mixin included), for a column the write sets: `.values(col=...)`,
  `.values({"col": ...})`, `.values({M.col: ...})`, the `Query.update({...})` dict. When the columns cannot be read
  (`insert(M), rows`, `.values(**d)`, a values dict held in a name, `bulk_*_mappings`, an upsert's
  `on_conflict_do_update`, `from_select`), every column counts. `bulk_save_objects` builds its objects with `M(...)`,
  so their validators and `set` events already ran; only its insert mapper events count.

The message names every skipped hook with its path and line, and says to do the hook's work at the write or to change
the rows through the session, and to leave the write alone when skipping the hooks is deliberate.

It leaves alone a hook the write makes up for, read from the listener's own code:

- a listener whose only effect is assigning columns of its target (`target.updated_at = now()`,
  `target.revision += 1`, under ifs too; local assignments and docstrings aside, no call made for its effect, no
  `raise`), when the write sets every one of those columns: polar's `expire_open_checkouts` sets `status=expired`,
  all that its `check_expiration` listener would do;
- a mapper listener that never reads its target (a cache clear, a version bump), when the same function later changes,
  adds or deletes an instance of the model through the session (`obj.col = v`, `session.add(obj)`,
  `session.delete(obj)`; `obj` resolved as an instance: a local, a parameter, or `self._theme` annotated
  `Optional[Theme]`) for an operation the same listener is registered for: the flush runs it once, which is all it
  does (superset's `SetSystemDefaultThemeCommand`).

It also leaves alone: models with no hook for that operation (a validator or `set` event is no delete hook; a `delete`
listener is no update hook); a validator or `set` event on a column the write does not set, when the set columns can
be read; a listener on a base class without `propagate=True`; a write inside one of the model's own hooks (the
listener def, a method the registration names such as superset's
`sa.event.listen(SqlaTable, "before_update", SqlaTable.before_update)`, a validator), which writes in bulk on purpose;
writes whose operation a session-level `do_orm_execute` listener inspects (`is_update`, `is_delete`, `is_insert`)
when the listener names the model or names no model (it may run the hooks itself); tests; Alembic revisions (a CLI
module importing `alembic.command` is checked); Core tables of no model (`update(table)`, `sa.table(...)`).

**Gaps:** a model held in an attribute set at run time (`self.model = model`, mealie's generic repository) or
`type(obj)`; relationship-based dynamic queries (`obj.items.filter(...).delete()`); `event.listen(Mapper, ...)` or a
listener registered on a variable target; a `do_orm_execute` listener that delegates to helpers; a hook whose work the
rows make moot (a listener that would leave the written rows alone, as polar's expiry check does for checkouts that
are already expired) is still reported, since that is data.

**Overlap:** none. Ruff, Bandit, pylint, mypy, flake8-sqlalchemy(2) and the Semgrep registry have no check that
relates a bulk write to the model's events; SQLAlchemy warns about nothing.

**Corpus:** every match read; "real" means the skipped hook's work is missing where the write stands.

| Repository (commit) | Run | Matches | Real |
|---|---|--:|--:|
| apache/superset (`fdf6172`, `superset/`) | this version | 4 | 3 |
| mealie-recipes/mealie (`8dbb928`) | this version | 4 | 3 |
| polarsource/polar (`872272f`, `server/polar` reduced) | this version | 1 | 0 |
| open-webui/open-webui (`0666e59`), fastapi/full-stack-fastapi-template (`77e550a`), jupyterhub/jupyterhub (`3ca3744`) | this version | 0 | - |
| Netflix/dispatch (`dd2837e`) | this version | 0 | - |
| langgenius/dify (`724ac15`, `api/`) | not re-run | 0 | - |
| freqtrade/freqtrade (`7fcb509`), fastapi-users/fastapi-users (`e9c57ff`) | review's run | 0 | - |
| **Total** | | **9** | **6 (67%)** |

The review measured 12 matches, 6 real (50%). The three it read as harmless and this version leaves alone: superset
`superset/commands/theme/set_system_theme.py:44` and `:75` (the Set commands change and add a Theme right after, whose
flush runs the target-free `clear_bootstrap_cache` listener) and polar `polar/checkout/repository.py:131` (the write
sets `status=expired`, all its `check_expiration` listener assigns). Real: superset `set_system_theme.py:99` and `:116`
(the Clear commands flush nothing afterwards, so the bootstrap cache serves the old theme),
`superset/views/sql_lab/views.py:199` (`Query.update(fields)` skips `ExtraJSONMixin.ensure_extra_json_is_not_none`);
mealie `mealie/repos/repository_factory.py:230`, `repository_foods.py:143`, `repository_units.py:130`
(`update(ShoppingListItem)` skips the listener that bumps the shopping lists' `updated_at`). Not real: superset
`superset/semantic_layers/models.py:297` (a cache-version bump the permission-sync listener does not need), mealie
`mealie/repos/repository_recipes.py:165` (the rating recompute is for a recipe deleted in the same method), polar
`polar/checkout/repository.py:183` (anonymizes expired checkouts the expiry listener would leave alone). At 67% it
shipped in `log`, off.

**Sources:**
- SQLAlchemy docs, [ORM-Enabled INSERT, UPDATE, and DELETE statements: Important Notes and Caveats for ORM-Enabled
  Update and Delete](https://docs.sqlalchemy.org/en/20/orm/queryguide/dml.html#important-notes-and-caveats-for-orm-enabled-update-and-delete):
  "The ORM-enabled UPDATE and DELETE features bypass ORM unit of work automation in favor of being able to emit a
  single UPDATE or DELETE statement that matches multiple rows at once without complexity"; they do not run
  in-Python relationship cascades, and "In order to intercept ORM-enabled UPDATE and DELETE operations with event
  handlers, use the SessionEvents.do_orm_execute() event."
- SQLAlchemy docs, [ORM Events: Execute Events](https://docs.sqlalchemy.org/en/20/orm/session_events.html#execute-events):
  `do_orm_execute` is "a comprehensive hook designed to intercept all SELECT statements made on behalf of the ORM as
  well as bulk UPDATE and DELETE statements"; the mapper events (`before_update` and the rest) run inside the flush.
- SQLAlchemy GitHub issue [#9339 "before_update is not triggered for update statement"](https://github.com/sqlalchemy/sqlalchemy/issues/9339):
  the maintainer's answer: "before_update applies only to ORM flush operations. for all use at [the ORM DML page], the
  only event hook to use is do_orm_execute()".
- SQLAlchemy docs, [Simple Validators](https://docs.sqlalchemy.org/en/20/orm/mapped_attributes.html#simple-validators):
  "Validators, like all attribute extensions, are only called by normal userland code": they run when an attribute
  of an object is set, which a bulk statement never does.

### `sqlalchemy-practice-lazy-many-to-one-in-loop`

**Left the pack on 2026-11-30:** 12 of its 17 judged matches are real (71%), all in 1 app (Netflix/dispatch): under
the floor, with 5 false. It shipped in Log, off.

Rerail's own rule, not a port; the many-to-one half of `sqlalchemy-practice-lazy-load-in-loop`. A lazily loaded single
object (many-to-one or one-to-one) read on each row of a loop emits a SELECT for each parent the session's identity map
has not seen yet: one per row when every row has its own parent (an incident's commander), one in all when they share
it (a handful of priorities or tag types). The rule cannot see the data, so it shipped in `log` and off.

It matches the same loops, rows and reads as the collection rule, for a relationship that is a single object
(`Mapped["B"]`, `Optional[...]`, `uselist=False`, a foreign key on the declaring model: `b_id =
Column(ForeignKey("b.id"))`, `foreign_keys=[b_id]`, `remote_side=`; or the backref of a one-to-many) or whose direction
cannot be decided.

It leaves alone a statement that keeps the rows to one parent: a `where`/`filter` comparing one of the relationship's
foreign key columns with `==` (`select(Line).where(Line.order_id == order_id)`), or `filter_by(order_id=...)`, in the
loop's function or in the callee that builds the rows; collections (the other rule); and everything the collection
rule leaves alone (loader options, streams, single rows, tests, Alembic revisions).

**Gaps:** how many distinct parents the rows have is data; a filter on the parent through a join
(`.join(M.rel).where(P.id == v)`) is not read as one parent; a loop that stops after a few rows is reported.

**Overlap:** none, as for the collection rule.

**Corpus:** every match read; "real" means the rows point at a distinct parent each.

| Repository (commit) | Run | Matches | Real |
|---|---|--:|--:|
| Netflix/dispatch (`dd2837e`) | this version | 17 | 12 |
| mealie-recipes/mealie (`8dbb928`), open-webui/open-webui (`0666e59`), fastapi/full-stack-fastapi-template (`77e550a`), jupyterhub/jupyterhub (`3ca3744`) | this version | 0 | - |
| **Total** | | **17** | **12 (71%)** |

Real (a distinct parent per row): dispatch `feedback/service/scheduled.py:128` and `:134` (`commander`, `assignee`),
`incident/scheduled.py:278` and `:301`, `report/flows.py:116`, `task/scheduled.py:39`, and, read through the
function each loop hands its row to, `case/scheduled.py:46`, `:72`, `:92` (`case.assignee` in the reminder helpers),
`incident/scheduled.py:232`, `report/scheduled.py:66`, `:87` (`incident.commander`). Not real: `ai/service.py:558`
(`tag.tag_type`, a handful of types), `cli.py:919`, `:924`, `:1173` (one organization, a few plugins, a loop that
stops at its first match) and `report/scheduled.py:49` (`incident.incident_priority`, a few priorities). The
shared-parent reads are data the rule cannot see, so it shipped in `log`, off.

**Sources:**
- SQLAlchemy 2.0 docs, [Relationship Loading Techniques: Lazy Loading](https://docs.sqlalchemy.org/en/20/orm/queryguide/relationships.html#lazy-loading):
  "The one case where SQL is not emitted is for a simple many-to-one relationship, when the related object can be
  identified by its primary key alone and that object is already present in the current Session. For this reason,
  while lazy loading can be expensive for related collections, in the case that one is loading lots of objects with
  simple many-to-ones against a relatively small set of possible target objects, lazy loading may be able to refer to
  these objects locally without emitting as many SELECT statements as there are parent objects."
- SQLAlchemy 2.0 docs, [Relationship Loading Techniques: Select IN loading](https://docs.sqlalchemy.org/en/20/orm/queryguide/relationships.html#select-in-loading):
  selectin loading emits a SELECT with "the primary key values of the parent object, or in the case of a many-to-one
  relationship to those of the child objects, inside of an IN clause".
