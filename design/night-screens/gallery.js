// The gallery's own chrome: the light/dark switch (Night or Dawn), and the clock in the
// screens' status lines.
(() => {
  const root = document.documentElement;
  const stored = localStorage.getItem("night-appearance");
  if (stored === "light" || stored === "dark") root.setAttribute("data-theme", stored);

  const sync = () => {
    const light = root.getAttribute("data-theme") === "light";
    document.querySelectorAll("[data-set-theme]").forEach((b) => {
      b.setAttribute("aria-pressed", String(b.dataset.setTheme === (light ? "light" : "dark")));
    });
  };

  document.querySelectorAll("[data-set-theme]").forEach((b) => {
    b.addEventListener("click", () => {
      root.setAttribute("data-theme", b.dataset.setTheme);
      localStorage.setItem("night-appearance", b.dataset.setTheme);
      sync();
      window.dispatchEvent(new Event("night-theme-change"));
    });
  });
  sync();

  const clock = () => {
    const now = new Date();
    const time = now.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
    document.querySelectorAll("[data-clock]").forEach((el) => {
      el.textContent = time;
    });
  };
  clock();
  setInterval(clock, 15000);
})();

// Screen 10's dialog, made to behave as `new_instance.rs` does: the name follows the kind, the
// loader and the version while it is the one the dialog gave (never one the player typed),
// Snapshots and Old add rows, the search filters them, and the icon tiles pick one icon.
(() => {
  const scrim = document.querySelector('[data-dialog]');
  if (!scrim) return;
  const $ = (sel, root = scrim) => root.querySelector(sel);
  const $$ = (sel, root = scrim) => Array.from(root.querySelectorAll(sel));

  const nameField = $$(".dialog-row").find((r) => r.querySelector(".field-label")?.textContent === "Name")?.querySelector("input");
  const versionSearch = $("[data-version-search]");
  const state = { kind: "Modded", loader: "Fabric", version: "26.3", snapshots: false, old: false };

  const isTyped = () => {
    if (!nameField) return false;
    const v = nameField.value.trim();
    return v !== "" && !/^(Quilt|Fabric|Vanilla) \S+$/.test(v);
  };
  // `default_name`: "Vanilla 1.21.4" for a Java kind, "Quilt 1.21.4" for Modded.
  const defaultName = () =>
    state.kind === "Horizon" ? "" : state.kind === "Modded" ? `${state.loader} ${state.version}` : `Vanilla ${state.version}`;

  const followName = () => {
    if (nameField && !isTyped()) nameField.value = defaultName();
  };

  const filter = () => {
    const q = (versionSearch?.value || "").trim().toLowerCase();
    $$(".version-list .row").forEach((row) => {
      const tag = row.dataset.tag;
      const hiddenByTag = (tag === "snapshot" && !state.snapshots) || (tag === "old" && !state.old);
      const hiddenBySearch = q && !row.dataset.version.toLowerCase().includes(q);
      row.hidden = Boolean(hiddenByTag || hiddenBySearch);
    });
    const shown = $$(".version-list .row").filter((r) => !r.hidden);
    const empty = $(".version-list .empty");
    if (shown.length === 0 && !empty) {
      const note = document.createElement("div");
      note.className = "row empty";
      note.innerHTML = '<span class="sub">No version matches.</span>';
      $(".version-list").appendChild(note);
    } else if (shown.length && empty) {
      empty.remove();
    }
  };

  const syncKind = () => {
    $$("[data-kind-tabs] button").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.kind === state.kind)));
    const java = state.kind !== "Horizon";
    $("[data-java-part]").hidden = !java;
    $("[data-loader-heading]").hidden = state.kind !== "Modded";
    $("[data-loader-part]").hidden = state.kind !== "Modded";
    // A Java instance's icon is its loader's mark or the grass block; Horizon's is its own.
    $('[data-tile="mark"]').innerHTML =
      state.kind === "Modded"
        ? `<span class="inst-icon ${state.loader === "Quilt" ? "tint-a" : "tint-b"} sm">${state.loader[0]}</span>`
        : '<span class="inst-icon grass sm"></span>';
    followName();
  };

  $$("[data-kind-tabs] button").forEach((b) =>
    b.addEventListener("click", () => {
      state.kind = b.dataset.kind;
      syncKind();
      filter();
    }),
  );

  $$("[data-toggle]").forEach((b) =>
    b.addEventListener("click", () => {
      state[b.dataset.toggle] = !state[b.dataset.toggle];
      b.setAttribute("aria-pressed", String(state[b.dataset.toggle]));
      b.classList.toggle("btn--raised", state[b.dataset.toggle]);
      b.classList.toggle("btn--quiet", !state[b.dataset.toggle]);
      filter();
    }),
  );

  $$(".version-list .row").forEach((row) =>
    row.addEventListener("click", () => {
      $$(".version-list .row").forEach((r) => {
        r.setAttribute("aria-selected", "false");
        const mark = r.querySelector("[data-chosen]");
        if (mark) mark.hidden = true;
      });
      row.setAttribute("aria-selected", "true");
      const mark = row.querySelector("[data-chosen]");
      if (mark) mark.hidden = false;
      state.version = row.dataset.version;
      followName();
    }),
  );

  versionSearch?.addEventListener("input", filter);

  $$("[data-loader]").forEach((card) =>
    card.addEventListener("click", () => {
      state.loader = card.dataset.loader;
      $$("[data-loader]").forEach((c) => c.setAttribute("aria-pressed", String(c === card)));
      syncKind();
    }),
  );

  $$("[data-tile]").forEach((tile) =>
    tile.addEventListener("click", () => {
      $$("[data-tile]").forEach((t) => t.setAttribute("aria-pressed", String(t === tile)));
    }),
  );

  $("[data-close]")?.addEventListener("click", () => {
    scrim.closest(".scrim")?.remove();
  });
  $(".dialog-foot .btn--quiet:last-of-type")?.addEventListener("click", () => {
    scrim.closest(".scrim")?.remove();
  });

  // Open on Modded, Fabric, 26.3, with the loader's card picked — as the launcher comes up.
  syncKind();
  filter();
})();
