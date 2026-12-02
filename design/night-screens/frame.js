// The window's frame, in one place: `HZ.frame(body, { page, tab, sidebar })` returns the sky,
// the sidebar's plate and rows, the top bar's tabs and account chip, and the page the screen
// fills. The screens below only write what is inside the page.
window.HZ = window.HZ || {};
(() => {
  const mark = HZ.mark;
  const face = HZ.face;
  const icon = (name, cls = "i") =>
    `<svg class="${cls}" aria-hidden="true"><use href="#i-${name}"/></svg>`;

  HZ.icon = icon;
  HZ.mark = mark;
  HZ.face = face;

  const PAGES = [
    ["Home", "home"],
    ["Mods", "package"],
    ["Servers", "server"],
    ["Versions", "archive"],
    ["Patch notes", "notes"],
  ];

  // The instances the sidebar lists: name, what it plays, its state, and its mark.
  HZ.INSTANCES = [
    { name: "Horizon", sub: "Minecraft 26.3 · Ready", state: "ok", mark: "vplus", active: true },
    { name: "Fabric 1.21.4", sub: "Needs preparing", state: "warn", mark: "fabric" },
    { name: "Vanilla", sub: "26.2 · Not played yet", state: "", mark: "grass" },
  ];
  HZ.SERVERS = [
    { name: "Survival", sub: "Running", state: "ok" },
    { name: "Creative", sub: "Stopped", state: "" },
  ];

  const stateSquare = (state) =>
    state ? `<span class="sq ${state === "ok" ? "ok" : state === "warn" ? "warn" : "bad"}"></span>` : "";

  // Vortex's own block, drawn in `block.js`; plain Minecraft keeps the plain grass block.
  const instanceIcon = (kind, cls = "") => {
    if (kind === "vplus") return `<span class="inst-icon grass ${cls}" aria-hidden="true">${HZ.grassBlock(28)}</span>`;
    if (kind === "grass") return `<span class="inst-icon grass ${cls}" aria-hidden="true"></span>`;
    if (kind === "fabric") return `<span class="inst-icon tint-b ${cls}" aria-hidden="true">F</span>`;
    if (kind === "quilt") return `<span class="inst-icon tint-a ${cls}" aria-hidden="true">Q</span>`;
    return `<span class="inst-icon tint-c ${cls}" aria-hidden="true">V</span>`;
  };
  HZ.instanceIcon = instanceIcon;

  const sidebar = () => `
    <aside class="side">
      <div class="wordmark">
        ${HZ.vortexLockup(44)}
        <span class="name">Horizon<small>Vortex</small></span>
      </div>
      <div class="group-head">Instances
        <button class="icon-btn" aria-label="New instance">${icon("plus", "i i-14")}</button>
      </div>
      ${HZ.INSTANCES.map(
        (i) => `
        <div class="side-row" role="button" tabindex="0" ${i.active ? 'aria-current="true"' : ""}>
          <span class="plate-bg"></span>
          ${instanceIcon(i.mark)}
          <span class="text">
            <b>${i.name}</b>
            <span>${stateSquare(i.state)}${i.sub}</span>
          </span>
        </div>`,
      ).join("")}
      <div class="group-head">Servers</div>
      ${HZ.SERVERS.map(
        (s) => `
        <div class="side-row" role="button" tabindex="0">
          <span class="plate-bg"></span>
          <span class="inst-icon tint-b" aria-hidden="true">${icon("server", "i i-18")}</span>
          <span class="text">
            <b>${s.name}</b>
            <span>${stateSquare(s.state)}${s.sub}</span>
          </span>
        </div>`,
      ).join("")}
      <div class="foot">
        <div class="side-launch">
          <button class="btn btn--main side-play">${icon("play", "i i-16")} Play</button>
        </div>
        <span class="ver">0.7.7 · Nightly</span>
        <a class="row-link" href="#">${icon("globe", "i i-14")} Website</a>
        <a class="row-link" href="#">${icon("message", "i i-14")} Discord</a>
      </div>
    </aside>`;

  const topbar = (tab) => `
    <header class="topbar">
      <nav aria-label="Pages">
        ${PAGES.map(
          ([name, ic]) =>
            `<a class="tab" href="#" ${name === tab ? 'aria-current="page"' : ""}><span>${name}</span></a>`,
        ).join("")}
      </nav>
      <span class="spacer"></span>
      <a class="tab" href="#" aria-label="Settings">${icon("sliders", "i i-18")}</a>
      <a class="account" href="#">
        <span class="face-wrap">${characterHead(28)}</span>
        <span class="who"><b>steve_dev</b><span>Microsoft account</span></span>
      </a>
    </header>`;

  // `overlay` draws over the dimmed window (a dialog, the sign-in sheet).
  // The chip's head: the top eight rows of the dashboard's character.
  HZ.characterHead = (size = 28) => {
    const art = HZ.character(size * 2);
    return `<span class="character-head">${art}</span>`;
  };
  const characterHead = HZ.characterHead;

  HZ.frame = (body, { tab = "Home", sidebar: withSide = true, overlay = "" } = {}) => `
    <div class="window">
      <div class="sky" aria-hidden="true"></div>
      <div class="app">
        ${withSide ? sidebar() : ""}
        <div class="main">
          ${topbar(tab)}
          <main class="page">${body}</main>
        </div>
      </div>
      ${overlay}
    </div>`;

  // The mini hero the Home tabs share: the instance's icon, its name, what it plays.
  HZ.miniHero = (name, sub, state = "ok", extra = "") => `
    <div class="mini-hero">
      ${instanceIcon("vplus", "sm")}
      <div>
        <h2>${name}</h2>
        <div class="sub">${stateSquare(state)}${sub}</div>
      </div>
      <span style="flex:1"></span>
      ${extra}
    </div>`;
})();
