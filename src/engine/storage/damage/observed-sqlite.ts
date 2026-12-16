import Database from "better-sqlite3";
import { reportDatabaseError } from "./database-damage.js";

/** Report before a caller can catch, translate or discard the error. Never change what the caller catches. */
function observed<Args extends unknown[], Result>(path: string, call: (...args: Args) => Result, ready?: (result: Result) => void) {
  return function (this: unknown, ...args: Args): Result {
    try {
      const result = call.apply(this, args);
      ready?.(result);
      return result;
    } catch (error) {
      reportDatabaseError(path, error);
      throw error;
    }
  };
}

/** SQLite reads pages as it steps a statement, including on the iterator's next call. Modes like raw() return this same statement. */
function watchStatement(path: string, statement: Database.Statement): void {
  // Look up each method at execution time so a SQL counter sees statements prepared before counting began.
  const methods: Database.Statement = Object.getPrototypeOf(statement);
  statement.run = observed(path, (...args: unknown[]) => methods.run.apply(statement, args));
  statement.get = observed(path, (...args: unknown[]) => methods.get.apply(statement, args));
  statement.all = observed(path, (...args: unknown[]) => methods.all.apply(statement, args));
  statement.iterate = observed(path, (...args: unknown[]) => methods.iterate.apply(statement, args), rows => {
    rows.next = observed(path, rows.next);
  });
}

/** The driver runs BEGIN and COMMIT itself, outside the statements it hands to us. */
function watchTransactions(path: string, client: Database.Database): void {
  const transaction = observed(path, client.transaction.bind(client));
  client.transaction = fn => {
    const run = transaction(fn);
    const start = observed(path, run);
    return Object.assign(start, {
      default: start,
      deferred: observed(path, run.deferred),
      immediate: observed(path, run.immediate),
      exclusive: observed(path, run.exclusive),
    });
  };
}

/** All connections to the Rerail file, including those that must not run schema upgrades. Only wrap this handle. */
export function openObservedSqlite(path: string, options: Database.Options): Database.Database {
  const client = observed(path, () => new Database(path, options))();
  client.exec = observed(path, client.exec);
  client.pragma = observed(path, client.pragma);
  const prepare = client.prepare.bind(client);
  client.prepare = <Params extends NonNullable<unknown>, Row>(sql: string) => {
    const statement = observed(path, () => prepare<Params, Row>(sql))();
    watchStatement(path, statement);
    return statement;
  };
  watchTransactions(path, client);
  return client;
}
