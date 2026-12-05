// The eleven screens. Each one writes only what is inside the page; the frame (sky, sidebar, top
// bar) is HZ.frame's, and the pieces are the ones docs/design-system.md names for Night.
(() => {
  const { icon, instanceIcon, miniHero, frame, mark, face, character } = HZ;

  const dot = (state = "ok") => `<span class="sq ${state}"></span>`;

  const tabStrip = (tabs, actions = "") => `
    <div class="strip">
      <div class="tabs" role="tablist">
        ${tabs
          .map(
            ([name, count, open]) => `
          <button class="tab-pill" role="tab" aria-selected="${open ? "true" : "false"}">
            <span>${name}</span>${count != null ? `<b>${count}</b>` : ""}
          </button>`,
          )
          .join("")}
      </div>
      ${actions ? `<div class="actions">${actions}</div>` : ""}
    </div>`;

  // ---------------------------------------------------------------------------------------------
  // 01 · Home
  // ---------------------------------------------------------------------------------------------
  // Home is the dashboard: the instance's character in the middle over the sky, and Launch (the
  // one main action) off to its side, so a thumb finds it on a phone and a pointer finds it on a
  // desktop. The version picker, Mods and Folder sit under the character.
  const home = () => `
    <div class="dash">
      <div class="dash-hero">
        <div class="dash-middle">
          <div class="dash-state">
            ${dot()}<span>Minecraft: Java Edition 26.3</span>
            <span class="sep">·</span><span>Horizon 0.7.7</span>
            <span class="sep">·</span><span>Ready</span>
          </div>
          <div class="character" role="img" aria-label="Your skin, steve_dev">
            ${character(224)}
          </div>
          <h1 class="dash-name">Horizon</h1>
          <div class="dash-played">Played yesterday · 4 h 12 min</div>
          <div class="dash-now">
            <span class="dim">1,284 playing now</span>
            <span class="sep">·</span>
            <span class="dim">312 on the official SMP</span>
          </div>
        </div>

        <aside class="dash-side">
          <div class="dash-side-label micro-head">Launch</div>
          <button class="btn btn--main dash-launch">
            ${icon("play", "i i-20")} Play
          </button>
          <div class="dash-side-rows">
            <button class="btn btn--raised">
              <span class="mono dim" style="font-size:10px;letter-spacing:.08em">VERSION</span>
              <span style="font-size:14px;font-weight:600">0.7.7</span>
              ${icon("chevron-down", "i i-14")}
            </button>
            <button class="btn btn--quiet">${icon("package", "i i-14")} Mods</button>
            <button class="btn btn--quiet">${icon("folder", "i i-14")} Folder</button>
          </div>
          <div class="install-line">
            ${dot("accent")}<span>0.8.0 available</span>
            <a class="link" href="#" style="font-size:12px">Install</a>
          </div>
        </aside>
      </div>

      <div class="dash-cards">
        <div class="dash-card plate">
          <span class="micro-head">What's new</span>
          <strong>0.8.0 · The Nether, finished</strong>
          <p class="soft">
            Bastions, piglin trading and the soul sand valley's fog. Nether portals keep their link
            through a restart.
          </p>
        </div>
        <div class="dash-card plate">
          <span class="micro-head">Join a friend</span>
          <strong>Their invite code, or nothing at all</strong>
          <div class="field-row">
            <input class="field field--mono" placeholder="Paste an invite code" />
            <button class="btn btn--raised btn--sm">Join</button>
          </div>
          <p class="soft">Friends over the internet go through Tailscale; on this network, the address is enough.</p>
        </div>
      </div>
    </div>

    ${tabStrip(
      [
        ["Overview", null, true],
        ["Mods", 24, false],
        ["Worlds", 6, false],
        ["Multiplayer", 4, false],
        ["Packs", 3, false],
        ["Screenshots", 18, false],
        ["Console", null, false],
      ],
      `<button class="btn btn--quiet btn--sm">${icon("folder", "i i-14")} Open folder</button>`,
    )}

    <div class="plate">
      <div class="need-row">
        <span class="slot slot--a">${icon("box", "i i-20")}</span>
        <div class="grow">
          <div class="label">The game</div>
          <div class="detail">Minecraft 26.3, from Mojang, for your account.</div>
        </div>
        <div class="state">${dot()} Ready</div>
        <button class="btn btn--quiet btn--sm">Verify</button>
      </div>
      <div class="need-row">
        <span class="slot slot--d">${icon("zap", "i i-20")}</span>
        <div class="grow">
          <div class="label">Resources</div>
          <div class="detail">1.4 GB prepared · sounds, models, textures, language files.</div>
        </div>
        <div class="state">${dot()} Ready</div>
        <button class="btn btn--quiet btn--sm">${icon("reload", "i i-14")}</button>
      </div>
      <div class="need-row">
        <span class="slot slot--b">${icon("package", "i i-20")}</span>
        <div class="grow">
          <div class="label">Mods</div>
          <div class="detail">24 installed · 2 updates found in the browser.</div>
        </div>
        <div class="state"><span class="pill">2 updates</span></div>
        <button class="btn btn--quiet btn--sm">Update all</button>
      </div>
      <div class="need-row">
        <span class="icon-tile">${face(28)}</span>
        <div class="grow">
          <div class="label">steve_dev</div>
          <div class="detail">Microsoft account · signs in once, keeps the token.</div>
        </div>
        <div class="state">${dot()} Signed in</div>
        <button class="btn btn--quiet btn--sm">Manage accounts</button>
      </div>
    </div>`;

  // ---------------------------------------------------------------------------------------------
  // 02 · Getting ready
  // ---------------------------------------------------------------------------------------------
  const steps = [
    ["Game files", "done", "26.3 · 412 MB"],
    ["Java", "done", "Java 21 · Temurin"],
    ["Sounds", "done", "1,204 files"],
    ["Prepare", "now", "68% · about 40 s left"],
    ["Play", "next", ""],
  ];
  const gettingReady = () => `
    <div class="hero">
      <div class="hero-copy">
        <div class="hero-state">
          ${dot("warn")}<span>Minecraft: Java Edition 26.3</span>
          <span class="sep">·</span><span>Horizon 0.7.7</span>
          <span class="sep">·</span><span>Getting ready… 68%</span>
        </div>
        <div class="hero-name">
          ${instanceIcon("vplus", "lg")}
          <h1>Horizon</h1>
        </div>
        <div class="hero-played">Played yesterday · 4 h 12 min</div>
        <div class="hero-actions">
          <button class="btn btn--main is-disabled" style="min-width:300px;justify-content:flex-start">
            <span style="display:flex;flex-direction:column;align-items:flex-start;gap:2px">
              <span>Getting ready… 68%</span>
              <span style="font-size:12px;font-weight:500;opacity:.82">Downloads 26.3 and Java 21, about 600 MB</span>
            </span>
          </button>
          <button class="btn btn--quiet">Cancel</button>
        </div>
        <div class="progress" style="max-width:440px;margin-top:18px;height:4px">
          <i style="width:68%"></i>
        </div>
        <div class="row-inline" style="margin-top:8px;font-size:12px;color:var(--night-muted)">
          <span class="mono">Prepare · 412 of 606 MB</span>
          <span>·</span>
          <span>about 40 s left</span>
        </div>
        <div class="steps" style="margin-top:22px;max-width:560px">
          ${steps
            .map(
              ([name, state, detail], i) => `
            <div class="step" data-state="${state}">
              <span class="step-mark">${
                state === "done"
                  ? icon("check", "i i-14")
                  : state === "now"
                    ? `<span class="step-dot"></span>`
                    : ""
              }</span>
              <span class="step-name">${name}</span>
              <span class="step-detail mono">${detail}</span>
            </div>`,
            )
            .join("")}
        </div>
      </div>

      <div class="hero-card plate">
        <span class="micro-head">What Play does</span>
        <p class="soft" style="margin:0;font-size:12px;line-height:1.6">
          It downloads the game from Mojang for your account, prepares its resources, then starts the
          game with the four mods you turned on.
        </p>
        <div class="rule" style="margin:8px 0"></div>
        <div class="row-inline" style="justify-content:space-between;font-size:12px">
          <span class="dim">Started</span><span class="mono soft">14:02</span>
        </div>
        <div class="row-inline" style="justify-content:space-between;font-size:12px">
          <span class="dim">Kept for next time</span><span class="mono soft">game files · Java</span>
        </div>
      </div>
    </div>`;

  // ---------------------------------------------------------------------------------------------
  // 03 · Worlds
  // ---------------------------------------------------------------------------------------------
  const worlds = [
    {
      name: "The Long Winter",
      facts: "Survival · 1.21.4 · today · 412 MB",
      slot: "slot--c",
      play: false,
    },
    { name: "Skyblock", facts: "Survival · 1.21.4 · 3 days ago · 88 MB", slot: "slot--d", play: false },
    { name: "Redstone lab", facts: "Creative · 26.3 · 8 days ago · 1.2 GB", slot: "slot--a", play: false },
    { name: "Amplified", facts: "Survival · 26.3 · 2026-10-14 · 640 MB", slot: "slot--b", play: false },
  ];
  const worldsScreen = () => `
    ${miniHero(
      "Horizon",
      "Minecraft 26.3 · Ready",
      "ok",
      `<button class="btn btn--raised btn--sm">${icon("folder", "i i-14")} Open folder</button>`,
    )}
    ${tabStrip([
      ["Overview", null, false],
      ["Mods", 24, false],
      ["Worlds", 6, true],
      ["Multiplayer", 4, false],
      ["Packs", 3, false],
      ["Screenshots", 18, false],
      ["Console", null, false],
    ])}
    <div class="notice plate">
      <span class="dot"></span>
      <span><strong>The Long Winter</strong> backed up.</span>
      <a class="link" href="#" style="font-size:12px;margin-left:auto">Open backups</a>
    </div>
    <div class="list plate">
      ${worlds
        .map(
          (w) => `
        <div class="row">
          <span class="slot slot--world ${w.slot}"></span>
          <div class="grow">
            <div class="name lg">${w.name}</div>
            <div class="sub">${w.facts}</div>
          </div>
          <div class="end">
            <button class="btn btn--raised btn--sm">${icon("play", "i i-14")} Play</button>
            <button class="btn btn--quiet btn--sm">Back up</button>
            <button class="btn btn--quiet btn--sm">Copy</button>
            <button class="btn btn--quiet btn--sm">Delete</button>
            <button class="btn btn--quiet btn--sm" aria-label="Open folder">${icon("folder", "i i-14")}</button>
          </div>
        </div>`,
        )
        .join("")}
      <div class="row">
        <span class="slot slot--world" style="background:color-mix(in srgb,var(--night-ink) 6%,transparent)">${icon("image", "i i-18")}</span>
        <div class="grow">
          <div class="name lg">Pocket world</div>
          <div class="sub">Survival · 26.3 · not played yet · 24 MB</div>
        </div>
        <div class="end">
          <button class="btn btn--raised btn--sm">${icon("play", "i i-14")} Play</button>
          <button class="btn btn--quiet btn--sm">Back up</button>
          <button class="btn btn--quiet btn--sm">Copy</button>
          <button class="btn btn--quiet btn--sm">Delete</button>
        </div>
      </div>
      <div class="row" style="background:color-mix(in srgb,var(--night-danger) 7%,transparent)">
        <span class="slot slot--world slot--b"></span>
        <div class="grow">
          <div class="name lg">Old creative</div>
          <div class="sub bad">Move it to the trash?</div>
        </div>
        <div class="end">
          <button class="btn btn--quiet btn--sm">Keep</button>
          <button class="btn btn--raised btn--sm" style="color:var(--night-danger)">Move to trash</button>
        </div>
      </div>
    </div>`;

  // ---------------------------------------------------------------------------------------------
  // 04 · Multiplayer
  // ---------------------------------------------------------------------------------------------
  const servers = [
    ["Hypixel", "mc.hypixel.net", "3 bars", "lvl-3", "1,204 ms", false],
    ["play.volt.plus", "play.volt.plus", "2 bars", "lvl-2", "84 ms", false],
    ["Survival", "192.168.1.24:25565", "3 bars", "lvl-3", "4 ms", true],
    ["An old friend's", "mc.example.net", "no answer", "", "timed out", false],
  ];
  const multiplayer = () => `
    ${miniHero(
      "Horizon",
      "Minecraft 26.3 · Ready",
      "ok",
      `<button class="btn btn--raised btn--sm">${icon("plus", "i i-14")} Add server</button>`,
    )}
    ${tabStrip([
      ["Overview", null, false],
      ["Mods", 24, false],
      ["Worlds", 6, false],
      ["Multiplayer", 4, true],
      ["Packs", 3, false],
      ["Screenshots", 18, false],
      ["Console", null, false],
    ])}
    <div class="notice plate">
      <span class="dot"></span>
      <span>Copied the address of <strong>Survival</strong> to the clipboard.</span>
    </div>
    <div class="list plate">
      ${servers
        .map(
          ([name, address, barsLabel, bars, ping, onLan]) => `
        <div class="row">
          <span class="slot ${onLan ? "slot--d" : "slot--a"}">${icon("server", "i i-20")}</span>
          <div class="grow">
            <div class="name">${name}${onLan ? ' <span class="pill pill--ok" style="margin-left:6px">On this network</span>' : ""}</div>
            <div class="sub mono">${address}</div>
          </div>
          <div class="end">
            <span class="mono dim" style="display:flex;align-items:center;gap:8px">
              <span class="ping ${bars}" title="${barsLabel}"><i></i><i></i><i></i></span>${ping}
            </span>
            <button class="btn btn--raised btn--sm">Join</button>
            <button class="btn btn--quiet btn--sm" aria-label="Copy the address">${icon("book-open", "i i-14")}</button>
            <button class="btn btn--quiet btn--sm">Edit</button>
            <button class="btn btn--quiet btn--sm">Remove</button>
          </div>
        </div>`,
        )
        .join("")}
    </div>
    <div class="dropzone" style="margin-top:12px">
      Drop a server address here to add it, or type one with Add server.
    </div>`;

  // ---------------------------------------------------------------------------------------------
  // 05 · Packs
  // ---------------------------------------------------------------------------------------------
  const pack = (name, kind, detail, on, slot, extra = "") => `
    <div class="row">
      <span class="slot ${slot}"></span>
      <div class="grow">
        <div class="name">${name}${extra}</div>
        <div class="sub">${detail}</div>
      </div>
      <div class="end">
        <span class="mono dim">${kind}</span>
        <button class="switch" role="switch" aria-checked="${on}" aria-label="${name}"></button>
        <button class="btn btn--quiet btn--sm" aria-label="Open its folder">${icon("folder", "i i-14")}</button>
      </div>
    </div>`;
  const packs = () => `
    ${miniHero(
      "Horizon",
      "Minecraft 26.3 · Ready",
      "ok",
      `<button class="btn btn--raised btn--sm">${icon("plus", "i i-14")} Add pack</button>`,
    )}
    ${tabStrip([
      ["Overview", null, false],
      ["Mods", 24, false],
      ["Worlds", 6, false],
      ["Multiplayer", 4, false],
      ["Packs", 3, true],
      ["Screenshots", 18, false],
      ["Console", null, false],
    ])}
    <div class="split" style="grid-template-columns:minmax(0,1fr) minmax(0,300px)">
      <div>
        <div class="section-head">
          <h3>Resource packs</h3>
          <span class="caption">Loaded top to bottom; a skin is packed last</span>
        </div>
        <div class="list plate">
          ${pack("Vortex UI", "32×", "From this launcher · 42 MB", true, "slot--a")}
          ${pack("Bare Bones", "16×", "From Modrinth · 18 MB", true, "slot--d")}
          ${pack("Stay True", "16×", "Dropped in · 12 MB", false, "slot--b")}
        </div>
        <div class="section-head">
          <h3>Shader packs</h3>
          <span class="caption">Rendered by Horizon's own pipeline</span>
        </div>
        <div class="list plate">
          ${pack("Nebula", "shader", "From Modrinth · 3 MB", true, "slot--c")}
          <div class="row">
            <span class="slot" style="background:transparent;border:1px dashed var(--night-stroke)">${icon("plus", "i i-18")}</span>
            <div class="grow">
              <div class="name dim" style="font-weight:500">None yet: drop a .hshader or a shader pack .zip here.</div>
              <div class="sub">Horizon reads shader packs from this folder only.</div>
            </div>
          </div>
        </div>
      </div>
      <div class="stack">
        <div class="plate" style="padding:16px">
          <span class="micro-head">The pack's order</span>
          <p class="soft" style="font-size:12px;line-height:1.6;margin:8px 0 12px">
            A pack above another wins where both change the same picture. Drag a row to move it.
          </p>
          <div class="row-inline">
            <button class="btn btn--quiet btn--sm">${icon("arrow-left", "i i-14")} Up</button>
            <button class="btn btn--quiet btn--sm">${icon("chevron-down", "i i-14")} Down</button>
          </div>
        </div>
        <div class="dropzone">Drop a .zip or .hshader here</div>
      </div>
    </div>`;

  // ---------------------------------------------------------------------------------------------
  // 06 · Mods (the browser)
  // ---------------------------------------------------------------------------------------------
  const modCard = (title, from, stats, shot, action) => `
    <article class="mod-card plate">
      <div class="shot ${shot}">the mod's own picture</div>
      <h4>${title}</h4>
      <span class="from">${from}</span>
      <div class="foot">
        <span class="stats">${stats}</span>
        ${action}
      </div>
    </article>`;
  const mods = () => `
    <div class="page-head" style="align-items:center;margin-bottom:16px">
      <div class="row-inline" style="gap:12px">
        <h1 style="font-size:40px">Mods</h1>
        <div class="segmented" role="group" aria-label="Source">
          <button aria-pressed="true">Modrinth</button>
          <button aria-pressed="false">Horizon's registry</button>
          <button aria-pressed="false">Local files</button>
        </div>
      </div>
      <div class="actions">
        <label class="search" style="min-width:300px">
          ${icon("search", "i i-18")}
          <input placeholder="Search mods, packs and shaders" value="sodium" />
        </label>
      </div>
    </div>
    <div class="row-inline" style="margin-bottom:16px;justify-content:space-between">
      <div class="chips">
        <button class="chip" aria-pressed="true">26.3</button>
        <button class="chip" aria-pressed="false">Fabric</button>
        <button class="chip" aria-pressed="false">Performance</button>
        <button class="chip" aria-pressed="false">Client and server</button>
        <button class="chip" aria-pressed="false">Open source</button>
      </div>
      <span class="mono dim">128 results for “sodium” · sorted by downloads</span>
    </div>
    <div class="card-grid">
      ${modCard(
        "Sodium",
        "from Modrinth · 26.3 · Fabric",
        "18.4M downloads · ★ 4.9",
        "",
        `<button class="btn btn--accent btn--sm">Install</button>`,
      )}
      ${modCard(
        "Iris Shaders",
        "from Modrinth · 26.3 · Fabric",
        "9.1M downloads · ★ 4.8",
        "alt",
        `<button class="btn btn--raised btn--sm">Installed</button>`,
      )}
      ${modCard(
        "Lithium",
        "from Modrinth · 26.3 · Fabric",
        "7.7M downloads · ★ 4.8",
        "alt2",
        `<button class="btn btn--accent btn--sm">Install</button>`,
      )}
      ${modCard(
        "Horizon native: fast leaves",
        "from Horizon's registry · a native mod",
        "built here · needs a rebuild",
        "alt",
        `<button class="btn btn--raised btn--sm">Build</button>`,
      )}
      ${modCard(
        "Indium",
        "from Modrinth · 26.3 · Fabric",
        "2.2M downloads · ★ 4.6",
        "",
        `<button class="btn btn--accent btn--sm">Install</button>`,
      )}
      ${modCard(
        "Create",
        "from Modrinth · 26.3 · Fabric",
        "12.8M downloads · ★ 4.9",
        "alt2",
        `<button class="btn btn--accent btn--sm">Install</button>`,
      )}
    </div>
    <div class="row-inline" style="justify-content:center;margin-top:18px">
      <button class="btn btn--quiet">Show more</button>
    </div>`;

  // ---------------------------------------------------------------------------------------------
  // 07 · Instance mods
  // ---------------------------------------------------------------------------------------------
  const jar = (name, version, from, slot, on, update) => `
    <div class="row">
      <span class="slot ${slot}">${icon("box", "i i-18")}</span>
      <div class="grow">
        <div class="name">${name} <span class="mono dim" style="font-weight:400">${version}</span></div>
        <div class="sub">${from}</div>
      </div>
      <div class="end">
        ${update ? `<span class="pill">${update}</span>` : ""}
        <button class="switch" role="switch" aria-checked="${on}" aria-label="${name}"></button>
      </div>
    </div>`;
  const instanceMods = () => `
    ${miniHero(
      "Horizon",
      "Minecraft 26.3 · Ready",
      "ok",
      `<button class="btn btn--quiet btn--sm">${icon("folder", "i i-14")} Open folder</button>
       <button class="btn btn--raised btn--sm">${icon("plus", "i i-14")} Add mods</button>`,
    )}
    ${tabStrip([
      ["Overview", null, false],
      ["Mods", 24, true],
      ["Worlds", 6, false],
      ["Multiplayer", 4, false],
      ["Packs", 3, false],
      ["Screenshots", 18, false],
      ["Console", null, false],
    ])}
    <div class="plate plate-solid">
      <div class="row" style="border-bottom:1px solid var(--night-rule);padding:14px">
        <div class="grow" style="flex-direction:row;align-items:center;gap:12px">
          <h3 style="margin:0;font-size:20px;letter-spacing:-.01em">Fabric mods</h3>
          <span class="mono dim">24 · 22 on</span>
        </div>
        <div class="end">
          <label class="search" style="min-width:200px;height:34px">
            ${icon("search", "i i-14")}
            <input placeholder="Filter installed" />
          </label>
          <button class="btn btn--quiet btn--sm">${icon("sliders", "i i-14")} Filters</button>
          <button class="btn btn--raised btn--sm">Update all 2</button>
        </div>
      </div>
      ${jar("Sodium", "0.6.9", "from Modrinth · needed by Iris", "slot--a", true, "0.6.13")}
      ${jar("Iris Shaders", "1.8.4", "from Modrinth", "slot--c", true, "1.8.8")}
      ${jar("Lithium", "0.15.2", "from Modrinth", "slot--d", true, "")}
      ${jar("Indium", "1.0.36", "from Modrinth · needed by Sodium", "slot--b", true, "")}
      ${jar("Fast leaves (native)", "0.4.0", "a native mod · built here", "slot--a", true, "")}
      ${jar("My tweaks.jar", "—", "a local file · my-tweaks.jar", "slot--b", false, "")}
      ${jar("Old backpack mod", "2.1.0", "a local file · renamed .disabled", "slot--c", false, "")}
    </div>`;

  // ---------------------------------------------------------------------------------------------
  // 08 · Console
  // ---------------------------------------------------------------------------------------------
  const log = [
    ["14:02:11", "INFO", "Starting Horizon 0.7.7 for Minecraft 26.3", ""],
    ["14:02:11", "INFO", "Java 21.0.2 · Temurin · 8 threads", ""],
    ["14:02:12", "INFO", "Loaded 24 mods in 1.84 s", ""],
    ["14:02:12", "WARN", "Iris Shaders: pack “Nebula” wants 26.2; loading anyway", "warn"],
    ["14:02:13", "INFO", "Preparing resources: 1,204 files", ""],
    ["14:02:15", "INFO", "Opening world <b>The Long Winter</b>", ""],
    ["14:02:16", "INFO", "Chunk renderer: 12 workers, 2.4 GB of buffer", ""],
    ["14:02:18", "INFO", "Steve joined the game", "ok"],
    ["14:02:41", "WARN", "Can't keep up: 32 ms behind (1200 ms)", "warn"],
    ["14:02:44", "INFO", "Saved the world in 412 ms", ""],
    ["14:03:02", "ERROR", "Failed to load sound minecraft:custom.loop — missing file", "bad"],
    ["14:03:02", "INFO", "Continuing without it", ""],
    ["14:03:20", "INFO", "FPS 260 · 16 chunks · Vulkan", "ok"],
  ];
  const consoleBody = (lines) => `
    <div class="console">
      <div class="log">
        ${lines
          .map(
            ([time, level, message, cls]) => `
          <div class="line"><span class="t">${time}</span><span class="lv ${cls}">${level}</span><span class="msg">${message}</span></div>`,
          )
          .join("")}
        <div class="line"><span class="t">14:03:24</span><span class="lv">INFO</span><span class="msg">Autosave: 412 ms</span></div>
      </div>
      <div class="cmd">
        <span class="mono accent-hi">/</span>
        <input class="field" placeholder="Type a command, e.g. /time set day" />
        <button class="btn btn--raised btn--sm">Send</button>
      </div>
    </div>`;
  const consoleScreen = () => `
    ${miniHero(
      "Horizon",
      "Minecraft 26.3 · Running",
      "ok",
      `<button class="btn btn--quiet btn--sm">${icon("archive", "i i-14")} Share the log</button>`,
    )}
    ${tabStrip(
      [
        ["Overview", null, false],
        ["Mods", 24, false],
        ["Worlds", 6, false],
        ["Multiplayer", 4, false],
        ["Packs", 3, false],
        ["Screenshots", 18, false],
        ["Console", null, true],
      ],
      `<label class="search" style="min-width:220px;height:32px">${icon("search", "i i-14")}<input placeholder="Search the log" /></label>
       <button class="btn btn--raised btn--sm">${icon("chevron-right", "i i-14")} Follow</button>`,
    )}
    ${consoleBody(log)}`;

  // ---------------------------------------------------------------------------------------------
  // 09 · Servers
  // ---------------------------------------------------------------------------------------------
  const serverPanel = () => `
    <div class="server-panel plate plate-solid">
      <div class="head">
        <span class="slot slot--d">${icon("server", "i i-20")}</span>
        <div class="grow">
          <h3>Survival</h3>
          <div class="state">${dot()} Running · 2 players online · 26.3 · up 3 h 12 min</div>
        </div>
        <div class="end">
          <button class="btn btn--raised btn--sm">${icon("reload", "i i-14")} Restart</button>
          <button class="btn btn--quiet btn--sm">Export to share</button>
          <button class="btn btn--quiet btn--sm">Stop</button>
        </div>
      </div>
      <div class="columns">
        <div class="stack">
          <div class="kv-grid">
            <div class="kv">
              <span class="k">Address on this network</span>
              <span class="v mono">192.168.1.24:25565</span>
            </div>
            <div class="kv">
              <span class="k">Online now</span>
              <span class="v">steve_dev, alex</span>
            </div>
            <div class="kv">
              <span class="k">Friends over the internet · Tailscale</span>
              <span class="v mono">100.84.12.9:25565</span>
            </div>
            <div class="kv">
              <span class="k">World</span>
              <span class="v">Survival · 1.4 GB · backed up today</span>
            </div>
          </div>
          <div class="dropzone" style="min-height:76px">
            Friends join with the address above; Tailscale shares it outside this network.
          </div>
        </div>
        <div class="stack">
          <div class="console" style="height:190px">
            <div class="log">
              <div class="line"><span class="t">14:02:02</span><span class="lv ok">INFO</span><span class="msg">Preparing spawn area: 100%</span></div>
              <div class="line"><span class="t">14:02:03</span><span class="lv ok">INFO</span><span class="msg">Done (1.842s)! For help, type "help"</span></div>
              <div class="line"><span class="t">14:02:18</span><span class="lv">INFO</span><span class="msg">steve_dev joined the game</span></div>
              <div class="line"><span class="t">14:04:40</span><span class="lv">INFO</span><span class="msg">alex joined the game</span></div>
              <div class="line"><span class="t">14:06:12</span><span class="lv">INFO</span><span class="msg">&lt;steve_dev&gt; anyone got spare iron?</span></div>
            </div>
            <div class="cmd">
              <span class="mono accent-hi">/</span>
              <input class="field" placeholder="Type a command" />
            </div>
          </div>
        </div>
      </div>
    </div>`;
  const serversScreen = () => `
    <div class="page-head">
      <div>
        <h1>Servers</h1>
        <p class="lede">Worlds that stay up for friends, hosted on this computer.</p>
      </div>
      <div class="actions">
        <button class="btn btn--accent">${icon("plus", "i i-14")} Create a server</button>
      </div>
    </div>
    ${serverPanel()}
    <div class="page-head" style="margin:22px 0 10px;align-items:flex-end">
      <div class="micro-head">Your servers</div>
      <div class="mono dim">2 · one running</div>
    </div>
    <div class="list plate">
      <div class="row" aria-current="true" style="background:color-mix(in srgb,var(--night-card-hi) 50%,transparent)">
        <span class="slot slot--d">${icon("server", "i i-18")}</span>
        <div class="grow">
          <div class="name">Survival</div>
          <div class="sub">${dot()}Running · 2 online · 192.168.1.24:25565</div>
        </div>
        <div class="end">
          <span class="ping lvl-3"><i></i><i></i><i></i></span>
          <span class="mono dim">4 ms</span>
        </div>
      </div>
      <div class="row">
        <span class="slot slot--a">${icon("server", "i i-18")}</span>
        <div class="grow">
          <div class="name">Creative</div>
          <div class="sub">${dot("")}Stopped · last played 2026-11-28</div>
        </div>
        <div class="end">
          <button class="btn btn--quiet btn--sm">Start</button>
        </div>
      </div>
    </div>
    <div class="partner">
      <span class="label">Partner</span>
      <a href="#" rel="sponsored">
        <img src="../../launcher/assets/sculk-banner.webp" alt="Sculk, a server host" loading="lazy" />
      </a>
    </div>`;

  // ---------------------------------------------------------------------------------------------
  // 10 · New instance
  // ---------------------------------------------------------------------------------------------
  const versions = [
    ["26.3", "the newest release", true],
    ["26.2", "release", false],
    ["26.2-rc2", "release candidate", false],
    ["26.1", "release", false],
    ["25.4", "release", false],
    ["25.4-pre3", "snapshot", false],
  ];
  // The dialog is `instances_page::instance_dialog` + `new_instance::java_choice_rows`:
  // Opacity, Kind, Minecraft version (search, Snapshots, Old, the 60-row list), Loader for
  // Modded, Name, Group, Icon (the 40 px tiles), then a foot with Import a modpack…, Cancel and
  // Create. The kind, the version rows and the name follow what is picked.
  const kindTabs = (active) => `
    <div class="segmented" role="tablist" style="align-self:flex-start" data-kind-tabs>
      ${[
        ["Horizon", "Horizon: this launcher's own build and updates"],
        ["Vanilla", "Minecraft: Java Edition, as Mojang ships it"],
        ["Modded", "Java Edition with a loader: Fabric or Quilt"],
      ]
        .map(
          ([name, title]) => `
        <button role="tab" aria-pressed="${name === active}" data-kind="${name}" title="${title}">${name}</button>`,
        )
        .join("")}
    </div>`;

  // Mojang's list, newest first; `snapshot` rows only show with Snapshots, `old` with Old.
  const VERSIONS = [
    ["26.3", "Release", "2026-11-18", ""],
    ["26.2", "Release", "2026-09-30", ""],
    ["26.2-rc2", "Release", "2026-09-27", ""],
    ["26.1", "Release", "2026-07-22", ""],
    ["25.4", "Release", "2026-05-13", ""],
    ["25.4-pre3", "Snapshot", "2026-05-02", "snapshot"],
    ["25.3", "Release", "2026-03-11", ""],
    ["25.3-rc1", "Snapshot", "2026-03-04", "snapshot"],
    ["1.21.4", "Release", "2025-11-12", ""],
    ["1.21.3", "Release", "2025-10-01", ""],
    ["1.20.1", "Release", "2024-06-13", ""],
    ["1.19.2", "Release", "2023-08-05", ""],
    ["1.18.2", "Release", "2023-02-27", ""],
    ["1.16.5", "Release", "2022-01-14", ""],
    ["1.12.2", "Release", "2019-09-18", ""],
    ["1.8.9", "Release", "2017-12-09", ""],
    ["1.7.10", "Release", "2014-06-26", ""],
    ["b1.7.3", "Beta", "2011-07-08", "old"],
    ["a1.2.6", "Alpha", "2010-12-03", "old"],
    ["c0.30", "Alpha", "2009-11-10", "old"],
  ];

  const versionList = (chosen) => `
    <div class="version-list" data-version-list role="listbox" aria-label="Minecraft version">
      ${VERSIONS.map(
        ([id, kind, released, tag]) => `
        <div class="row" role="option" data-version="${id}" data-tag="${tag}"
             aria-selected="${id === chosen}">
          <div class="grow" style="flex-direction:row;align-items:baseline;gap:10px">
            <span class="name" style="font-family:var(--mono);font-size:13px;width:96px;flex:none">${id}</span>
            <span class="sub">${kind} · ${released}</span>
          </div>
          <span class="mono accent-hi" data-chosen ${id === chosen ? "" : "hidden"}>chosen</span>
        </div>`,
      ).join("")}
    </div>`;

  // The 40 px icon tiles: the instance's own picture, its mark, block and item textures, colours.
  const TEXTURES = [
    ["grass_block_side", "linear-gradient(#8bc34a 0 26%, #6e9c37 26% 36%, #8d6e63 36%)"],
    ["oak_planks", "repeating-linear-gradient(90deg, #b58a5a 0 6px, #a87b4d 6px 12px)"],
    ["cobblestone", "radial-gradient(circle at 30% 30%, #9a9a9a 0 30%, #7d7d7d 31%)"],
    ["bricks", "repeating-linear-gradient(0deg, #a3543f 0 6px, #d9c7bd 6px 7px), repeating-linear-gradient(90deg, #a3543f 0 12px, #d9c7bd 12px 13px)"],
    ["bookshelf", "repeating-linear-gradient(0deg, #8a5a34 0 6px, #5c3b22 6px 12px)"],
    ["sand", "linear-gradient(#e0d3a2, #d3c48f)"],
    ["snow", "linear-gradient(#f4f8fb, #e4edf4)"],
    ["ice", "linear-gradient(140deg, #a8d8f0, #cfeafb)"],
    ["obsidian", "linear-gradient(140deg, #201a35, #120e22)"],
    ["netherrack", "radial-gradient(circle at 60% 40%, #8c3b39 0 40%, #6f2c2b 41%)"],
    ["end_stone", "linear-gradient(#e6e8b8, #d1d3a0)"],
    ["glowstone", "radial-gradient(circle at 50% 50%, #ffe9a8 0 40%, #d8b96a 41%)"],
    ["diamond_ore", "radial-gradient(circle at 40% 40%, #6fe0e0 0 22%, transparent 23%), linear-gradient(#8b8b8b, #7a7a7a)"],
    ["emerald", "linear-gradient(140deg, #55d68a, #2f9e63)"],
    ["apple", "radial-gradient(circle at 45% 55%, #d63b3b 0 55%, transparent 56%)"],
    ["ender_pearl", "radial-gradient(circle at 45% 45%, #6fd6c2 0 50%, #2f7f74 51%)"],
    ["diamond_sword", "linear-gradient(135deg, transparent 42%, #7fe3e3 43% 56%, transparent 57%)"],
    ["bow", "linear-gradient(120deg, transparent 45%, #a87b4d 46% 52%, transparent 53%)"],
  ];
  const COLOURS = ["#5b3fd6", "#3f7fd6", "#2f9e8f", "#4f9e2f", "#c9a227", "#d9732f", "#c4405a", "#7d7591"];

  const iconTiles = () => `
    <div class="tiles" data-tiles>
      <button class="tile" data-tile="picture" aria-pressed="false" title="Its own picture (icon.png)">${icon("image", "i i-14")}</button>
      <button class="tile" data-tile="mark" aria-pressed="true" title="Its mark: the loader's, or Vortex's block">
        ${instanceIcon("vplus", "sm")}
      </button>
      ${TEXTURES.map(
        ([name, bg]) =>
          `<button class="tile" data-tile="texture" title="${name}" style="background:${bg}"></button>`,
      ).join("")}
      ${COLOURS.map(
        (hex) => `<button class="tile" data-tile="colour" title="${hex}" style="background:${hex}"></button>`,
      ).join("")}
    </div>`;

  const field = (label, value, placeholder, wide = false) => `
    <div class="dialog-row">
      <span class="field-label">${label}</span>
      <input class="field ${wide ? "field--wide" : ""}" value="${value}" placeholder="${placeholder}" />
    </div>`;

  const loaderCards = (active) => `
    <div class="loader-cards" data-loader-cards>
      ${[
        ["Fabric", "0.16.9 · newest stable", `<span class="inst-icon tint-b" style="width:28px;height:28px;font-size:13px">F</span>`],
        ["Quilt", "0.27.1 · newest stable", `<img src="../../launcher/assets/logos/quilt.png" alt="" />`],
      ]
        .map(
          ([name, version, logo]) => `
        <button class="loader-card" data-loader="${name}" aria-pressed="${name === active}">
          ${logo}
          <span><b>${name}</b><span>${version}</span></span>
        </button>`,
        )
        .join("")}
    </div>`;

  // The dialog's Java part: shown for Vanilla and Modded, not for Horizon.
  const javaPart = (kind, chosen) => `
    <div data-java-part ${kind === "Horizon" ? "hidden" : ""} class="stack" style="gap:12px">
      <div class="row-inline" style="justify-content:space-between">
        <span class="field-label">Minecraft version</span>
        <span class="row-inline" style="gap:6px">
          <button class="btn btn--quiet btn--xs" data-toggle="snapshots" aria-pressed="false">Snapshots</button>
          <button class="btn btn--quiet btn--xs" data-toggle="old" aria-pressed="false">Old</button>
        </span>
      </div>
      <label class="search" style="height:36px;min-width:0">
        ${icon("search", "i i-14")}
        <input placeholder="Search versions" data-version-search />
      </label>
      ${versionList(chosen)}
      <span class="field-label" data-loader-heading ${kind === "Modded" ? "" : "hidden"}>Loader</span>
      <div data-loader-part ${kind === "Modded" ? "" : "hidden"}>${loaderCards("Fabric")}</div>
      <span class="fine-print">
        Play downloads the game from Mojang for your account the first time, with the Java it needs.
      </span>
    </div>`;

  const newInstance = () => {
    const dialog = `
      <div class="scrim">
        <div class="dialog" data-dialog>
          <div class="head">
            <div>
              <h2>New instance</h2>
              <div class="sub">Its own worlds and packs; your options and player name come along.</div>
            </div>
            <button class="icon-btn" aria-label="Close" data-close>${icon("close", "i i-18")}</button>
          </div>
          ${kindTabs("Modded")}
          ${javaPart("Modded", "26.3")}
          ${field("Name", "Quilt 26.3", "My instance")}
          ${field("Group", "", "No group")}
          <div class="dialog-row">
            <span class="field-label">Icon</span>
            ${iconTiles()}
            <div class="row-inline" style="margin-top:10px">
              <button class="btn btn--quiet btn--sm">${icon("image", "i i-14")} Choose image…</button>
            </div>
            <span class="fine-print" style="margin-top:8px">
              Block and item icons come from your prepared game files: prepare a version to see them.
            </span>
          </div>
          <div class="rule"></div>
          <div class="dialog-foot">
            <button class="btn btn--quiet btn--sm">Import a modpack…</button>
            <span class="spacer"></span>
            <button class="btn btn--quiet">Cancel</button>
            <button class="btn btn--main-sm">Create</button>
          </div>
        </div>
      </div>`;
    return { body: home(), overlay: dialog };
  };


  // ---------------------------------------------------------------------------------------------
  // 11 · Settings · Appearance: the ground behind Home, eleven ways plus your own picture
  // ---------------------------------------------------------------------------------------------
  const GROUNDS = [
    ["night", "Night", "The launcher's own look: the sky's bands, a sliced sunset, hills and square trees.", "sky-night"],
    ["dawn", "Dawn", "The same sky at first light; for players who keep the Light appearance.", "sky-dawn"],
    ["midnight", "Midnight", "No sun, no clouds: only stars over the darkest hills.", "sky-midnight"],
    ["ocean", "Ocean", "Cold blue water under a low sun, the horizon on the sea.", "sky-ocean"],
    ["aurora", "Aurora", "Green curtains of light lying across a black sky, the hills almost gone.", "sky-aurora"],
    ["ember", "Ember", "A red horizon, the sun just set and the air still warm.", "sky-ember"],
    ["enchant", "Enchant", "Violet, like a book held open; the stars low and bright.", "sky-enchant"],
    ["flat", "Flat", "No skyline and no clouds: the page's own colour with stars.", "sky-flat"],
    ["picture", "Your picture", "A PNG, JPEG or WebP of your own, cropped to fill Home.", "sky-picture"],
    ["color", "A colour", "One flat colour, picked from the scheme or your own.", "sky-color"],
    ["game", "The game's screenshot", "The last screenshot the game took, behind Home.", "sky-game"],
  ];

  // The picker itself: mounted once, over every window, so the masthead's Background button and the
  // Settings row open the same dialog.
  const groundsDialog = () => `
    <div class="scrim" data-grounds hidden>
      <div class="dialog grounds-dialog" role="dialog" aria-label="Ground behind Home">
        <div class="head">
          <div>
            <h2>Ground behind Home</h2>
            <div class="sub">Eleven grounds, or a picture, a colour or the game's own screenshot.</div>
          </div>
          <button class="icon-btn" aria-label="Close" data-close-grounds>${icon("close", "i i-18")}</button>
        </div>
        <div class="ground-grid">
          ${GROUNDS.map(
            ([name, title, note, cls]) => `
            <button class="ground" data-ground="${name}" aria-pressed="${name === "night"}">
              <span class="ground-shot ${cls}"></span>
              <span class="ground-text">
                <b>${title}</b>
                <span>${note}</span>
              </span>
            </button>`,
          ).join("")}
        </div>
        <div class="ground-picture" data-ground-picture hidden>
          <label class="field-row" style="gap:10px">
            <input class="field" type="url" placeholder="An image's address, or Choose a picture…" data-picture-url />
            <button class="btn btn--raised btn--sm" data-picture-file>${icon("image", "i i-14")} Choose…</button>
            <input type="file" accept="image/png,image/jpeg,image/webp" hidden data-picture-input />
          </label>
          <div class="swatches" data-color-row hidden>
            ${["#0d0b26", "#04121f", "#0a0618", "#150406", "#101522", "#2b3350", "#3a2f6b", "#0f2a2f"]
              .map(
                (hex) =>
                  `<button class="swatch" data-ground-color="${hex}" title="${hex}" style="background:${hex}"></button>`,
              )
              .join("")}
          </div>
          <p class="fine-print">A picture is cropped to fill — its middle at Home's middle — and kept in
            the launcher's data folder, never uploaded.</p>
        </div>
        <div class="dialog-foot">
          <button class="btn btn--quiet btn--sm" data-ground-reset>Use Night</button>
          <span class="spacer"></span>
          <button class="btn btn--main-sm" data-close-grounds>Done</button>
        </div>
      </div>
    </div>`;

  const settingsScreen = () => `
    <div class="page-head">
      <div>
        <h1>Settings</h1>
        <p class="lede">How the launcher looks and what it does; what Home shows behind its pages.</p>
      </div>
      <div class="actions">
        <button class="btn btn--quiet btn--sm">${icon("notes", "i i-14")} Keyboard shortcuts</button>
      </div>
    </div>

    <div class="setting-group plate plate-solid">
      <div class="group-title">Appearance</div>
      <div class="setting">
        <div class="grow">
          <div class="label">Ground behind Home</div>
          <div class="help">What sits behind Home's character and the tabs. The launcher's own sky is
            drawn in code; a picture of yours is cropped to fill.</div>
        </div>
        <div class="control">
          <button class="btn btn--raised btn--sm" data-open-grounds>
            ${icon("image", "i i-14")} <span data-ground-name>Night</span>
            ${icon("chevron-down", "i i-14")}
          </button>
        </div>
      </div>
      <div class="setting">
        <div class="grow">
          <div class="label">Appearance</div>
          <div class="help">Night follows the sky; Dawn is the pale sky for daylight rooms; System follows the phone.</div>
        </div>
        <div class="control">
          <div class="segmented" role="group" aria-label="Appearance">
            <button aria-pressed="true">Night</button>
            <button aria-pressed="false">Dawn</button>
            <button aria-pressed="false">System</button>
          </div>
        </div>
      </div>
      <div class="setting">
        <div class="grow">
          <div class="label">Accent colour</div>
          <div class="help">The one colour the main action, links and progress take.</div>
        </div>
        <div class="control">
          <div class="swatches" role="group" aria-label="Accent colour">
            ${["#2f6fe0", "#1d7fd6", "#2f9e8f", "#4f9e2f", "#7656fa", "#c9a227", "#d9732f", "#c4405a"]
              .map(
                (hex, i) =>
                  `<button class="swatch" data-accent="${hex}" aria-pressed="${i === 0}" title="${hex}" style="background:${hex}"></button>`,
              )
              .join("")}
          </div>
        </div>
      </div>
      <div class="setting">
        <div class="grow">
          <div class="label">Show the opening</div>
          <div class="help">The 5-second intro before Home, with VORTEX and V+ VORTEX STUDIO.</div>
        </div>
        <div class="control">
          <button class="switch" role="switch" aria-checked="true" aria-label="Show the opening"></button>
        </div>
      </div>
    </div>

    <div class="setting-group plate">
      <div class="group-title">The game</div>
      <div class="setting">
        <div class="grow">
          <div class="label">Minecraft folder</div>
          <div class="help">Where the game's files, worlds and screenshots live.</div>
        </div>
        <div class="control">
          <span class="path">/storage/emulated/0/Android/data/…/files/minecraft</span>
          <button class="btn btn--quiet btn--sm">Choose…</button>
        </div>
      </div>
      <div class="setting">
        <div class="grow">
          <div class="label">Install new versions automatically</div>
          <div class="help">A newer release downloads while the launcher is open; Play uses it next time.</div>
        </div>
        <div class="control">
          <button class="switch" role="switch" aria-checked="true" aria-label="Install new versions automatically"></button>
        </div>
      </div>
      <div class="setting">
        <div class="grow">
          <div class="label">Framerate cap</div>
          <div class="help">260 FPS uncapped; a cap saves battery on long sessions.</div>
        </div>
        <div class="control">
          <div class="segmented" role="group" aria-label="Framerate cap">
            <button aria-pressed="false">60</button>
            <button aria-pressed="false">120</button>
            <button aria-pressed="true">Uncapped</button>
          </div>
        </div>
      </div>
    </div>

    <div class="setting-group plate">
      <div class="group-title">Data collection</div>
      <div class="setting">
        <div class="grow">
          <div class="label">Help make Vortex faster and steadier?</div>
          <div class="help">The version, the device, the framerate and crashes — never a world, a chat
            or an account token. Off until you say yes.</div>
        </div>
        <div class="control">
          <button class="switch" role="switch" aria-checked="false" aria-label="Data collection"></button>
        </div>
      </div>
    </div>`;

  // ---------------------------------------------------------------------------------------------
  // 12 · Skin Online
  // ---------------------------------------------------------------------------------------------
  // The catalogue is browsed, not equipped: the left plate turns whichever skin is chosen on the
  // grid, so the character is seen from every side without changing what the player wears.
  const CATALOGUE = [
    ["Creation 924c", "SkinMC · Classic", 0],
    ["SkinMC · Blue Knight", "SkinMC · Slim", 40],
    ["SkinMC · Sunset", "SkinMC · Classic", 80],
    ["SkinMC · Deep", "SkinMC · Classic", 120],
    ["SkinMC · Explorer", "SkinMC · Slim", 160],
    ["SkinMC · Gold", "SkinMC · Classic", 200],
    ["SkinMC · Rose", "SkinMC · Slim", 240],
    ["SkinMC · Neon", "SkinMC · Classic", 280],
  ];
  const skinOnline = (chosen = 1) => `
    <div class="skins">
      <div class="card stage">
        <div class="who" data-turn-name>${CATALOGUE[chosen][0]}</div>
        <div class="pixels" data-turn>${character(200, null, 20)}</div>
        <button class="btn btn--raised btn--sm">Model: Classic (4px)</button>
        <div class="turn-line">
          <button class="btn btn--quiet btn--sm">&lt; Turn</button>
          <button class="btn btn--quiet btn--sm">Turn &gt;</button>
        </div>
        <div class="model">drag the model, or the buttons, to turn it</div>
      </div>
      <div class="results">
        <div class="find">
          <label class="search">${icon("search", "i i-14")}<input placeholder="e.g. Dream, Knight, Cyberpunk…" /></label>
          <button class="btn btn--raised btn--sm">Search</button>
          <button class="btn btn--quiet btn--sm">Refresh</button>
        </div>
        <div class="skin-grid">
          ${CATALOGUE.map(
            ([name, meta, turn], i) => `
            <button class="card skin-card" data-skin="${i}" aria-current="${i === chosen}">
              <span class="thumb">${character(72, null, turn)}</span>
              <span class="meta">
                <b>${name}</b>
                <span>${meta}</span>
                <span class="by">SkinMC Community</span>
                <span class="btn btn--raised btn--sm equip">${i === 3 ? "Equipped" : "Equip"}</span>
              </span>
            </button>`,
          ).join("")}
        </div>
      </div>
      <div class="rail" aria-label="Catalogue filters">
        <span class="rail-label">Order</span>
        <button class="chip" aria-pressed="true">Trending</button>
        <button class="chip">Popular</button>
        <button class="chip">Latest</button>
        <span class="rail-label">Display</span>
        <button class="btn btn--quiet btn--sm">Wavey: ON</button>
        <span class="grow"></span>
        <span class="sub">Page 1 of 6</span>
        <button class="btn btn--quiet btn--sm">Prev page</button>
        <button class="btn btn--raised btn--sm">Next page</button>
      </div>
    </div>`;

  // ---------------------------------------------------------------------------------------------
  // · Install: an add-on landing in a folder
  // ---------------------------------------------------------------------------------------------
  // The installer says four things and no more: what the file is, which folder it goes into, how
  // far the copy has really got (bytes the source reported, the rate measured), and which of the
  // four steps is live. It never guesses a size or a speed; a step with no byte count (converting
  // a mod) drops the numbers rather than inventing them. When the file lands, the same plate turns
  // into the verdict: whether the game will actually read it.
  const installSteps = (upTo) =>
    ["Get", "Download", "Check", "Install"]
      .map(
        (name, i) => `
        <span class="pill ${i < upTo ? "is-done" : i === upTo ? "is-now" : ""}">
          ${i < upTo ? icon("check", "i i-12") : i === upTo ? '<span class="step-dot"></span>' : ""}
          ${name}
        </span>`,
      )
      .join("");

  const installCard = ({ title, kind, folder, stage, pct, bytes, rate, eta, step, paused }) => `
      <div class="plate install-plate">
        <div class="install-head">
          <span class="install-tile">${icon(kind === "shaders" ? "zap" : "package", "i i-26")}</span>
          <div class="install-names">
            <strong class="install-title">${title}</strong>
            <span class="dim install-sub">${kind === "shaders" ? "Shader pack" : "Resource pack"} · Modrinth · Profile 1</span>
            <span class="install-dest">Installs into ${folder}</span>
          </div>
          <span class="install-pct">${pct}%</span>
        </div>
        <div class="progress install-bar"><i style="width:${pct}%"></i></div>
        <div class="install-stage">${stage}</div>
        <div class="install-stats mono">${[bytes, rate, eta].filter(Boolean).join("  ·  ")}</div>
        <div class="install-steps">${installSteps(step)}</div>
        <div class="install-foot">
          <span class="dim">Pause keeps the download; Cancel removes the unfinished file.</span>
          <button class="btn btn--main btn--sm">${icon(paused ? "play" : "download", "i i-14")} ${paused ? "Resume" : "Pause"}</button>
          <button class="btn btn--quiet btn--sm">${icon("close", "i i-14")} Cancel</button>
        </div>
      </div>`;

  const installDone = ({ title, file, folder, verdict, note }) => `
      <div class="plate install-plate">
        <div class="install-head">
          <span class="install-tile is-ok">${icon("check", "i i-26")}</span>
          <div class="install-names">
            <strong class="install-title">${title}</strong>
            <span class="dim install-sub">${file} · ${folder} · installed</span>
            <span class="install-dest">${verdict}</span>
            <span class="dim install-sub">${note}</span>
          </div>
        </div>
        <div class="install-foot">
          <button class="btn btn--main btn--sm">${icon("play", "i i-14")} Play</button>
          <button class="btn btn--quiet btn--sm">${icon("folder", "i i-14")} Open folder</button>
          <button class="btn btn--quiet btn--sm">Done</button>
        </div>
      </div>`;

  const install = () => `
    <div class="install-pair">
      ${installCard({
        title: "BSL Shaders",
        kind: "shaders",
        folder: "shaderpacks",
        stage: "Downloading BSL_v8.4.zip",
        pct: 42,
        bytes: "4.1 / 9.7 MiB",
        rate: "3.8 MiB/s",
        eta: "2s left",
        step: 1,
      })}
      ${installCard({
        title: "Sodium",
        kind: "packs",
        folder: "horizon-mods",
        stage: "Porting to .hnmod",
        pct: 78,
        bytes: null,
        rate: null,
        eta: null,
        step: 3,
        paused: true,
      })}
      ${installDone({
        title: "Fresh Animations",
        file: "FreshAnimations.zip",
        folder: "resourcepacks",
        verdict: "Ready: the game reads this file",
        note: "Selected in the game's Resource Packs list. Play to see it.",
      })}
      ${installDone({
        title: "Bare Bones",
        file: "BareBones.zip",
        folder: "resourcepacks",
        verdict: "made for an older Minecraft: it will load, some textures may be flat",
        note: "Selected in the game's Resource Packs list. Play to see it.",
      })}
    </div>`;

  // ---------------------------------------------------------------------------------------------
  // Mount
  // ---------------------------------------------------------------------------------------------
  // Where the windows go. The gallery has one host per screen; a page that only wants some of them
  // (the website) can set `window.VORTEX_HOSTS` to a map of screen → element, or leave it alone.
  const HOSTS = window.VORTEX_HOSTS || null;
  const MOUNTS = [
    ["s01", () => frame(home())],
    ["s02", () => frame(gettingReady())],
    ["s03", () => frame(worldsScreen())],
    ["s04", () => frame(multiplayer())],
    ["s05", () => frame(packs())],
    ["s06", () => frame(mods(), { tab: "Mods" })],
    ["s07", () => frame(instanceMods())],
    ["s08", () => frame(consoleScreen())],
    ["s09", () => frame(serversScreen(), { tab: "Servers" })],
    ["s10", () => {
      const last = newInstance();
      return frame(last.body, { overlay: last.overlay });
    }],
    ["s12", () => frame(skinOnline(), { tab: "Skin Online" })],
    ["s13", () => frame(install())],
  ];
  MOUNTS.forEach(([id, body]) => {
    const host = HOSTS ? HOSTS[id] : document.getElementById(id);
    if (host) host.innerHTML = body();
  });

  // Skin Online's plate turns, and clicking a card moves the turn to that skin. This is a
  // drawing of the launcher, so it turns where the launcher rasterises.
  const turnHost = document.querySelector("[data-turn]");
  const nameHost = document.querySelector("[data-turn-name]");
  if (turnHost) {
    const grid = [...document.querySelectorAll("[data-skin]")];
    const turns = grid.map((card) => Number(card.dataset.skin) * 40);
    let chosen = grid.findIndex((card) => card.getAttribute("aria-current") === "true");
    if (chosen < 0) chosen = 0;
    let angle = turns[chosen] || 0;
    const paint = () => {
      turnHost.innerHTML = character(200, null, angle);
      if (nameHost) nameHost.textContent = grid[chosen]?.querySelector("b")?.textContent || "";
    };
    grid.forEach((card, i) =>
      card.addEventListener("click", (event) => {
        // Equip stays a button of its own; the card only chooses what turns.
        if (event.target.closest(".equip")) return;
        chosen = i;
        grid.forEach((other, j) => other.setAttribute("aria-current", String(i === j)));
        paint();
      }),
    );
    if (!window.matchMedia?.("(prefers-reduced-motion: reduce)")?.matches) {
      const started = performance.now();
      const spin = (now) => {
        angle = (turns[chosen] || 0) + (now - started) * 0.045;
        paint();
        requestAnimationFrame(spin);
      };
      requestAnimationFrame(spin);
    }
  }
  // The picker is the gallery's own; a page that has one sets `VORTEX_HOSTS` and draws it itself.
  const dialogHost = HOSTS ? null : document.getElementById("grounds");
  if (dialogHost) dialogHost.innerHTML = groundsDialog();
  if (!HOSTS) {
    const s11 = document.getElementById("s11");
    if (s11) s11.innerHTML = frame(settingsScreen(), { tab: "Settings" });
  }

  // The gallery's masthead: the lockup and the name. A page with its own header skips this.
  if (document.getElementById("brand") && !HOSTS) {
    document.getElementById("brand").innerHTML = `${HZ.vortexLockup(30)}<span>Horizon <span style="color:var(--night-accent-hi)">Vortex</span></span>`;
  }

  // The step list on screen 02.
  document.querySelectorAll(".step").forEach((step) => {
    const state = step.dataset.state;
    if (state === "done") step.style.color = "var(--night-ink-soft)";
    if (state === "now") step.style.color = "var(--night-ink)";
    if (state === "next") step.style.color = "var(--night-muted)";
  });
})();
