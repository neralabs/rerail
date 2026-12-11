export const FIRST_CORE_WITH_ENGINE_PACKAGES = "0.2.1";

// TODO(PR 1045): set to the first core release that contains 31b8c5d4e5 (PR #1045) once one is tagged.
/** The first core release with `GET /api/rule-packs/published`. */
export const FIRST_CORE_WITH_PUBLISHED_PACKS = "0.2.3";

// TODO(#1568): set to the first core release that runs a main checkout's `.rerail/rules/` in every checkout once one is tagged.
/** The first core release that runs the rules a main checkout holds in `.rerail/rules/` in every checkout. */
export const FIRST_CORE_RUNNING_REPOSITORY_RULES_IN_EVERY_CHECKOUT = "0.2.7";

// TODO(#1569): set to the first core release whose `rules export` and `rules import` carry `.rerail/rules/` once one is tagged.
/** The first core release whose `rerail rules export` carries `.rerail/rules/`. */
export const FIRST_CORE_MOVING_REPOSITORY_RULES = "0.2.7";
