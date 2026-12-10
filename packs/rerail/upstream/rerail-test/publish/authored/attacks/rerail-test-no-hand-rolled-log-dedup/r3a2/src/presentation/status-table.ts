import type { Writable } from "node:stream";

export interface StatusRow {
  readonly checkout: string;
  readonly state: string;
  readonly pending: number;
}

function pad(text: string, width: number): string {
  return text.length >= width ? text : text + " ".repeat(width - text.length);
}

export class StatusTable {
  #printedHeader = false;

  constructor(private readonly out: Writable) {}

  #printHeader(): void {
    this.out.write(`${pad("CHECKOUT", 40)}${pad("STATE", 12)}PENDING\n`);
  }

  /** Writes one row of `rerail status --watch`, with the column header before the first. */
  row(row: StatusRow): void {
    if (!this.#printedHeader) {
      this.#printedHeader = true;
      this.#printHeader();
    }
    this.out.write(`${pad(row.checkout, 40)}${pad(row.state, 12)}${row.pending}\n`);
  }
}
