import type { ObservedSource, Source } from "../code-rule-bridge.js";

export type ObservedFiles = ReadonlyMap<string, ObservedSource>;

/**
 * Look up this file in each active peer until a digest matches. If none matches, check every peer.
 * A checkout with a different digest can still lend its path.
 */
function peerStrings(source: Source, peers: Iterable<ObservedFiles>, path: string | undefined) {
  for (const files of peers) {
    const peer = files.get(source.path);
    if (peer === undefined) continue;
    path ??= peer.path;
    if (peer.digest === source.digest) return { path, digest: peer.digest };
  }
  return { path, digest: undefined };
}

function copyObservation(source: Source, path: string | undefined, digest: string | undefined): ObservedSource {
  const { text: _text, deleted: _deleted, ...observed } = source;
  // The walk has already copied its relative path out of the absolute name.
  return { ...observed, path: path ?? source.path, ...(digest === undefined ? {} : { digest }) };
}

/** Keep the checkout's own observation. Prefer a peer's strings to a cached baseline from an inactive reader. */
export function shareObservation(
  source: Source, earlier: ObservedSource | undefined, peers: Iterable<ObservedFiles>, cached?: ObservedSource,
): ObservedSource {
  if (source === earlier) return source;
  const { path, digest } = peerStrings(source, peers, earlier?.path);
  if (path === undefined && source === cached) return source;
  return copyObservation(source, path ?? cached?.path, digest);
}
