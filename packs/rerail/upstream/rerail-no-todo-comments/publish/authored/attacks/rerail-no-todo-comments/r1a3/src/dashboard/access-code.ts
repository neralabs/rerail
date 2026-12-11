/**
 * The one-time code a dashboard link carries.
 *
 * XXX-XXX is its printed shape: six characters from the alphabet below, split by a dash.
 */
const ALPHABET = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

export function formatCode(bytes: Uint8Array): string {
  const chars = Array.from(bytes.slice(0, 6), b => ALPHABET[b % ALPHABET.length]);
  return `${chars.slice(0, 3).join("")}-${chars.slice(3).join("")}`;
}
