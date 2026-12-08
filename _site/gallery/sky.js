// The night sky behind each screen, painted from the launcher's own shapes: the banded sky
// (launcher/src/sky.rs, `bands`), the three cloud layers, the sliced sun, the far and near
// skylines and the stars. Everything is on a 4 px texel grid so it stays crisp, and a dawn
// appearance gets sky.rs's `DAWN_ART` colours.
(() => {
  const TEXEL = 4;
  const LAND = 6;
  const SHARES = [0.2, 0.18, 0.17, 0.15, 0.15, 0.15];
  const SUN_RADIUS = 15;
  const SUN_RISE = 8;

  const PUFF = [
    "..............############..................",
    "......##########################............",
    "..##########################################",
    "============================================",
    ".....----------------------------------.....",
  ];
  const LONG = [
    "......................##############............................",
    "..............##################################................",
    "....############################################################",
    "==============================================================..",
    "..........------------------------------------------............",
    "..............................#################.................",
    "..............................=================.................",
  ];
  const WISP = ["......##################......", "=============================="];
  const BANK = [
    "............##########........................................",
    "......##########################........##############........",
    "..##################################..########################",
    "====================================..========================",
    "......-------------------------.........---------------.......",
  ];
  const CLOUDS = [
    { period: 300, top: 0.36, clouds: [[20, 0, WISP], [140, 3, PUFF], [230, 1, WISP]] },
    { period: 380, top: 0.52, clouds: [[30, 1, BANK], [200, 0, PUFF], [300, 4, WISP]] },
    { period: 460, top: 0.64, clouds: [[60, 0, LONG], [290, 2, PUFF]] },
  ];

  const TREE = [".###.", "#####", "#####", ".###.", "..#..", "..#.."];
  const PINE = ["..#..", ".###.", "..#..", ".###.", "#####", "..#.."];
  const POST = [".#.", "###", ".#.", ".#.", ".#."];
  const TOWER = ["#.#", "###", "###", "###", "###", "###", "###"];

  const FAR = {
    runs: [[18, 8], [10, 10], [6, 13], [14, 11], [22, 9], [8, 12], [12, 14], [16, 11], [20, 8], [10, 10], [14, 12], [24, 9], [12, 11], [18, 8]],
    props: [[32, TOWER], [118, PINE], [176, TOWER]],
    rows: 20,
  };
  const NEAR = {
    runs: [[12, 7], [6, 9], [10, 8], [4, 11], [14, 10], [8, 8], [6, 6], [16, 7], [5, 10], [9, 12], [7, 9], [12, 7], [10, 8], [6, 11], [11, 9], [9, 7], [15, 7]],
    props: [[5, TREE], [36, POST], [60, PINE], [95, TREE], [124, POST], [139, TREE]],
    rows: 18,
  };

  // Horizon's own intro: the sunset over the water, the light behind the block.
  const NIGHT_ART = {
    sun: ["#ffe28c", "#ffbf66", "#ff944f"],
    far: "#3a1f5e",
    near: "#150f2e",
    cloud: ["#3b2869", "#6e3a7e", "#c96a86"],
    lit: ["#5a3f8a", "#9c5a92", "#f7a98a"],
    shade: "#2a1a4c",
    star: "#f4f2ff",
  };
  const DAWN_ART = {
    sun: ["#fffbea", "#ffeac2", "#ffd3a1"],
    far: "#baa8de",
    near: "#8c79c6",
    cloud: ["#eef0fb", "#fbeef3", "#fff1e4"],
    lit: ["#ffffff", "#ffffff", "#ffffff"],
    shade: "#d9cbe8",
    star: "#ffffff",
  };
  const OCEAN_ART = {
    sun: ["#9fe4ff", "#4fb8f0", "#1f7fc0"],
    far: "#1d3f6b",
    near: "#0a1a33",
    cloud: ["#2a4c78", "#3f6d9e", "#7fb2dd"],
    lit: ["#6fa0cf", "#9fc8ee", "#cfe7ff"],
    shade: "#16294a",
    star: "#eaf6ff",
  };
  const ENCHANT_ART = {
    sun: ["#f5e6ff", "#d8b4ff", "#b07cff"],
    far: "#2c2a63",
    near: "#141234",
    cloud: ["#3b2869", "#5a3f8a", "#8f6fd0"],
    lit: ["#7a5fb0", "#a98ce0", "#e0ccff"],
    shade: "#241a46",
    star: "#f4f2ff",
  };
  const EMBER_ART = {
    sun: ["#fff1c9", "#ffc46b", "#ff8a3d"],
    far: "#4a1f24",
    near: "#1c0d12",
    cloud: ["#4a2130", "#7a3440", "#c05a4a"],
    lit: ["#8a4a3a", "#c07a52", "#ffc08a"],
    shade: "#2a1218",
    star: "#ffe9c9",
  };

  const AURORA_ART = {
    sun: ["#bff5e4", "#6fe3c0", "#2f9c86"],
    far: "#08222c",
    near: "#03100f",
    cloud: ["#0d3b3a", "#166b5e", "#3fc79a"],
    lit: ["#2f9c86", "#6fe3c0", "#bff5e4"],
    shade: "#051a20",
    star: "#eafff8",
  };

  // Each ground: the sky's six stops, then the art that sits in it, how high the horizon is and
  // whether it keeps the sun, the clouds, the skylines and the stars.
  const GROUNDS = {
    night: { sky: [0x060519, 0x0b1230, 0x10224e, 0x173a78, 0x1f57a8, 0x2f6fe0], art: NIGHT_ART, sun: true, clouds: true, land: true, stars: true },
    dawn: { sky: [0xc7d8f6, 0xd5e1f8, 0xe1eaf9, 0xecf1fa, 0xf4f1ee, 0xfbe7d2], art: DAWN_ART, sun: true, clouds: true, land: true, stars: false },
    midnight: { sky: [0x03040d, 0x05060f, 0x080a16, 0x0b0e1e, 0x0d1126, 0x10152f], art: { ...NIGHT_ART, far: "#080a18", near: "#03040b", star: "#ffffff" }, sun: false, clouds: true, land: true, stars: true },
    ocean: { sky: [0x04121f, 0x072438, 0x0b3a55, 0x115a7a, 0x1c8aa8, 0x63c9d8], art: OCEAN_ART, sun: true, clouds: true, land: true, stars: true },
    aurora: { sky: [0x03110f, 0x061c22, 0x082436, 0x0b3348, 0x0e4a56, 0x127064], art: AURORA_ART, sun: false, clouds: false, land: true, stars: true, curtains: true },
    ember: { sky: [0x150406, 0x260809, 0x3c0d0c, 0x5e1510, 0x8a2713, 0xd3561e], art: EMBER_ART, sun: true, clouds: true, land: true, stars: true },
    enchant: { sky: [0x0a0618, 0x140a2e, 0x231045, 0x3a1a63, 0x5b2a86, 0x8f4fb0], art: ENCHANT_ART, sun: false, clouds: true, land: true, stars: true },
    flat: { sky: [0x080b1c, 0x080b1c, 0x0a0f24, 0x0c1429, 0x0e192f, 0x101e35], art: NIGHT_ART, sun: false, clouds: false, land: false, stars: true },
  };

  // Grounds that are not painted: a picture, one colour, the game's screenshot. CSS draws them.
  const CSS_GROUNDS = ["picture", "color", "game"];
  // The player's own picture, chosen in Settings: drawn over the ground, under the pages.
  let custom = null;
  const setGround = (name) => {
    const ground = GROUNDS[name] || CSS_GROUNDS.includes(name) ? name : "night";
    document.documentElement.setAttribute("data-sky", ground);
    localStorage.setItem("vortex-ground", ground);
    return ground;
  };
  const setImage = (url) => {
    custom = url;
    if (url) {
      document.documentElement.setAttribute("data-sky-image", "true");
      document.documentElement.style.setProperty("--sky-image", `url("${url}")`);
      localStorage.setItem("vortex-ground-image", url);
    } else {
      document.documentElement.removeAttribute("data-sky-image");
      document.documentElement.style.removeProperty("--sky-image");
      localStorage.removeItem("vortex-ground-image");
    }
    all().forEach((c) => c.dispatchEvent(new Event("vortex-repaint", { bubbles: true })));
  };
  window.addEventListener("vortex-ground-change", () => {
    all().forEach((c) => c.dispatchEvent(new Event("vortex-repaint", { bubbles: true })));
  });

  const hex = (h) => {
    const n = parseInt(String(h).replace("#", ""), 16);
    return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
  };
  const mix = (a, b, t) => {
    const A = hex(a);
    const B = hex(b);
    return `rgb(${A.map((v, i) => Math.round(v + (B[i] - v) * t)).join(",")})`;
  };
  const rgb = (h, alpha = 1) => {
    const [r, g, b] = hex(h);
    return `rgba(${r},${g},${b},${alpha})`;
  };

  // A small deterministic generator, so a redraw keeps the stars where they were.
  const rng = (seed) => () => {
    seed = (seed * 1664525 + 1013904223) % 4294967296;
    return seed / 4294967296;
  };

  function paint(canvas) {
    const host = canvas.parentElement;
    const w = host.clientWidth;
    const h = host.clientHeight;
    if (!w || !h) return;
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    canvas.width = Math.round(w * dpr);
    canvas.height = Math.round(h * dpr);
    canvas.style.width = `${w}px`;
    canvas.style.height = `${h}px`;
    const g = canvas.getContext("2d");
    g.setTransform(dpr, 0, 0, dpr, 0, 0);
    g.imageSmoothingEnabled = false;

    const name = document.documentElement.getAttribute("data-sky") || "night";
    // A picture, one colour and the game's screenshot are CSS's: keep the canvas empty so it never
    // covers the image the window paints behind its pages.
    if (CSS_GROUNDS.includes(name)) return;
    const ground = GROUNDS[name] || GROUNDS.night;
    const sky = ground.sky.map((c) => "#" + c.toString(16).padStart(6, "0"));
    const art = ground.art;
    const dawn = hex(sky[0]).reduce((a, b) => a + b, 0) / 3 > 140;

    // The bands: each stop of the sky in four steps toward the next.
    const rows = Math.ceil(h / TEXEL);
    let at = 0;
    for (let i = 0; i < sky.length; i += 1) {
      const span = Math.max(4, Math.round(SHARES[i] * rows));
      if (i === sky.length - 1) {
        g.fillStyle = sky[i];
        g.fillRect(0, at * TEXEL, w, h - at * TEXEL);
        break;
      }
      let from = at;
      for (let k = 0; k < 4; k += 1) {
        const to = Math.round(at + (span * (k + 1)) / 4);
        g.fillStyle = mix(sky[i], sky[i + 1], k / 4);
        g.fillRect(0, from * TEXEL, w, (to - from) * TEXEL + 1);
        from = to;
      }
      at += span;
    }

    // Stars: only over the upper part of the sky, where the night is still dark.
    if (ground.stars) {
      const next = rng(20261202);
      const limit = h * 0.66;
      for (let i = 0; i < 150; i += 1) {
        const x = Math.floor(next() * (w / TEXEL)) * TEXEL;
        const y = Math.floor(next() * (limit / TEXEL)) * TEXEL;
        const faded = 1 - y / limit;
        const alpha = (0.2 + next() * 0.55) * (0.35 + faded);
        const size = next() > 0.94 ? 2 : 1;
        g.fillStyle = rgb(art.star, Math.min(1, alpha));
        g.fillRect(x, y, size * TEXEL * 0.5, size * TEXEL * 0.5);
      }
    }

    // Clouds: each layer repeats across the window every `period` texels.
    for (const layer of ground.clouds ? CLOUDS : []) {
      const index = CLOUDS.indexOf(layer);
      const top = layer.top * h;
      for (let shift = 0; shift < w; shift += layer.period * TEXEL) {
        for (const [x, row, sprite] of layer.clouds) {
          sprite.forEach((line, sy) => {
            for (let sx = 0; sx < line.length; sx += 1) {
              const ch = line[sx];
              if (ch === ".") continue;
              const px = shift + (x + sx) * TEXEL;
              const py = top + (row + sy) * TEXEL;
              if (px < -TEXEL || px > w || py < 0 || py > h) continue;
              if (ch === "#") g.fillStyle = rgb(art.cloud[index], 0.55);
              else if (ch === "=") g.fillStyle = rgb(art.lit[index], 0.4);
              else g.fillStyle = rgb(art.shade, 0.35);
              g.fillRect(px, py, TEXEL, TEXEL);
            }
          });
        }
      }
    }

    // Aurora: ribbons of light lying across the sky. Each ribbon is a run of columns; a column
    // fades out as it rises, and the whole ribbon rises and falls along its length, so it reads as
    // a curtain. Columns are drawn edge to edge so the light never shows seams.
    if (ground.curtains) {
      const next = rng(771202);
      const [r0, g0, b0] = hex(art.lit[1]);
      const COL = 16;
      const ribbons = Math.max(3, Math.round(w / 340) + 1);
      for (let i = 0; i < ribbons; i += 1) {
        const foot = h * (0.34 + next() * 0.26) + i * (h * 0.04);
        const thick = h * (0.18 + next() * 0.2);
        const amp = h * (0.035 + next() * 0.06);
        const wave = 120 + next() * 200;
        const phase = next() * 6.28;
        const x0 = -w * 0.2 + next() * w * 0.5;
        const span = w * (0.7 + next() * 0.7);
        const rows = Math.round(thick / TEXEL);
        for (let cx = x0; cx < x0 + span; cx += COL) {
          const along = (cx + COL / 2 - x0) / span;
          const taper = Math.sin(Math.PI * Math.min(1, Math.max(0, along)));
          if (taper <= 0.02) continue;
          const rise = Math.sin(cx / wave + phase) * amp;
          for (let ry = 0; ry < rows; ry += 1) {
            const fade = (1 - ry / rows) ** 2;
            const alpha = 0.26 * taper * fade;
            if (alpha < 0.006) continue;
            g.fillStyle = `rgba(${r0},${g0},${b0},${alpha.toFixed(4)})`;
            g.fillRect(cx, foot + rise - ry * TEXEL, COL + 0.5, TEXEL);
          }
        }
      }
      // A pale wash along the horizon, in three steps, where the light comes down.
      for (let i = 0; i < 3; i += 1) {
        g.fillStyle = rgb(art.lit[1], 0.04 + i * 0.03);
        g.fillRect(0, h * (0.62 + i * 0.03), w, TEXEL * 3);
      }
    }

    // The sun, an upper half in three bands, its lower rows sliced like the mark's.
    if (ground.sun) {
    const cx = Math.round((w * 0.72) / TEXEL) * TEXEL;
    const foot = h - 62;
    const sunW = SUN_RADIUS * 2 * TEXEL;
    const sunH = SUN_RADIUS * TEXEL;
    for (let y = 0; y < SUN_RADIUS; y += 1) {
      const dy = SUN_RADIUS - y - 0.5;
      const half = Math.round(Math.sqrt(SUN_RADIUS * SUN_RADIUS - dy * dy));
      const depth = y / SUN_RADIUS;
      if (depth > 0.5 && (SUN_RADIUS - y) % 3 === 0) continue;
      g.fillStyle = art.sun[depth < 0.4 ? 0 : depth < 0.7 ? 1 : 2];
      g.fillRect(
        cx - half * TEXEL,
        foot - SUN_RISE * TEXEL - (SUN_RADIUS - y) * TEXEL,
        half * 2 * TEXEL,
        TEXEL,
      );
    }
    void sunW;
    void sunH;
    }

    // The skylines: runs of blocks along the foot, props stood on top of them.
    const drawLine = (line, colour, alpha, height) => {
      const footY = h - 2;
      const columns = new Map();
      let x = 0;
      const heights = [];
      while (x < w / TEXEL) {
        for (const [runW, runH] of line.runs) {
          for (let i = 0; i < runW; i += 1) heights[Math.round(x) + i] = runH;
          x += runW;
        }
      }
      g.fillStyle = rgb(colour, alpha);
      for (let tx = 0; tx < Math.ceil(w / TEXEL); tx += 1) {
        const rh = heights[tx] || line.runs[0][1];
        const top = footY - Math.min(rh, height / LAND) * LAND;
        g.fillRect(tx * TEXEL, top, TEXEL + 0.5, footY - top);
        columns.set(tx, top);
      }
      for (const [px, sprite] of line.props) {
        const base = columns.get(px % Math.ceil(w / TEXEL) || 0);
        if (base === undefined) continue;
        sprite.forEach((row, sy) => {
          for (let sx = 0; sx < row.length; sx += 1) {
            if (row[sx] !== "#") continue;
            g.fillRect((px + sx) * TEXEL, base - (sprite.length - sy) * LAND, TEXEL, LAND);
          }
        });
      }
    };
    if (ground.land) {
      const near = host.querySelector(".skyline--near");
      const far = host.querySelector(".skyline--far");
      drawLine(FAR, art.far, 1, far ? far.clientHeight : 120);
      drawLine(NEAR, art.near, 1, near ? near.clientHeight + 2 : 112);
    }
  }

  const all = () => Array.from(document.querySelectorAll(".sky canvas"));

  function paintAll() {
    all().forEach(paint);
  }

  function setup() {
    document.querySelectorAll(".sky").forEach((host) => {
      if (host.querySelector("canvas")) return;
      const canvas = document.createElement("canvas");
      canvas.setAttribute("aria-hidden", "true");
      host.prepend(canvas);
    });
    paintAll();
  }

  document.addEventListener("vortex-repaint", () => {
    cancelAnimationFrame(raf);
    raf = requestAnimationFrame(paintAll);
  });

  HZ.sky = {
    grounds: Object.keys(GROUNDS),
    setGround: (name) => {
      const now = setGround(name);
      window.dispatchEvent(new Event("vortex-ground-change"));
      return now;
    },
    setImage,
    picture: () => custom || localStorage.getItem("vortex-ground-image"),
    current: () => document.documentElement.getAttribute("data-sky") || "night",
  };

  let raf = 0;
  const schedule = () => {
    cancelAnimationFrame(raf);
    raf = requestAnimationFrame(paintAll);
  };

  const stored = localStorage.getItem("vortex-ground-image");
  if (stored) setImage(stored);
  setGround(localStorage.getItem("vortex-ground") || "night");

  window.addEventListener("resize", schedule, { passive: true });
  window.addEventListener("night-theme-change", schedule);
  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", setup, { once: true });
  } else {
    setup();
  }
  document.fonts?.ready.then(schedule);
})();
