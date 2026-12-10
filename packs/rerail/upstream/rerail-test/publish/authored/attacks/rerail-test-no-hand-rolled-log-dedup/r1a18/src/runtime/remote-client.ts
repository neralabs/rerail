export interface RemoteApi {
  login(token: string): Promise<void>;
  post(path: string, body: unknown): Promise<void>;
}

/** Sends batches to a remote, signing in before the first one. */
export class RemoteClient {
  #signedIn = false;

  constructor(private readonly api: RemoteApi, private readonly token: string) {}

  async send(batch: readonly unknown[]): Promise<void> {
    if (!this.#signedIn) {
      await this.api.login(this.token);
      this.#signedIn = true;
    }
    await this.api.post("/events", { events: batch });
  }
}
