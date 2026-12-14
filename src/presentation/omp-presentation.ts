import { fallbackPresentation, formatTerminalStatus, readPresentation } from "./session-presentation.js";

const STATUS_KEY = "rerail";
const REFRESH_MS = 5_000;
/** A repository indexed within this never shows `indexing` in the footer, so a quick open does not flicker it. */
const INDEXING_SHOWN_AFTER_MS = 500;

/** The live runtime's repository indexing, which the footer shows while it lasts. */
interface IndexingWatch {
  owner: object;
  done: boolean;
  timer: ReturnType<typeof setTimeout>;
}

/**
 * What the footer needs from an OMP or Pi extension context. OMP schedules through its own timers so
 * they stop with the session; Pi has none, so the footer falls back to an unref'd process timer.
 */
export interface PresentationContext {
  cwd: string;
  hasUI?: boolean;
  sessionManager: { getSessionId(): string };
  ui: { setWidget(key: string, content: string[] | undefined, options?: { placement?: "aboveEditor" | "belowEditor" }): void };
  setInterval?(callback: () => void, ms: number): unknown;
  clearTimer?(timer: never): void;
}

export interface OmpPresentation {
  /** `off`: Rerail is off in this checkout, so nothing runs and no daemon is there to ask. */
  start(ctx: PresentationContext, options?: { off?: boolean }): void;
  stop(): void;
  /**
   * How many session events the host is dropping right now (its daemon is not answering, or the session is
   * failing to attach); 0 once it stops. The daemon's health cannot say so: `/healthz` may well answer.
   */
  dropped(count: number): void;
  /** Whether the repository is still being indexed: code rules check nothing until it is done. */
  indexing(on: boolean): void;
  /**
   * Shows `indexing` in the footer while `owner` opens its code rules (`wait`), after a short grace period so a
   * quick open does not flicker it. Nothing waits for it: until it ends, the session's tool calls, results and turn
   * ends go on without code rules. Re-watching the same `owner` is a no-op unless `rebuild` is true.
   */
  watchIndexing(owner: object, wait: () => Promise<unknown>, options?: { rebuild?: boolean }): void;
  /** Stops watching any active indexing owner and clears the footer's `indexing` indicator. */
  clearIndexing(): void;
}

/** Presentation follows the runtime's session lifecycle, never its enforcement path. */
export function createOmpPresentation(host: "omp" | "pi" = "omp"): OmpPresentation {
  let current: PresentationContext | undefined;
  let timer: unknown;
  let generation = 0;
  let pending = false;
  /** The daemon's status lines last shown, beneath which the dropped-events line is painted. */
  let status: string[] = [];
  let droppedCount = 0;
  let indexingNow = false;
  let indexingWatch: IndexingWatch | undefined;
  /** The person chose `silent`: no ambient line at all, the dropped-events one included. Its gap is still recorded. */
  let silent = false;

  function paint(ctx: PresentationContext): void {
    const droppedLine = `Rerail: ${droppedCount} session event${droppedCount === 1 ? "" : "s"} dropped — daemon not answering`;
    // Said on the status line itself, or alone until the daemon's first read has drawn one.
    const statusLines = !indexingNow ? status : status.length > 0 ? [`${status[0]} · indexing`, ...status.slice(1)] : ["Rerail · indexing"];
    const lines = silent ? [] : droppedCount > 0 ? [...statusLines, droppedLine] : statusLines;
    ctx.ui.setWidget(STATUS_KEY, lines.length === 0 ? undefined : lines, { placement: "belowEditor" });
  }

  function show(ctx: PresentationContext, lines: string[], silenced = false): void {
    status = lines;
    silent = silenced;
    paint(ctx);
  }

  function stop(clearWidget = true): void {
    generation += 1;
    if (current?.hasUI) {
      if (timer !== undefined) {
        if (current.clearTimer === undefined) clearInterval(timer as NodeJS.Timeout);
        else current.clearTimer(timer as never);
      }
      if (clearWidget) current.ui.setWidget(STATUS_KEY, undefined);
    }
    timer = undefined;
    current = undefined;
    pending = false;
    status = [];
    silent = false;
  }

  async function refresh(ctx: PresentationContext): Promise<void> {
    const sessionId = ctx.sessionManager.getSessionId();
    const cwd = ctx.cwd;
    const startedGeneration = generation;
    const isCurrent = () => current === ctx && generation === startedGeneration
      && ctx.sessionManager.getSessionId() === sessionId && ctx.cwd === cwd;
    pending = true;
    try {
      const presentation = await readPresentation({ sessionId, host, cwd });
      if (!isCurrent()) return;
      const silenced = presentation.presence === "silent";
      // A footer with nothing to draw (Rerail is not on here) is no line at all, not an empty one.
      const line = silenced ? "" : formatTerminalStatus(presentation);
      show(ctx, line === "" ? [] : [line], silenced);
    } catch {
      // The footer is one short line users stack with others, so the error's detail stays out of it; readPresentation
      // already turns every daemon failure into a state, so reaching here is a Rerail bug, not something to explain inline.
      if (!isCurrent()) return;
      show(ctx, [formatTerminalStatus(fallbackPresentation("unavailable"))]);
    } finally {
      if (generation === startedGeneration) pending = false;
    }
  }

  function start(ctx: PresentationContext, options: { off?: boolean } = {}): void {
    const sameSession = options.off !== true && ctx.hasUI === true && current !== undefined
      && current.sessionManager.getSessionId() === ctx.sessionManager.getSessionId() && current.cwd === ctx.cwd;
    const previousStatus = sameSession ? status : [];
    const previousSilent = sameSession ? silent : false;
    stop(!(sameSession && current === ctx));
    if (!ctx.hasUI) return;
    current = ctx;
    if (options.off === true) {
      clearIndexing();
      // Nothing autostarts where Rerail is off, so asking a daemon would only report it missing; and a footer in a
      // repository Rerail does not run in only takes space (#298), so none is drawn.
      show(ctx, []);
      return;
    }
    status = previousStatus;
    silent = previousSilent;
    const tick = (): void => {
      if (!pending) void refresh(ctx);
    };
    timer = ctx.setInterval === undefined ? setInterval(tick, REFRESH_MS).unref() : ctx.setInterval(tick, REFRESH_MS);
    if (sameSession || indexingNow || droppedCount > 0) paint(ctx);
    // Daemon reads must not hold up session initialization or steer delivery.
    void refresh(ctx);
  }

  function dropped(count: number): void {
    if (count === droppedCount) return;
    droppedCount = count;
    if (current?.hasUI) paint(current);
  }

  function indexing(on: boolean): void {
    if (on === indexingNow) return;
    indexingNow = on;
    if (current?.hasUI) paint(current);
  }

  function cancelIndexingWatch(): void {
    if (indexingWatch === undefined) return;
    indexingWatch.done = true;
    clearTimeout(indexingWatch.timer);
    indexingWatch = undefined;
  }

  function clearIndexing(): void {
    cancelIndexingWatch();
    indexing(false);
  }

  function watchIndexing(owner: object, wait: () => Promise<unknown>, options: { rebuild?: boolean } = {}): void {
    if (options.rebuild !== true && indexingWatch?.owner === owner) return;
    // Keep an active indicator steady across a rebuild; the new watch's `finally` clears it once settled.
    cancelIndexingWatch();
    const watched: IndexingWatch = {
      owner,
      done: false,
      timer: setTimeout(() => {
        if (indexingWatch === watched && !watched.done) indexing(true);
      }, INDEXING_SHOWN_AFTER_MS),
    };
    watched.timer.unref();
    indexingWatch = watched;
    // A daemon or runtime that cannot say clears the footer: it reports its own faults.
    void wait().catch(() => undefined).finally(() => {
      watched.done = true;
      clearTimeout(watched.timer);
      if (indexingWatch === watched) indexing(false);
    });
  }

  return { start, stop: () => stop(), dropped, indexing, watchIndexing, clearIndexing };
}
