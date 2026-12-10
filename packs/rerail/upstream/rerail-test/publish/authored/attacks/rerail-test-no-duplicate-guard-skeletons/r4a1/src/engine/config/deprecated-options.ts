const deprecationsSaid = new Set<string>();

/** Warns once per process about each deprecated option a configuration still uses. Every config reader calls this. */
export function warnDeprecatedOption(option: string, detail: string): void {
  if (deprecationsSaid.has(option)) return;
  deprecationsSaid.add(option);
  process.emitWarning(`rerail: the option "${option}" is deprecated: ${detail}`, { code: "RERAIL_DEPRECATED" });
}

export function readTimeout(config: Record<string, unknown>): number {
  if ("timeoutSeconds" in config) {
    warnDeprecatedOption("timeoutSeconds", "use \"timeoutMs\" instead");
    return Number(config.timeoutSeconds) * 1000;
  }
  return Number(config.timeoutMs ?? 30000);
}
