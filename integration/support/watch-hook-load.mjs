import { registerHooks } from "node:module";

// Observe resolution attempts without changing what Node loads. The main bundle used to import SQLite directly.
registerHooks({
  resolve(specifier, context, nextResolve) {
    if (specifier === "better-sqlite3" || specifier.endsWith("/hook-fallback.js")) {
      process.stderr.write(`Unexpected hook dependency: ${specifier}\n`);
    }
    return nextResolve(specifier, context);
  },
});
