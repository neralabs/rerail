/** Constants shared by the daemon's event schemas and the command hook's wire reader. */
export const INACTIVE_SESSION = "inactive-session";
export const RERAIL_EVENT_ERROR_CODES = ["invalid-event", INACTIVE_SESSION, "unsupported-version", "internal-error", "overloaded"] as const;
export type RerailEventErrorCode = (typeof RERAIL_EVENT_ERROR_CODES)[number];
export const RERAIL_EVENT_MAX_FRAME_BYTES = 1024 * 1024;

/** The header a hook sends to tell the daemon which fields it accepts in an answer. */
export const EVENT_ANSWER_HEADER = "x-rerail-event-answer";
/** The answer version that adds `dashboard` and `sessionNote`. */
export const EVENT_ANSWER_WITH_FACTS = 2;
/** The answer version whose `sessionNote` can report an unaccepted checkout. */
export const EVENT_ANSWER_WITH_UNACCEPTED_NOTE = 3;
