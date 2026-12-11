import { fetchJson } from "../http/fetch-json";

export interface PublishedPack {
  name: string;
  version: string;
}

const PUBLISHED_PACKS_PATH = "/api/rule-packs/published";

/*
 * Lists the rule packs the core has published.
 * TODO: follow the `next` cursor once the endpoint paginates.
 */
export async function listPublishedPacks(baseUrl: string): Promise<PublishedPack[]> {
  const body = await fetchJson<{ packs: PublishedPack[] }>(`${baseUrl}${PUBLISHED_PACKS_PATH}`);
  // FIXME [jeff] dedupe packs that appear under two names
  return body.packs;
}
