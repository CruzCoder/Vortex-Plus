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
