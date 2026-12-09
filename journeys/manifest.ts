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
  /** The situations a session is put in (`support/situations.ts`): where it writes, how, and what came before. */
  situations?: string[];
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
      situations: ["where:main-checkout", "write:claude-code:edit-tool", "write:codex:shell", "write:cursor:edit-tool", "before:clean", "sessions:one", "install:fresh", "network:online"],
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
      situations: ["where:main-checkout", "write:claude-code:edit-tool", "before:clean", "sessions:one", "install:upgraded-from-latest", "install:upgraded-from-older-release", "network:online"],
    },
  },
  {
    id: "registry-faults",
    file: "flows/registry-faults.journey.ts",
    tier: "scripted",
    covers: {
      // "update": the slow update to the candidate runs today's latest's updater; the candidate's own runs only its
      // check of npm, since nothing on npm is newer than it.
      commands: ["setup", "start", "update", "update status"],
      situations: ["install:fresh", "install:upgraded-from-latest", "network:online", "network:offline", "network:registry-error"],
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
      situations: ["where:main-checkout", "write:claude-code:edit-tool", "write:codex:shell", "write:cursor:edit-tool", "before:new", "sessions:one", "install:fresh", "network:online"],
    },
  },
  {
    id: "commands",
    file: "generated/commands.journey.ts",
    tier: "scripted",
    covers: { commands: runCommands(), situations: ["install:fresh", "network:online"] },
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
      situations: ["where:main-checkout", "before:clean", "sessions:one", "install:fresh", "network:online"],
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
      situations: ["where:main-checkout", "write:claude-code:edit-tool", "before:clean", "sessions:one", "install:fresh", "network:online"],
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
      situations: ["where:main-checkout", "write:claude-code:edit-tool", "before:clean", "sessions:one", "install:fresh", "network:online"],
    },
  },
  {
    id: "pack-upgrade",
    file: "flows/pack-upgrade.journey.ts",
    tier: "scripted",
    covers: {
      commands: ["packs", "packs add", "packs update", "packs remove"],
      routes: ["GET /api/rule-packs", "GET /api/repository/rules"],
      situations: ["before:new", "install:fresh", "network:online"],
    },
  },
  {
    id: "feedback",
    file: "flows/feedback.journey.ts",
    tier: "scripted",
    covers: {
      commands: ["feedback", "feedback list"],
      routes: ["GET /api/violations"],
      hosts: ["claude-code"],
      situations: ["where:main-checkout", "write:claude-code:edit-tool", "before:clean", "sessions:one", "install:fresh", "network:online"],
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
      situations: ["where:main-checkout", "write:claude-code:edit-tool", "before:clean", "sessions:one", "install:fresh", "network:online"],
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
      situations: ["where:main-checkout", "write:claude-code:edit-tool", "before:clean", "sessions:one", "install:fresh", "network:online"],
    },
  },
  {
    id: "worktree",
    file: "flows/worktree.journey.ts",
    tier: "scripted",
    covers: {
      commands: ["session"],
      routes: ["GET /api/repository/rules", "GET /api/violations", "GET /api/audits", "GET /api/sessions/{sessionId}"],
      hosts: ["claude-code"],
      situations: ["where:main-checkout", "where:linked-worktree", "write:claude-code:edit-tool", "write:claude-code:shell", "write:git-command", "before:old-violations", "sessions:one", "install:fresh", "network:online"],
    },
  },
  {
    id: "old-violations",
    file: "flows/old-violations.journey.ts",
    tier: "scripted",
    covers: {
      routes: ["GET /api/violations", "GET /api/sessions/{sessionId}"],
      hosts: ["claude-code"],
      situations: ["where:main-checkout", "write:claude-code:edit-tool", "write:claude-code:shell", "write:git-command", "before:old-violations", "sessions:two", "install:fresh", "network:online"],
    },
  },
  {
    id: "shell-writes",
    file: "flows/shell-writes.journey.ts",
    tier: "scripted",
    covers: {
      routes: ["GET /api/violations", "GET /api/sessions/{sessionId}"],
      hosts: ["claude-code", "codex", "cursor"],
      situations: ["where:main-checkout", "where:other-worktree", "write:claude-code:shell", "write:codex:edit-tool", "write:cursor:shell", "before:clean", "sessions:one", "install:fresh", "network:online"],
    },
  },
  {
    id: "noisy-rule",
    file: "flows/noisy-rule.journey.ts",
    tier: "scripted",
    covers: {
      routes: ["GET /api/violations", "GET /api/sessions/{sessionId}", "PUT /api/repository/settings"],
      hosts: ["claude-code"],
      situations: ["where:main-checkout", "write:claude-code:edit-tool", "before:clean", "sessions:one", "install:fresh", "network:online"],
    },
  },
  {
    id: "two-sessions",
    file: "flows/two-sessions.journey.ts",
    tier: "scripted",
    covers: {
      commands: ["provenance claim", "provenance dispatch"],
      routes: ["GET /api/violations", "GET /api/sessions/{sessionId}", "PUT /api/provenance/claims", "PUT /api/provenance/dispatch"],
      hosts: ["claude-code"],
      situations: ["where:main-checkout", "where:other-worktree", "write:claude-code:edit-tool", "write:claude-code:shell", "before:clean", "sessions:two", "install:fresh", "network:online"],
    },
  },
  {
    id: "day-two",
    file: "flows/day-two.journey.ts",
    tier: "scripted",
    covers: {
      commands: ["daemon stop", "daemon start", "start", "rules add"],
      routes: ["GET /api/repositories", "GET /api/violations", "GET /api/sessions/{sessionId}"],
      hosts: ["claude-code"],
      situations: ["where:main-checkout", "where:other-worktree", "write:claude-code:edit-tool", "before:clean", "sessions:one", "install:day-two", "network:online"],
    },
  },
  {
    id: "teammate-clone",
    file: "flows/teammate-clone.journey.ts",
    tier: "scripted",
    covers: {
      commands: ["setup"],
      routes: ["GET /api/repositories", "GET /api/repository/rules", "GET /api/violations", "GET /api/sessions/{sessionId}", "GET /api/presentation", "POST /api/checkouts/accept"],
      hosts: ["claude-code"],
      situations: ["where:main-checkout", "write:claude-code:edit-tool", "before:old-violations", "sessions:one", "install:fresh", "network:online"],
    },
  },
  {
    id: "api-routes",
    file: "flows/api-routes.journey.ts",
    tier: "scripted",
    covers: {
      commands: ["settings"],
      routes: [
        "GET /api/presentation", "GET /api/presentation-preferences", "PUT /api/presentation-preferences", "DELETE /api/presentation-preferences",
        "GET /api/coding-agents", "GET /api/sessions/{sessionId}/events", "GET /api/sessions/{sessionId}/work-links", "PUT /api/sessions/{sessionId}/work-links",
        "GET /api/sessions/{sessionId}/audit-settings", "PATCH /api/sessions/{sessionId}/audit-settings", "GET /api/rerail-rules",
        "GET /api/library-rules/{id}", "PUT /api/library-rules/{id}", "DELETE /api/library-rules/{id}",
        "POST /api/library-rules/{id}/move", "POST /api/library-rules/{id}/remove-local", "POST /api/repository/aliases",
        "PUT /api/repository/follow-gitignore", "POST /api/repository/start", "POST /api/repository/stop", "POST /api/repository/reset",
        "GET /api/rule-packs/published",
      ],
      hosts: ["claude-code"],
      situations: ["where:main-checkout", "write:claude-code:edit-tool", "before:clean", "sessions:one", "install:fresh", "network:online"],
    },
  },
  {
    id: "agent-skills",
    file: "agent/skills.journey.ts",
    tier: "agent",
    covers: {
      commands: ["setup", "status", "version", "state", "stop", "start", "session", "manage", "show-me", "update", "install"],
      skills: ["install", "rerail-create", "rerail-bug-report"],
      slashCommands: ["rerail", "rerail-manage", "rerail-create", "rerail-stop", "rerail-start", "rerail-update", "rerail-uninstall", "rerail-help", "rerail-show-me", "rerail-bug-report"],
      routes: ["GET /api/repositories", "GET /api/repository", "GET /api/repository/rules", "GET /api/library-rules", "GET /api/rule-packs", "GET /api/violations"],
      hosts: ["claude-code"],
      situations: ["where:main-checkout", "write:claude-code:edit-tool", "before:clean", "sessions:one", "install:fresh", "network:online"],
    },
  },
  {
    id: "real-agents",
    file: "agent/real-agents.journey.ts",
    tier: "agent",
    covers: {
      commands: ["setup", "rules test", "rules add"],
      routes: ["GET /api/violations"],
      hosts: ["claude-code", "codex", "cursor", "omp", "pi"],
      situations: ["where:main-checkout", "write:claude-code:edit-tool", "write:codex:shell", "write:cursor:edit-tool", "write:omp:edit-tool", "write:pi:edit-tool", "before:clean", "sessions:one", "install:fresh", "network:online"],
    },
  },
  {
    id: "cursor-cloud",
    file: "agent/cursor-cloud.journey.ts",
    tier: "agent",
    covers: {
      hosts: ["cursor"],
      situations: ["install:cursor-cloud"],
    },
  },
];
