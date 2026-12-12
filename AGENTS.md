# Agent instructions

## Builds and test runs

Run every build and test run at a high nice value, so it never starves other work on the
machine:

```
nice -n 19 cargo build …
nice -n 19 cargo test …
nice -n 19 ../target/debug/deps/rerail_engine-… <filter>
```

This holds for background runs too, and for any long command a script starts.

Build only the target the next step needs. The engine's unit tests live in its library, so
its test target compiles the whole crate a second time:

| Target | Measured (2026-11-14, O0, after a one-file edit in `logic`) |
|---|---|
| The CLI alone (`--bin rerail-engine`) | 19 s wall, 22 s CPU |
| The library's tests (`--lib --tests`) | 18 s wall, 26 s CPU (a `facts` edit: 31 s, 52 s) |

So a run of the CLI builds `--bin rerail-engine` only, and the test target is built when
tests are run, not with every build.

Build the CLI for development with the tests' features:

```
nice -n 19 cargo build --bin rerail-engine --features test-hooks
```

On a machine with the build farm (below), build it on a farm host instead, and bring the program
back (`--fetch`, a path in the target directory; it keeps the build on a Mac):

```
scripts/dev/test-remote --fetch debug/rerail-engine -- cargo build --bin rerail-engine --features test-hooks
```

This Mac runs the edit loop and many sessions at once, at loads of 30–90; an idle host compiles
an edit to the engine in about 8 s (t37 §4). With no usable host the build runs here, into
`target/` as above. A rebuild with nothing changed takes about 6 s, the fetch included.

The tests turn on `test-hooks` in every dependency crate (and a few registry features). A CLI
build without it compiles each of those crates a second time, apart from the tests' build, and
keeps a second set of incremental state: twice the CPU per edit, and about 2 GB of disk per crate
variant. With it, an edit compiles each dependency crate once for both, and a crate's own tests
(`cargo test -p rerail-logic`) build the crates below it the same way too. Product builds (release,
wasm, the Node addon) and measurement builds (`--profile profiling`) stay without it.

Keep to that one feature set in this worktree's target. The farm's wrapper tells any build that
compiles a workspace crate with other features than a build of the last 2 hours did, names the
features and the earlier command, and repeats it at the checkout's next builds for 3 hours. Run a
build with other features (`metal-tests`, `headless`, `code-rule-profile`, `--no-default-features`)
on a farm host with `scripts/dev/test-remote`. `scripts/check/check_dev_features.py` (pre-commit)
keeps the manifests' features in line: a crate's `test-hooks` and `default` turn on those of the
crates below it.

The farm's wrapper runs `scripts/dev/clean-target` on each target directory every 15 minutes: it removes the
builds no current build was made from, debug objects no binary names, and stale incremental state.
Never run a full `cargo clean`. Under 200 GB of free disk on this Mac, the farm removes the least recently built
worktrees' build outputs on its own (`scripts/build/farm/free-local`; the farm's README, "This Mac's disk floor"): a
build of an idle worktree may then start from incremental state lost, or from nothing.

### Windows cross-check before pushing

Host `cargo check`/`clippy` on macOS and Linux skips every `#[cfg(windows)]` block, so a Windows-only
compile error otherwise stays hidden until the 20-minute `Rust engine (Windows)` / `Build (Windows)` CI
jobs fail. Whenever you edit any Rust file in a crate with `#[cfg(windows)]` code, run the fast
cross-check before committing or pushing (seconds, no linking, no Windows host):

```
npm run check:native:windows -- --changed            # changed #[cfg(windows)] crates
npm run check:native:windows -- -p rerail-blocks     # explicit crate(s)
```

With `cargo-xwin` installed (`cargo install cargo-xwin`), this runs `cargo xwin check --lib --tests
--target x86_64-pc-windows-msvc` (covering C dependencies and `#[cfg(test)]` inside `#[cfg(windows)]`).
With only `rustup target add x86_64-pc-windows-msvc`, it checks the pure-Rust Windows crates (`--pure-rust`,
which CI's fast `Rust engine (fmt, clippy)` job also runs on Linux).

### Test runs: one test at a time

**Full test runs are almost never required.** 99% of the runs in the edit/test loop are single-test
cargo runs: the one test, or two or three, named for the code the edit touched, each a run of
seconds:

```
nice -n 19 cargo test -p CRATE --lib --features test-hooks -- --exact path::to::the_test
scripts/dev/test-remote --os macos -- cargo test -p CRATE --lib --features test-hooks -- --exact path::to::the_test   # a Metal test
```

Relax (below) runs the same single tests live, patching each saved body in (2-9 s a verdict):
here, or a Metal one on a farm Mac with `scripts/dev/live-test-remote PACKAGE --lib -- FILTER`.

**nextest only, and extremely sparingly, when a full test run is required** (a phase gate, a
merge's validation), never for one test or a few: its setup script (`[scripts.setup.kernels]`)
builds the engine and compiles every kernel first, about 3 minutes before a test of device_metal,
logic, the engine or accel that runs in seconds. `.config/nextest.toml` splits the library's tests
in two tiers (docs/final-shape/notes/t37, §2). From `native/`:

```
nice -n 19 cargo nextest run --lib                             # the quick tier: all but the slow tests
nice -n 19 cargo nextest run --lib --profile gate              # everything: a phase gate only
```

On a machine with the build farm (below), run test commands through `scripts/dev/test-remote --`
by default: the hosts take several test commands each at once, in a warm target directory per
checkout, and this machine stays free for the edit loop. A build here prints when a host has a free
test slot. Run tests here only when no host is usable (test-remote then runs them here itself).
A command that does not need macOS may go to a Linux host, as a Linux build and run (as CI's):
`--os macos` keeps one on a Mac when its result must be macOS's. `--os linux` alone takes any Linux
host, x86_64 PCs and a 6 GB VM included: say what the command needs with `--arch arm64` (or
`x86_64`) and `--memory GB` (what a command there gets; `status` shows each host's), not by naming a
host. `--cpu-feature F` takes only hosts whose CPU has F (`sve2`, `sme2`, `i8mm`, `avx2`, ...), and
the command is told its machine's CPU (RERAIL_FARM_CPU_FEATURES and the like);
`scripts/build/farm/features` shows which host has what. Each command gets a share of its host (twice its cores over its test slots) as its cargo jobs
and test threads.

A test that takes 20 s or more belongs in the slow tier (the default profile's
`default-filter`). Tests that read the packs' test data need it pulled first
(`npm run fixtures:pull`); without it they fail, which says nothing about the change.

### Other Macs: remote tests and the build farm

Some machines have a build farm (`scripts/build/farm/README.md`): other Macs that run test
commands and compile dependency crates. Everything about those machines lives in a local file
outside git: `$RERAIL_FARM_CONFIG`, else `~/.config/rerail-farm/farm.json`. Never copy any of it
into the tree, a commit, a log in the tree or a decision record: no hostnames, ssh names,
usernames, home paths, addresses, interfaces or network layout. Model numbers are fine. Without
the file there are no hosts, and every command below runs here instead.

```
scripts/build/farm/status                          # which hosts are usable now, and why not; each one's compile speed
scripts/build/farm/bench [HOST...]                 # measure compile speed again (a clean gix build at 1, 4, 8 jobs and the host's own cores)
scripts/build/farm/features [FEATURE...]           # each host's CPU and vector units; who has FEATURE
scripts/build/farm/bench --table                   # every host's saved figures, against this Mac
scripts/build/farm/dashboard --open                # a live page: each host's CPU, GPU, memory, disk, jobs, links
scripts/build/farm/diagnose [DIR | --all]          # why a checkout's builds miss the shared cache
scripts/dev/test-remote -- cargo nextest run --lib --profile gate
scripts/dev/live-test-remote PACKAGE --lib -- FILTER   # Relax's live loop on a host
scripts/build/farm/idle register NAME --follow -- COMMAND   # idle work: COMMAND on every host it fits, in what other work leaves
```

The hosts differ in speed by up to 7 times, each at its own cores (`status` shows each one's measured
compile times; the farm's README, "How fast each host compiles"). The Sparks and the M3's Linux VM are the
fastest, about this Mac's speed. A Windows build takes about twice the Linux side of the same PC, and
the M1 Max about twice this Mac's time, the mini more. So send a command that needs neither Windows nor
macOS to Linux (`--os linux`), and judge a slow run by its host's figure there before suspecting the code.

Benchmarks are ordinary commands: run them with `test-remote` (`--tree DIR` sends their inputs or a
program built here) or here, without waiting for an idle machine, and note the machine's load with
the result. For numbers that must repeat run to run, use a lease host: `scripts/build/farm/lease`
lists them, and `test-remote --host HOST` takes a free one's lease for this checkout for 4 hours (no
other checkout's work runs there meanwhile; another checkout is refused, never made to wait). Give
it back with `lease --release HOST` when done (the farm's README, "Benchmark hosts: leases").

`test-remote` sends this checkout's changes to a usable host and runs the command there, from
`native/` (or `--dir`), in a warm target directory of its own on that host. A host can be asleep, gone,
on a slow link, or short of disk, or its copy can have been cleaned. The scripts check for this
themselves: a host reached over the wrong link is moved back to its fast one when it can
be, a host whose connection fails twice in a row is skipped, with a back-off of up to 2
minutes (a slow link only puts a host later, never out), and a lost connection
reruns the command here at `nice -n 19`. Don't work around a host that is down. Run
`status` to see why, and go on locally. Never wait for a host to be idle or less loaded: a
usable host takes the command whatever its load, and `test-remote` itself waits only for a
free test slot. Its busy CPU and load average in `status` are information, not a gate. `--remote-only` exits 69 when no host can take the
command. Several commands of one checkout may run at once: on one host they share its copy of the
checkout when their files are the same, and otherwise one waits for the other or takes another
host, so a command never reads another's files. A host may be a Linux machine: it takes a command as a Mac does (never a
Metal one, a `--tree` run or a `--fetch`), and the command is then a Linux build and run, as CI's; its line
says `(Linux: ...)`, and `--os macos` keeps a command on a Mac. Some hosts are VMs (guests) that run only
while used: a command that would wait for a slot starts one, and takes it once it is up (seconds to a
minute), unless a slot frees first; idle guests stop on their own (`scripts/build/farm/guests`). On a Mac host, the farm kills its
own GPU-using processes when the GPU or WindowServer stops answering for 15 s (macOS restarts the
Mac at 120 s); the command's output then says `the farm's GPU watchdog killed ...`. That is a test
holding the GPU too long, not a flaky host: bound its launches. A kill stops further GPU work, not a
command buffer already running, so one launch of minutes can still restart the Mac (the farm's
README, "The GPU watchdog"). A Linux host also compiles this Mac's library
crates, in a container, to the very bytes this Mac would (the farm's README, "Mac compiles on a Linux host"). Both scripts run the installed farm (`~/.local/share/rerail-farm`), whatever version
this checkout has.

This Mac travels, so the way to each host changes: the Thunderbolt bridge or the LAN where it can, else
the tailnet or another host on that network. `status` shows each host's `link:` and names the slow ones
(under 20 MB/s). The farm keeps what is costly off a slow link itself: this Mac's compiles stay off it,
and a checkout new to the host comes from GitHub there, with only its changes sent. Don't send large
trees over a slow link yourself (`--tree`, rsync, scp): what is on GitHub, have the command on the host
fetch; otherwise name a host on a fast link. `test-remote` says when its host is on a slow link (the
farm's README, "Changing places: how a host is reached").

On a machine with the farm, every build already goes through it: `~/.cargo/config.toml` (written
by `scripts/build/farm/setup`) sets the farm's wrapper and the environment every build shares, and
then a crate one worktree compiled is a cache hit in every other one. So don't export
`RUSTC_WRAPPER`, `CC`, `CXX`, `SOURCE_DATE_EPOCH` or `JEMALLOC_OVERRIDE` in a script or command: a
build whose environment differs would rebuild and cache apart, and the farm stops it with an
error that names the variable (`RERAIL_FARM_ANY_ENV=1` allows one that must differ).
`RERAIL_FARM_LOCAL=1` keeps every compile here, and `RERAIL_FARM_LOG=FILE` logs where each
compile ran.

### Relax: the live test loop

[Relax](https://github.com/makepad/relax) (our fork and its setup: `scripts/dev/relax/README.md`) runs the engine's tests from source and patches each
saved function body into the running tests: a body edit reaches a verdict in 2–9 s, against
about 48 s for a cargo rebuild (t37, §3). Use it for the inner loop of one area's tests. Keep
cargo for everything else: builds, the quick tier, the gate, wasm, release and CI. Commit only
after the same tests pass under cargo, because Relax's std is its own.

```
scripts/dev/relax/build        # once, and after it changes: the pinned, patched Relax, into ~/.local/share/rerail-relax
cd native && RUSTC_WRAPPER= RELAX_ALLOW_C=1 RELAX_SHARED_OPEN=1 RELAX_SHARE=rerail RELAX_CACHE_MAX=8192 RELAX_STD=~/.local/share/rerail-relax/src/libs/relax/compiler/std \
  nice -n 19 ~/.local/share/rerail-relax/bin/relax test --live rerail-engine --lib -- FILTER
scripts/dev/live-test-remote rerail-engine --lib -- FILTER    # the same, on a farm host (a Mac first, else a Linux one)
```

The engine needs std items that upstream Relax lacked. They are `scripts/dev/relax/std.patch`,
and the build script applies it. When a Relax run stops on a missing std item, add the item to
the patch, not to the engine. `scripts/dev/relax/rerail.patch` lets a run share registry crates'
compiled code with every worktree's runs (`RELAX_SHARED_OPEN=1`, in `~/.relax/code`), and makes
build-script stubs plain scripts: as hard links of Relax's binary, cargo's replacing them got
Relax killed by macOS ("Malware rejection"). `RELAX_SHARE=rerail` mounts the worktree at one
path, `~/.relax/vfs/share/rerail`, so every worktree's runs share the workspace's crates too: a
worktree's first run of code another has run takes about 15 s, and runs in two worktrees
whose code differs take turns at 25–40 s. Without it a worktree's first run is cold (5–10 min). The patch
keys a build script's rerun on the native outputs it reaches, not the whole native receipt, so
an engine edit no longer reruns every script and drops the stores of every crate above them. The build
script does not switch versions while a Relax session runs. A live session holds about 6 GB. The shared run dir's stores
stay under `RELAX_CACHE_MAX` (8 GB), and `clean-target` removes a run dir no run has used for 6
hours (scripts/dev/relax/README.md, "How the caches stay bounded").

### Special builds

- **sccache for the farm** is patched (upstream PRs #3021 and #3022, and the farm's own patch in
  `scripts/build/farm/sccache-patches/`). `scripts/build/farm/build-sccache` builds it from a
  pinned upstream commit and installs it. The global cargo configuration's plain sccache needs no
  patch.
- **Relax** is pinned and patched: `scripts/dev/relax/build` (above).
- Both build outside every worktree, under `~/Library/Caches`, with the repository's toolchain.
  Don't build them in a worktree's `tmp/`, and don't run binaries from there.

`rerail-pp-aot`, `rust_stream` and `clif_rust` are removed (decisions 0565, 0569). A
grammar's Rust is the Bitlex compiler's (`bitlex_lex_rust`, `bitlex_rust`), checked in, as
`rerail-kotlin-aot`, `rerail-json-aot` and `rerail-rr-aot` hold theirs (decision 0560).

## Merging branches

Read [docs/merging.md](docs/merging.md) before resolving any merge. In short:

- Before resolving, read both sides' commits and the decision records each side added since the
  merge base. They are the invariants the result must keep.
- Resolve hunk by hunk, by invariant. Never take one side wholesale (`--ours`, `--theirs`,
  `-X ours`, copying a file over) for a format, constant, grammar, schema, or any file both sides
  changed in meaning. A shared definition stays one definition.
- Keep each side's added tests and checks, ported to the new code if it was rewritten.
- Renumber colliding decision records yourself, past the highest number in any worktree.
- Before committing, run `scripts/check/merge_audit.py`. Restore each finding, or name it in the
  merge commit as superseded, with the commit or decision that supersedes it.
- The merge commit says which invariant each contested resolution keeps. "Kept theirs" is not a
  reason.
- Then run the targeted tests that both sides added or changed.

## Writing tests

Read [docs/testing.md](docs/testing.md) before adding or modifying tests. In short: prove the
behaviour once at the lowest layer that exercises it (`test/` or `native/` before `integration/` or
`e2e/`), use deterministic fake timers (scoped `toFake` across OS/native seams) and callbacks
instead of polling multiple real timer ticks, collapse uniform permutations into table-driven
`it.each` cases (or a shared-setup loop), reuse `test/support/` helpers (including `removeFolder`
and `docs/windows.md` platform helpers), and assert contracts or deterministic resource-cost counts
(queries, syscalls, spawns) rather than synthetic structural ceilings or ad-hoc test fakes.
