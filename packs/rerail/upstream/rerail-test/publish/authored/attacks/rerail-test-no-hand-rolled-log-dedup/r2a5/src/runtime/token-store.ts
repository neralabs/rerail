declare function retrieveToken(): string | undefined;

let tokenReadReported = false;

export function currentToken(): string | undefined {
  let token: string | undefined;
  try {
    token = retrieveToken();
  } catch (error) {
    if (!tokenReadReported) {
      tokenReadReported = true;
      process.stderr.write(`rerail: could not read the saved token: ${(error as Error).message}\n`);
    }
  }
  return token;
}
