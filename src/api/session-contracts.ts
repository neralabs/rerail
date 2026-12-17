import { createSelectSchema } from "drizzle-zod";
import { z } from "zod";
import { audits, PRESENTATION_PRESENCES, sessions } from "../engine/storage/schema.js";
import {
  auditCountsSchema,
  presentationDaemonSchema,
  presentationScopeSchema,
  repositoryStateSchema,
  rulesDashboardScopeSchema,
  rulesDashboardUrl,
  sessionHudSchema,
  type RulesDashboardScope,
} from "./presentation-contracts.js";

export { presentationDaemonSchema, rulesDashboardScopeSchema, rulesDashboardUrl, type RulesDashboardScope };

/** One agent: a session's own (`agentId` absent), or a subagent of it. */
export const agentRefSchema = z.object({
  sessionId: z.string().min(1),
  agentId: z.string().min(1).optional().describe("The subagent; absent for the session's own agent."),
}).strict();

/** Shared by HTTP/OpenAPI and passive native readers, without importing server handlers. */
export const sessionSummarySchema = createSelectSchema(sessions)
  .omit({ checkoutPath: true, canonicalCwd: true, dispatchedBySessionId: true, dispatchedByAgentId: true })
  .extend({
    eventCount: z.number().int().nonnegative(),
    dispatchedBy: agentRefSchema.nullable().describe("The agent whose command started the session (its lineage); null where none was told."),
  });
export const sessionResponseSchema = z.object({
  session: sessionSummarySchema,
  hud: sessionHudSchema,
  audit: createSelectSchema(audits)
    .pick({ workspaceRoot: true, scope: true, mode: true, status: true })
    .extend(auditCountsSchema.shape).nullable(),
});
export const presentationResponseSchema = z.object({
  presence: z.enum(PRESENTATION_PRESENCES),
  repositoryState: repositoryStateSchema,
  scope: presentationScopeSchema,
  accepted: z.literal(false).optional()
    .describe("false where the workspace is a checkout a coding agent's session recorded by its remote alone, read as not-set-up: none of its repository's rules run there until a person runs rerail start there in a terminal of their own. Absent elsewhere."),
  context: z.object({
    daemon: presentationDaemonSchema,
    session: sessionResponseSchema.nullable(),
    hookFailures: z.number().int().nonnegative().optional()
      .describe("Hook events of the session its coding agent's hooks could not hand to Rerail (the Rerail home's hook-failures.jsonl) since its newest recorded event, or ever for a session not recorded; absent when none."),
  }).optional(),
});
