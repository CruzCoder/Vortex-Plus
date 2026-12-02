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

  const CLOUD = ["#", "=", "-"];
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

  const hex = (h) => {
    const n = parseInt(h.replace("#", ""), 16);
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

    const style = getComputedStyle(document.documentElement);
    const sky = [0, 1, 2, 3, 4, 5].map((i) =>
      style.getPropertyValue(`--night-sky-${i}`).trim() || "#07061a",
    );
    const dawn = hex(sky[0]).reduce((a, b) => a + b, 0) / 3 > 140;
    const art = dawn ? DAWN_ART : NIGHT_ART;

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
    if (!dawn) {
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
    for (const layer of CLOUDS) {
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

    // The sun, an upper half in three bands, its lower rows sliced like the mark's.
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
    const near = host.querySelector(".skyline--near");
    const far = host.querySelector(".skyline--far");
    drawLine(FAR, art.far, 1, far ? far.clientHeight : 120);
    drawLine(NEAR, art.near, 1, near ? near.clientHeight + 2 : 112);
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

  let raf = 0;
  const schedule = () => {
    cancelAnimationFrame(raf);
    raf = requestAnimationFrame(paintAll);
  };

  window.addEventListener("resize", schedule, { passive: true });
  window.addEventListener("night-theme-change", schedule);
  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", setup, { once: true });
  } else {
    setup();
  }
  document.fonts?.ready.then(schedule);
})();
