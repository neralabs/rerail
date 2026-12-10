/** Whether the current outage of the daemon link was written to stderr; cleared when the link answers again. */
let outageReported = false;

/** Notes that the daemon did not answer: written once per outage, not once per failed ping. */
function reportLinkDown(error: unknown): void {
  if (outageReported) return;
  outageReported = true;
  process.stderr.write(`rerail: the daemon stopped answering: ${error instanceof Error ? error.message : String(error)}\n`);
}

/** The link answered: a later outage is reported again. */
function reportLinkUp(): void {
  if (!outageReported) return;
  outageReported = false;
  process.stderr.write("rerail: the daemon answers again\n");
}

export async function ping(send: () => Promise<void>): Promise<boolean> {
  try {
    await send();
    reportLinkUp();
    return true;
  } catch (error) {
    reportLinkDown(error);
    return false;
  }
}
