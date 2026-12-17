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
  // Keep methods installed by prepare. Only inherited methods follow later changes to the prototype.
  const methods: Database.Statement = Object.getPrototypeOf(statement);
  function method<K extends "run" | "get" | "all" | "iterate">(name: K, inherited: Database.Statement[K]): Database.Statement[K] {
    return Object.hasOwn(statement, name) ? statement[name] : inherited;
  }
  statement.run = observed(path, method("run", (...args) => methods.run.apply(statement, args)));
  statement.get = observed(path, method("get", (...args) => methods.get.apply(statement, args)));
  statement.all = observed(path, method("all", (...args) => methods.all.apply(statement, args)));
  statement.iterate = observed(path, method("iterate", (...args) => methods.iterate.apply(statement, args)), rows => {
    rows.next = observed(path, rows.next);
  });
}

/** The driver runs BEGIN and COMMIT itself, outside the statements it hands to us. */
function watchTransactions(path: string, client: Database.Database): void {
  client.transaction = fn => {
    const run = observed(path, () => (Database.prototype.transaction<typeof fn>).call(client, fn))();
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
  // A busy-wait guard may start after the connection opens. Look up each driver method when it runs.
  client.exec = observed(path, sql => Database.prototype.exec.call(client, sql));
  client.pragma = observed(path, (source, options) => Database.prototype.pragma.call(client, source, options));
  client.prepare = <Params extends NonNullable<unknown>, Row>(sql: string) => {
    const statement = observed(path, () => (Database.prototype.prepare<Params, Row>).call(client, sql))();
    watchStatement(path, statement);
    return statement;
  };
  watchTransactions(path, client);
  return client;
}
