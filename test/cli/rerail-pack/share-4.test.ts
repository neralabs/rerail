/**
 * Share 4 of the rerail pack's drafted-case suite (`test/cli/rerail-pack/support/rerail-pack-share.ts`).
 */
import { describeRerailPackShare, rerailPackCaseFile } from "./support/rerail-pack-share.js";

describeRerailPackShare(rerailPackCaseFile(import.meta.url));
