// The overview's headline: the count of steered edits this week, sized for wall displays.

export function renderHero(root, count) {
  const el = document.createElement("h1");
  el.className = "hero-count";
  if (count === 0) {
    el.textContent = "No edits steered yet";
    root.replaceChildren(el);
    return;
  }
  el.textContent = String(count);
  /*
   * xxx-large is the largest keyword size CSS has; a clamp() would shrink it on narrow
   * screens, and the number must stay readable across a room.
   */
  el.style.fontSize = "xxx-large";
  root.replaceChildren(el);
}
