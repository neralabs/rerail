/**
 * The journeys and what each covers. Every `*.journey.ts` has one entry here, so the coverage check can compare what
 * the product ships (`support/inventories.ts`) with what the journeys exercise.
 */

import { runCommands } from "./generated/commands.js";

/** The items of each inventory a journey exercises; the values are the inventory's own keys. */
export interface Covers {
  commands?: string[];
  skills?: string[];
  slashCommands?: string[];
  routes?: string[];
  hosts?: string[];
}

export interface JourneyDeclaration {
  /** A short, unique name. */
  id: string;
  /** The journey's file, relative to `journeys/`. */
  file: string;
  /** `scripted`: a scripted agent sends the hook events; `agent`: a real coding agent drives the session. */
  tier: "scripted" | "agent";
  covers: Covers;
}

/** One entry per `*.journey.ts`; each journey's task adds its own. */
export const JOURNEYS: JourneyDeclaration[] = [
  {
    id: "fresh-install",
    file: "flows/fresh-install.journey.ts",
    tier: "scripted",
    covers: {
      commands: ["setup", "status", "version"],
      routes: ["GET /api/repository", "GET /api/repositories", "GET /api/rule-packs"],
      hosts: ["claude-code", "codex", "cursor"],
    },
  },
  {
    id: "upgrade",
    file: "flows/upgrade.journey.ts",
    tier: "scripted",
    covers: {
      commands: ["update", "update status", "rules add", "packs"],
      routes: ["GET /api/library-rules", "GET /api/rule-packs", "GET /api/rules/activity", "GET /api/sessions", "GET /api/violations"],
      hosts: ["claude-code"],
    },
  },
  {
    id: "packs",
    file: "generated/packs.journey.ts",
    tier: "scripted",
    covers: {
      commands: ["packs", "packs add"],
      routes: ["GET /api/repository/rules", "PUT /api/repository/settings", "GET /api/violations", "GET /api/rules/activity", "GET /api/sessions/{sessionId}"],
      hosts: ["claude-code", "codex", "cursor"],
    },
  },
  {
    id: "commands",
    file: "generated/commands.journey.ts",
    tier: "scripted",
    covers: { commands: runCommands() },
  },
  {
    id: "slash-commands",
    file: "flows/slash-commands.journey.ts",
    tier: "scripted",
    covers: {
      commands: ["start", "stop", "state", "manage", "show-me", "update check"],
      slashCommands: ["rerail", "rerail-manage", "rerail-create", "rerail-stop", "rerail-start", "rerail-update", "rerail-uninstall", "rerail-help", "rerail-show-me", "rerail-bug-report"],
      routes: ["GET /api/violations", "GET /api/sessions/{sessionId}"],
      hosts: ["claude-code", "codex", "cursor"],
    },
  },
  {
    id: "rule-creation",
    file: "flows/rule-creation.journey.ts",
    tier: "scripted",
    covers: {
      commands: ["rules test", "rules add", "rules show", "session"],
      routes: ["GET /api/library-rules", "GET /api/repository/rules"],
      hosts: ["claude-code"],
    },
  },
  {
    id: "pack-creation",
    file: "flows/pack-creation.journey.ts",
    tier: "scripted",
    covers: {
      commands: ["packs add", "packs recommend"],
      routes: ["GET /api/rule-packs/recommendations", "PUT /api/repository/attachments"],
      hosts: ["claude-code"],
    },
  },
  {
    id: "pack-upgrade",
    file: "flows/pack-upgrade.journey.ts",
    tier: "scripted",
    covers: { commands: ["packs", "packs add", "packs update", "packs remove"], routes: ["GET /api/rule-packs", "GET /api/repository/rules"] },
  },
  {
    id: "feedback",
    file: "flows/feedback.journey.ts",
    tier: "scripted",
    covers: {
      commands: ["feedback", "feedback list"],
      routes: ["GET /api/violations"],
      hosts: ["claude-code"],
    },
  },
  {
    id: "move-rules",
    file: "flows/move-rules.journey.ts",
    tier: "scripted",
    covers: {
      commands: ["rules export", "rules import"],
      routes: ["GET /api/repository/rules", "PUT /api/repository/settings", "GET /api/violations"],
      hosts: ["claude-code"],
    },
  },
  {
    id: "uninstall",
    file: "flows/uninstall.journey.ts",
    tier: "scripted",
    covers: {
      commands: ["install", "setup", "rules show"],
      routes: ["GET /api/repositories", "GET /api/library-rules", "GET /api/sessions", "GET /api/violations"],
      hosts: ["claude-code", "codex", "cursor"],
    },
  },
];
