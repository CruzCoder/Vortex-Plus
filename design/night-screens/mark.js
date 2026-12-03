// Horizon's mark (docs/media/brand/mark.svg, docs/design-system.md): an H whose crossbar is the
// horizon, the stems above it in full strength and their reflection below at a third.
// `mark("#f4f2ff", "#a08cff", 18)` draws it at any size; a symbol #mark is injected too.
window.HZ = window.HZ || {};
(() => {
  const mark = (ink = "#f4f2ff", line = "#a08cff", size = 18) => {
    const s = size / 16;
    return `<svg class="mark" width="${size}" height="${size}" viewBox="0 0 16 16" aria-hidden="true">`;
      + `<g fill="${ink}"><rect x="4" y="3" width="2" height="4"/><rect x="10" y="3" width="2" height="4"/></g>`;
      + `<g fill="${ink}" opacity=".36"><rect x="4" y="8" width="2" height="4"/><rect x="10" y="8" width="2" height="4"/></g>`;
      + `<rect x="1" y="7" width="14" height="1" fill="${line}"/>`;
      + `</svg>`;
    void s;
  };
  // A face built from a skin head's colours, at an integer scale so it stays pixel art.
  const face = (size = 28) => {
    const s = size / 8;
    return `<svg width="${size}" height="${size}" viewBox="0 0 8 8" shape-rendering="crispEdges" aria-hidden="true">`
      + `<rect width="8" height="8" fill="#f0c39a"/>`
      + `<rect y="0" width="8" height="2" fill="#4a2f22"/>`
      + `<rect x="0" y="2" width="1" height="5" fill="#4a2f22"/>`
      + `<rect x="7" y="2" width="1" height="5" fill="#4a2f22"/>`
      + `<rect x="2" y="3" width="1" height="1" fill="#2a1c14"/>`
      + `<rect x="5" y="3" width="1" height="1" fill="#2a1c14"/>`
      + `<rect x="3" y="5" width="2" height="1" fill="#c58a63"/>`
      + `<rect x="1" y="6" width="6" height="2" fill="#4a2f22"/>`
      + `<rect x="2" y="6" width="4" height="1" fill="#b07b52"/>`
      + `</svg>`;
    void s;
  };
  // The brand mark is Vortex's V (block.js), not the old H: one mark everywhere.
  HZ.mark = HZ.vortexV || mark;
  HZ.face = face;
})();
