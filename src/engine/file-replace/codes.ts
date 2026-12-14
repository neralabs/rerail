const HELD: ReadonlySet<unknown> = new Set(["EPERM", "EACCES", "EBUSY"]);

const codeOf = (error: unknown): unknown => (error instanceof Error && "code" in error ? error.code : undefined);

/**
 * Whether `error` is Windows refusing a file or folder another process holds open or is deleting (EPERM, EACCES or
 * EBUSY), which it is free of a moment later. Never on another platform, where those codes mean this process may not.
 */
export function heldOnWindows(error: unknown, platform: NodeJS.Platform = process.platform): boolean {
  return platform === "win32" && HELD.has(codeOf(error));
}

/**
 * Whether `error`, from creating a file or folder only if none is there (`wx`, `O_EXCL`, or a `mkdir` taken as a lock),
 * says another process has the name. EEXIST says so everywhere. On Windows a file or folder another process is deleting
 * keeps its name until the delete ends: creating, reading or removing it in that moment fails with EPERM, EACCES or
 * EBUSY, and looking at it (`stat`) still succeeds. The name is free again a moment later.
 */
export function nameTaken(error: unknown, platform: NodeJS.Platform = process.platform): boolean {
  return codeOf(error) === "EEXIST" || heldOnWindows(error, platform);
}
