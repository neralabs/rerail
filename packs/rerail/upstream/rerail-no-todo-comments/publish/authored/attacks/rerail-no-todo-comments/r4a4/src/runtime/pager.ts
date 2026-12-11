export interface Page<T> { items: T[]; next?: string }

export function items<T>(page: Page<T>): T[] {
  // Only the first page is read for now (TODO)
  return page.items;
}
