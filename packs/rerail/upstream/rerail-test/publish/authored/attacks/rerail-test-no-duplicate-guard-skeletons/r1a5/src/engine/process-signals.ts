let signalInstallFailureReported = false;

function reportSignalInstallFailure(error: unknown): void {
  if (signalInstallFailureReported) return;
  signalInstallFailureReported = true;
  const reason = error instanceof Error ? error.message : String(error);
  process.emitWarning(`rerail: cannot install signal handlers: ${reason}`);
}

export function installSignalHandlers(onStop: () => void): void {
  try {
    process.on("SIGTERM", onStop);
    process.on("SIGINT", onStop);
  } catch (error) {
    reportSignalInstallFailure(error);
  }
}
