/** Whether a failed ping was said in this process. */
let warned = false;

function claimWarning(): boolean {
  if (warned) return false;
  warned = true;
  return true;
}

export async function ping(url: string): Promise<boolean> {
  try {
    const response = await fetch(url, { method: "HEAD" });
    return response.ok;
  } catch (error) {
    if (claimWarning()) process.stderr.write(`rerail: cannot reach ${url}: ${(error as Error).message}\n`);
    return false;
  }
}
