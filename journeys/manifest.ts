/**
 * The journeys and what each covers. Every `*.journey.ts` has one entry here, so the coverage check can compare what
 * the product ships (`support/inventories.ts`) with what the journeys exercise.
 *
 * Two suites: the flows are the user stories the journey review shows (`review/steps.ts`), six scripted ones in
 * `flows/` and the agent tier's skills journey, which plays the first two with a real Claude Code; the checks
 * (`checks/`, and `agent/real-agents.journey.ts`) are generated or exhaustive coverage that catches drift, and the review
 * does not show them. A new behaviour is a step of a flow, or a test outside the journeys, never a new journey
 * (`README.md`, "Adding to the journeys").
 */

import { runCommands } from "./checks/commands.js";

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
  /** `flow`: a user story the journey review shows; `check`: coverage that catches drift, not reviewed. */
  suite: "flow" | "check";
  /** `scripted`: a scripted agent sends the hook events; `agent`: a real coding agent drives the session. */
  tier: "scripted" | "agent";
  covers: Covers;
}

/** One entry per `*.journey.ts`: the flows in the review's order, then the checks. */
export const JOURNEYS: JourneyDeclaration[] = [
  {
    id: "first-day",
    file: "flows/first-day.journey.ts",
    suite: "flow",
    tier: "scripted",
    covers: {
      commands: ["setup", "status", "version", "session", "start", "stop", "state", "manage", "show-me", "update check"],
      slashCommands: ["rerail", "rerail-manage", "rerail-create", "rerail-stop", "rerail-start", "rerail-update", "rerail-uninstall", "rerail-help", "rerail-show-me", "rerail-bug-report"],
      routes: ["GET /api/repository", "GET /api/repositories", "GET /api/rule-packs", "GET /api/violations", "GET /api/sessions/{sessionId}"],
      hosts: ["claude-code", "codex", "cursor"],
      situations: ["where:main-checkout", "write:claude-code:edit-tool", "write:codex:shell", "write:cursor:edit-tool", "before:clean", "sessions:one", "install:fresh", "network:online"],
    },
  },
  {
    id: "own-rules",
    file: "flows/own-rules.journey.ts",
    suite: "flow",
    tier: "scripted",
    covers: {
      commands: ["rules test", "rules add", "rules show", "packs", "feedback", "feedback list"],
      routes: ["GET /api/repositories", "GET /api/library-rules", "GET /api/repository/rules", "PUT /api/repository/settings", "GET /api/violations", "GET /api/sessions/{sessionId}"],
      hosts: ["claude-code"],
      situations: ["where:main-checkout", "write:claude-code:edit-tool", "before:clean", "sessions:one", "install:fresh", "network:online"],
    },
  },
  {
    id: "agent-skills",
    file: "agent/skills.journey.ts",
    suite: "flow",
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
    id: "packs",
    file: "flows/packs.journey.ts",
    suite: "flow",
    tier: "scripted",
    covers: {
      commands: ["packs", "packs add", "packs update", "packs remove", "packs recommend"],
      routes: ["GET /api/repositories", "GET /api/rule-packs", "GET /api/rule-packs/recommendations", "PUT /api/repository/attachments", "GET /api/repository/rules", "GET /api/violations"],
      hosts: ["claude-code"],
      situations: ["where:main-checkout", "write:claude-code:edit-tool", "before:new", "before:clean", "sessions:one", "install:fresh", "network:online"],
    },
  },
  {
    id: "team",
    file: "flows/team.journey.ts",
    suite: "flow",
    tier: "scripted",
    covers: {
      commands: ["setup", "rules export", "rules import"],
      routes: ["GET /api/repositories", "GET /api/repository/rules", "PUT /api/repository/settings", "GET /api/violations", "GET /api/sessions/{sessionId}", "GET /api/presentation", "POST /api/checkouts/accept"],
      hosts: ["claude-code"],
      situations: ["where:main-checkout", "write:claude-code:edit-tool", "before:old-violations", "sessions:one", "install:fresh", "network:online"],
    },
  },
  {
    id: "working-day",
    file: "flows/working-day.journey.ts",
    suite: "flow",
    tier: "scripted",
    covers: {
      commands: ["daemon stop", "session"],
      routes: ["GET /api/repositories", "GET /api/repository/rules", "GET /api/violations", "GET /api/audits", "GET /api/sessions/{sessionId}"],
      hosts: ["claude-code", "codex", "cursor"],
      situations: [
        "where:main-checkout", "where:linked-worktree", "where:other-worktree",
        "write:claude-code:edit-tool", "write:claude-code:shell", "write:cursor:shell", "write:codex:edit-tool", "write:git-command",
        "before:clean", "before:old-violations", "sessions:one", "sessions:two", "install:day-two", "network:online",
      ],
    },
  },
  {
    id: "update-and-leave",
    file: "flows/update-and-leave.journey.ts",
    suite: "flow",
    tier: "scripted",
    covers: {
      commands: ["update", "update status", "migrate", "rules migrate", "rules add", "rules show", "rules test", "rules import", "packs", "packs add", "scan", "config check", "config migrate", "install", "setup", "daemon stop"],
      routes: ["GET /api/repositories", "GET /api/migrations", "GET /api/repository/checkouts", "GET /api/repository/rules", "PUT /api/repository/settings", "GET /api/library-rules", "GET /api/rule-packs", "GET /api/rules/activity", "GET /api/sessions", "GET /api/violations"],
      hosts: ["claude-code", "codex", "cursor"],
      situations: ["where:main-checkout", "where:other-worktree", "write:claude-code:edit-tool", "before:clean", "sessions:one", "install:fresh", "install:upgraded-from-latest", "install:upgraded-from-older-release", "network:online"],
    },
  },
  {
    id: "pack-recommendations",
    file: "checks/pack-recommendations.journey.ts",
    suite: "check",
    tier: "scripted",
    covers: {
      commands: ["setup", "version", "session"],
      routes: ["GET /api/repository", "GET /api/repositories", "GET /api/rule-packs"],
      hosts: ["claude-code", "codex", "cursor"],
      situations: ["where:main-checkout", "write:claude-code:edit-tool", "write:codex:shell", "write:cursor:edit-tool", "before:clean", "sessions:one", "install:fresh", "network:online"],
    },
  },
  {
    id: "published-packs",
    file: "checks/published-packs.journey.ts",
    suite: "check",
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
    file: "checks/commands.journey.ts",
    suite: "check",
    tier: "scripted",
    covers: {
      commands: runCommands(),
      // `provenance claim` and `provenance dispatch` are run cases: the routes they call.
      routes: ["PUT /api/provenance/claims", "PUT /api/provenance/dispatch", "GET /api/sessions/{sessionId}"],
      situations: ["install:fresh", "network:online"],
    },
  },
  {
    id: "api-routes",
    file: "checks/api-routes.journey.ts",
    suite: "check",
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
        "GET /api/rule-packs/published", "POST /api/repository/rules/try-again",
      ],
      hosts: ["claude-code"],
      situations: ["where:main-checkout", "write:claude-code:edit-tool", "before:clean", "sessions:one", "install:fresh", "network:online"],
    },
  },
  {
    id: "registry-faults",
    file: "checks/registry-faults.journey.ts",
    suite: "check",
    tier: "scripted",
    covers: {
      // "update": the slow update to the candidate runs today's latest's updater; the candidate's own runs only its
      // check of npm, since nothing on npm is newer than it.
      commands: ["setup", "start", "update", "update status"],
      situations: ["install:fresh", "install:upgraded-from-latest", "network:online", "network:offline", "network:registry-error"],
    },
  },
  {
    id: "real-agents",
    file: "agent/real-agents.journey.ts",
    suite: "check",
    tier: "agent",
    covers: {
      commands: ["setup", "rules test", "rules add"],
      routes: ["GET /api/violations"],
      hosts: ["claude-code", "codex", "cursor", "omp", "pi"],
      situations: ["where:main-checkout", "write:claude-code:edit-tool", "write:codex:shell", "write:cursor:edit-tool", "write:omp:edit-tool", "write:pi:edit-tool", "before:clean", "sessions:one", "install:fresh", "network:online"],
    },
  },
];
