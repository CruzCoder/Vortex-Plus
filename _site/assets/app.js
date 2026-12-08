// The page's behaviour. The launcher's own drawing code does the hard part: `screens.js` writes each
// window, `sky.js` paints its sky, `character.js` draws the skin, `wordmark.js` the mark. This file
// places those windows in the frames, sizes them down to fit, and runs the small controls.
(() => {
  const { RELEASE_FALLBACK, GROUNDS, SCREENS, FEATURES, STEPS, FAQ } = window.VORTEX;
  const $ = (sel, root = document) => root.querySelector(sel);
  const $$ = (sel, root = document) => Array.from(root.querySelectorAll(sel));
  const root = document.documentElement;
  const reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;

  // ---- The marks ------------------------------------------------------------------------------
  const mark = (where, size) => {
    const host = $(where);
    if (host && window.HZ?.vortexLockup) host.innerHTML = window.HZ.vortexLockup(size);
  };
  mark("#brand-mark", 38);
  mark("#foot-mark", 34);

  // ---- Hosts and frames -------------------------------------------------------------------------
  // `screens.js` mounts into `#s01…#s11`. The hosts live in a hidden bench; each frame that needs a
  // window gets a clone of the bench's, because one node cannot be in two places and the phone, the
  // dashboard, the grounds frame and the viewer all want one.
  const BENCH = ["s01", "s02", "s03", "s04", "s05", "s06", "s07", "s08", "s09", "s10", "s11"];
  const ID = { home: "s01", "getting-ready": "s02", worlds: "s03", multiplayer: "s04", packs: "s05", mods: "s06", "instance-mods": "s07", console: "s08", servers: "s09", "new-instance": "s10", settings: "s11" };

  const bench = document.createElement("div");
  bench.id = "vortex-bench";
  bench.setAttribute("aria-hidden", "true");
  bench.style.cssText = "position:absolute;left:-10000px;top:0;width:1180px;height:720px;overflow:hidden;pointer-events:none";
  BENCH.forEach((id) => {
    const host = document.createElement("div");
    host.id = id;
    host.style.cssText = "width:1180px;height:720px";
    bench.append(host);
  });
  document.body.append(bench);

  // The bench is off-screen and its hosts are 1180 × 720 (the gallery's window size), so the sky a
  // window draws on the bench is the same picture it draws in a frame.

  // A window drawn for a frame: the bench's node cloned, its canvas removed (it is repainted here).
  const windowFor = (screen) => {
    const host = document.getElementById(ID[screen] || screen);
    const win = host?.querySelector(".window");
    if (!win) return null;
    const copy = win.cloneNode(true);
    copy.style.cssText = "";
    copy.querySelectorAll("canvas").forEach((c) => c.remove());
    copy.querySelectorAll("[id]").forEach((el) => el.removeAttribute("id"));
    return copy;
  };

  // Scale a 1180 × 720 window into a frame. `crop` fills a tall frame (the phone) by height.
  const fit = (frame, win) => {
    frame.replaceChildren(win);
    win.style.position = "absolute";
    win.style.left = "0";
    win.style.top = "0";
    win.style.transformOrigin = "0 0";
    win.style.border = "0";
    win.style.borderRadius = "0";
    win.style.background = "transparent";
    const size = () => {
      const width = frame.clientWidth;
      const height = frame.clientHeight;
      if (!width || !height) return;
      const scale = Math.max(width / 1180, height / 720);
      win.style.height = `${Math.max(720, height / scale)}px`;
      win.style.transform = `scale(${scale})`;
      frame.style.overflow = "hidden";
    };
    size();
    if (!frame.dataset.fitted) {
      frame.dataset.fitted = "1";
      new ResizeObserver(size).observe(frame);
    }
  };

  // A frame holds a screen, repainted for the ground in force.
  const frames = [];
  const fill = (frame, screen) => {
    frame.dataset.screen = screen;
    const win = windowFor(screen);
    if (!win) return;
    fit(frame, win);
    frames.push({ frame, win });
    paintSky(win);
  };

  // `sky.js` paints `.sky` from a canvas it creates; a frame's window has none after cloning.
  const paintSky = (win) => {
    const sky = win.querySelector(".sky");
    if (!sky) return;
    sky.style.position = "absolute";
    sky.style.inset = "0";
    const canvas = document.createElement("canvas");
    canvas.setAttribute("aria-hidden", "true");
    sky.prepend(canvas);
    // Standing the window at a known box lets sky.js size it: 1180 × 720, like the gallery.
    win.style.width = "1180px";
    window.dispatchEvent(new Event("vortex-repaint"));
  };

  // ---- The screen viewer ------------------------------------------------------------------------
  let current = 0;
  const buildViewer = () => {
    const list = $("#screen-list");
    if (!list) return;
    list.innerHTML = SCREENS.map(
      (s, i) => `<button class="screen-pick" role="listitem" type="button" data-i="${i}" aria-pressed="${i === 0}"><b>${s.index}</b>${s.name}</button>`,
    ).join("");
    const select = (i, scroll = false) => {
      current = (i + SCREENS.length) % SCREENS.length;
      const s = SCREENS[current];
      $("#viewer-index").textContent = s.index;
      $("#viewer-name").textContent = s.name;
      $("#viewer-file").textContent = s.file;
      $("#viewer-note").textContent = s.copy;
      $$("#screen-list .screen-pick").forEach((b) => b.setAttribute("aria-pressed", String(Number(b.dataset.i) === current)));
      const stage = $("#viewer-stage");
      stage.replaceChildren();
      const box = document.createElement("div");
      box.className = "viewer-box";
      stage.append(box);
      fill(box, s.id);
      if (scroll) $("#viewer").scrollIntoView({ behavior: reduced ? "auto" : "smooth", block: "start" });
    };
    list.addEventListener("click", (event) => {
      const pick = event.target.closest("[data-i]");
      if (pick) select(Number(pick.dataset.i));
    });
    $("#viewer-prev").addEventListener("click", () => select(current - 1));
    $("#viewer-next").addEventListener("click", () => select(current + 1));
    select(0);
  };

  // ---- The grounds ---------------------------------------------------------------------------
  const swatch = (colours) => `linear-gradient(180deg, ${colours.join(", ")})`;
  const syncGround = () => {
    const now = window.HZ?.sky?.current?.() || "night";
    $$("[data-ground]").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.ground === now)));
    const ground = GROUNDS.find((g) => g.key === now) || GROUNDS[0];
    const name = $("#ground-name");
    if (name) name.textContent = ground.name.toUpperCase();
    if ($("#ground-title")) $("#ground-title").textContent = ground.name;
    if ($("#ground-note")) $("#ground-note").textContent = ground.note;
  };

  const buildGrounds = () => {
    const row = $("#ground-row");
    const grid = $("#ground-grid");
    const cards = GROUNDS.map(
      (g) => `<button class="ground-card" type="button" data-ground="${g.key}" aria-pressed="${g.key === "night"}"><i style="background:${swatch(g.swatch)}"></i><b>${g.name}</b><span>${g.note}</span></button>`,
    ).join("");
    if (grid) grid.innerHTML = cards;
    if (row) {
      row.innerHTML = GROUNDS.map(
        (g) => `<button class="ground-pick" type="button" data-ground="${g.key}" aria-pressed="${g.key === "night"}"><i style="background:${swatch(g.swatch)}"></i>${g.name}</button>`,
      ).join("");
    }
    syncGround();
  };

  const openGrounds = (open) => {
    const scrim = $("#grounds-host");
    if (!scrim) return;
    scrim.hidden = !open;
    document.body.style.overflow = open ? "hidden" : "";
    if (open) {
      syncGround();
      (scrim.querySelector('[aria-pressed="true"]') || scrim.querySelector("button"))?.focus();
    }
  };

  // ---- The release ---------------------------------------------------------------------------
  const RELEASE_PAGE = `https://github.com/${RELEASE_FALLBACK.repo}/releases/latest`;
  const ABIS = { arm64: "ARM64-V8A", armv7: "ARMEABI-V7A", universal: "UNIVERSAL" };
  const release = async () => {
    const state = $("#release-state");
    let info = { ...RELEASE_FALLBACK, assets: {} };
    try {
      const response = await fetch("latest-release.json", { cache: "no-store" });
      if (response.ok) {
        const manifest = await response.json();
        if (manifest.status === "ready") {
          info = { ...info, ...manifest, tag: manifest.tag_name || info.tag, version: manifest.version || info.version };
        }
      }
    } catch {
      /* opened from the file system: the fallback keeps the page honest */
    }
    const tag = info.tag || `v${info.version}`;
    ["#fact-version", "#release-version", "#tag-version"].forEach((sel) => {
      const el = $(sel);
      if (el) el.textContent = tag;
    });
    if ($("#fact-game")) $("#fact-game").textContent = info.game || RELEASE_FALLBACK.game;
    const hasAssets = Object.keys(info.assets || {}).length > 0;
    if (state) state.textContent = hasAssets ? "Signed release, direct" : "Links open the release page";

    for (const button of $$(".dl-btn")) {
      const abi = button.dataset.abi;
      const asset = info.assets?.[abi];
      const size = document.querySelector(`[data-size="${abi}"]`);
      if (asset?.url) {
        button.href = asset.url;
        button.setAttribute("download", asset.filename || "");
        button.removeAttribute("aria-disabled");
        if (size) size.textContent = asset.size_mb || `${(asset.size_bytes / 1048576).toFixed(1)} MB`;
      } else {
        button.href = RELEASE_PAGE;
        button.setAttribute("target", "_blank");
        button.setAttribute("rel", "noopener");
        if (size) size.textContent = "on the release page";
      }
    }
    const size = info.assets?.arm64?.size_mb;
    if (size && $("#fact-size")) $("#fact-size").textContent = size;

    const sums = $("#sums");
    if (sums) {
      const rows = Object.entries(info.assets || {}).map(
        ([abi, asset]) => `<li class="sum-line"><b>${ABIS[abi] || abi.toUpperCase()}</b><code>${asset.sha256 || "—"}</code></li>`,
      );
      sums.innerHTML = rows.length ? rows.join("") : `<li class="sum-line"><b>SHA-256</b><code>Listed on the release page</code></li>`;
    }
  };

  // ---- The features, the steps and the questions ------------------------------------------------
  const ICONS = {
    steps: '<svg viewBox="0 0 24 24" fill="currentColor"><path d="M3 16h5v4H3zm0-7h9v3H3zm0-7h15v3H3z" opacity=".5"/><path d="M11 16h5v4h-5zM16 6h4v3h-4z"/></svg>',
    sky: '<svg viewBox="0 0 24 24" fill="currentColor"><path d="M2 7h20v3H2zm0 5h20v3H2zm0 5h20v3H2z" opacity=".55"/><path d="M17 2h3v3h-3zM6 3h2v2H6z"/></svg>',
    palette: '<svg viewBox="0 0 24 24" fill="currentColor"><path d="M4 4h8v8H4zm9 0h7v7h-7zM4 13h7v7H4zm8 3h3v4h-3zm4-1h4v5h-4z" opacity=".85"/></svg>',
    box: '<svg viewBox="0 0 24 24" fill="currentColor"><path d="M3 8h18v3H3zm0 4h18v7H3z" opacity=".55"/><path d="M7 4h10v3H7zm2 12h6v2H9z"/></svg>',
    server: '<svg viewBox="0 0 24 24" fill="currentColor"><path d="M3 4h18v6H3zm0 10h18v6H3z" opacity=".6"/><path d="M6 6h3v2H6zm0 10h3v2H6zM15 6h3v2h-3zm0 10h3v2h-3z"/></svg>',
    users: '<svg viewBox="0 0 24 24" fill="currentColor"><path d="M9 4h6v6H9zM4 12h16v6H4z" opacity=".8"/><path d="M16 3h5v5h-5zM2 12h4v4H2z"/></svg>',
  };
  const fillStatic = () => {
    const grid = $("#feature-grid");
    if (grid) {
      grid.innerHTML = FEATURES.map(
        (f) => `<article class="feature"><div class="feature-top"><span class="feature-tag">${f.tag}</span><span class="feature-icon" aria-hidden="true">${ICONS[f.icon] || ""}</span></div><h3>${f.title}</h3><p>${f.copy}</p><span class="feature-foot">${f.detail}</span></article>`,
      ).join("");
    }
    const steps = $("#steps");
    if (steps) {
      steps.innerHTML = STEPS.map(
        (s) => `<li class="${s.state}"><span class="sq" aria-hidden="true"></span><div><b>${s.name}</b><span>${s.copy}</span></div></li>`,
      ).join("");
    }
    const faq = $("#faq");
    if (faq) {
      faq.innerHTML = FAQ.map((item, i) => `<details${i === 0 ? " open" : ""}><summary>${item.q}</summary><p>${item.a}</p></details>`).join("");
    }
  };

  // ---- Events -----------------------------------------------------------------------------------
  document.addEventListener("click", (event) => {
    if (event.target.closest("[data-open-grounds]")) {
      event.preventDefault();
      openGrounds(true);
      return;
    }
    if (event.target.closest("[data-close-grounds]") || event.target.id === "grounds-host") {
      openGrounds(false);
      return;
    }
    if (event.target.closest("[data-ground-reset]")) {
      window.HZ?.sky?.setImage?.(null);
      window.HZ?.sky?.setGround?.("night");
      syncGround();
      return;
    }
    const pick = event.target.closest("[data-ground]");
    if (pick) {
      event.preventDefault();
      window.HZ?.sky?.setGround?.(pick.dataset.ground);
      syncGround();
    }
  });
  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape") openGrounds(false);
  });
  window.addEventListener("vortex-ground-change", syncGround);

  $("#copy-sums")?.addEventListener("click", async (event) => {
    const text = $$("#sums .sum-line").map((li) => li.textContent.trim()).join("\n");
    try {
      await navigator.clipboard.writeText(text);
      event.target.textContent = "Copied";
      setTimeout(() => (event.target.textContent = "Copy all"), 1600);
    } catch {
      event.target.textContent = "Select the text";
    }
  });

  // A ground change repaints the page's sky and every frame's.
  window.addEventListener("vortex-ground-change", () => {
    frames.forEach(({ win }) => {
      const sky = win.querySelector(".sky");
      if (sky && !sky.querySelector("canvas")) {
        const canvas = document.createElement("canvas");
        canvas.setAttribute("aria-hidden", "true");
        sky.prepend(canvas);
      }
    });
    window.dispatchEvent(new Event("vortex-repaint"));
  });

  // ---- The sky ----------------------------------------------------------------------------------
  const paintPage = () => {
    window.dispatchEvent(new Event("vortex-repaint"));
    setTimeout(() => window.dispatchEvent(new Event("vortex-repaint")), 250);
  };
  window.addEventListener("load", paintPage);

  // ---- Reveal on scroll -------------------------------------------------------------------------
  const reveals = $$(".section, .hero-copy, .hero-visual");
  reveals.forEach((el) => el.classList.add("will-reveal"));
  if ("IntersectionObserver" in window && !reduced) {
    const io = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          if (!entry.isIntersecting) continue;
          entry.target.classList.add("revealed");
          io.unobserve(entry.target);
        }
      },
      { threshold: 0.06, rootMargin: "0px 0px -40px 0px" },
    );
    reveals.forEach((el) => io.observe(el));
  } else {
    reveals.forEach((el) => el.classList.add("revealed"));
  }

  // ---- Boot: the gallery draws, then the page fills ----------------------------------------------
  fillStatic();
  // The gallery's drawing code is loaded, not inlined: it is the same file the gallery uses. When it
  // arrives it says so, and the page fills.
  const start = document.createElement("script");
  start.src = "gallery/screens.js";
  start.onload = () => window.dispatchEvent(new Event("vortex-screens-ready"));
  document.body.append(start);

  let filled = false;
  const onScreens = () => {
    if (filled) return;
    filled = true;
    const phone = $("#hero-shot");
    const screenFrame = document.querySelector("[data-screen-shot='home'].shot-body");
    const readyFrame = document.querySelector("[data-screen-shot='getting-ready'].shot-body");
    const groundFrame = document.querySelector("[data-screen-shot='settings'].shot-body");
    if (phone) fill(phone, "home");
    if (screenFrame) fill(screenFrame, "home");
    if (readyFrame) fill(readyFrame, "getting-ready");
    if (groundFrame) fill(groundFrame, "settings");
    buildViewer();
    buildGrounds();
    release();
    paintPage();
    document.body.classList.add("ready");
  };
  window.addEventListener("vortex-screens-ready", onScreens);
})();
