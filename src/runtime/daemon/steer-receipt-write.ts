import { serialize } from "node:v8";
import type { AdapterSession } from "../../engine/adapter-contract.js";
import { physicalPath, withinCheckout } from "../../engine/catalog/checkout-control.js";
import { checkoutAccepted, lookupCheckout } from "../../engine/catalog/repository-registry.js";
import { stableJsonText } from "../../engine/stable-json.js";
import { openRerailDatabase, type RerailDatabase } from "../../engine/storage/database.js";
import type { RecordWrite } from "../../engine/storage/record-writes.js";
import { checkouts, events, sessions } from "../../engine/storage/schema.js";
import type { SteerReceipt } from "../event-protocol.js";

/** The event payload shape recorded for a steer delivery receipt. */
export interface SteerReceiptEvent {
  readonly sessionId: string;
  readonly eventId: string;
  readonly kind: "steering-delivered";
  readonly payload: { readonly ruleIds: string[] };
}

/** The event a steer's receipt is recorded as: its id is the receipt's, so a receipt recorded twice counts once. */
export function steerEvent(session: AdapterSession, receiptId: string, ruleIds: readonly string[]): SteerReceiptEvent {
  return { sessionId: session.sessionId, eventId: `steering-delivered:${receiptId}`, kind: "steering-delivered", payload: { ruleIds: [...ruleIds] } };
}

function isForeignKeyFailure(error: unknown): boolean {
  const cause = error instanceof Error && "cause" in error ? error.cause : error;
  return typeof cause === "object" && cause !== null && "code" in cause && cause.code === "SQLITE_CONSTRAINT_FOREIGNKEY";
}

function resolveSessionCheckoutPath(database: RerailDatabase, cwd: string): string {
  const real = physicalPath(cwd);
  return database.select({ path: checkouts.checkoutPath }).from(checkouts).all()
    .map(row => row.path)
    .filter(path => withinCheckout(path, real))
    .sort((left, right) => right.length - left.length)[0] ?? real;
}

function checkoutRepository(database: RerailDatabase, cwd: string): string | null {
  try {
    const checkout = lookupCheckout(database, cwd);
    return checkout === undefined || !checkoutAccepted(database, checkout) ? null : checkout.repositoryKey;
  } catch {
    return null;
  }
}

/** Builds a database write that records one steer receipt without pulling in the full session store or Zod. */
export function steerReceiptWrite(databasePath: string, { session, receiptId, ruleIds }: SteerReceipt): RecordWrite {
  const database = openRerailDatabase(databasePath, { readonly: true });
  let repositoryId: string | null;
  try {
    repositoryId = checkoutRepository(database, session.cwd);
  } finally {
    database.$client.close();
  }
  const event = steerEvent(session, receiptId, ruleIds);
  const row: typeof events.$inferInsert = {
    sessionId: event.sessionId,
    eventId: event.eventId,
    kind: event.kind,
    observedAt: Date.now(),
    payloadJson: stableJsonText(event.payload) ?? JSON.stringify({ encoding: "node:v8" }),
    payloadV8: serialize(event.payload),
  };
  const restore: typeof sessions.$inferInsert = { ...session, repositoryId, startedAt: Date.now(), endedAt: null };
  return target => {
    try {
      target.insert(events).values(row).onConflictDoNothing().run();
    } catch (error) {
      if (!isForeignKeyFailure(error)) throw error;
      const checkoutPath = restore.checkoutPath ?? resolveSessionCheckoutPath(target, restore.cwd);
      target.insert(sessions).values({ ...restore, checkoutPath }).onConflictDoNothing().run();
      target.insert(events).values(row).onConflictDoNothing().run();
    }
  };
}
