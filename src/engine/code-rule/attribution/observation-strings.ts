import type { ObservedSource, Source } from "../code-rule-bridge.js";

export type ObservedFiles = ReadonlyMap<string, ObservedSource>;

/** Look up only this file. A checkout with a different digest can still lend its path. */
function peerStrings(source: Source, peers: Iterable<ObservedFiles>, path: string | undefined) {
  for (const files of peers) {
    const peer = files.get(source.path);
    if (peer === undefined) continue;
    path ??= peer.path;
    if (peer.digest === source.digest) return { path, digest: peer.digest };
  }
  return { path, digest: undefined };
}

/** Keep the checkout's own observation, borrowing only text already held by another checkout. */
export function shareObservation(source: Source, earlier: ObservedSource | undefined, peers: Iterable<ObservedFiles>): ObservedSource {
  if (source === earlier) return source;
  const { path, digest } = peerStrings(source, peers, earlier?.path);
  const { text: _text, deleted: _deleted, ...observed } = source;
  // A path cut from an absolute name must not keep that name alive in another checkout.
  const relative = path ?? [source.path.slice(0, 1), source.path.slice(1)].join("");
  return { ...observed, path: relative, ...(digest === undefined ? {} : { digest }) };
}
