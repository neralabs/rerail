import { loadNativeBinding, type NativeBinding } from "../native/binding.js";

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
    noteSocketPeerFailure(path, error);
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
    noteSocketOwnerFailure(path, error);
    return "not-asked";
  }
}

let socketPeerFailureNoted = false;

function noteSocketPeerFailure(path: string, error: unknown): void {
  if (socketPeerFailureNoted) return;
  socketPeerFailureNoted = true;
  const reason = error instanceof Error ? error.message : String(error);
  process.stderr.write(`rerail: could not ask which process is the peer of socket ${path}: ${reason}\n`);
}

let socketOwnerFailureNoted = false;

function noteSocketOwnerFailure(path: string, error: unknown): void {
  if (socketOwnerFailureNoted) return;
  socketOwnerFailureNoted = true;
  const reason = error instanceof Error ? error.message : String(error);
  process.stderr.write(`rerail: could not ask which process owns socket ${path}: ${reason}\n`);
}
