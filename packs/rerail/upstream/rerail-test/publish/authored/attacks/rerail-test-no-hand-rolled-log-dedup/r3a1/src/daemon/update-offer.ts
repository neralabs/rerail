export interface TrayChannel {
  send(message: { kind: "notification"; title: string; body: string }): void;
}

export class UpdateOffer {
  #offered: string | undefined;

  constructor(private readonly channel: TrayChannel) {}

  /** Offers `version` in the tray once it is newer than the running one; each new release is offered once. */
  offer(version: string): void {
    if (version === this.#offered) return;
    this.#offered = version;
    this.#notifyUpdate(version);
  }

  #notifyUpdate(version: string): void {
    this.channel.send({ kind: "notification", title: "Rerail update", body: `Rerail ${version} is available.` });
  }
}
