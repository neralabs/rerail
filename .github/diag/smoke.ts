// Diagnostic smoke (issue 1696, throwaway): loads the engine, then lets an engine call pass a 2 s deadline so the
// probe in withinEngineDeadline takes this process's stacks with cdb. Proves the stacks and symbols read.
import { loadNativeBinding } from "../../src/engine/native/native.ts";
import { withinEngineDeadline } from "../../src/engine/native/engine-call-deadline.ts";
console.log("smoke: loading the engine");
loadNativeBinding();
console.log("smoke: loaded; waiting past a 2 s deadline");
await withinEngineDeadline(new Promise(() => {}), { what: "the smoke call", giveUp: () => {}, deadlineMs: 2000 }).catch(error => console.log(String(error)));
console.log("smoke: done");
process.exit(0);
