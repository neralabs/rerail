"""Regressions for scripts/check/check_no_new_caches.py, each run on a change staged in a repository of its own."""

import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

CHECK = Path(__file__).resolve().parents[3] / "scripts" / "check" / "check_no_new_caches.py"
# Git with a fixed identity and none of the machine's configuration.
ENV = {
    **os.environ,
    "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull,
    "GIT_AUTHOR_NAME": "T", "GIT_AUTHOR_EMAIL": "t@example.invalid", "GIT_COMMITTER_NAME": "T", "GIT_COMMITTER_EMAIL": "t@example.invalid",
}
ENV.pop("GIT_INDEX_FILE", None)
# A module Map that neither follows checkout removal nor says what its keys are.
KEPT = "export const kept = new Map<string, number>();\n"


def git(root, *args):
    subprocess.run(["git", *args], cwd=root, env=ENV, check=True, capture_output=True)


def write(root, path, text):
    file = root / path
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_text(text, encoding="utf-8")


class CheckNoNewCachesTest(unittest.TestCase):
    def setUp(self):
        self.root = Path(tempfile.mkdtemp(prefix="rerail-no-new-caches-"))
        self.addCleanup(shutil.rmtree, self.root)
        git(self.root, "init", "-q", "-b", "main")
        write(self.root, "src/old.ts", KEPT)
        git(self.root, "add", "-A")
        git(self.root, "commit", "-q", "-m", "base")

    def check(self, *args):
        run = subprocess.run([sys.executable, "-B", str(CHECK), *args], cwd=self.root, env=ENV, capture_output=True, text=True)
        return run.returncode, run.stderr

    def test_a_moved_file_keeps_the_maps_it_had(self):
        git(self.root, "mv", "src/old.ts", "src/moved.ts")
        self.assertEqual(self.check("--checkouts-only"), (0, ""))

    def test_the_engine_checks_run_beside_a_typescript_map_refused(self):
        write(self.root, "src/new.ts", KEPT)
        write(self.root, "native/src/code_rule_dsl/cache.rs", "static CACHE: Mutex<HashMap<u32, u32>> = Mutex::new(HashMap::new());\n")
        git(self.root, "add", "-A")
        self.assertEqual(self.check(), (2, (
            "Refused: the commit adds a cache beside the facts (decision 0104).\n"
            "  native/src/code_rule_dsl/cache.rs:1: a new static map `CACHE`. Fix the flow (compute it once and pass it on, or make it a fact); never a memo map.\n"
            "src/new.ts:1: kept needs checkoutRecords at its declaration or a preceding '// not checkout-keyed: <what the keys are>' comment.\n"
        )))


if __name__ == "__main__":
    unittest.main()
