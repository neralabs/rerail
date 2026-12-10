export interface RuleProblem {
  readonly ruleId: string;
  readonly message: string;
}

/** Writes each distinct problem of one check once, and returns how many lines were written. */
export function printProblems(problems: readonly RuleProblem[], out: NodeJS.WritableStream = process.stderr): number {
  const said: string[] = [];
  for (const problem of problems) {
    const line = `rerail: ${problem.ruleId}: ${problem.message}\n`;
    if (!said.includes(line)) {
      said.push(line);
      out.write(line);
    }
  }
  return said.length;
}
