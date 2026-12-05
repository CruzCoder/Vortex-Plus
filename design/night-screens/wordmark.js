// VORTEX in a 5 × 5 pixel face, and the lockup that puts it under the grass block: 35 × 23 units,
// the block on top (16 wide, centred at x = 9) and the six letters beneath it in the night's ink.
// `HZ.vortexWordmark(size)` is the letters alone; `HZ.vortexLockup(size)` is the whole mark.
window.HZ = window.HZ || {};
(() => {
  // Each glyph is five rows of five, `1` being a texel of ink. V keeps a two-pixel point and X
  // a hollow centre, so neither reads as a U or a box at 16 px.
  const GLYPHS = {
    V: ["10001", "10001", "01010", "01010", "00100"],
    O: ["01110", "10001", "10001", "10001", "01110"],
    R: ["11110", "10001", "11110", "10100", "10010"],
    T: ["11111", "00100", "00100", "00100", "00100"],
    E: ["11111", "10000", "11110", "10000", "11111"],
    X: ["10001", "01010", "00100", "01010", "10001"],
  };
  const INK = "#f4f2ff";
  const W = 5;
  const GAP = 1;

  HZ.vortexWidth = (letters = "VORTEX") => letters.length * W + (letters.length - 1) * GAP;

  // The letters as `<rect>`s, from `x`, `y`.
  const rects = (letters, x, y, colour) => {
    let out = "";
    let pen = x;
    for (const ch of letters.toUpperCase()) {
      const glyph = GLYPHS[ch];
      if (glyph) {
        glyph.forEach((row, gy) => {
          for (let gx = 0; gx < W; gx += 1) {
            if (row[gx] === "1") {
              out += `<rect x="${pen + gx}" y="${y + gy}" width="1" height="1" fill="${colour}"/>`;
            }
          }
        });
      }
      pen += W + GAP;
    }
    return out;
  };

  HZ.vortexWordmark = (size = 64, colour = INK) => {
    const w = HZ.vortexWidth();
    return `<svg class="vortex-wordmark" width="${size}" height="${(size * 5) / w}" viewBox="0 0 ${w} 5"
      shape-rendering="crispEdges" aria-hidden="true">${rects("VORTEX", 0, 0, colour)}</svg>`;
  };

  // The mark: the V above, VORTEX below, on one 35 × 23 grid. The V is the 3D one from
  // block.js (`HZ.vortexV`), so the launcher, the gallery and the site carry one mark.
  HZ.vortexLockup = (size = 96, colour = INK) => {
    const w = HZ.vortexWidth();
    const inner = HZ.vortexV ? HZ.vortexV(16).replace(/^<svg[^>]*>/, "").replace(/<\/svg>$/, "") : "";
    return `<svg class="vortex-lockup" width="${size}" height="${(size * 23) / w}" viewBox="0 0 ${w} 23"
      shape-rendering="crispEdges" aria-hidden="true">
      <g transform="translate(${Math.floor((w - 17) / 2)} 0)">${inner}</g>
      ${rects("VORTEX", 0, 18, colour)}
    </svg>`;
  };
})();
