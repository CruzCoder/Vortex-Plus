// The player's character for Home's dashboard: a Minecraft skin head over a body, drawn on an
// 8 × 12 grid of whole texels (which is what a skin is: 64 × 64 pixels of 8 × 8 faces). It is
// drawn here rather than shipped, and takes the scheme's accent for the shirt.
window.HZ = window.HZ || {};
(() => {
  const SKIN = "#e8b98d";
  const SKIN_DARK = "#cf9a6d";
  const SKIN_LIGHT = "#f2cba3";
  const HAIR = "#3a2418";
  const HAIR_LIGHT = "#54331f";
  const EYE = "#2a1c14";
  const SHIRT = "#2f6fe0";
  const SHIRT_DARK = "#2258b8";
  const SHIRT_LIGHT = "#5b93f2";
  const TROUSERS = "#1d2a46";
  const TROUSERS_DARK = "#16203a";
  const SHOES = "#101624";

  // 8 columns × 12 rows; each row is eight one-letter cells.
  //   h hair, s skin, e eye, d skin shadow, S shirt, l shirt light, t trousers, o shoe
  const BODY = [
    "hhhhhhhh",
    "hhhhhhhh",
    "hhssssss",
    "hssesses",
    "hsssssss",
    "hsssslls",
    "hsssssds",
    "sSSSSSSs",
    "SSSSSSSS",
    "sSSSSSSs",
    "tttttttt",
    "ooo..ooo",
  ];
  const COLOURS = {
    h: HAIR,
    H: HAIR_LIGHT,
    s: SKIN,
    d: SKIN_DARK,
    l: SKIN_LIGHT,
    e: EYE,
    S: SHIRT,
    D: SHIRT_DARK,
    L: SHIRT_LIGHT,
    t: TROUSERS,
    T: TROUSERS_DARK,
    o: SHOES,
  };

  // `size` is the character's height in pixels; every texel is a whole number of pixels.
  HZ.character = (size = 190, accent = null) => {
    const colours = { ...COLOURS };
    if (accent) colours.S = accent;
    const cols = 8;
    const rows = BODY.length;
    const texel = Math.max(1, Math.floor(size / rows));
    const width = cols * texel;
    const height = rows * texel;
    let rects = "";
    BODY.forEach((line, y) => {
      for (let x = 0; x < cols; x += 1) {
        const ch = line[x];
        const fill = colours[ch];
        if (fill) {
          rects += `<rect x="${x * texel}" y="${y * texel}" width="${texel}" height="${texel}" fill="${fill}"/>`;
        }
      }
    });
    // A soft floor shadow, so the character stands on the sky rather than floating in it.
    const shadow = `<ellipse cx="${width / 2}" cy="${height + texel * 0.9}" rx="${width * 0.62}"
      ry="${texel * 0.75}" fill="rgba(10, 6, 30, .38)"/>`;
    return `<svg class="character-art" width="${width}" height="${height + texel * 2}"
      viewBox="0 0 ${width} ${height + texel * 2}" shape-rendering="crispEdges" aria-hidden="true">
      ${shadow}${rects}</svg>`;
  };
})();
