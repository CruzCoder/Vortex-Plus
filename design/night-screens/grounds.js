// The ground picker's behaviour: which ground is on, the dialog, a picture (address or a file) and
// one colour. `sky.js` owns the painted grounds and the storage; this only talks to `HZ.sky`.
(() => {
  const root = document.documentElement;
  const sky = () => HZ.sky;

  const MARK = (name) => {
    // The chosen card, the name on the Settings row and the dialog's own extra fields.
    document.querySelectorAll("[data-ground]").forEach((card) => {
      card.setAttribute("aria-pressed", String(card.dataset.ground === name));
    });
    document.querySelectorAll("[data-ground-name]").forEach((label) => {
      const card = document.querySelector(`[data-ground="${name}"] .ground-text b`);
      label.textContent = card ? card.textContent : "Night";
    });
    document.querySelectorAll("[data-ground-picture]").forEach((box) => {
      box.hidden = name !== "picture" && name !== "color";
    });
    document.querySelectorAll("[data-color-row]").forEach((row) => {
      row.hidden = name !== "color";
    });
    document.querySelectorAll("[data-ground-color]").forEach((dot) => {
      dot.setAttribute("aria-pressed", String(dot.dataset.groundColor === colour));
    });
  };

  let colour = localStorage.getItem("vortex-ground-colour") || "#0d0b26";

  const choose = (name) => {
    if (!sky()) return;
    sky().setGround(name);
    if (name === "color") root.style.setProperty("--sky-colour", colour);
    MARK(name);
  };

  const picture = (url) => {
    if (!sky()) return;
    sky().setGround("picture");
    if (url) sky().setImage(url);
    else sky().setImage(null);
    MARK("picture");
  };

  // The dialog.
  const open = (wants) => {
    const scrim = document.querySelector(".scrim[data-grounds]");
    if (!scrim) return;
    scrim.hidden = !wants;
    if (wants) {
      MARK(sky() ? sky().current() : "night");
      const first = scrim.querySelector("[aria-pressed='true']") || scrim.querySelector("button");
      first?.focus();
    }
  };

  document.addEventListener("click", (event) => {
    const hit = (selector) => event.target.closest(selector);

    if (hit("[data-open-grounds]")) {
      event.preventDefault();
      open(true);
      return;
    }
    if (hit("[data-close-grounds]") || (event.target.classList?.contains("scrim") && event.target.hasAttribute("data-grounds"))) {
      open(false);
      return;
    }
    const card = hit("[data-ground]");
    if (card) {
      event.preventDefault();
      choose(card.dataset.ground);
      return;
    }
    const dot = hit("[data-ground-color]");
    if (dot) {
      colour = dot.dataset.groundColor;
      localStorage.setItem("vortex-ground-colour", colour);
      root.style.setProperty("--sky-colour", colour);
      MARK("color");
      return;
    }
    if (hit("[data-picture-file]")) {
      const input = document.querySelector("[data-picture-input]");
      input?.click();
      return;
    }
    if (hit("[data-ground-reset]")) {
      localStorage.removeItem("vortex-ground-colour");
      colour = "#0d0b26";
      if (sky()) {
        sky().setImage(null);
        sky().setGround("night");
      }
      MARK("night");
      return;
    }
  });

  document.addEventListener("change", (event) => {
    const file = event.target.closest("[data-picture-input]");
    if (file && file.files && file.files[0]) {
      const reader = new FileReader();
      reader.onload = () => picture(String(reader.result));
      reader.readAsDataURL(file.files[0]);
      return;
    }
    const url = event.target.closest("[data-picture-url]");
    if (url && url.value.trim()) {
      picture(url.value.trim());
      return;
    }
    if (url && !url.value.trim() && sky()?.picture()?.startsWith("data:image/svg+xml")) {
      sky().setImage(null);
    }
  });

  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape") open(false);
  });

  window.addEventListener("vortex-ground-change", () => {
    MARK(sky() ? sky().current() : "night");
  });

  // The accent swatches in Settings: the one colour the main action takes.
  document.addEventListener("click", (event) => {
    const dot = event.target.closest("[data-accent]");
    if (!dot) return;
    const hex = dot.dataset.accent;
    root.style.setProperty("--night-accent", hex);
    localStorage.setItem("vortex-accent", hex);
    document.querySelectorAll("[data-accent]").forEach((b) => {
      b.setAttribute("aria-pressed", String(b.dataset.accent === hex));
    });
  });

  const boot = () => {
    const accent = localStorage.getItem("vortex-accent");
    if (accent) {
      root.style.setProperty("--night-accent", accent);
      document.querySelectorAll("[data-accent]").forEach((b) => {
        b.setAttribute("aria-pressed", String(b.dataset.accent === accent));
      });
    }
    if (!sky()) return;
    const saved = sky().current();
    if (saved === "color") root.style.setProperty("--sky-colour", colour);
    MARK(saved);
  };
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", boot, { once: true });
  else boot();

  HZ.grounds = { choose, picture, open, colour: () => colour };
})();
