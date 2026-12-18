/**
 * bandit-b202-tarfile-unsafe-members must report `extractall` on an archive bound by `with tarfile.open(...) as tar`
 * (#252).
 *
 * Bandit 1.9.4's B202 (bandit/plugins/tarfile_unsafe_members.py) does not trace the receiver. It reports a call whose
 * function name contains `extractall` once the file has run `import tarfile` (an exact module match, so
 * `from tarfile import open` does not count), unless the call passes `filter="data"`. A from-import with only dots
 * for its module, `from . import tarfile`, counts too: Bandit's `visit_ImportFrom` hands it to `visit_Import`, which
 * records the bare name; `from .pkg import tarfile` records `pkg.tarfile` and does not. The port used to report only a
 * receiver assigned from `tarfile.open(...)`, so a `with` binding, `tarfile.TarFile.open` and `tarfile.extractall`
 * were missed and `filter="data"` was still reported. Each case's expected positions are what Bandit 1.9.4 reports on
 * it (line, then its column plus one).
 */
import { describe, expect, it } from "vitest";
import { PACK_RULE_TIMEOUT, packRuleFindings, reportedPositions } from "../../../../support/engine/pack-rerail-rule.js";

const RULE_ID = "bandit-b202-tarfile-unsafe-members";

/** The `line:column` (both 1-based) of each finding the shipped rule reports in `source`. */
async function reported(source: string): Promise<string[]> {
  return reportedPositions(await packRuleFindings("python", RULE_ID, [{ path: "app/archive.py", source }]));
}

const cases: readonly { name: string; source: string; expected: readonly string[] }[] = [
  {
    name: "an archive bound by with ... as",
    source: "import tarfile\n\ndef unpack(p):\n    with tarfile.open(p) as tar:\n        tar.extractall()\n",
    expected: ["5:9"],
  },
  {
    name: "a with binding from tarfile.TarFile.open, among other items",
    source:
      "import os, tarfile\n\ndef unpack(p):\n    with tarfile.TarFile.open(p) as t, open(p) as other:\n" +
      '        t.extractall(path="d")\n        other.extractall()\n',
    expected: ["5:9", "6:9"],
  },
  {
    name: "an archive assigned from tarfile.open, as before",
    source: "import tarfile\ntar = tarfile.open(p)\ntar.extractall()\ntar.extractall(members=[])\n",
    expected: ["3:1", "4:1"],
  },
  {
    name: "tarfile imported under an alias, extractall called on the module",
    source: "import tarfile as tf\ntf.extractall(members=tar)\n",
    expected: ["2:1"],
  },
  {
    name: "a filter other than the literal data",
    source: 'import tarfile\nt.extractall(filter="fully_trusted")\nt.extractall(filter=choice)\nt.extractall(filter=f"data")\n',
    expected: ["2:1", "3:1", "4:1"],
  },
  {
    name: "a filter that is a name, an attribute or bytes, though each reads data",
    source: 'import tarfile\nt.extractall(filter=data)\nt.extractall(filter=tarfile.data)\nt.extractall(filter=b"data")\n',
    expected: ["2:1", "3:1", "4:1"],
  },
  {
    name: "filter=data, however the literal is written",
    source:
      "import tarfile\n\ndef unpack(p):\n    with tarfile.open(p) as tar:\n        tar.extractall(filter=\"data\")\n" +
      "        tar.extractall(filter='data', members=m)\n        tar.extractall(filter=(\"da\" \"ta\"))\n",
    expected: [],
  },
  {
    name: "tarfile imported by a relative from-import with only dots for its module",
    source: "from . import tarfile\nt.extractall()\n",
    expected: ["2:1"],
  },
  {
    name: "tarfile under an alias among other names of a relative from-import",
    source: "from .. import os, tarfile as tf\nt.extractall()\n",
    expected: ["2:1"],
  },
  {
    name: "tarfile in a parenthesized relative from-import",
    source: "from . import (\n    tarfile,\n)\nt.extractall()\n",
    expected: ["4:1"],
  },
  {
    name: "a relative from-import that names a package, a longer name or a wildcard",
    source: "from .pkg import tarfile\nfrom . import tarfiles\nfrom . import *\nt.extractall()\n",
    expected: [],
  },
  {
    name: "a file that only imports from tarfile",
    source: "from tarfile import open\nt = open(p)\nt.extractall()\n",
    expected: [],
  },
  {
    name: "a call before import tarfile",
    source: "t.extractall()\nimport tarfile\n",
    expected: [],
  },
  {
    name: "a submodule named tarfile",
    source: "import os.tarfile\nt.extractall()\n",
    expected: [],
  },
  {
    name: "a function whose name does not contain extractall",
    source: "import tarfile\nt.extract_all()\nt.extract(member)\n",
    expected: [],
  },
];

describe(RULE_ID, { timeout: PACK_RULE_TIMEOUT }, () => {
  it.each(cases)("$name", async ({ source, expected }) => {
    expect(await reported(source)).toEqual(expected);
  });
});
