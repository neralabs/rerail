// Loaded with `--import` (NODE_OPTIONS) into a Node process a test starts, as daemon-start-gate.mjs is. The hook
// launcher rebuilds the environment of the process it starts from the person's settings, so a test names the user home
// it wants in RERAIL_TEST_USER_HOME, and this points that child process's own home there before Rerail's code runs:
// HOME for os.homedir() on POSIX, USERPROFILE on Windows.
const user = process.env.RERAIL_TEST_USER_HOME;
if (user !== undefined && user !== "") {
  process.env.HOME = user;
  process.env.USERPROFILE = user;
}
