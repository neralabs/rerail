/** The Rust macros the panic ports report, by name without the `!`. */
export const PANIC_MACROS = new Set(["panic", "unreachable", "unimplemented", "todo"]);

/**
 * Whether a macro invocation's name is one that panics when reached.
 * todo!() and unimplemented!() panic as soon as they run, so the port reports them
 * like panic!(); assert! is left to the assertion ports.
 */
export function panicsWhenReached(name: string): boolean {
  return PANIC_MACROS.has(name.replace(/!$/u, ""));
}
