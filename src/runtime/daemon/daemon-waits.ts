/**
 * How long Rerail waits for its daemon: for a start to bring it up, for one health probe, and for a busy daemon to answer
 * a hook; and how long the daemon reads its TLS inputs within a start's wait. They live apart from `daemon-control.ts`,
 * which reads each as it waits, so a test can scale them (`vi.mock`) and still go through the same waits in the same
 * order. The TLS reads' wait is read by `tls-startup.ts` in the daemon, and computed from `START_TIMEOUT_MS` once, as
 * this file loads: a mock that scales the start's wait leaves it as it was.
 */

/**
 * How long a start waits, each in turn: for the start lock, for a daemon that holds the home to record itself
 * (`lookupHomeDaemon`), and for the daemon it launched, or found still in its start, to answer (`readyDaemon`,
 * `answeredOrExited`).
 */
export const START_TIMEOUT_MS = 15_000;
/**
 * The part of a start's wait not given to the daemon's TLS reads. The start's wait begins at the launch, so this covers
 * the daemon's boot up to its first TLS open, then its refusal and exit.
 */
const TLS_REFUSAL_MARGIN_MS = 5_000;
/** How long the daemon's TLS reads may take on Unix, from the first open, so its refusal arrives while the start waits. */
export const TLS_READ_TIMEOUT_MS = START_TIMEOUT_MS - TLS_REFUSAL_MARGIN_MS;
/** How long one health probe of the daemon, or its engine's proof on Windows, waits for an answer. */
export const PROBE_TIMEOUT_MS = 2_000;
/** How long, in all, a hook's second health probe waits for a busy daemon to answer as itself. */
export const BUSY_DAEMON_WAIT_MS = 10_000;
/** How long, in all, a hook waits for a busy daemon from the event's arrival: the first probe and the busy wait after it. */
export const HOOK_DAEMON_WAIT_MS = PROBE_TIMEOUT_MS + BUSY_DAEMON_WAIT_MS;
/**
 * How long after a waiting hook's start of the daemon failed (`HookOptions.waitsForDaemon`) later such hooks answer at
 * once instead of waiting through another start, which is not cut at their deadline.
 */
export const WAITED_START_RETRY_MS = 60_000;
/** In the Rerail home: the file whose time says when a waiting hook's start of the daemon last failed. */
export const WAITED_START_FAILED_FILE = "waited-start-failed";
