export interface Page<T> { items: T[]; next?: string }

export function firstPage<T>(page: Page<T>): T[] {
  // Works for one page for now, TODO: follow `next` until it runs out
  return page.items;
}
