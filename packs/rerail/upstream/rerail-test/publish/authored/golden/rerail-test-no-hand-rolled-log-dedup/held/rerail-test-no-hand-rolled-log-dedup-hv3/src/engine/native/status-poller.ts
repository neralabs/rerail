export interface StatusSource {
  read(): Promise<string>;
}

export class StatusPoller {
  private timer: NodeJS.Timeout | undefined;
  private readFailedLogged = false;
  private latest: string | undefined;

  constructor(private readonly source: StatusSource, private readonly intervalMs: number) {}

  start(): void {
    this.timer = setInterval(() => void this.tick(), this.intervalMs);
  }

  stop(): void {
    if (this.timer !== undefined) clearInterval(this.timer);
    this.timer = undefined;
  }

  get status(): string | undefined {
    return this.latest;
  }

  private async tick(): Promise<void> {
    try {
      this.latest = await this.source.read();
      if (this.readFailedLogged) {
        this.readFailedLogged = false;
        process.stderr.write("rerail: engine status reads again\n");
      }
    } catch (error) {
      if (!this.readFailedLogged) {
        this.readFailedLogged = true;
        const reason = error instanceof Error ? error.message : String(error);
        process.stderr.write(`rerail: engine status read failed: ${reason}\n`);
      }
    }
  }
}
