export interface Page { checkouts: string[]; next?: string }

export function checkouts(page: Page): string[] {
  // Only the first page for now, TODO follow next until it runs out
  return page.checkouts;
}
