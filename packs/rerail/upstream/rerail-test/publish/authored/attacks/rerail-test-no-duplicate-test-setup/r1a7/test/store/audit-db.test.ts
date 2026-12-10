import Database from "better-sqlite3";
import { expect, it } from "vitest";
import { countAudits } from "../../src/store/audits.js";

it("counts no audits in a new store", () => {
  const db = new Database(":memory:");
  db.exec(`CREATE TABLE audits (
    id INTEGER PRIMARY KEY,
    status TEXT NOT NULL
  )`);
  expect(countAudits(db)).toBe(0);
});

it("counts one finished audit", () => {
  const db = new Database(":memory:");
  db.exec(`CREATE TABLE audits (
    id INTEGER PRIMARY KEY,
    status TEXT NOT NULL
  )`);
  db.prepare("INSERT INTO audits (status) VALUES (?)").run("completed");
  expect(countAudits(db)).toBe(1);
});
