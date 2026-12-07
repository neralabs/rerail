# The build farm

One compiler cache for every Rerail worktree on this Mac, and the other Macs for what it misses.

## Intro

Most worktrees edit one crate. Each still compiled every other crate itself, because a compiler cache
keyed on the checkout's path saw each worktree's crates as different. The farm fixes both halves:

- **Sharing.** Every compile goes through one sccache server (port 4227, its own cache in
  `~/Library/Caches/rerail-farm/sccache`). It is a patched sccache: the worktrees are its *basedirs*,
  so a crate's key holds paths relative to its checkout, and `--remap-path-prefix` makes its outputs
  the same in every checkout. A crate compiled in one worktree is a hit in all the others.
  This needs the engine not to write its checkout's path into its build (decision 0224).
- **Spreading.** On a miss, a library crate from cargo's registry compiles on another Mac when one
  has a free core (the hosts of the local configuration, reached by ssh; see Configuration). It
  reads its sources from the host's own registry, in place, after a check that they are the same
  files; the live mirror sends its dependencies' `.rmeta` files into the host's farm root, only
  what changed since the last send, and the outputs come back, the same bytes as a compile here.
- **One configuration, one version.** Every Rerail build on this Mac has the same wrapper and the
  same environment, from `~/.cargo/config.toml`, and a build that differs is stopped, not quietly
  compiled apart. Every worktree runs the one installed farm.
- **Editing.** A workspace crate that misses is being edited here: it compiles incrementally on
  this Mac, never on another, so its next edit starts from that state. Until 2 hours after its last
  compile it skips the cache, as without the farm. A crate that was a hit has no incremental state: its first
  edit compiles it whole. A hot compile runs rustc with the `--remap-path-prefix` arguments sccache
  gives a miss (`sccache_remaps`): rustc counts them in its incremental state's options, and
  without them each change between the two ways threw the state away. The first edit after a
  miss then compiled every crate it reached whole: 10 crates, 524 s CPU, against 45 s with them
  (farm 59).

```
cargo ──▶ rustc-wrapper ──┬─ hot crate ───────────────▶ rustc -C incremental (here)
                          └─ else ─▶ sccache :4227 ──┬─ hit ─▶ outputs from the shared cache
                                                     └─ miss ─▶ farm-rustc ─┬─ lib ─▶ mirror ─▶ a host
                                                                            └─ else ─▶ rustc (here)
```

What is never remote: build scripts, proc macros, binaries and tests (they link), the workspace's
own crates and any crate whose build script wrote sources (they are this machine's paths only:
see "The farm's root on a host"), a registry crate the host lacks or has otherwise, and any
compile whose send or run failed there, or whose outputs named the host's root: it runs here
instead, and only that run's output is shown.

## Files

| File | Role |
|---|---|
| `rustc-wrapper` | cargo's `RUSTC_WRAPPER` |
| `farm-rustc` | the compiler the farm's sccache runs on a miss |
| `farm-cc` | build scripts' C and C++ compiler (`CC`; `farm-c++` for `CXX`): clang through the farm's sccache |
| `farm.py` | all of them |
| `mirror.py` | the live mirror's daemon here, and the call a compile makes to it |
| `farm-agent` | the live mirror's end on each host, and (`exec`) a test command there |
| `gpu-guard` | a Mac host's GPU watchdog: kills the farm's GPU users when the GPU or WindowServer stalls ("The GPU watchdog") |
| `cargo-linux` | cargo for the Linux hosts' target, from this Mac ("Building for the Linux hosts here") |
| `linux-sysroot` | copies a Linux host's headers and libraries for `cargo-linux` |
| `connect` | ssh's `ProxyCommand` for a host: the Thunderbolt bridge, the LAN, the tailnet, or through another host, whichever works from where this Mac is ("Changing places") |
| `test-mirror` | a test of the mirror against an agent run here: a file the checkout deleted goes from the host's copy; files as they are in the checkout's commit come from GitHub |
| `test-mac-compiles HOST` | a test of this Mac's compiles on HOST: a small crate's library compiles (proc-macros, `OUT_DIR`, bundled C) go there through the farm, and each output must be this Mac's bytes |
| `status` | what the farm can use now: each host probed, and why one is not usable; each host's compile benchmark |
| `features` | each host's CPU: its model, vector units and lengths, every feature by one set of names; which hosts have given features ("CPU features") |
| `bench` | the compile benchmark: a clean `gix` build at 1, 4 and 8 jobs and at its own cores on each host, kept in the farm's state for `status` ("How fast each host compiles") |
| `dashboard` | a live page of every host and this Mac: CPU (farm, fleet, the machine's own, idle), GPU, memory, disk, the compile cache's hit rate and problems, jobs, reachability, round trip, traffic ("Dashboard") |
| `sampler` | the dashboard's end on each machine: one JSON line of its state every 3 seconds |
| `free-local` | this Mac's disk floor: the trash, then Rerail's least recently built builds go under `local_min_free_gb` |
| `host-sccache` | installs the patched sccache on the hosts for their own compile cache, a Linux architecture's built once on a host of it ("A host's compile cache") |
| `idle`, `idle.py` | idle work: a registered command run on every host it fits, at the lowest priority, frozen or stopped by the host's own rules ("Idle work") |
| `provision.py` | provisions a host the same as every other of its system: on Linux packages, docker, rustup, the toolchain with the Mac target's std, cargo-nextest, the farm's sccache; on a Mac rustup, the toolchain, cargo-nextest, git-lfs, Xcode's Metal Toolchain; `setup` runs it on the running hosts and the farm on each guest it starts ("Provisioning a Linux host") |
| `host-privacy` | keeps the farm's files on the hosts out of Time Machine, and (`--spotlight`, with sudo) Spotlight |
| `setup` | installs all of it here, the machine's cargo configuration, a configuration to fill in, and the toolchain on each host |
| `cargo-config` | writes the farm's part of `~/.cargo/config.toml` (`--check` reports) |
| `build-sccache` | builds the patched sccache from upstream and runs `setup` with it |
| `sccache-patches/` | the patches on upstream sccache: `0000` PRs #3021 and #3022, `0001` the farm's own |
| `farm.example.json` | a configuration to start from (generic names), copied to `~/.config/rerail-farm/farm.json` |

## Setup

```
scripts/build/farm/build-sccache     # the patched sccache, then setup with it
scripts/build/farm/setup             # setup alone (keeps the installed sccache)
```

The sccache is upstream at the commit `build-sccache` pins, with PRs #3021
(`SCCACHE_BASEDIRS_REMAP_PATHS`) and #3022 (`SCCACHE_BASEDIRS_VERBATIM_ENV_DEPS`) as merged on it
(`sccache-patches/0000`), and the farm's patch (`0001`). Its source and build stay in
`~/Library/Caches/rerail-farm/sccache-src`. Until the PRs land upstream, a newer base means
merging them again and exporting `0000` anew. The farm's patch caches
the crate types that link when `SCCACHE_CACHE_LINKED` is set (proc macros, build scripts, the
engine's cdylib, test harnesses: upstream never does), keyed also on the linker's and the SDK's versions; accepts
`--extern proc_macro` without a path; and keeps `SOURCE_DATE_EPOCH`, which upstream drops, so a C
file that uses `__TIME__` (mimalloc's) is cached. A test harness is shared by the checkouts because
no crate reads its checkout's path as it compiles (decision 0224; `scripts/check/ci/path-free-builds.mjs`
checks it in CI). On Linux the wrapper copies a program it got from the cache (a build script, a
test) to a file of its own before cargo runs it: the server's other threads hold the file it wrote
open until they exec, and running it failed with "Text file busy". Nothing of the farm is installed on a host:
`farm-agent` is sent with each command and run by the host's `/usr/bin/python3`.
Each host needs ssh without a password (its name in `farm.json` is a name ssh connects to: a `Host`
entry of `~/.ssh/config`), the toolchain of `rust-toolchain.toml` (`setup` installs it) and
`cargo-nextest` for `scripts/dev/test-remote`.

## One configuration

A compile is reused across worktrees only when it is the same compile: the same wrapper (the
farm's, whose sccache keys a crate by its paths relative to its checkout), and the same
environment for its build scripts. A build script reruns, and every crate above it rebuilds and
keys apart, when a variable it reads changes: `CC` set by one script and not by another, or
`JEMALLOC_OVERRIDE` (a 612 s rebuild of the engine's tree, 2026-11-15). So there is one place for
them, the machine's `~/.cargo/config.toml`, which every checkout reads wherever it is (`setup` runs
`cargo-config`, which writes it and keeps the file's other keys):

```toml
[build]
rustc-wrapper = "<home>/.local/share/rerail-farm/rustc-wrapper"

[env]
CC = { value = "<home>/.local/share/rerail-farm/farm-cc", force = true }
CXX = { value = "<home>/.local/share/rerail-farm/farm-c++", force = true }
SOURCE_DATE_EPOCH = { value = "0", force = true }
```

`force` makes cargo's value win over one a script exports. Other projects read the same file: the
wrapper sends their compiles to plain sccache and `farm-cc` to clang, as before. A Rerail build
that still differs is stopped with an error that names the difference:

- The wrapper refuses a compile whose environment is not `farm.CANONICAL` (`CC`, `CXX`,
  `SOURCE_DATE_EPOCH`), or that has one of `farm.FORBIDDEN` set (`JEMALLOC_OVERRIDE`: it links a
  prebuilt jemalloc that a version bump in Cargo.lock would not notice). A forced value cannot
  differ at all. `SOURCE_DATE_EPOCH` is not forced: Rerail's own `.cargo/config.toml` sets it as a
  plain string, and cargo cannot merge that with a forced one, so every build there would fail.
  A forbidden variable has no value to force (an empty `JEMALLOC_OVERRIDE` is a missing file to
  its build script). The refusal comes at the build's first compile, but cargo reruns a build
  script whose binary is built without calling rustc, so that build script has run once with
  the variable: one rebuild follows, and the build fails, rather than every later build quietly
  rebuilding. cargo's own probes (`--print`) are never refused: cargo keeps their output, a
  failure included, in `target/.rustc_info.json`, and would repeat the refusal after its cause
  was gone.
- The engine's build script refuses a build whose `RUSTC_WRAPPER` is not the farm's, on a machine
  with the farm's configuration: an exported `RUSTC_WRAPPER` overrides the configuration's, and
  then the farm's wrapper never runs to check. Relax (`RELAX_STD` set) builds without one.
- `RERAIL_FARM_ANY_ENV=1` allows a build that must differ (a measurement of the compiler).

Without `CC` and `CXX` every new target directory compiles the build scripts' C again (SQLite's
alone takes 90 s at a load of 80).

## One version

The daemon, the wrapper and the agents on the hosts are the installed farm
(`~/.local/share/rerail-farm`), one version for every worktree; `test-remote` and
`live-test-remote` run it too, not their checkout's copy, and say when their checkout's is newer.
`farm.VERSION` numbers it: `setup` refuses to install an older version over a newer one, or
over an install from a commit this checkout has not merged (`installed-from`: a branch's farm
changes at the same version were lost so, 2026-11-21) (`--force` does both), the daemon refuses a caller of another version, and stops taking compiles once `setup`
installs another (it finishes the ones it has; the next compile starts the new one). A change to
the farm's protocol or to what a host keeps raises `VERSION`.

## Old builds

Rerail's worktrees together write terabytes of builds a day: each edit of a workspace crate leaves
the previous build, its debug objects and its incremental state behind, and cargo never removes
them. So the wrapper starts `scripts/dev/clean-target --wait` (installed beside it) on a build's
target directory, at most once every 15 minutes per directory, detached and at nice 19. It waits for that
build to end (cargo's lock on the profile directory), then removes what no build can use any more:
another rustc's artifacts, builds that none of the current builds was made from (a mark and sweep
over cargo's own dependency records, an hour's grace), debug objects no binary names, incremental
state of crates no longer built or untouched for 2 hours, and Relax run dirs no run has used for
6 hours (a worktree's own `target/relax`, another share's, never the most recently used shared one
nor one a Relax process runs in: scripts/dev/relax/README.md). Each target
directory's runs are logged in `~/Library/Caches/rerail-farm/tidy/<key>.log`.
`RERAIL_FARM_NO_TIDY=1` keeps a build from starting one.

A host's target directories (`test-remote` and `live-test-remote` build there) are
cleaned the same way: when a command ends, the host's agent runs the cleaner on its target directory
(its text goes with the job), detached at nice 19, at most once every 15 minutes per directory, and
logs it in that directory's `.cleaned.log`. A profile directory another command builds in is skipped
and cleaned when that command ends. Its only Relax home is the farm's own, under the root. Before
farm 17 nothing did this: one host's target directories reached 207 GB, 195 GB of it leftovers, and
the host fell under `min_free_gb` (2026-11-16).

The root is pruned too, after a command ends, at most hourly, logged in `root.log` beside it: what
no run has read or written for 3 days goes (a directory none of whose files was used goes whole; in
a directory still in use, only the copies the mirror sent, which it sends again when a run needs
them; a file a command wrote stays while its directory is in use). While the host has less than
`min_free_gb` + 40 GB free, the same goes at 1 day idle, then 6 hours. The farm's Relax home is left
to the cleaner. A compile that misses a pruned copy fails once, runs on the build machine, and the
host is asked what it holds. Before farm 18 the root kept every copy and run output (95 GB on one
host). A file the mirror is asked about for a run counts as used from then on, each path is checked
again just before it goes (the walk's view of a big tree is minutes old by then), and a directory a
command runs in is never pruned (`busy.noindex` holds a lock per directory while it runs): before
farm 22 a pass removed a checkout's `Cargo.lock` and `rust-toolchain.toml` under a run that had just
been told they were there, and that run's cargo resolved its crates afresh on the host's default
toolchain. The commands' `TMPDIR` is the farm's (`tmp.noindex`), pruned the same way (every file
counts, not only the sent ones), so what their runs leave is the farm's to free.

#### A host short of disk

A host is never left out quietly. Under `min_free_gb` free, the probe that sees it starts
`farm-agent free` there (at most every 10 minutes): test targets no command runs in go, least
recently used first, then the rest are cleaned, then the root and `TMPDIR` go down to what the last
hour used, until `min_free_gb` + 40 GB are free. It logs the result in
`~/Library/Caches/rerail-farm/freeing/<host>.json` here, and when the host is still short the
farm shows a notification on this machine's screen (at most every 6 hours a host): how much it
freed, how much it still holds there, and that the rest is the host's own data. `status` and
`test-remote` say it too. The host stays in use down to `floor_free_gb` (20 GB, left to the host's
own work); under that it is out until the next probe finds room. Before farm 22 a host under 40 GB
free was simply skipped, while 1.8 TB of its own data, not the farm's 18 GB, had filled it.

## Told at the build

What an agent does wrong is printed in its own build output, not left for someone to find. At the
first compile of each cargo command the wrapper prints, as `warning: rerail-farm:` lines: a nice
value under 19, a rustc other than the checkout pins, a development build of the engine's CLI without
`--features test-hooks` (it compiles every dependency crate apart from the tests' build of it:
native/Cargo.toml), a workspace crate compiled with other features than a build of the same target
and profile in the last 2 hours did (a second variant, compiled at each edit with every crate above
it and with its own incremental state; said once per command and difference, with the crates, the
features and the earlier command, and repeated at the checkout's builds for 3 hours; the records are
in `~/Library/Caches/rerail-farm/variants/`), and the checkout's latest `diagnose --brief`
findings (another toolchain or cargo configuration than the active worktrees, profile settings that
differ, scripts that set the variables builds share), each with what to do. A cargo command that
runs tests here (`cargo test` or `cargo nextest run`, filtered or not) while a test host has a free
test slot is told the `test-remote` command that runs it there (`RERAIL_FARM_TESTS_HERE=1` when it must run here). After a cleaner run, at most hourly per checkout, the job writes
those findings (`~/Library/Caches/rerail-farm/findings/<key>`). A build that
turns the wrapper off (`RUSTC_WRAPPER=`) is stopped by `native/build.rs` instead, with the fix in
its message.
A variable builds must share (CC, CXX, SOURCE_DATE_EPOCH, JEMALLOC_OVERRIDE) stops the
build at the first compile. `RERAIL_FARM_QUIET=1` silences the warnings.

## A crate built against a replaced one

A library in a target directory can be replaced under the same file name and cargo fingerprint, and
keep a file time no newer than the crates built against it: cargo then sees all of them fresh, and
rustc refuses the next crate that links both (E0460 "found possibly newer version of crate", E0463,
or "compiled by an incompatible version of rustc"; cranelift_frontend against cranelift_codegen,
2026-11-21). A compile here that fails so compiles each refused crate again, from the record of its
last compile (`calls/`, for Rerail checkouts and registry crates), down to 3 levels of what that
crate links in turn, and then runs again. It says so as a `warning: rerail-farm:` line, and logs
each one in `~/Library/Caches/rerail-farm/stale-externs.log`, since what replaced the library is
still unknown.

## Configuration

The farm's configuration is local to this Mac and never in git: `$RERAIL_FARM_CONFIG` if set, else
`~/.config/rerail-farm/farm.json` (`farm.example.json` shows its shape). Without one there are no
hosts, and everything compiles and tests here, as without the farm.

| Key | Meaning |
|---|---|
| `hosts` | the hosts: `{"name", "cores", "enabled", "tests", "link", "unattended", "os", "nice", "max_target_gb"}` |
| `os` | `"macos"` (default) or `"linux"`: a Linux host runs test commands as Linux builds, Relax runs, and this Mac's library compiles in a container (below, "Linux hosts") |
| `mac_compiles` | `false` keeps a Linux host to tests and Relax runs: no compiles of this Mac's (default `true`) |
| `nice` | the nice value of `test-remote`'s commands there (default 10; 0 where the farm is an equal of the host's other work) |
| `fleet` | `true` on a node of Nera's job fleet: while any fleet job runs there (a container labelled `fleet.job`), the farm starts no command there, and asks again each minute. The two are equals: neither preempts the other, and what runs finishes |
| `name` | what ssh connects to (a `Host` entry of `~/.ssh/config`) |
| `enabled` | `false` leaves a host out (default `true`) |
| `tests` | whether `scripts/dev/test-remote` runs there (default `true`) |
| `by_name` | `true`: only a command that names the host (`--host`) runs there, and only such a command starts it (a guest). Nothing else picks it, compiles included: a billed cloud GPU VM, kept for the work that needs it |
| `test_slots` | how many `test-remote` commands the host runs at once (default: a third of its cores). One at a time left a 16-core host mostly idle while commands queued for 25 minutes; a command waits only when every slot of every host is taken, and goes to whichever frees first. A checkout's second command goes to another host when one has a slot (its commands on one host share a target directory, which cargo builds in one at a time) |
| `link` | the host's network interface the farm's traffic must arrive on (its fast link); unset: any |
| `min_free_gb` | under this much free disk, the farm frees its own data on the host and says so (default 40) |
| `local_min_free_gb` | this Mac's floor: under it, `free-local` removes Rerail's least recently built builds here (default 200) |
| `floor_free_gb` | the free disk left to the host's own work: under it the host is not used (default 20) |
| `max_target_gb` | the most a host's test target directories hold together (default 150 GB; per host too) |
| `tcp` | `false` keeps the live mirror's data on ssh (default `true`; also `RERAIL_FARM_TCP=0`) |

A host takes a compile per core while nobody has touched its keyboard or mouse for 5 minutes, and
half as many otherwise (`HIDIdleTime`). A host nobody sits at whose
trackpad reports touches on its own (one did, every 0.1–4 s, on 2026-11-15) is marked
`"unattended": true`: then its input counts for nothing. Compiles take slots in turn across the hosts (each host's
first slot, then each one's second), so every host works, not only the first listed. Not its load average: macOS's background analysis (Photos,
Spotlight) keeps that high on an idle Mac, at a priority every compile preempts.

### Linux hosts

A Linux host (`"os": "linux"`) runs `test-remote` commands, as a Linux build and run of the
checkout: the engine's Linux build is CI's, on Ubuntu 24.04. It also compiles this Mac's library
crates, after the Macs' slots (below, "Mac compiles on a Linux host").

`live-test-remote` runs Relax there too, once every Mac is taken (or with `--host`, `--os
linux`): the installed version's `bin/relax-linux`, which `scripts/dev/relax/build` makes with
`cargo-linux` once the sysroot below is here (scripts/dev/relax/README.md, fork change 10; a body edit's verdict 2.6 s after the save there). It is
a Linux run of the tests, as a `test-remote` one is.

`test-remote` gives a command to a Linux host as readily as to a Mac (farm 48; before, Macs went
first, and two Macs ran loads of 44 and 88 while the Linux hosts' 150 cores sat idle). Hosts on a
link of 8 MB/s or more through ssh go first (a slower one, such as a remote site's tunnel, costs
minutes a send), then slower links, then VMs on this Mac; within those, the
most free slots, then the most spare cores. A slow link only puts a host later; it never takes it
out ("Health"). Waiting commands take slots first come, first served (farm 60, `farm.SlotQueue`): each
holds a ticket in `tests/queue` naming the machines it would take now, and a freed slot goes to the
earliest one that would take it, not to whichever looks first. Without the line, a command held to
the M3 by `--host` waited 20 minutes while later commands took its slots as they freed. Both figures are measured through ssh: the round trip is the least of three (each
starts an ssh process, which a loaded Mac delays), and the throughput 32 MB through a plain pipe,
every 10 minutes. They fall when either machine is busy, so a low one is no proof of a slow link:
the order uses the best throughput of the last hour (`mbps_best`). A PC's 10 MB/s link read 4.6
to 10.5 in one afternoon, and on its latest figure it fell behind every Mac at each low one. Each command gets its share of its host
(`farm.cpu_share`: twice the cores over the test slots) as CARGO_BUILD_JOBS, NEXTEST_TEST_THREADS
and RUST_TEST_THREADS. A command that names Metal, sends a `--tree` (a program built here is a macOS
one) or fetches a program back (`--fetch`, a build for this Mac) runs on a Mac only; `--os` chooses
(`macos`, `linux`, `any`). The host's line says it is Linux, so a result
is never taken for a macOS one.

There the farm's directory is `~/.cache/rerail-farm` (XDG's), the mirror's attribute is
`user.org.rerail.farm.sent`, free disk is statvfs's, and the probe reads the arrival interface
with `ip`, the load from `/proc`, NFS mounts with `findmnt`. A server has no keyboard: it is never
attended.

#### Provisioning a Linux host

Every Linux host is provisioned the same, by `provision.py` (farm 75), and nothing is set up on one
by hand but ssh without a password:

- the build packages (`build-essential cmake clang libclang-dev libssl-dev pkg-config git zstd
  python3`) and docker, with the host's user in the `docker` group (the Mac compiles' container);
- no unattended upgrades (a background apt run is noise in a benchmark);
- rustup, the toolchain of `rust-toolchain.toml` with `aarch64-apple-darwin`'s std, and
  `cargo-nextest` at this Mac's version (`setup` records both in the installed farm's `provision.json`);
- the farm's sccache ("A host's compile cache").

The first two need root: sudo, or where the user has none but is in the `docker` group (the
Sparks), the packages are installed through docker, by apt run in the host's own root from a
container (`chroot /host`). With neither, it says what is missing. Each step is checked first, so a provisioned host costs one ssh
round trip. `setup` runs it on every running Linux host, and the farm on each guest it starts,
before the guest takes a command. Until farm 75 `setup` skipped a stopped guest ("checked when it
runs") and nothing else did, so a cloud host made after the last `setup`, or stopped at it, ran
commands without the compile cache or the Mac target's std; a new host was set up by a script of
its own, which left out what `setup` would have added.

A Mac host is provisioned by the same script (farm 77), with what a Mac lacks: rustup, the toolchain,
`cargo-nextest` at this Mac's version, git-lfs (by Homebrew), and Xcode's Metal Toolchain, which
Xcode downloads apart from itself (`xcodebuild -downloadComponent MetalToolchain`): without it
`xcrun metal` fails, and every build and test that compiles Metal shaders with it. Xcode itself is
installed by a person; a Mac without it is reported as missing. Until farm 77 `setup` installed only
the toolchain on a Mac, so a new or rebuilt Mac had no Metal Toolchain until someone noticed.

An x86_64 Linux host takes test commands, but not this Mac's compiles (`"mac_compiles": false`):
its rustc, compiling for `aarch64-apple-darwin`, gave 12 of `test-mac-compiles`' 42 outputs other
bytes than this Mac's (proc-macro2, regex-automata, libc; 2026-11-19). The agent uses the host's
own triple for its rustc and its proc-macro builds (farm 39), so the test can be run there again.

### Windows PCs, through WSL

A Windows PC joins as a Linux host: its WSL2 Ubuntu 24.04, reached by ssh directly, as the other
Linux hosts are. Nothing of the farm runs on Windows itself. Set up once, as an administrator:

- Windows' OpenSSH server (`Add-WindowsCapability -Online -Name OpenSSH.Server~~~~0.0.1.0`, the
  service automatic, PowerShell its shell), and a local administrator account for the farm,
  this Mac's key in `C:\ProgramData\ssh\administrators_authorized_keys` (icacls: Administrators
  and SYSTEM only). An Azure AD account cannot log in by key (sshd resets the connection), and
  a local account keeps the farm's files apart from the PC's user's.
- WSL (the features by `dism /online /enable-feature`, `Microsoft-Windows-Subsystem-Linux` and
  `VirtualMachinePlatform`, then Microsoft's WSL release MSI: the inbox `wsl --install` refuses
  over ssh), a restart, `wsl --install Ubuntu-24.04 --no-launch`.
- In the account's `.wslconfig`: `networkingMode=mirrored` (WSL has the PC's address), `memory`,
  `processors`, `vmIdleTimeout=-1`, and `instanceIdleTimeout=-1` under `[general]`. The Hyper-V
  firewall lets WSL's VMs take connections in (`Set-NetFirewallHyperVVMSetting` for WSL's creator
  id, a rule for the port), and a task with no trigger, as the account (S4U), runs
  `wsl.exe -d Ubuntu-24.04 -u root -- sleep infinity`: the farm starts it when a command needs the
  PC, with no one signed in, and ends the distribution once it idles ("Guests").
- In Ubuntu: systemd (`/etc/wsl.conf`), the packages a Linux host has (build-essential, cmake,
  clang, libclang-dev, libssl-dev, pkg-config, git, zstd, python3, docker.io), a `farm` user in
  `docker` with this Mac's key, and sshd on a port of its own (Windows' sshd has 22), password
  logins off. Then rustup and cargo-nextest as above, the host in `farm.json` as `"os": "linux"`
  (with its `link`, WSL's `eth0`), and `setup`.
- A laptop: on AC power, no sleep and no action on closing the lid (`powercfg`).

### A Linux VM on a Mac

A Mac host can run a Linux host beside itself: an Ubuntu 24.04 ARM VM made with Lima (Apple's
Virtualization framework, no licence; Parallels needs a valid one to start a VM), reached by ssh
through the Mac (`ProxyJump`, Lima's forwarded ssh port). Its configuration: `cpus`, `memory`,
`disk` (sparse), no mounts, a provision script with the Linux host's packages and a `farm` user in
`docker` holding the build machine's key; not started with the Mac (a guest: "Guests"). Then
rustup and cargo-nextest as above, its entry in `farm.json`, `setup`. An ARM VM gave
`test-mac-compiles`' 42 outputs as this Mac's bytes (2026-11-19), so it takes this Mac's compiles
too. Its CPU is the Mac's when it idles: a VM's vCPUs take nothing while no command runs.

A Mac with OrbStack can use an OrbStack machine instead (`orb create ubuntu:noble NAME`, its
limits by `orb config set machine.NAME.cpu` and `.memory_mib`, inside OrbStack's own memory
limit): the same packages and `farm` user, sshd on a port of its own, reached at the machine's
`.orb.local` name. On the build machine itself such a host takes Linux tests only
(`"mac_compiles": false`): this Mac's compiles sent to its own VM would gain nothing. Linux on a
Mac is a guest of macOS directly, never nested inside a Windows VM.

### Windows hosts

The same PC's Windows side is a host of its own (`"os": "windows"`), for Windows builds and runs
of the tests: `scripts/dev/test-remote --os windows -- cargo nextest run ...` (or `--host`). Its
entry names the machine's Linux entry (`"shares"`) and its farm directory on the Windows drive as
WSL mounts it (`"windows_dir": "/mnt/c/rf"`); ssh reaches it through the same WSL (a second ssh
name for it), and Windows itself through its own sshd (`"windows_ssh"`: the dashboard's sampler,
and a WSL guest's start and stop). Name the machine after its Windows entry (`pc1`) and its WSL
after it (`pc1-linux`): the PC is the host, its WSL a VM on it. When the WSL is a guest, a
Windows job starts it first (about 10 s). Then:

- One copy of a checkout per machine: the mirror sends to the Linux side's (WSL's own disk), and
  before a Windows command the agent brings the Windows drive's copy up to it: the files changed
  since the last time (size or time, from a manifest) in one tar stream to Windows' own `tar`,
  the files gone removed (`windows_sync`). Through WSL's mount of the drive the mirror wrote 13
  files a second; the stream wrote a checkout's 11,600 files in 14 s, and a repeat run's whole
  overhead is about 2 s (2026-11-19).
- The command runs natively: a batch file, run by Windows' `cmd` through WSL's interop at
  `BELOWNORMAL` priority (`LOW` for `nice -n 19`, which is taken off the command), its children
  inheriting it, with its target directory on the drive. A stopped run's Windows processes are
  ended by their command line (`taskkill /T`).
- Linux and Windows share the machine's test slots, so what is queued decides how many of each
  run; the CPU is the scheduler's, and WSL hands memory back as it idles (`autoMemoryReclaim`).
  The machine's card on the dashboard is Windows' (`sampler.ps1`, in Windows' own PowerShell over
  `windows_ssh`), and its WSL's card is that of a VM on it.

On Windows, once, as an administrator: Visual Studio Build Tools 2022 (the C++ workload, x64 and
ARM64 tools, the Windows 11 SDK, CMake, Clang), long paths on (`LongPathsEnabled`), the farm's
directory left out of Defender's scanning (`Add-MpPreference -ExclusionPath`), and in the farm's
account rustup with the pinned toolchain (`x86_64-pc-windows-msvc`, and the ARM64 target) and
cargo-nextest's Windows build in `%USERPROFILE%\.cargo\bin`.

### A Windows VM on a Mac

A Windows 11 ARM VM in Parallels is a Windows host for `aarch64-pc-windows-msvc` builds and
runs. Windows' boot manager panicked in the VM with nested virtualisation on (Parallels 27.1 on an
M5 Max, 2026-11-20), so the VM has no WSL2: WSL1 carries the agent instead. WSL1 needs no
virtualisation, runs Windows' programs, and shares Windows' network (its sshd, on a port of its
own, has the VM's address). WSL1 is not a Linux host to run jobs on: a slow file system over NTFS,
no containers. So the Linux entry takes none (`"tests": false, "mirror": false`; `setup` says
"takes no jobs") and holds only the checkout's copy for the Windows entry that `shares` it.

Set up once, from the Mac (`prlctl exec VM ...` runs as SYSTEM, until Windows' sshd is up; its
command line is short, so a longer script goes in by chunks):

- The VM: nested virtualisation off, no autostart (a guest, sized as it starts: "Guests").
- In Windows, the farm account, OpenSSH, long paths, the farm directory out of Defender's
  scanning, no sleep, as on a PC; the WSL feature only (not `VirtualMachinePlatform`), Microsoft's
  WSL MSI (arm64), `wsl --set-default-version 1`. `wsl --install` turns
  `VirtualMachinePlatform` on again, so Ubuntu's ARM64 `.wsl` image (its URL and SHA-256 in WSL's
  `DistributionInfo.json`) goes in by `wsl --import ... --version 1`, its directory out of
  Defender's scanning too.
- In Ubuntu: openssh-server, rsync, python3, zstd, git; the `farm` user with the key; sshd on its
  port, password logins off; `/etc/wsl.conf` with the default user and no Windows PATH. WSL1 has no
  systemd: the startup task (as the account, S4U) runs `sshd -D` itself.
- Windows' toolchain as on a PC, for ARM64: rustup-init's `aarch64-pc-windows-msvc` build,
  nextest's `windows-arm` build, and VS Build Tools with the ARM64 tools.

The VM's disk is this Mac's: its entries' `max_target_gb` keeps the targets in it small.

### Guests

A host that is a VM on another machine is a guest (`guest.py`): a Linux VM on a Mac (Lima,
OrbStack), a Windows VM on a Mac (Parallels), WSL on a Windows PC, a cloud VM (Google Compute
Engine). A VM holds the memory it was
given while it runs, and gives little of it back as it idles (Apple's Virtualization framework and
Parallels keep what the guest has touched), so a guest runs only while the farm uses it:

- **Started when a command needs it.** `test-remote` starts a stopped guest of the command's OS
  when it would otherwise wait (no running host of that OS has a free test slot, or there is none),
  in the background, and takes the first slot that frees, a running host's or the guest's once it
  answers. One guest a command (another machine's before this Mac's, then the most cores): a
  second command that would wait starts the next. `--host GUEST` starts it and waits for it. A start that fails is not tried again for 10
  minutes. Compiles (`mac_compiles`) use a guest only while it runs: a compile is too short to boot
  a VM for.
- **Sized as it starts**, from what its machine has then: all its machine's cores (a VM's idle
  vCPUs take nothing, and the scheduler shares busy ones; half on this Mac), and its share of the
  memory (`memory_fraction`, 0.5, a quarter on this Mac; or `memory_gb`), never more than the
  machine has available less 4 GB. Under 8 GB available it does not start.
- **Stopped once idle, if the farm started it**: `guests watch`, this Mac's LaunchAgent (`setup` installs it when the
  configuration has a guest), looks every minute, and stops a guest none of whose test slots,
  compile slots or checkout copies (a Relax session's) has been held for `idle_minutes` (10). It
  holds them all while it stops it, so nothing starts there meanwhile. WSL: the distribution ends,
  then WSL's VM (`wsl --shutdown`, the farm account's own VM; the PC's user's WSL is apart). A
  guest found running that the farm did not start (by hand, with `gcloud`, from another session)
  is left running: it is whoever started it's to stop, and the farm takes commands there meanwhile.
  `guests adopt NAME` makes it the farm's: stopped once idle, like one the farm started.

Its entry: `"guest": {"on": "local" or the ssh name of its machine, "kind": "lima" | "orb" |
"parallels" | "wsl" | "gce", "vm": its name}`, and the optional `cpus`, `memory_gb`, `memory_fraction`,
`idle_minutes`. A Windows host on it (`shares`) is the same guest. `farm.health` takes a stopped
guest as not usable without probing it, and with no back-off. Nothing starts a guest at boot (no
Lima start-at-login, no Parallels autostart, no trigger on a PC's WSL task).

**A cloud VM** (`"kind": "gce"`, with `"project"` and `"zone"`; `"on": "local"`, as this Mac's
`gcloud` runs it) is started and stopped with `gcloud compute instances start` / `stop`, keeps its
disk (its checkout copy and targets) while stopped, and is sized by its machine type (`cpus`,
`memory_gb` say what it has). ssh reaches it through Google's IAP tunnel, a `ProxyCommand` in
`~/.ssh/config` (`gcloud compute start-iap-tunnel VM 22 --listen-on-stdin`), so it needs no
external address; its host key is gcloud's (`HostKeyAlias compute.ID` in
`google_compute_known_hosts`). It bills while it runs, so its entry has `"by_name": true` (below):
it runs only what names it. A GPU VM with a V100 (2026-11-20): started by `test-remote --host` in
about 70 s (31 s for the start, then ssh); the first checkout sent through the tunnel in 79 s,
then about 1 s; a command 3 s warm. When `gcloud`'s sign-in has expired its state is unknown and
nothing starts it: `gcloud auth login` brings it back.

**An EC2 instance** (`"kind": "ec2"`, with `"vm"` its instance id, `"region"`, and `"profile"` when
not the default; farm 67) is the same through this Mac's `aws`: `ec2 start-instances` and
`stop-instances`, each waited for. ssh reaches it through an EC2 Instance Connect Endpoint (a
`ProxyCommand` of `aws ec2-instance-connect open-tunnel --instance-id ID`), whose security group
is the only one the instance's lets in, so no port is open to the internet. EC2 has no limit on an
on-demand instance's run as GCE has, so what the provider holds is set before each start
instead: an OS shutdown stops it (never terminates it), and a CloudWatch alarm stops it once its CPU
has idled under 2% for 30 minutes (its EC2 action needs no role). The run's `max_hours` is the
watcher's and the drop-dead switch's, which powers the VM off at that uptime as well (below; on GCE
too). AWS's sign-in expires as gcloud's does: `aws login` brings it back.

**A GPU's counters.** At each start of a cloud guest with an NVIDIA driver, the farm sets the driver's
`NVreg_RestrictProfilingToAdminUsers=0` (`/etc/modprobe.d`) and loads the driver again with it while
nothing but `nvidia-persistenced` holds the GPU (`GPU_COUNTERS`): `ncu` and `nsys` then read the
counters as the farm's user, where they failed with ERR_NVGPUCTRPERM (2026-11-30, on the V100).

#### Cloud cost

A cloud guest bills while it runs, so four things keep that known and bounded (2026-11-20):

- **A ledger and budgets.** Each cloud guest's entry gives its price (`"cost_per_hour"`, US$). Every
  start and stop the farm makes or sees goes in `guests/cost.jsonl` in the farm's state directory,
  a hand start or stop included (the watcher sees it within a minute). A start is refused once
  today's or this month's spend reaches its budget, and a guest the farm started is stopped when
  either is reached. The limits are the configuration's `"cloud"`: `budget_day_usd` (20),
  `budget_month_usd` (200), `max_hours` (4) and `deadman_minutes` (30). Each provider's budget is
  its own (farm 71): its guests' spend against its limits, `"cloud": {"providers": {"ec2": {...}}}`
  over the defaults, so an AWS benchmark lease never refuses a GCE start. The dashboard's header shows
  each provider's.
- **The provider's own limit.** Before each start the farm sets the VM's scheduling (`gcloud
  compute instances set-scheduling`): stopped `max_hours` after a start (`--max-run-duration`,
  `--instance-termination-action=STOP`), and never restarted by the provider after a host's
  maintenance or failure (`--no-restart-on-failure`). These hold however the VM is started, by
  hand included, and whatever happens on the Mac or the VM. The farm also stops a guest that has
  run `max_hours`.
- **A drop-dead switch on the VM.** At each start the farm installs `cloud-deadman` on the VM with
  a systemd timer, run every minute. The VM powers itself off (a stop: the machine's billing ends,
  its disk stays) once the farm's heartbeat file has not been touched for `deadman_minutes`. The
  watcher touches it every minute, so a VM outlives the Mac that runs it (a crash, a closed lid,
  the network gone) by half an hour at most, and it powers off at `max_hours` of uptime whatever the heartbeat. Tested on 2026-11-20: fired by hand, the VM stopped,
  the provider reported it stopped, and the watcher closed the ledger and said so.
- **The user told.** A notification on this Mac at every cloud start and stop, the farm's own or
  not, and each hour a guest started outside the farm runs over budget. The dashboard's header
  shows today's and this month's spend against the budgets, and a cloud guest's line shows its
  price, its cost so far and its hard stop.

The disk of a stopped VM still bills (about US$4 a month for 100 GB of standard disk); the ledger
counts only the running time.

`scripts/build/farm/guests` lists them (state, size, when each stops); `guests start NAME` and
`guests stop NAME` do it by hand. The dashboard shows each guest on its machine's card, and its own
card after it, with its state, size and when it stops.

### Mac compiles on a Linux host

A Linux host compiles this Mac's registry libraries (`remote_eligible`: an rlib, nothing linked),
and gives the very bytes this Mac would: `test-mac-compiles HOST` compiles a small crate's 21
library compiles there and compares each output (42, all the same on 2026-11-18). Compiles take
the Macs' slots first, then the Linux hosts'.

rustc hashes each source file's real path into its output, so the compile must read every file at
this Mac's path. The host's agent keeps one container (`rerail-farm-xc`, from `ubuntu:24.04`: rustc
needs only glibc) with the farm's root mounted at this Mac's top directory (`/Users`), so the
Mac's paths are real inside it, and the host's rustup at `/opt/rustup`, read-only. No network. A
compile runs there by `docker exec`, with the same toolchain's Linux rustc and
`--target aarch64-apple-darwin` (the std of that target is installed on the host by `setup`).
Docker is the only way to do this: AppArmor on Ubuntu 24.04 refuses unprivileged user
namespaces, so there is no `unshare` or `bwrap`, and the account has no sudo but is in `docker`.

What the compile reads goes there through the mirror, at this Mac's paths: the crate's sources
(the host's own cargo registry is at another path), what its build script wrote to `OUT_DIR`, its
`--extern` crates and native libraries. So a crate whose build script wrote `OUT_DIR` compiles
there too, as it cannot on a Mac host. C compiles stay here: no macOS SDK there.

A proc-macro the compile loads is a macOS library, which rustc on Linux cannot load. The host
builds it again as a Linux one: the farm's wrapper records how each registry library and
proc-macro was compiled here (`calls/` in the state, by output; a record unused for a week goes),
and the host replays the proc-macro's compile and its dependencies', dependencies first, natively
with its own linker, each in a directory of its own (`xc-pm.noindex`, shared by every proc-macro
that links it, pruned as the root is). A crate that loads a proc-macro records the proc-macro's SVH
(the 16 bytes after the target triple in its metadata header), so the agent puts this Mac's SVH
into the Linux library, and the compile loads that. A proc-macro compiled before farm 32 (no
record) keeps the compiles that load it here, until it is compiled again.

An output that names the host's home or `/opt/rustup` is not sent (code 71), as one that names the
root on a Mac host. A compile whose output directory or dependencies are outside this Mac's home
stays here: the container holds only the home's top directory.

### Building for the Linux hosts here

`cargo-linux` is cargo for `aarch64-unknown-linux-gnu` from this Mac: Rust with the pinned
toolchain's std for the target, C and C++ with Apple's clang for the target, every link with
rustup's lld, against a sysroot that `linux-sysroot HOST` copies from a Linux host (its headers,
glibc's startup objects and libraries, gcc's support directory: about 90 MB, in the farm's cache).
A binary built here links the very glibc and libstdc++ the hosts run (checked: bundled SQLite, zstd
and a C++ file, run on a host). It needs Homebrew's `llvm-ar` (macOS's `ar` writes no index lld
reads). Such compiles stay here: the Macs' toolchains have no std of the target, and ld64's flags
(`-oso_prefix`, `-install_name`) go on macOS links only.

    scripts/build/farm/linux-sysroot HOST     # once, and after the host's system is upgraded
    scripts/build/farm/cargo-linux build --release --bin rerail-engine

### The farm's root on a host

A host is someone's own Mac, with its own work. The farm writes only under
`~/Library/Caches/rerail-farm` there, never anywhere else: the mirrored files in `root.noindex`,
where this machine's path P is kept at `root.noindex` + P, and `test-remote`'s target directories
in `targets.noindex`. Nothing of the host's own is moved, renamed, written or mounted over. (An
earlier version kept the files at this machine's own paths, and moved a host's own `~/orca`
aside to make room: everything on that host that used its `~/orca` broke until it was put back.)

A compile must give the same bytes there as here: its output goes into the shared cache, and every
crate above it keys on those bytes. rustc hashes each source file's real path into its output,
remapped or not (measured: the same crate compiled from two directories, each remapped to the same
path, gives other bytes; the output directory makes no difference). So a remote compile reads its
sources at the path they have here, which only cargo's own downloads allow: a crate of
`~/.cargo/registry/src` (or `git/checkouts`) is the same files at the same path on every machine.
The daemon checks the host's copy file for file (sha256, once a crate per connection) and the
compile reads it in place; nothing is written there. A crate the host lacks, or has otherwise,
compiles here, as do the workspace's own crates and a crate whose build script wrote `OUT_DIR`.

What it does need from here, its dependencies' `.rmeta` files and native libraries, is kept under
the root, and the agent maps those paths (`farm-agent`, `run`): each is replaced by where the host
keeps it, in rustc's arguments, its environment and its working
directory, and `--remap-path-prefix <root>=/` goes first among the arguments: rustc applies the last
remap that matches, so every remap the compile had keeps its meaning, and paths that none
reached lose the root. The dep-info and rustc's messages have the root taken out. An output that
still names the root (a path that no remap reaches: `env!("CARGO_MANIFEST_DIR")` written into the
crate) is not used: the compile runs here, and that crate compiles here from then on.

A file the mirror writes there has the time of the write as its mtime, not this machine's: a
cargo on the host (`test-remote`) then rebuilds what a file changed, however late the file
arrived and however old its mtime here. The file keeps this machine's mtime and size in an
extended attribute, and the mirror compares those.

A command's target directory there is its checkout's, and only its checkout's workspace builds in
it (farm 66). cargo names a workspace crate, and keys its fingerprint, by its path relative to the
workspace root, so a second workspace in the same target directory (an A/B's old tree sent with
`--tree tmp/old` and built with `cd ../tmp/old/native && cargo test`) replaces the checkout's
crates under the same file names. The checkout's next build then takes the other's crate as fresh
whenever its own sources are older than that build: on 2026-11-29 the M3 linked an old tree's
`rerail-ukl-rust`, and two tests failed on its constant. The agent puts a `cargo` of its own first on
the command's PATH (`CARGO_SHIM`), which builds any other workspace in `ws-<key of its root>` inside
the command's target directory: under its lock, cleaned with it. A `CARGO_TARGET_DIR` the command
sets itself is left as it is.

### A host's compile cache

A `test-remote` command builds on the host itself, not through this Mac's cache. Until farm 68 it
built with no cache at all (`RUSTC_WRAPPER=""`, since this Mac's wrapper is this Mac's): a checkout's
first command on a host, a new worktree's, or one after the cleaner pruned its target directory,
compiled the whole tree there, about 400 s for the engine's tests on the M3, though another
checkout had built the same crates there an hour before.

Now each host has a shared cache of its own: the farm's patched sccache (`host-sccache` installs it,
`setup` runs that), its server on port 4229 apart from any sccache of the host's owner (4230 on Linux:
Lima forwards a guest's listening ports to its Mac's localhost, and until farm 69 the mini's Mac
compiles went to its Linux guest's server, which could not run them), its cache in
the farm's directory there (`sccache-cache`), at most 30 GB or a tenth of the host's disk, whichever is
less, least recently used entries going first. The job carries the wrapper (`farm.host_wrapper` and
the functions it uses, sent as they are, written to `bin/rustc-wrapper`) and this Mac's worktrees;
the agent makes their copies under the root, and their target directories on the host
(`targets.noindex/<key of the checkout>`), the server's basedirs, and restarts the server when a
worktree is new to it. The target directories are outside the copies, and a build script's remaps
and OUT_DIR, which serde's compile and many others read, name them: until farm 69 those crates keyed
apart in each checkout, and every crate above them with them, so most compiles of a checkout's first
build on a host missed. The wrapper keeps a crate's outputs the same in every checkout as this Mac's
does (`same_in_every_checkout`, the basedirs' remaps), so a crate one checkout compiled is a hit in
every other. A crate being edited compiles as here: a miss compiles incrementally, the crate is
then hot for 2 hours, and a hot crate compiles incrementally outside the cache, with the remaps
sccache would pass, so its incremental state stays valid. A host without the installed sccache
builds as before, without a cache; a Linux guest gets it as the farm starts it ("Provisioning a
Linux host").

A Mac host takes this Mac's sccache. A Linux host takes one built from the same commit and patches
without sccache's default features (a local disk cache needs no cloud backend), once per
architecture on a host of it, kept here in the installed farm's `host-sccache/linux-<arch>`, and sent
to the others. An install is stamped with the source's key, and a host is sent another only when
the patches or the commit change.

The agent and a job's large texts (the cleaner, the GPU watchdog, the wrapper) go compressed, on
the command's input, not its command line (farm 74): the command line is a loader of about 200
bytes that reads the agent's text from the first line of its input, and `exec` and `free` their job
from the next. A large command line failed with multiplexing: ssh hands the request to the shared
master over a Unix socket before passing it the command's stdin, stdout and stderr, and macOS
refuses the descriptors (`mm_send_fd: sendmsg(N): Message too long`, `send fds failed`, exit 255)
when the master has not yet read the request off the socket's 8 KB buffer. With the agent's 35 KB
(72 KB with test-remote's job, which names every worktree), that happened on every host whenever
this Mac was busy.

### The hosts' backups and indexing

`~/Library/Caches` is not backed up by default; `host-privacy` (run by `setup`) excludes the farm's
directories from Time Machine explicitly too. Spotlight skips folders whose names end in
`.noindex`: the root and the target directories. `host-privacy --spotlight` (sudo, from a terminal)
also puts them in Spotlight's privacy list. Its report counts what Spotlight still has indexed.

## Health

Hosts come and go: they sleep, leave the network, fall back to WiFi, fill their disk, or have their
copies cleaned. Nothing waits on one for long, and anything a host cannot do runs here.

- **Probe.** Before a host is used its health is read: one ssh command (3 s to connect) reports the
  interface the connection arrived on, its free disk, its idle time and its mounts; the round
  trip is timed, and every 10 minutes (or while it is slow) a 4 MB transfer measures the
  throughput. A host short of disk or past the limits is not used.
- **Blocked here, not down.** macOS's Local Network privacy can deny the application the agents
  run under (and every program it starts: ssh, nc, ping) any connection to a local address, as
  "No route to host", while the hosts answer everyone else; it happened to every host at once on
  2026-11-16. When a host cannot be reached, the probe tries it again from a job launchd starts:
  if that reaches it, the reason names the application and the setting (System Settings, Privacy
  & Security, Local Network), and the host is probed again every 30 s rather than backed off.
- **Off its link: recovered.** A host's name (often an mDNS `.local` name) resolves to whichever
  of its addresses answers first, so ssh can reach it over WiFi while its fast link is up. When
  a probe arrives on another interface than `link`, the farm asks the host, over the connection
  that works, for its addresses on `link`, tries each (3 s), and the first that arrives there
  becomes the host's route: every later ssh goes to that address, the shared connections made
  the other way are closed, and each route has its own. While no address works (the link is
  down) the host is still used, over the way it answers (farm 73: until then it was refused, and a
  host whose Thunderbolt cable was out sat unused all morning while it answered at 40 MB/s), its
  throughput ordering it; `status` says `off its link`. Recovery is tried again every 60 s. A route
  that stops answering is dropped, and the host is reached by name, then recovered again.
- **Away from home: over the tailnet.** A probe that arrives on a tunnel's interface (`utun*` on
  macOS, `tailscale0` on Linux) waives the host's `link` (farm 72): the link cannot be had from
  elsewhere. No recovery is tried over a tunnel ("Changing places: how a host is reached").
- **Cache and back-off.** A healthy record holds 30 s, shared by every worktree (one caller probes,
  the others read). A host is down only when two connections in a row fail, the second with
  10 s to connect and 20 s to answer: one lost or slow probe (this Mac at a load of 90 can take
  seconds to start ssh) is not a host gone. A host that is down is not probed again for 30 s,
  doubling to 2 minutes, so a sleeping host costs little. A slow round trip or link never makes a
  host unusable: it only orders the hosts (`test-remote`, "Linux hosts"). Until farm 50 one
  probe over 150 ms or under 8 MB/s took a reachable host out, with the back-off up to 5 minutes,
  while commands queued here. A back-off ends at once when this Mac's network
  changes (its addresses, `scutil --nwi`), and when `test-remote` finds no usable host it asks
  every backed-off host again, together, before it runs the command here. `status` probes every
  host now, whatever its back-off. Until farm 33 the back-off doubled to 30 minutes and outlived
  a move: hosts that had failed all evening at home showed "unreachable" for half an hour at the
  office while ssh reached them, and agents ran their tests here (2026-11-18).
- **Lost mid-job.** A compile whose send or run fails there runs here. When its connection or agent
  is gone, or a file could not be written there (its disk full: agent code 70; the daemon then
  drops the agent and forgets what it sent), the host's record goes stale (`mark_down`): the next
  health check probes it at once, and it is down only if that probe fails too. A test run whose
  ssh connection drops (exit 255) chooses a host again, once, and runs here only if that one is
  lost too. Until farm 51, one lost connection (a host at a load of 127 missing its keep-alives)
  took the host out for a back-off and ran the command here, the busiest machine of the farm.
- **One tree per copy.** A host holds one copy of a checkout, at the checkout's path (its warm
  target directory's paths point there), so two commands of one checkout on one host share it.
  A command finds it idle and sends its tree, or finds it running from the very tree it has (the
  same files with the same stats: `mirror.fingerprint`) and runs too, sending nothing; else it
  goes to another host, or waits as for a slot. A Relax session (`live-test-remote`) sends each
  save, so it takes the copy alone, and waits up to 9 minutes for it. The locks are this Mac's
  (`farm.CopyUse`: `tests/HOST.CHECKOUT.send` and `.tree`). Before farm 34 a second command only
  preferred another host: on the same one it sent its tree into the copy the first was running
  from, and the first read the other's files, a failure that looked like a broken merge
  (2026-11-18). test-remote and live-test-remote are installed beside the farm since, and a
  checkout's own copy hands itself to them (as an old `quiet-run` is), so every branch takes a
  copy by the same rules.
- **Cleaned copies.** The mirror remembers what it sent each host, and a host restarted or cleaned
  forgets: an agent is asked what it holds when it starts, a compile that read a stale file clears
  what was sent, and `test-remote` asks the host again for every file of the checkout before it runs.
  Nothing but the farm writes under the root, so nothing else makes what the mirror remembers wrong.
- **Disk.** `test-remote`'s target directories (one per checkout, by a hash of its path) are
  cleaned after each command (above), go after 3 unused days, and the least recently used go while
  the host has less than `min_free_gb` + 40 GB free: pruning only to `min_free_gb` left the host
  just above it, and the next build took it under. Within that headroom only targets unused for 2
  hours go; one used more recently goes only under `min_free_gb` itself, and `test-remote` sends a
  command to a host short of disk last. Before farm 36 any went: an M3 whose own data held it at
  50-60 GB free (the farm's part of it 67 GB) had every target no command held removed by each
  minute's sweep, and its checkouts' next commands rebuilt them whole, never reaching their tests
  (2026-11-18). Never one a command is running in: each command
  holds its target's lock (`targets.noindex/.locks`) until it ends, and pruning skips a held one
  (farm 21; before, a checkout's run on a short disk removed another's target mid-build).
  The targets together stay under `max_target_gb` (150 GB): over it, the least recently used no
  command holds go. While a command runs, its agent checks the host every minute (one agent at a
  time): targets due a clean are cleaned whether or not their own commands ever ended, the budget is
  measured every 10 minutes, and under `min_free_gb` + 40 GB free the least recently used targets
  and the root's idle copies go. A target goes by a rename aside first, so a removal cut short
  leaves no half a target. An agent whose connection drops (its caller killed) stays to stop the
  command and clean after it. Before farm 27 a host's targets were checked only when a command
  started and cleaned only when one ended normally: 16 checkouts' targets reached 318 GB, 33 GB of
  one of them leftovers never cleaned, and concurrent builds took the host from 255 GB free to none
  within the hour (2026-11-17).

`scripts/build/farm/status` probes every host now and prints whether it is usable and why not,
with its round trip, throughput, free disk, how busy its CPUs are and its load average (`--json`
for scripts; exit 1 when none is usable).

**Busy is never a reason to wait.** A usable host takes a command whenever it has a free test slot,
however busy it is; how busy it is only orders the hosts. Its busy figure is measured CPU (`busy`,
percent of all its CPUs: `/proc/stat` over 0.3 s on Linux, the processes' CPU over the last minute
on a Mac). The load average is shown but means little on a Mac: it counts threads waiting on I/O
and macOS's background work, and an M3 about a third idle showed a load 31 over its cores. Until
farm 33 `status` printed "cores to spare" (cores less the load average), and an agent read a
negative figure as a full machine and waited 9 minutes before giving up on a run (2026-11-18).

## Changing places: how a host is reached

This Mac travels; the hosts stay where they are (some at home, some at the office, some in a cloud).
Each command takes the fastest way to a host that works from where this Mac is, and a host stays
usable over a slow way rather than drop out, while the farm keeps what is costly off it.

- **The way: `connect`.** A host's entry in `~/.ssh/config` (outside the tree: the addresses are
  there, as arguments) runs the farm's `connect` as its `ProxyCommand`:
  `connect %n %h %p [--bridge IF] [--tailnet ADDR] [--via HOST,...]`. It tries the Thunderbolt bridge
  (the host's link-local address on IF, by mDNS), then the LAN (`%h`, only when it is on one of this
  Mac's own networks: a home address from elsewhere may be another machine), then the tailnet address
  (Tailscale), then through another host on the host's network (`ssh -W`, for a machine without a
  tailnet of its own: the first `--via` host the farm last found usable). The way taken is kept in the
  farm's state (`paths/HOST`), and `status` shows it: `link: over the LAN (en0), 41 MB/s`.
- **A new way is a new link.** When a probe finds a host reached another way than before, its
  throughput is measured again, not taken from the last hour's best (that was another link's).
- **Slow links.** A link under `FAST_MBPS` (20 MB/s through ssh, the best of the last hour; 0 is one
  the probe could not measure in 10 s) is slow:
  - this Mac's compiles stay off it (each sends its sources and `.rmeta`s, and waits on the round trip);
  - a test command goes there after the hosts on fast links (`test-remote`, `live-test-remote`);
  - a checkout new to it (or one whose copy was cleaned) comes from GitHub, not over the link: when what
    a job still has to send would take over 15 s at the link's speed, the host fetches the commit the
    checkout is based on (its merge-base with its upstream, which is on GitHub; anonymous HTTPS) into
    the farm's store there (`git.noindex`, one shallow fetch a commit, started again past 40), and writes
    each file that is as it is in that commit from there, tagged as the mirror's own. Only the rest goes
    over the link: the checkout's edits, unpushed commits and untracked files. Measured 2026-12-03 from
    the office: the 222 MB of a checkout new to a home Mac over a relayed tailnet path took 169 s over
    the link, and 14 s this way;
  - `test-remote` and `live-test-remote` say so when they pick one, and `test-remote` names a `--tree`
    that would take over 30 s to go over it.
- **Through another host,** the mirror's stream stays on ssh: the host would connect back to the host it
  came through, not here.
- **For agents.** Before sending anything large to a host yourself (`--tree`, rsync, scp), read its
  link in `status`. On a slow link, have the host get what is on GitHub itself (a command run there can
  `git fetch`), or pick a host on a fast link.

## The GPU watchdog

macOS restarts a Mac whose WindowServer has not checked in for 120 s (a kernel panic: "userspace
watchdog timeout: no successful checkins from WindowServer"). Farm commands' Metal work did that to
this Mac and to a farm Mac on 2026-11-20: WindowServer's main thread waited in the GPU driver,
first behind one test's command buffers of minutes, then behind seven test processes of three
checkouts at once. Nothing on a command line says whether it uses the GPU (the engine opens Metal
from many places, without `metal` in the command), so no rule about which commands go where keeps
a Mac safe. The watch is on the machine instead.

Each Mac host runs `gpu-guard` while it has farm commands: farm-agent starts it with a command
(its text is sent with each one, as the cleaner's is), and it stops 15 minutes after the last. A
probe it compiles there (the Xcode's `swiftc`) checks every 2 s that the GPU finishes a one-thread
compute dispatch and that WindowServer answers a client (the window list), timing each from a
thread of its own, so a step that blocks in the driver counts too. When either has not finished for
15 s, every process holding the GPU (ioreg's `AGXDeviceUserClient`) that is the farm's is killed,
and again every 10 s while the stall lasts: its program is under the farm's directory (a test
binary in a farm target directory, a program `--tree` sent), or it runs under a farm-agent's
command. No other process is ever touched. The command's output then names what was killed and
why (`farm-agent: the farm's GPU watchdog killed ...`), and the host's
`~/Library/Caches/rerail-farm/gpu-guard/` keeps `guard.log` (stalls, checks over 2 s, kills) and
`kills.log`.

A busy GPU alone trips neither check: macOS time-slices the GPU between processes, and a dispatch
of 2^18 spinning threads filling an M3 MacBook Pro's GPU for 10 s did not delay the probe's
(2026-11-20). So the watchdog acts on the stall that precedes the panic, not on load.

What a kill does and does not do: the killed processes submit no more work, which ends a pile-up
of many processes' work. A command buffer already on the GPU may run on: on 2026-11-20 a test's
persistent grid was killed with its process, and WindowServer stopped 6 s later and the Mac
restarted. Against one launch that runs for minutes the watchdog may only name the program;
bounding each launch's GPU time is the tests' work.

## This Mac's disk floor

`clean-target` removes what no current build uses (about 540 GB a day here on 2026-11-18), but
keeps every worktree's current builds with no cap: 30 worktrees' targets of 15 to 90 GB each.
With the rest of the disk holding all but about 120 GB, agents' builds filled it that day. The
hosts had a floor already (their agent's `free`); this Mac has one since farm 35:

- Every Rerail build records its target directory (`farm.record`, in the farm's `targets/`) and,
  at most every 2 minutes across all builds, looks at the free disk (`guard_disk`).
- Under `local_min_free_gb` (default 200 GB) it starts `free-local`. It first empties the trash:
  what agents moved into `/tmp/ai-trash` (where they move what they delete) over 2 hours ago,
  oldest first (farm 65; it held 165 GB of moved targets when this Mac fell to 1 GB free on
  2026-11-28). Then it removes Rerail's builds until 100 GB more is free, the least recently built
  targets first, in stages:
  incremental state of targets not built for 30 minutes; profiles but `debug` (`profiling`,
  `release`, other triples) not built for 2 hours; whole targets not built for 12 hours.
- Never a profile a cargo build runs in (its `.cargo-lock`), and only directories of Rerail
  checkouts' targets the farm saw a build in, and the trash: no other project's data, no scratch,
  no store.
- Each removal is logged (`free-local.log` in the farm's state) and a notification says what
  went. When Rerail's builds are not what fills the disk, the notification says so.

`scripts/build/farm/free-local --dry-run --floor GB` shows what it would remove at a floor.
`status` prints this Mac's free disk and the floor.

## Dashboard

```
scripts/build/farm/dashboard [--port 8740] [--open]      # then http://127.0.0.1:8740/
```

A live page of each enabled host and this Mac, with five minutes of history:

- A card per machine or VM, each with its one system: a chip (macOS, Linux or Windows) and the
  system's name, version and architecture. A VM (a guest, or a PC's WSL) names the machine it
  runs on, and is listed on that machine's card. A Windows card is Windows' own view, from
  `sampler.ps1` over its `windows_ssh` (Windows has no Python): live while its WSL is stopped. It
  runs in sshd's PowerShell, which keeps its input, so it has no pings (its round trip is the
  probe's) and ends itself every 10 minutes for the next. Memory is in GiB, as the systems'
  settings count it; a VM's is its limit, and a machine's says what the firmware keeps (an
  integrated GPU's share).
- CPU, split by who uses it: the farm (the trees under its agents: test commands, Relax
  sessions, the mirror; on a Linux host also the Mac-compile container; on this Mac, Rerail's
  builds), the fleet's jobs (their containers), the machine's own load, and idle. The split
  divides the machine's measured ticks; it never adds to them.
- GPU busy % and memory (ioreg's statistics on a Mac, `nvidia-smi` on a Linux host).
- Memory available, used and the farm's resident share; disk free, and on a Mac what an
  important write can have (what macOS purges for it); a disk under 50 GB free shows red.
- The farm's jobs on each machine (command, checkout, cores, memory), compiles, the fleet's jobs,
  and whether someone is at it (a Mac's input idle time).
- The compile cache: this Mac's shared one, and a host's own (farm 68). Its Rust hits and misses
  over the last hour, its size against its cap, and its problems, each in words, on the card and
  named in the page's header: another server on its port (its compiles do not reach the cache; a
  Lima guest's forwarded port did that to the mini's), 5 or more cache errors, and fewer than half of 50 or
  more compiles hitting (red under a quarter). The sampler reads the server's statistics every 15
  seconds, only when its port is open, with the environment the agent started it with
  (`sccache.env` in the farm's directory on a host); a server's counts start again when it does
  (after 10 idle minutes), and the sampler adds them up across restarts. Its first read takes the
  running server's whole count, of unknown age: the card then says "since its server started".
  A low rate right after a change of the cache's keys (a new farm version that changes them, a
  toolchain) is the cache filling, and passes within the hour.
- Reachability: the dashboard's own connection (and why it failed), and the farm's last health
  probe (usable or why not, its round trip and the link's measured MB/s); the round trip now,
  one line each way every 2 seconds over the open connection; the network traffic.

Its cost: one `sampler` per machine, sent over one ssh connection when the dashboard starts and
ended with it (on its input's end). It sleeps between samples and reads counters the system keeps
(`/proc` on Linux; on a Mac the processor ticks and libproc, not `ps`, which cost 60 ms of CPU a
sample); `ioreg` or `nvidia-smi` every 6 seconds, docker every 15. Each line reports what the
sampler used, shown under each card: 0.3 to 2% of one core (2026-11-19). The dashboard adds no
health probe: it reads the farm's records. The page and its data stay on 127.0.0.1; the hosts'
names come from the configuration at run time.

## CPU features

Each health probe records the host's CPU (farm 57): its model, every feature its kernel reports, and
the SVE and SME vector lengths. A VM's are what the VM passes on, which is less than its machine's
(the Linux VMs on Macs show no bf16, i8mm or SME), so a VM's record is its own. The names are one
set for macOS and Linux: x86 Linux's flags (`avx2`, `avx512f`, `avx_vnni`, `amx_tile`); on arm64,
Linux's (`sve`, `sve2`, `sme`, `bf16`, `i8mm`), with `neon`, `fp16`, `dotprod`, `fhm` and `rdm` for
the asimd ones, and macOS's FEAT_X as `x`.

```
scripts/build/farm/features                 # each host: model, vector units, lengths
scripts/build/farm/features sve2 i8mm       # who has these, and what the rest lack
scripts/build/farm/features --host NAME     # one host's every feature (`local`: this Mac)
scripts/build/farm/features --json
scripts/dev/test-remote --cpu-feature sve2 -- cargo nextest run ...
```

`test-remote --cpu-feature F` (repeatable) takes only hosts that have F; with none, COMMAND runs
here only if this Mac has F. COMMAND is told its machine's CPU, on a host or here:
RERAIL_FARM_CPU_MODEL, RERAIL_FARM_CPU_FEATURES (space-separated), RERAIL_FARM_SVE_BITS and
RERAIL_FARM_SME_BITS (0: none). A stopped guest's record is from its last run (none before its
first, so `--cpu-feature` leaves it out until then). As of 2026-11-21 no host has AVX-512 (both
PCs stop at AVX2), SVE2 is on the Sparks alone (at 128 bits), and SME2 on this Mac alone (512-bit
streaming vectors).

## How fast each host compiles

`bench` measures each host on one task: a clean debug build of the workspace's `gix` (121 crates, the
same `Cargo.lock` everywhere), with no compile cache, from an empty target directory, at 1, 4 and 8
jobs and at the host's own cores as the farm counts them, SMT threads included (the configuration's
`cores`: the jobs the farm gives it). It runs through `test-remote --host`, so on a Linux or Windows
host it is that OS's build. The results stay in the farm's state, outside the tree, and `status`
prints each host's under its line. A host is rated by its time at its own cores, against this Mac's at
its own (18). `bench HOST` measures one again (after a change to a host, or a run marked contended);
`bench HOST --jobs own` only at its own cores.

Rating at 8 jobs undersold the hosts with more: the Ryzen 7 7735HS mini PC (8 cores with SMT, 16 threads)
built in 46.4 s at 8 jobs on its Linux side and 34.6 s at 16, and in 82 s and 70 s on Windows
(2026-11-22, back to back; one run at 8 jobs there varies from 40 to 46 s).

Measured 2026-11-21 and 22, in seconds (`*`: the host was busy with other work, so the time is high):

| Machine | OS | 1 job | 4 jobs | 8 jobs | own cores | own cores, against this Mac |
|---|---|---|---|---|---|---|
| DGX Spark (two) | Linux | 116, 121 | 33.5, 33.8 | 20.8, 19.4 | 11.0, 14.0* (20) | 0.78, 0.99 |
| M3 Max Mac | Linux VM (Lima) | 101 | 29.5 | 16.6 | 13.9 (12) | 0.98 |
| M5 Max MacBook Pro (this Mac, nice 19) | macOS | 113 | 36.1 | 20.9 | 14.1 (18) | 1.00 |
| M3 Max Mac | macOS, the first-run check off | 147* | 39.0 | 20.6 | 15.8 (16) | 1.12 |
| M1 Max Mac | macOS, the first-run check off | 156 | 46.0 | 25.6 | 26.4 (10) | 1.87 |
| M5 Max MacBook Pro | Linux VM (OrbStack) | 118 | 45.7 | 27.6 | 27.6 (8) | 1.95 |
| M5 Max MacBook Pro | Windows 11 ARM VM (Parallels) | 200 | 45.8 | 29.9 | 29.9 (8) | 2.12 |
| Mac mini M1 | Linux VM (Lima, 6 cores) | 126* | 39.1 | 31.9 | 31.9 (at 8) | 2.25 |
| Ryzen 7 7735HS mini PC | Linux (WSL2) | 167 | 55.4 | 46.4 | 34.6 (16) | 2.45 |
| M1 Max Mac | Linux VM (Lima) | 161 | 54.1 | 42.9 | 42.9 (8) | 3.03 |
| Core Ultra 7 268V laptop | Linux (WSL2) | 152 | 73.0 | 58.2 | 58.2 (8) | 4.11 |
| Ryzen 7 7735HS mini PC | Windows (MSVC) | 392 | 137* | 82 | 70.0 (16) | 4.95 |
| Mac mini M1 | macOS | 185 | 74* | 80* | 80* (8) | 5.66 |
| Core Ultra 7 268V laptop | Windows (MSVC) | 379 | 115 | 102 | 102 (8) | 7.21 |

What follows from it:

- A Linux side beats macOS on the same Mac (the M3 Max: 101 s against 142 s at 1 job). One cause is
  measured: macOS checks each new program the first time it runs, and over ssh (the farm's way in) that
  took 290 ms a program on the M3 Max and 345 ms on the M1 Max, against 5 ms in this Mac's terminal,
  which is a Developer Tool (System Settings, Privacy & Security, Developer Tools). A build runs a few
  dozen new build scripts. With `/usr/libexec/sshd-keygen-wrapper` added there (it starts sshd, so
  every ssh session counts as a developer tool), a first run takes 3 ms, and the M3 Max's macOS
  build at 8 jobs went from 26.9 s to 20.6 s, the M1 Max's from 37.9 s to 25.6 s. On macOS 26 the
  grant reaches only ssh sessions that start after it: the shared connections already open (ssh's
  and the farm's, `~/Library/Caches/rerail-farm/ssh/`) keep the check until they are told
  `ssh -O stop` (2026-11-21: the M1 Max's grant looked lost for that). macOS 15 applies it at once.
- A Windows build costs about twice the Linux side of the same PC. Defender is not the cause: with
  the farm's directory, the toolchains and the compilers excluded (2026-11-21), the PCs' times moved by
  under 10% at 4 and 8 jobs. Only the Windows VM gained (51 s to 30 s at 8 jobs). On Windows, add
  exclusions with literal paths: a PowerShell command that adds them through `$env:` variables is
  stopped as `Trojan:Win32/PowExcEnv`.
- So a command that does not need Windows or macOS goes fastest to a Linux side.

## Idle work

A worktree registers a command once, and the farm runs it on every host it fits, in what the host's
other work leaves (farm 76). It is for the fuzzer, and for any job that improves with machine time
and can stop at any moment.

    scripts/build/farm/idle register fuzz --follow --os any --memory 8 -- sh -c 'exec scripts/dev/fuzz-parsers --continuous --out "$RERAIL_FARM_IDLE_DIR/out/campaign"'
    scripts/build/farm/idle                 # each job, and on each host: running, frozen, stopped, held, and why
    scripts/build/farm/idle pull fuzz       # its results now (every 5 minutes on their own)

**Where.** Every host the job fits (`--os`, `--arch`, `--memory`, at most `--hosts`, or `--only`), one job
a host, jobs spread over the hosts and rotated hourly where there are more. Never this Mac, a
Windows side, a leased host, or a host whose entry says `"idle_work": false`. A guest, cloud ones
included, runs it while it is up, but idle work never starts one, never counts as busy for the
guests' watcher, and never delays its stop. The Mac hosts run it whenever they are not on battery:
nobody works at them.

**From what.** The job's own copy of its checkout's commit on GitHub, fetched on the host (git-lfs
fetches the large files): never this checkout's live copy there, which another command may be
sending to, and nothing over a slow link but the request. `--follow` runs the newest commit of the
checkout's HEAD that GitHub has, and restarts the job when it moves; `register` says when HEAD is
not pushed. It builds in a target directory of its own (`idle-NAME`), kept between runs, and
without the host's compile cache: that cache's server runs each compile itself, outside the job's
process group and cgroup, so the job's compiles ran at full priority and counted as other work,
freezing the job every 30 s through its first build; and a fuzzer's instrumented builds would hit
nothing there and push the farm's entries out.

**How it gives way.** Three ways, each measured on a DGX Spark's 20 cores with a fixed load (2026-12-05):

- *Its cgroup.* On Linux every ssh session is a cgroup of its own (`session-N.scope`), and the kernel
  shares CPU between cgroups by their weights before any priority within one counts: a job started
  from a session took 8 of the 20 cores from a load at nice 10, `SCHED_IDLE` and all. So on Linux a
  job runs only in idle work's slice, `rerailidle.slice`, top level and at `CPUWeight=idle` (no dash:
  a dash in a slice's name nests it in another, of full weight), started there by its daemon,
  `rerail-farm-idle.service`; `provision.py` installs both (root: sudo, or docker on a host without
  it). There the job took 0.3 cores from the same load. A Linux host without the slice runs no idle
  work, and says so.
- *Its priority.* In the slice, `SCHED_IDLE` (`chrt --idle 0`), `ionice -c3` and nice 19; on macOS,
  which has neither, nice 19 under `taskpolicy -c utility`, on every core.
- *Frozen while other work runs.* Even taking almost no CPU, a job burning every core cost the load
  15% of its time (5.91-6.17 s against 6.75-6.98 s; the chip's shared power and clocks, as far as can
  be told). So the job's supervisor freezes it (SIGSTOP) once other work takes 2 cores or a fifth of
  them, within 2 s, and lets it go after 30 s without: the load then took 5.88-6.05 s without the job
  and 6.00-6.12 s with it. On an M1 Max the same.

What else the supervisor decides on the host, every 2 s (farm-agent's `idle_run`; nothing waits on
the link here):

| When | Then |
|---|---|
| leased (`hold_now` at the lease's taking), unregistered, or the host about to stop | stopped |
| on battery, or the disk under the farm's floor | stopped |
| other work on 2 cores or a fifth of them | frozen, until 30 s without; stopped after 10 min frozen (its memory freed), started again 5 min later at the earliest |
| memory available under the job's `--memory` + 4 GB | frozen, stopped after 2 min; started again 5 min after, when there is enough |
| under 5% of the cores for 10 min while running | stopped (started again 5 min later at the earliest) |
| exited on its own | started again after 1 min, doubling on failures up to 30 |

A stop is SIGTERM to the job's process group, SIGKILL 30 s later. Before a guest stops, its jobs are
told: a `shutdown` file (with the time) in the work directory, and SIGTERM. The notice waits at most
5 s here, and the stop goes ahead whatever the job does. A supervisor that dies leaves no job behind:
the next one ends it first, and the daemon (or the next `idle-sync`) ends one whose job is not to run.

**Its files on a host**, under the farm's `idle.noindex/NAME`: `src/` (the copy), `work/`
(`RERAIL_FARM_IDLE_DIR`, kept between runs: `out/` comes back here to
`~/.local/state/rerail-farm/idle/NAME/HOST/`, new files only; `idle push NAME DIR` writes `in/`),
`log` (the supervisor's), `job.log` (the command's), `state.json`. A job unregistered goes from a
host a week later. The command is also told `RERAIL_FARM_IDLE=1`, `RERAIL_FARM_IDLE_NAME` and
`RERAIL_FARM_IDLE_HOST_CORES`.

**Placement** is the guests' watcher's (the LaunchAgent `setup` installs), every minute, in a thread
of its own: one `idle-sync` per host, which writes each job's wish there (and the agent's text, which
the daemon runs); the daemon (on a Mac, `idle-sync` itself) starts the supervisor of a job to run. `idle place` does it at once.

**A job's own care.** Its wall clock is not its own: a frozen or starved job sees seconds pass with
no CPU. A timeout measured on the wall clock (libFuzzer's `-timeout`) is then no proof of a slow
input: replay it at normal priority before counting it.

## Benchmark hosts: leases

The shared hosts take whatever comes, so a benchmark there is an ordinary command and its result says
how loaded the machine was. For repeatable numbers, the farm has lease hosts (farm 71, 2026-12-02):
cloud machines no other work reaches, each held by one checkout for hours.

- **Their entry** has `"lease": true`. A lease host runs only commands that name it (`--host`, as
  `by_name`), and while one checkout holds its lease, only that checkout's. It takes no compiles of
  this Mac's and no other checkout's commands, and with `"test_slots": 1` its holder's commands run
  one at a time, so a benchmark never shares the machine with another command.
- **Taking one.** A command that names a free lease host (`test-remote --host HOST`,
  `live-test-remote --host HOST`) takes its lease for 4 hours and says until when. `scripts/build/farm/lease
  HOST --hours H` takes it or extends this checkout's to H hours from now (at most 12); `lease` alone
  lists who holds what; `lease --release HOST` gives it back. A command of another checkout is
  refused at once and told who holds the host until when: nothing waits for a lease (farm 9 to 19's
  `quiet-run` waited, with turns and drains, and stalled every agent's work; farm 20 removed it).
- **Idle stops still apply.** A lease host is an ordinary cloud guest: it stops after its idle minutes
  and at its provider's `max_hours`, under its provider's budget. Its lease outlives the stop, and the
  holder's next command starts it again (about a minute; its disk keeps the checkout's copy and
  target, so the build stays warm).
- **The machines** are compute-optimized EC2 types whose vCPUs are each a whole core (no SMT siblings),
  one x86_64 and one arm64, 32 cores each; `status` and `features` show each one's CPU.

`quiet-run` still runs its COMMAND at once, through `test-remote` (or here with `--here`), so existing
scripts still work.

## No shared volume, no copy mode

Two other ways were measured and removed (docs/final-shape/notes/t37, §4). Copy mode (tar over ssh
per compile) cost as much as the compile itself. A shared volume (this machine's checkouts over
NFS) was slower than the mirror on every run (105–185 s against 91 s for the same crates, every
compile forced to miss), and lost compiles to stale views (E0463, E0460), since the NFS server
commits each write before it answers; and it needed the hosts' system configuration changed
(an automount over the host's own path). A setting that answers before committing
(`vfs.generic.nfs.server.async`) was not measured.

## Live mirror

A host keeps a copy of what its compiles read on its own disk, under its farm root, and is sent
only what changed, over one connection that stays open. A daemon here
(`mirror.py`, started by the first compile, gone after 15 idle minutes) holds a `farm-agent` per
host over ssh. For each compile it scans what the compile may read from here (the dependency
directory and native library directories; `test-remote` and `live-test-remote` send a checkout's
files the same way; one scan serves every compile that started before it), sends each file whose size or mtime differs from what it last sent, then the
compile, on the same stream: the agent writes the files before it runs the compile. The outputs
come back on the stream, staged beside their places (`.farm-PID-JOB`): the compile moves them in,
the `.rmeta` last, only once every output it asked for came and what the compile read is as it is
here; otherwise it removes them and compiles here. An output the host's compile did not write
fails it there (code 72), and the files of a compile no one waits for any more are dropped. Before,
a remote compile's outputs went straight into place as they came, any one missing was skipped,
and a late file of a compile given up could land beside a newer compile's: an `.rmeta` that was
not its `.rlib`'s, which sccache then keeps as one entry. A crate above it failed with E0463
("can't find crate") with the `.rmeta` present and compiled against the `.rlib` (Q377,
2026-11-20; the cache's 554 Cranelift entries were all consistent, so the pair formed in the
target directory). `SCCACHE_RECACHE=1` (with `RERAIL_FARM_ANY_ENV=1`) rewrites such a pair.

The stream starts on ssh, then moves to plain TCP: the daemon listens on a port of its own,
sends the agent the port and a one-time token over ssh, and the agent connects back to the
address it sees ssh arrive from (the host's `link`, which the health check confirmed) and sends
the token. ssh's encryption and flow control capped the mirror at about 40–120 MB/s on a link
that carries 600 MB/s; over TCP a fresh 330 MB tree reaches a host at 220–330 MB/s, the host's
own disk writes included. ssh stays open as the lifeline: the agent ends when it does, and a
dead TCP connection is noticed in about 10 s (keepalive). If the agent cannot connect back
within 8 s, the stream stays on ssh. The data on the link is not encrypted: `tcp: false` keeps it
on ssh. Every file the compile read (its dep-info, and each `--extern` crate, which the dep-info leaves
out and the host is asked for again before each compile) must have the size and mtime
it has here, or the compile runs here. The agent refuses to write when its root is under a network
mount.

The daemon keeps a log, `mirror.log` in the farm's state directory (`~/Library/Caches/rerail-farm`
on a Mac): its start and end, how each host's stream is carried (TCP, or ssh and why), and a line
per job: the host, the crate (or the command), its result, how many files went and how long the
sync and the run took, how many outputs came back (and which ones did not), the reads it could not
match, and the end of a failed compile's stderr; then each agent dropped and why, and each late
file thrown away. It rotates at 5 MB and keeps 4 old ones (`mirror.log.1` the newest, 25 MB in
all). Each agent's own stderr (`mirror/HOST.err`) keeps its last 5 MB in `HOST.err.1` once over
5 MB, as the guests' log (`guests/log`, at 2 MB) does.

`RERAIL_FARM_LOG=file` logs each decision (hot, hit: nothing logged, here, or which host) with
where a remote compile's time went, and why a compile did not go remote. `RERAIL_FARM_LOCAL=1`
compiles every miss here.
