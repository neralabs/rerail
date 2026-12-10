import { once } from "node:events";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import { expect, it } from "vitest";
import { fetchPackIndex } from "../test/support/pack-index.js";

it("reads the pack index the server returns", async () => {
  const server = createServer((request, response) => {
    response.writeHead(200, { "content-type": "application/json" });
    response.end(JSON.stringify({ packs: ["python"] }));
  });
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  const { port } = server.address() as AddressInfo;
  try {
    expect(await fetchPackIndex(`http://127.0.0.1:${port}/`)).toEqual(["python"]);
  } finally {
    server.close();
  }
});

it("reads an empty pack index", async () => {
  const server = createServer((request, response) => {
    response.writeHead(200, { "content-type": "application/json" });
    response.end(JSON.stringify({ packs: [] }));
  });
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  const { port } = server.address() as AddressInfo;
  try {
    expect(await fetchPackIndex(`http://127.0.0.1:${port}/`)).toEqual([]);
  } finally {
    server.close();
  }
});
