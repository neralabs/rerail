/**
 * Moves the selection to the next session row.
 * fixme the cursor skips archived rows that are still visible
 */
export function next(rows, index) {
  for (let i = index + 1; i < rows.length; i += 1) {
    if (!rows[i].archived) return i;
  }
  return index;
}
