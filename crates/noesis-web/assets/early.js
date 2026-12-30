(() => {
  const script = document.currentScript;
  const defLight = script?.dataset.defaultLight || "liquid-light";
  const defDark = script?.dataset.defaultDark || "liquid-dark";
  if ("scrollRestoration" in history) history.scrollRestoration = "manual";
  const mq = window.matchMedia("(prefers-color-scheme: dark)");
  const safeDecode = s => { try { return decodeURIComponent(s); } catch { return s; } };
  const themeColors = {
    "liquid-light": "#EFF5FB", "liquid-dark": "#07101C", "light": "#F1F5F9", "dark": "#0B1120",
    "linen-light": "#F7F3EB", "olive-light": "#F8FAFC",
    "library-light": "#FBF6EC", "nord-light": "#ECEFF4",
    "amoled": "#000000", "carbon-black": "#090A0D",
    "midnight-ink": "#0C111E", "espresso-night": "#14100D",
    "deep-sea": "#020D1A", "plum-dusk": "#140F17",
  };
  const applyTheme = () => {
    const rawSaved = localStorage.getItem("noesis-theme");
    const migrated = rawSaved === "pine-night" ? "midnight-ink" : (rawSaved === "chamomile-light" ? "liquid-light" : rawSaved);
    if (migrated && migrated !== rawSaved) localStorage.setItem("noesis-theme", migrated);
    const theme = (migrated && themeColors[migrated]) ? migrated : (mq.matches ? defDark : defLight);
    document.documentElement.setAttribute("saved-theme", theme);
    const metaTheme = document.querySelector('meta[name="theme-color"]');
    if (metaTheme && themeColors[theme]) metaTheme.setAttribute("content", themeColors[theme]);
  };
  applyTheme();
  mq.addEventListener("change", () => {
    if (!localStorage.getItem("noesis-theme")) applyTheme();
  });
  const fs = localStorage.getItem("noesis-font-size");
  if (fs) document.documentElement.style.setProperty("--base-font-size", fs);
  const lfs = localStorage.getItem("noesis-left-font-size");
  if (lfs) document.documentElement.style.setProperty("--left-font-size", lfs);
  const rfs = localStorage.getItem("noesis-right-font-size");
  if (rfs) document.documentElement.style.setProperty("--right-font-size", rfs);
  const lh = localStorage.getItem("noesis-line-height");
  if (lh) document.documentElement.style.setProperty("--line-height", lh);
  const rawCw = localStorage.getItem("noesis-content-width");
  const widthMap = {
    "68ch": "narrow", "narrow": "narrow",
    "78ch": "balanced", "balanced": "balanced",
    "108ch": "wide", "wide": "wide",
    "100%": "full", "full": "full",
  };
  const rw = widthMap[rawCw] || "balanced";
  document.documentElement.setAttribute("data-reading-width", rw);
  if (rw === "full") {
    document.documentElement.style.setProperty("--note-shell-max", "100%");
    document.documentElement.style.setProperty("--content-max-width", "100%");
  } else if (rw === "wide") {
    document.documentElement.style.setProperty("--note-shell-max", "1240px");
    document.documentElement.style.setProperty("--content-max-width", "100%");
  } else if (rw === "narrow") {
    document.documentElement.style.setProperty("--note-shell-max", "680px");
    document.documentElement.style.setProperty("--content-max-width", "100%");
  } else {
    document.documentElement.style.setProperty("--note-shell-max", "880px");
    document.documentElement.style.setProperty("--content-max-width", "100%");
  }
  if (localStorage.getItem("noesis-auto-expand") === "false") {
    document.documentElement.classList.add("noesis-no-auto-expand");
  }
  const offlineFonts = {
    "system-sans": '"Plus Jakarta Sans", "Adwaita Sans", "Inter", system-ui, -apple-system, "Segoe UI", "Roboto", sans-serif',
    "open-sans": '"Open Sans", "Cantarell", "Source Sans 3", "Noto Sans", "Segoe UI", sans-serif',
    "montserrat": '"Montserrat", "URW Gothic", "Avenir Next", "Century Gothic", "Trebuchet MS", sans-serif',
    "liberation-sans": '"Liberation Sans", "Nimbus Sans", "Helvetica Neue", Arial, sans-serif',
    "dejavu-sans": '"DejaVu Sans", "Verdana", "Geneva", "Atkinson Hyperlegible", sans-serif',
    "bookerly": '"Bookerly", "Literata", "Charter", "Palatino Linotype", "P052", Georgia, serif',
    "noto-serif": '"Noto Serif", "Lora", Georgia, "Droid Serif", serif',
    "liberation-serif": '"Liberation Serif", "Nimbus Roman", "Times New Roman", Times, serif',
    "dejavu-serif": '"DejaVu Serif", "URW Bookman", "Bookman Old Style", Georgia, serif',
    "jetbrains-mono": '"JetBrains Mono", "Fira Code", "Source Code Pro", "Liberation Mono", "DejaVu Sans Mono", "SFMono-Regular", Consolas, monospace',
  };
  const ff = localStorage.getItem("noesis-font-family");
  if (ff && offlineFonts[ff]) {
    document.documentElement.style.setProperty("--font-sans", offlineFonts[ff]);
  } else if (ff && ff !== "Plus Jakarta Sans") {
    document.documentElement.style.setProperty("--font-sans", `"${ff}", "Plus Jakarta Sans", sans-serif`);
    const injectFont = () => {
      if (!document.head || document.getElementById("dynamic-google-font")) return;
      const link = document.createElement("link");
      link.id = "dynamic-google-font";
      link.rel = "stylesheet";
      link.href = `https://fonts.googleapis.com/css2?family=${encodeURIComponent(ff)}:wght@400;500;600;700&display=swap`;
      document.head.appendChild(link);
    };
    if (document.head) injectFont();
    else window.addEventListener("DOMContentLoaded", injectFont, { once: true });
  }
  for (const [k, cls] of [
    ["noesis-walk-mode", "noesis-walk-mode"],
    ["noesis-code-line-numbers", "noesis-code-line-numbers"],
    ["noesis-code-collapsible", "noesis-code-collapsible"],
    ["noesis-left-collapsed", "noesis-left-collapsed"],
    ["noesis-right-collapsed", "noesis-right-collapsed"],
  ]) {
    if (localStorage.getItem(k) === "true") document.documentElement.classList.add(cls);
  }
  const decodedHash = safeDecode(location.hash);
  if (location.hash.includes("%CC%87") || decodedHash.includes("\u0307")) {
    window.addEventListener("DOMContentLoaded", () => {
      const raw = safeDecode(location.hash.slice(1));
      const clean = raw.replace(/\u0307/g, "");
      const target = document.getElementById(clean) || document.querySelector(`[data-legacy-id="${CSS.escape(raw)}"]`);
      if (target) target.scrollIntoView({ behavior: "instant" });
    });
  }
  const scrollKey = "noesis-scroll:" + location.pathname;
  const restoreInitialScroll = () => {
    if (location.hash) return;
    const raw = sessionStorage.getItem(scrollKey);
    if (!raw) return;
    try {
      const parsed = JSON.parse(raw);
      const y = typeof parsed === "number" ? parsed : parsed?.y;
      const t = typeof parsed?.t === "number" ? parsed.t : Date.now();
      if (typeof y === "number" && Date.now() - t < 300000 && y > 0) {
        const root = document.documentElement;
        const prev = root.style.scrollBehavior;
        root.style.scrollBehavior = "auto";
        window.scrollTo(0, y);
        if (prev) root.style.scrollBehavior = prev;
        else root.style.removeProperty("scroll-behavior");
      }
    } catch {}
  };
  window.addEventListener("DOMContentLoaded", restoreInitialScroll);
  window.addEventListener("pagehide", () => {
    sessionStorage.setItem(scrollKey, JSON.stringify({ y: window.scrollY, t: Date.now() }));
  });
})();
