export type Handler = (path: string) => Promise<void>;

const registered: Record<string, true> = {};
const handlers: Handler[] = [];

/** Adds `handler` under `name`; a second handler of the same name is refused and said each time. */
export function registerHandler(name: string, handler: Handler): void {
  if (registered[name]) {
    console.warn(`rerail: a handler named ${name} is already registered; the first one stays`);
    return;
  }
  registered[name] = true;
  handlers.push(handler);
}

export async function runHandlers(path: string): Promise<void> {
  for (const handler of handlers) await handler(path);
}
