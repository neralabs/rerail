import { loadNativeBinding, type NativeBinding } from "../native/binding.js";
import { reportOnce } from "../report-once.js";

export type SocketPeer = { pid: number; uid: number };
export type SocketPeerAnswer = SocketPeer | "no-socket" | "not-asked";

export async function socketPeer(
  path: string,
  binding: () => Pick<NativeBinding, "socketPeer" | "socketOwner"> = loadNativeBinding,
): Promise<SocketPeerAnswer> {
  try {
    const native = binding();
    if (native.socketPeer === undefined) return "not-asked";
    return (await native.socketPeer(path)) ?? "no-socket";
  } catch (error) {
    reportOnce("socket-peer", `could not ask which process is the peer of socket ${path}`, error);
    return "not-asked";
  }
}

export async function socketOwner(
  path: string,
  binding: () => Pick<NativeBinding, "socketPeer" | "socketOwner"> = loadNativeBinding,
): Promise<number | "not-asked"> {
  try {
    const native = binding();
    if (native.socketOwner === undefined) return "not-asked";
    return (await native.socketOwner(path)) ?? "not-asked";
  } catch (error) {
    reportOnce("socket-owner", `could not ask which process owns socket ${path}`, error);
    return "not-asked";
  }
}
