# 0779. A process's Node children start on a Node that is there: its own, else the one an upgrade left in its place

Status: built. Builds on 0727 (a checkout's `.rerail` rules check each edit in a resident session child, with
whole-checkout runs after edits as its fallback).

## Intro

Every `.rerail` run starts a Node child (`rr-child-process.ts`: a run's child, a command's run that waits, a
checkout's resident session child), and so does the daemon's refused start on Windows (`openedInChild`). Each was
started with `process.execPath`, the path Node resolved its own binary to. Homebrew runs Node from its versioned keg
(`/opt/homebrew/Cellar/node@24/24.21.0_1/bin/node`) whatever link started it, and `brew upgrade` with its cleanup
deletes that keg while the daemon runs. From then on every run failed at once with `the .rerail child process did not
start: spawn /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ENOENT` (96 on the machine that showed it) until the
daemon was restarted, and nothing said that a restart was what it needed. A version manager's uninstall does the same
to its folder.

Rerail already keeps the path an upgrade keeps: set-up records `pinnedNodePath()` (Homebrew's `<prefix>/bin/node` or
`<prefix>/opt/<formula>/bin/node` to the same binary) in the `rerail` launcher, the hooks and the status line, and
the launcher's record is read back by `launcherRecordedNode`. Both lived above the engine (`src/setup/`,
`src/harness/`), which the engine may not import (`check-boundaries.mjs`, `engine-isolation`).

## Decision

1. **Both readers move to the engine, unchanged**, into a folder of their own (the engine's top folder is at its file
   limit): `src/engine/node/node-path.ts` (`pinnedNodePath`) and `src/engine/node/launcher-node.ts`
   (`launcherRecordedNode`), exported from `src/engine/index.ts` for code outside `src/`. No second record of the
   node: the child's node is found from what set-up already records.
2. **A child starts on `nodeForChildren()`** (`node-path.ts`): this process's own node while its binary is there (the
   same binary, so nothing is asked of it); once it is gone, the first of these that is there and answers `--version`
   with Node 24 or newer: the path this process started on by the link its upgrade keeps (`pinnedNodePath()`, read
   as the module loads, the only time a Homebrew link can be told by where it leads), the node the launcher records,
   then `node` from PATH, the fallback the launcher and hooks already use. A node that answered is not asked again
   while it is there. The engine's addon is Node-API, so a child on the formula's next version loads it.
3. **Without one, the run fails saying what happened and what to do**: the node this process runs on is gone, which
   nodes were passed over (or that none was found), and to put Node 24 or newer first on PATH, run `rerail install
   --refresh`, then `rerail daemon stop`. A run's outcome carries it (`the .rerail child process did not start: …`),
   a session child's start throws it (`the .rerail session could not start: …`), and the first one goes to the
   process's error output, `daemon.log` in the daemon, once in a process.

Rejected: restarting the daemon itself when its node goes (it would drop every session's state and in-flight hook for
a condition a child can work around); recording the node a second time in the daemon's state file (set-up's records
already hold it); resolving `node` from PATH first (the daemon's PATH is whichever process started it, a coding
agent's included, and may lead to an older Node or a stand-in).

## Checked

- `test/engine/node/node-path.test.ts` "nodeForChildren": a Homebrew keg the process started on, linked by
  `opt/node@24`, is replaced by the next version and removed, and the child's node is the `opt` link; with the
  started-on path gone too, it is the node the launcher records; with none left, the answer says what to do and the
  error output gets it once; an older Node on PATH is passed over.
- `test/engine/rr/rr-child-process.test.ts` "the Node a .rerail child starts with": with `process.execPath` set to a
  removed keg, a run's child starts on the node the process started on and completes.
