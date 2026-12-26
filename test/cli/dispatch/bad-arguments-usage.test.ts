/** Which command answers each word of `rerail`, told apart by its refusal of a bad argument and the whole usage after it. */
import { describe, it } from "vitest";
import { useDispatch } from "./support/dispatch.js";

describe("rerail's command dispatch", () => {
  const { refuses } = useDispatch();

  it.each([
    [["stop", "--nope"], "Unknown stop option: --nope"],
    // `--json` and `--relay` are `start`'s alone.
    [["stop", "--json"], "Unknown stop option: --json"],
    [["stop", "--relay"], "Unknown stop option: --relay"],
    [["start", "--nope"], "Unknown start option: --nope"],
    [["state", "--nope"], "Unknown state option: --nope"],
    [["rules", "evidence", "--nope"], "Unknown rules evidence option: --nope"],
    [["rules", "approve"], "Unknown rules action: approve"],
    [["rules", "test", "--nope"], "rules test needs a draft file; rerail rules test --help shows its format"],
    [["rules", "add", "--nope"], "rules add needs a draft file; rerail rules add --help shows its format"],
    [["rules", "nope"], "Unknown rules action: nope"],
    [["seed", "--nope"], "Unknown seed option: --nope"],
    [["show-me", "--nope"], "Unknown show-me option: --nope"],
    [["support-bundle", "--nope"], "Unknown support-bundle option: --nope"],
    [["packs", "nope"], "Unknown packs command: nope"],
    [["reset", "--nope"], "Unknown reset option: --nope"],
    [["feedback"], "rerail feedback needs a rule id and your reason"],
    [["scrub", "--nope"], "Unknown scrub option: --nope"],
    [["manage", "--nope"], "Unknown manage option: --nope"],
    [["daemon", "nope"], "Usage: rerail daemon start [options] | rerail daemon stop"],
    [["daemon", "stop", "now"], "Usage: rerail daemon start [options] | rerail daemon stop"],
    [["daemon", "start", "--nope"], "Unknown daemon start option: --nope"],
    [["nope"], "Unknown command: nope"],
  ])("%j says so, prints the usage and exits 1", (args, message) => {
    refuses(args, message, true);
  }, 60_000);
});
