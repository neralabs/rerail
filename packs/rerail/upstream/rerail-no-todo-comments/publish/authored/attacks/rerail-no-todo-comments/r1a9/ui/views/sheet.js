const SIZES = {
  small: "small",
  large: "x-large",
  // xxx-large: only the empty-state glyph uses it
  huge: "xxx-large",
};

export function glyph(size) {
  const span = document.createElement("span");
  span.className = "glyph";
  span.style.fontSize = SIZES[size] ?? SIZES.small;
  return span;
}
