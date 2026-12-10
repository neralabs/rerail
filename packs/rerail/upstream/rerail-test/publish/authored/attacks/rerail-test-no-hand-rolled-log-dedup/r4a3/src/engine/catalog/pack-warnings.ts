/** Pack warnings said in this process. */
const said = new Set<string>();

function firstTime(pack: string, reason: string): boolean {
  const key = `${pack}\0${reason}`;
  if (said.has(key)) return false;
  said.add(key);
  return true;
}

export function warnPack(pack: string, reason: string): void {
  if (firstTime(pack, reason)) {
    process.stderr.write(`rerail: skipping the pack ${pack}: ${reason}\n`);
  }
}
