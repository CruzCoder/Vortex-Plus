// Everything the page shows, in one place: the release, the grounds, the screens, the features and
// the questions. `index.html` is the markup; `app.js` fills it from here.
//
// The release numbers come from the thing that builds the APK, not from a badge:
//   - `build_apk.py` owns VERSION_NAME / VERSION_CODE / MIN_SDK / TARGET_SDK;
//   - `build_pages_site.py` writes `latest-release.json` next to this file when it publishes;
//   - if neither is readable (the page is open from the file system), the fallback below is used.
(() => {
  const RELEASE_FALLBACK = {
    tag: "v1.1.4",
    version: "1.1.4",
    repo: "decreased890-del/volt-plus",
    min_sdk: 26,
    target_sdk: 35,
    game: "26.3",
  };

  // The eleven grounds `design/night-screens/sky.js` paints, in the order the picker shows them.
  const GROUNDS = [
    { key: "night", name: "Night", swatch: ["#07061a", "#2a1656", "#b0477d", "#f08a5d"], note: "Vortex's own sky: bands, a sliced sunset, hills, square trees." },
    { key: "dawn", name: "Dawn", swatch: ["#c9d3f2", "#ead5ec", "#f9d6bd", "#fbe4c6"], note: "The same sky at first light, for the Dawn appearance." },
    { key: "midnight", name: "Midnight", swatch: ["#03040d", "#080a16", "#0b0e1e", "#10152f"], note: "No sun, no clouds: stars over the darkest hills." },
    { key: "ocean", name: "Ocean", swatch: ["#04121f", "#0b3a55", "#1c8aa8", "#63c9d8"], note: "Cold blue water under a low sun." },
    { key: "aurora", name: "Aurora", swatch: ["#03110f", "#082436", "#127064", "#6fe3c0"], note: "Green curtains of light across a black sky." },
    { key: "ember", name: "Ember", swatch: ["#150406", "#3c0d0c", "#8a2713", "#d3561e"], note: "A red horizon, the sun just set and the air still warm." },
    { key: "enchant", name: "Enchant", swatch: ["#0a0618", "#231045", "#5b2a86", "#8f4fb0"], note: "Violet, like a book held open; the stars low and bright." },
    { key: "flat", name: "Flat", swatch: ["#0d0b26", "#0e0c2a", "#100e2e", "#151237"], note: "The page's colour and stars, no skyline, no clouds." },
    { key: "picture", name: "Your picture", swatch: ["#2f6fe0", "#8fc0ff", "#0d0b26", "#151237"], note: "A PNG, JPEG or WebP of your own, cropped to fill." },
    { key: "color", name: "A colour", swatch: ["#0d0b26", "#150406", "#0f2a2f", "#2b3350"], note: "One flat colour, from the scheme or your own." },
    { key: "game", name: "The game", swatch: ["#1b2c4a", "#2f6b4a", "#234f38", "#0d0b26"], note: "The last screenshot the game took, behind Home." },
  ];

  // The screens in the gallery, in their order, with what each one is for.
  const SCREENS = [
    { id: "home", index: "01", name: "Home", file: "launcher/src/home.rs", copy: "The dashboard: your character in the middle, Launch at its side, the tabs and what Play needs underneath." },
    { id: "getting-ready", index: "02", name: "Getting ready", file: "launcher/src/home.rs", copy: "Play names the step it is on, with the bar and the five steps it will pass." },
    { id: "worlds", index: "03", name: "Worlds", file: "launcher/src/worlds_page.rs", copy: "Every world with its seed, its last session, and a backup before a delete." },
    { id: "multiplayer", index: "04", name: "Multiplayer", file: "launcher/src/multiplayer_page.rs", copy: "The instance's servers, ping, player counts and Join." },
    { id: "packs", index: "05", name: "Packs", file: "launcher/src/packs_page.rs", copy: "Resource and shader packs, switches, and a drop zone for a new zip." },
    { id: "mods", index: "06", name: "Mods", file: "launcher/src/mods_page.rs", copy: "Modrinth and the registry behind one search, with the instance's own on screen 07." },
    { id: "instance-mods", index: "07", name: "Instance mods", file: "launcher/src/instance_mods.rs", copy: "A loader's mods on one card, updates as amber pills." },
    { id: "console", index: "08", name: "Console", file: "launcher/src/console_page.rs", copy: "A plate of mono lines and the command field inside it." },
    { id: "servers", index: "09", name: "Servers", file: "launcher/src/servers_page.rs", copy: "A hosted server's state, address, players and console." },
    { id: "new-instance", index: "10", name: "New instance", file: "launcher/src/new_instance.rs", copy: "Kind, version list and loader over the dimmed window — the one screen that behaves." },
    { id: "settings", index: "11", name: "Settings", file: "launcher/src/themes_page.rs", copy: "The ground behind Home, the appearance, the accent, the game folder and what the launcher may collect." },
  ];

  const FEATURES = [
    {
      tag: "01 / A LAUNCHER",
      title: "Getting ready, step by step",
      copy: "Play names the step, the bar shows it, and the five steps under it say what is left: the version, the loader, the mods, the assets, the world.",
      detail: "launcher/src/home.rs",
      icon: "steps",
    },
    {
      tag: "02 / ELEVEN GROUNDS",
      title: "Any sky you like",
      copy: "Night, Dawn, Midnight, Ocean, Aurora, Ember, Enchant, Flat — or your own picture, one colour, or the last screenshot the game took. Every screen follows it.",
      detail: "sky.js · GROUNDS",
      icon: "sky",
    },
    {
      tag: "03 / BLUE, BUT NIGHT",
      title: "One colour for the one action",
      copy: "The Night scheme keeps its cool neutrals and gives the main action a daytime blue. Pick another accent in Settings if you would rather.",
      detail: "#2f6fe0",
      icon: "palette",
    },
    {
      tag: "04 / MODS AND PACKS",
      title: "Modrinth, in the launcher",
      copy: "Search Modrinth and the registry together, install into the instance, and see which of its mods have an update waiting.",
      detail: "launcher/src/mods_page.rs",
      icon: "box",
    },
    {
      tag: "05 / SERVERS",
      title: "A server you can watch",
      copy: "Host it, read its state, its address and who is on, and type into its console without leaving the launcher.",
      detail: "launcher/src/servers_page.rs",
      icon: "server",
    },
    {
      tag: "06 / FRIENDS",
      title: "Join over the internet",
      copy: "An invite code, or an address on this network. Friends over the internet go through Tailscale.",
      detail: "crates/horizon-friends",
      icon: "users",
    },
  ];

  // The five steps `home.rs` shows, in its order and with its own words.
  const STEPS = [
    { name: "The version", copy: "Mojang's files, checked against their hashes.", state: "done" },
    { name: "The loader", copy: "Fabric, Quilt or Vanilla, laid over the version.", state: "done" },
    { name: "The mods", copy: "The instance's mods, built and staged.", state: "now" },
    { name: "The assets", copy: "Textures, sounds and language.", state: "next" },
    { name: "The world", copy: "Then the game takes the window.", state: "next" },
  ];

  const FAQ = [
    {
      q: "Is this Minecraft on my phone?",
      a: "Yes — the Java Edition you already own, with your own account and your own worlds. The launcher prepares the game's files on the phone; nothing is uploaded.",
    },
    {
      q: "Which build do I need?",
      a: "64-bit ARM (arm64-v8a) for nearly every phone since 2019. 32-bit ARM is there for older devices and is a legacy, experimental build. If you are not sure, the universal build carries both.",
    },
    {
      q: "How do I install it?",
      a: "Allow your browser to install unknown apps, open the APK, and install. An update goes over a previous build only when the package and the signing key match — back up your worlds before removing an installation.",
    },
    {
      q: "Where do my worlds live?",
      a: "In the game folder you choose in Settings, with the game's own files. Nothing leaves the phone, and no account token is ever collected.",
    },
    {
      q: "What does the launcher collect?",
      a: "Nothing by default. Settings has one switch for the version, the device, the framerate and crashes — never a world, a chat or a token — and it is off until you turn it on.",
    },
  ];

  window.VORTEX = { RELEASE_FALLBACK, GROUNDS, SCREENS, FEATURES, STEPS, FAQ };
})();
