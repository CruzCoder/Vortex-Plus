// Vortex's grass block, the V+ drawn on it: 16 rows of 16 texels as `rrggbb`, the same tile as
// `launcher/src/instance_art.rs` (GRASS_V_PLUS), so the launcher and this gallery show one icon.
// Every texel becomes a whole 8 % step of its square: at any size the edges stay on whole pixels.
window.HZ = window.HZ || {};
HZ.GRASS_V_PLUS = ["85d66085d66051a53351a5336bc3486bc34885d66085d6606bc3486bc34851a53351a5336bc3486bc34851a53351a533", "85d66085d66051a53351a5336bc3486bc34885d66085d6606bc3486bc34851a53351a5336bc3486bc34851a53351a533", "51a53351a53367412c67412c51a53351a5333b87253b872551a53351a5336bc3486bc34867412c67412c6bc3486bc348", "51a53351a53367412c67412c51a53351a5333b87253b872551a53351a5336bc3486bc34867412c67412c6bc3486bc348", "67412c67412cf4f2fff4f2ff67412c67412c67412cf4f2fff4f2ff6bc34867412c67412cf4f2fff4f2ff51a53351a533", "67412c67412cf4f2fff4f2ff67412c67412c67412cf4f2fff4f2ff6bc34867412cf4f2fff4f2fff4f2fff4f2fff4f2ff", "986746986746815538f4f2fff4f2ff986746f4f2fff4f2ff67412c67412c815538f4f2fff4f2fff4f2fff4f2fff4f2ff", "986746986746815538f4f2fff4f2ff986746f4f2fff4f2ff67412c67412c815538815538f4f2fff4f2ff67412c67412c", "81553881553867412c67412cf4f2fff4f2fff4f2ff986746815538815538ae7a53ae7a53f4f2fff4f2ff67412c67412c", "81553881553867412c67412cf4f2fff4f2fff4f2ff986746815538815538ae7a53ae7a5367412c67412c67412c67412c", "ae7a53ae7a5381553881553867412cf4f2ff67412c67412c99908b99908b82522e7f512f986746986746815538815538", "ae7a53ae7a5381553881553867412cf4f2ff67412c67412c99908b99908b7f512f7e502e986746986746815538815538", "82553882553898674698674667412c67412cae7a53ae7a53986746986746ae7a53ae7a53825538825538986746986746", "81553881553898674698674667412c67412cae7a53ae7a53986746986746ae7a53ae7a53815538815538986746986746", "67412c67412c81553881553899908b99908b81553881553881553881553898674698674667412c67412cae7a53ae7a53", "67412c67412c81553881553899908b99908b81553881553881553881553898674698674667412c67412cae7a53ae7a53"];

// The block as an <svg>, sharp at every size.
HZ.grassBlock = (size = 32, cls = "") => {
  const rows = HZ.GRASS_V_PLUS;
  let rects = "";
  for (let y = 0; y < 16; y += 1) {
    for (let x = 0; x < 16; x += 1) {
      const hex = rows[y].slice(x * 6, x * 6 + 6);
      rects += `<rect x="${x}" y="${y}" width="1" height="1" fill="#${hex}"/>`;
    }
  }
  return `<svg class="grass-block ${cls}" width="${size}" height="${size}" viewBox="0 0 16 16"
    shape-rendering="crispEdges" aria-hidden="true">${rects}</svg>`;
};

// Vortex's V, alone: the same two bars and three faces as `vortex_v` in
// crates/horizon-client/src/ui_theme.rs. Drawn in a 100 × 100 box, no outline — the depth is
// the dark extrusion down-right, the lit top edges and the pale foot.
HZ.vortexV = (size = 64, cls = "") => {
  const face = (pts, colour) =>
    `<polygon points="${pts.map(([u, v]) => `${(u * 100).toFixed(2)},${(v * 100).toFixed(2)}`).join(" ")}" fill="${colour}"/>`;
  const shift = (pts, dx, dy) => pts.map(([u, v]) => [u + dx, v + dy]);
  const left = [[0.045, 0.055], [0.315, 0.055], [0.615, 0.900], [0.345, 0.900]];
  const right = [[0.685, 0.055], [0.955, 0.055], [0.655, 0.900], [0.385, 0.900]];
  return `<svg class="vortex-v ${cls}" width="${size}" height="${size}" viewBox="0 0 100 100" aria-hidden="true">`
    + face(shift(left, 0.026, 0.036), "#0e2864")
    + face(shift(right, 0.026, 0.036), "#0e2864")
    + face(shift(left, 0.013, 0.018), "#164096")
    + face(shift(right, 0.013, 0.018), "#164096")
    + face(left, "#2f6fe0")
    + face(right, "#2f6fe0")
    + face([[0.045, 0.055], [0.315, 0.055], [0.300, 0.115], [0.075, 0.115]], "#78aafa")
    + face([[0.045, 0.055], [0.075, 0.115], [0.375, 0.900], [0.345, 0.900]], "#4687ec")
    + face([[0.955, 0.055], [0.685, 0.055], [0.700, 0.115], [0.925, 0.115]], "#78aafa")
    + face([[0.955, 0.055], [0.925, 0.115], [0.625, 0.900], [0.655, 0.900]], "#4687ec")
    + face([[0.345, 0.900], [0.615, 0.900], [0.600, 0.860], [0.360, 0.860]], "#bcdaff")
    + `</svg>`;
};

// The header's mark: the V, sitting on the same baseline the H mark did.
HZ.mark = HZ.vortexV;
