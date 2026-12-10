/** The files `entry` loads, each after the files it imports; a cycle is said and broken where it closes. */
export function importOrder(entry: string, importsOf: (file: string) => readonly string[]): string[] {
  const order: string[] = [];
  const visiting = new Set<string>();
  const done = new Set<string>();
  const visit = (file: string): void => {
    if (done.has(file)) return;
    if (visiting.has(file)) {
      console.warn(`rerail: import cycle through ${file}`);
      return;
    }
    visiting.add(file);
    for (const next of importsOf(file)) visit(next);
    visiting.delete(file);
    done.add(file);
    order.push(file);
  };
  visit(entry);
  return order;
}
