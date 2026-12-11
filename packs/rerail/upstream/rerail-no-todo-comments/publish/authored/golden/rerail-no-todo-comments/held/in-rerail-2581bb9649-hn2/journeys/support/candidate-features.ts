export const FIRST_CORE_WITH_ENGINE_PACKAGES = "0.2.1";

/** The first core release with `GET /api/rule-packs/published` (PR #1045). */
export const FIRST_CORE_WITH_PUBLISHED_PACKS = "0.2.3";

// Release 0.2.7 is the first tag that runs a main checkout's `.rerail/rules/` in every checkout (#1568).
/** The first core release that runs the rules a main checkout holds in `.rerail/rules/` in every checkout. */
export const FIRST_CORE_RUNNING_REPOSITORY_RULES_IN_EVERY_CHECKOUT = "0.2.7";

// Once the journey has nothing left to do it returns early, so this constant is only read at startup.
/** The first core release whose `rerail rules export` carries `.rerail/rules/`. */
export const FIRST_CORE_MOVING_REPOSITORY_RULES = "0.2.7";
