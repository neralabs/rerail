export interface PickerItem { readonly id: string; readonly label: string; readonly disabled?: boolean }

export class RulePicker {
  #items: readonly PickerItem[];
  #index = 0;
  #top = 0;
  readonly #height: number;

  constructor(items: readonly PickerItem[], height: number) {
    this.#items = items;
    this.#height = height;
  }

  up(): void {
    if (this.#items.length === 0) return;
    let next = this.#index;
    for (let step = 0; step < this.#items.length; step += 1) {
      next = next === 0 ? this.#items.length - 1 : next - 1;
      if (this.#items[next]?.disabled !== true) break;
    }
    this.#index = next;
    if (this.#index < this.#top) this.#top = this.#index;
    if (this.#index >= this.#top + this.#height) {
      this.#top = this.#index - this.#height + 1;
    }
  }

  selected(): PickerItem | undefined {
    return this.#items[this.#index];
  }
}

export class SessionPicker {
  #items: readonly PickerItem[];
  #index = 0;
  #top = 0;
  readonly #height: number;
  readonly #title: string;

  constructor(items: readonly PickerItem[], height: number, title: string) {
    this.#items = items;
    this.#height = height;
    this.#title = title;
  }

  up(): void {
    if (this.#items.length === 0) return;
    let next = this.#index;
    for (let step = 0; step < this.#items.length; step += 1) {
      next = next === 0 ? this.#items.length - 1 : next - 1;
      if (this.#items[next]?.disabled !== true) break;
    }
    this.#index = next;
    if (this.#index < this.#top) this.#top = this.#index;
    if (this.#index >= this.#top + this.#height) {
      this.#top = this.#index - this.#height + 1;
    }
  }

  heading(): string {
    return `${this.#title} (${this.#items.length})`;
  }
}
