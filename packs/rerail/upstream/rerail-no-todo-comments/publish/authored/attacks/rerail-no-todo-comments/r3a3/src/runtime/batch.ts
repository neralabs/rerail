export function flush(batch: string[]): string[] {
  // Todo handle an empty batch without writing a blank line
  return batch.map(line => `${line}\n`);
}
