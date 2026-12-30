const basePath = (document.body.dataset.basePath || "").replace(/\/$/, "");
const buildId = document.body.dataset.buildId || "";
const verQs = buildId ? `?v=${encodeURIComponent(buildId)}` : "";
const pageCache = new Map();
const parsedDocCache = new Map();
const PAGE_CACHE_MAX = 24;
const PARSED_DOC_CACHE_MAX = 2;
let contentIndexPromise = null;
let searchIndexPromise = null;
let explorerTreePromise = null;
let katexPromise = null;
let mermaidPromise = null;
let pelePromise = null;
let activeTocObserver = null;
let searchDebounceTimer = null;
let searchSeq = 0;
const THEME_META_COLORS = {
  "liquid-light": "#EFF5FB", "liquid-dark": "#07101C", "light": "#F1F5F9", "dark": "#0B1120",
  "linen-light": "#F7F3EB", "olive-light": "#F8FAFC",
  "library-light": "#FBF6EC", "nord-light": "#ECEFF4",
  "amoled": "#000000", "carbon-black": "#090A0D",
  "midnight-ink": "#0C111E", "espresso-night": "#14100D",
  "deep-sea": "#020D1A", "plum-dusk": "#140F17",
};
let modulesList = [];
let modulesMeta = { title: "Modules", subtitle: "Interactive Practice", institution: "Noesis", enabled: true };
let secretCommands = {};

try { modulesList = JSON.parse(document.getElementById("noesis-modules-data")?.textContent || "[]"); } catch {}
try { modulesMeta = { ...modulesMeta, ...JSON.parse(document.getElementById("noesis-modules-meta")?.textContent || "{}") }; } catch {}
try { secretCommands = JSON.parse(document.getElementById("noesis-secrets-data")?.textContent || "{}"); } catch {}

const MODULE_ICONS = {
  oop: `<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 2 2 7 12 12 22 7 12 2"/><polyline points="2 17 12 22 22 17"/><polyline points="2 12 12 17 22 12"/></svg>`,
  language: `<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20"/><path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z"/></svg>`,
  default: `<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="3" width="20" height="14" rx="2" ry="2"/><line x1="8" y1="21" x2="16" y2="21"/><line x1="12" y1="17" x2="12" y2="21"/></svg>`,
  finance: `<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="12" y1="1" x2="12" y2="23"/><path d="M17 5H9.5a3.5 3.5 0 0 0 0 7h5a3.5 3.5 0 0 1 0 7H6"/></svg>`,
  web: `<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><path d="M3 12h18"/><path d="M12 3c2.5 2.7 4 5.7 4 9s-1.5 6.3-4 9c-2.5-2.7-4-5.7-4-9s1.5-6.3 4-9Z"/></svg>`,
  ethics: `<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m16 16 3-8 3 8c-.87.2-1.93.3-3 .3s-2.13-.1-3-.3Z"/><path d="m2 16 3-8 3 8c-.87.2-1.93.3-3 .3s-2.13-.1-3-.3Z"/><path d="M7 21h10"/><path d="M12 3v18"/><path d="M3 7h18"/></svg>`,
  cpu: `<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="4" width="16" height="16" rx="2"/><rect x="9" y="9" width="6" height="6"/><path d="M15 2v2M15 20v2M2 15h2M2 9h2M20 15h2M20 9h2M9 2v2M9 20v2"/></svg>`,
  briefcase: `<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="7" width="20" height="14" rx="2" ry="2"/><path d="M16 21V5a2 2 0 0 0-2-2h-4a2 2 0 0 0-2 2v16"/></svg>`,
  research: `<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><polygon points="16.24 7.76 14.12 14.12 7.76 16.24 9.88 9.88 16.24 7.76"/></svg>`,
};

const TR_LOWER_MAP = {
  "I\u0307": "i",
  "\u0307": "",
  "İ": "i",
  "I": "ı",
};
const TR_LOWER_RE = /I\u0307|[\u0307İI]/g;

const TR_ASCII_MAP = {
  "I\u0307": "i",
  "\u0307": "",
  "İ": "i",
  "I": "i",
  "ı": "i",
  "Î": "i",
  "î": "i",
  "Ç": "c",
  "ç": "c",
  "Ğ": "g",
  "ğ": "g",
  "Ö": "o",
  "ö": "o",
  "Ş": "s",
  "ş": "s",
  "Ü": "u",
  "ü": "u",
  "Û": "u",
  "û": "u",
  "Â": "a",
  "â": "a",
};
const COMBINING_MARK_RE = /[\u0300-\u036f]/;
const TR_ASCII_RE = /I\u0307|[\u0307İIıÎîÇçĞğÖöŞşÜüÛûÂâ]/g;

function fastTrLower(s) {
  if (!s) return "";
  return s.replace(TR_LOWER_RE, ch => TR_LOWER_MAP[ch]).toLowerCase();
}
function fastTrAscii(s) {
  if (!s) return "";
  return s.replace(TR_ASCII_RE, ch => TR_ASCII_MAP[ch]).toLowerCase();
}
const trLower = fastTrLower;
const trAscii = fastTrAscii;
function safeDecode(s) {
  try { return decodeURIComponent(s || ""); } catch { return String(s || ""); }
}
function slugUrl(slug) {
  const clean = (slug || "").replace(/^\/+/, "");
  if (!clean || clean === "index") return (basePath || "") + "/";
  if (clean.endsWith("/index")) return basePath + "/" + clean.slice(0, -5);
  return basePath + "/" + clean;
}
function showToast(msg) {
  const host = document.getElementById("noesis-toast-container");
  if (!host) return;
  const el = document.createElement("div");
  el.className = "noesis-toast";
  el.textContent = msg;
  host.appendChild(el);
  while (host.children.length > 3) host.firstChild.remove();
  setTimeout(() => el.remove(), 2600);
}
window.__noesisToast = showToast;

function fetchContentIndex() {
  if (!contentIndexPromise) {
    contentIndexPromise = fetch(`${basePath}/static/contentIndex.json`, { cache: "no-cache" }).then(r => r.ok ? r.json() : {}).catch(() => ({}));
  }
  return contentIndexPromise;
}
function fetchSearchIndex() {
  if (!searchIndexPromise) {
    searchIndexPromise = fetch(`${basePath}/static/searchIndex.json`, { cache: "no-cache" })
      .then(r => { if (!r.ok) throw new Error("searchIndex"); return r.json(); })
      .catch(() => { searchIndexPromise = null; return {}; });
  }
  return searchIndexPromise;
}
function fetchExplorerTree() {
  if (!explorerTreePromise) {
    explorerTreePromise = fetch(`${basePath}/static/explorerTree.json`, { cache: "no-cache" })
      .then(r => { if (!r.ok) throw new Error("explorerTree"); return r.json(); })
      .catch(() => { explorerTreePromise = null; return []; });
  }
  return explorerTreePromise;
}

function touchLru(map, key, value, max) {
  if (map.has(key)) map.delete(key);
  map.set(key, value);
  while (map.size > max) {
    const first = map.keys().next().value;
    if (first !== undefined && first !== key) map.delete(first);
    else break;
  }
}

function fetchPageEntry(url) {
  const u = new URL(url, location.origin);
  u.hash = "";
  u.search = "";
  const key = u.pathname;
  if (pageCache.has(key)) {
    const existing = pageCache.get(key);
    touchLru(pageCache, key, existing, PAGE_CACHE_MAX);
    return existing;
  }
  const p = fetch(u.href)
    .then(async res => {
      if (!res.ok) {
        if (pageCache.get(key) === p) pageCache.delete(key);
        return null;
      }
      const html = await res.text();
      return { html, url: u.href };
    })
    .catch(() => {
      if (pageCache.get(key) === p) pageCache.delete(key);
      return null;
    });
  touchLru(pageCache, key, p, PAGE_CACHE_MAX);
  return p;
}

async function fetchPageDoc(url, seen = new Set()) {
  const u = new URL(url, location.origin);
  u.hash = "";
  u.search = "";
  const key = u.pathname;
  if (seen.has(key)) return null;
  seen.add(key);
  const entry = await fetchPageEntry(u.href);
  if (!entry) return null;
  const entryUrl = new URL(entry.url, location.origin);
  entryUrl.hash = "";
  entryUrl.search = "";
  const docKey = entryUrl.pathname;
  if (parsedDocCache.has(docKey)) {
    const cachedDoc = parsedDocCache.get(docKey);
    touchLru(parsedDocCache, docKey, cachedDoc, PARSED_DOC_CACHE_MAX);
    return cachedDoc;
  }
  const doc = new DOMParser().parseFromString(entry.html, "text/html");
  const canon = doc.head?.querySelector('link[rel="canonical"]')?.getAttribute("href");
  if (canon) {
    const target = new URL(canon, entryUrl.href);
    if (target.origin === entryUrl.origin && target.pathname !== entryUrl.pathname) {
      const targetDoc = await fetchPageDoc(target.href, seen);
      if (targetDoc) {
        const targetKey = target.pathname;
        const resolved = await pageCache.get(targetKey);
        if (resolved && key !== targetKey) {
          touchLru(pageCache, key, Promise.resolve(resolved), PAGE_CACHE_MAX);
        }
      }
      return targetDoc;
    }
  }
  touchLru(parsedDocCache, docKey, doc, PARSED_DOC_CACHE_MAX);
  return doc;
}

const SCROLL_STORE_KEY = "noesis-nav-scroll-stack";
let navHistorySeq = 0;
let activeNavToken = 0;
let scrollMapCache = null;
let scrollMapDirty = false;
let scrollSaveTimer = 0;
let activeScrollRestoreCleanup = null;
function getScrollMap() {
  if (!scrollMapCache) {
    try { scrollMapCache = JSON.parse(sessionStorage.getItem(SCROLL_STORE_KEY) || "{}"); } catch { scrollMapCache = {}; }
  }
  return scrollMapCache;
}
function flushScrollMap() {
  if (!scrollMapDirty || !scrollMapCache) return;
  scrollMapDirty = false;
  try { sessionStorage.setItem(SCROLL_STORE_KEY, JSON.stringify(scrollMapCache)); } catch {}
}
function instantScrollTo(y) {
  const root = document.documentElement;
  const prev = root.style.scrollBehavior;
  root.style.scrollBehavior = "auto";
  window.scrollTo(0, Math.max(0, Math.round(y)));
  if (prev) root.style.scrollBehavior = prev;
  else root.style.removeProperty("scroll-behavior");
}
function getArticleAnchorPath(node) {
  const article = document.querySelector("#quartz-body article.popover-hint");
  if (!article || !node || !article.contains(node) || node === article) return null;
  const path = [];
  let cur = node;
  while (cur && cur !== article) {
    const parent = cur.parentElement;
    if (!parent) return null;
    let idx = 0;
    let sib = cur.previousElementSibling;
    while (sib) { idx++; sib = sib.previousElementSibling; }
    path.push(idx);
    cur = parent;
  }
  path.reverse();
  return path.length ? path : null;
}
function resolveArticleAnchorPath(path) {
  if (!Array.isArray(path) || !path.length) return null;
  let cur = document.querySelector("#quartz-body article.popover-hint");
  for (let i = 0; i < path.length && cur; i++) {
    cur = cur.children[path[i]] || null;
  }
  return cur;
}
function captureScrollAnchor(preferredEl = null) {
  const y = Math.max(0, Math.round(window.scrollY));
  if (y <= 4) return { y: 0, anchorPath: null, anchorTop: 0 };
  const article = document.querySelector("#quartz-body article.popover-hint");
  let target = null;
  if (preferredEl && article && article.contains(preferredEl)) {
    const r = preferredEl.getBoundingClientRect();
    if (r.height > 0 && r.bottom > 0 && r.top < window.innerHeight) {
      target = preferredEl.closest("p, li, blockquote, pre, tr, h1, h2, h3, h4, h5, h6, div") || preferredEl;
      if (!article.contains(target)) target = preferredEl;
    }
  }
  if (!target && article) {
    const blocks = article.querySelectorAll("h1, h2, h3, h4, p, li, blockquote, table, .callout, .code-figure, .mermaid-wrap");
    for (let i = 0; i < blocks.length; i++) {
      const r = blocks[i].getBoundingClientRect();
      if (r.bottom > 16 && r.top >= -40 && r.top < window.innerHeight * 0.65) {
        target = blocks[i];
        break;
      }
    }
  }
  if (target) {
    const anchorPath = getArticleAnchorPath(target);
    if (anchorPath) {
      return { y, anchorPath, anchorTop: Math.round(target.getBoundingClientRect().top) };
    }
  }
  return { y, anchorPath: null, anchorTop: 0 };
}
function saveScrollForKey(key, snapshotOrY, flushNow = false) {
  if (key == null) return;
  const entry = typeof snapshotOrY === "number"
    ? { y: Math.max(0, Math.round(snapshotOrY)), anchorPath: null, anchorTop: 0 }
    : {
      y: Math.max(0, Math.round(snapshotOrY?.y || 0)),
      anchorPath: Array.isArray(snapshotOrY?.anchorPath) ? snapshotOrY.anchorPath : null,
      anchorTop: Math.round(snapshotOrY?.anchorTop || 0),
    };
  const map = getScrollMap();
  map[String(key)] = entry;
  const keys = Object.keys(map);
  if (keys.length > 80) {
    for (const k of keys.slice(0, keys.length - 80)) delete map[k];
  }
  scrollMapDirty = true;
  if (flushNow) flushScrollMap();
}
function getScrollForKey(key) {
  if (key == null) return null;
  const val = getScrollMap()[String(key)];
  if (typeof val === "number") return { y: val, anchorPath: null, anchorTop: 0 };
  if (val && typeof val.y === "number") return val;
  return null;
}
function cancelScrollRestore() {
  if (activeScrollRestoreCleanup) {
    activeScrollRestoreCleanup();
    activeScrollRestoreCleanup = null;
  }
}
function restoreScrollPosition(saved, navToken, mermaidPromiseOpt = null) {
  cancelScrollRestore();
  if (!saved) return;
  const root = document.documentElement;
  let cancelled = false;
  const timers = [];
  const abortEvents = ["wheel", "touchstart", "pointerdown", "keydown"];
  const onAbort = () => cancelScrollRestore();
  const cleanup = () => {
    if (cancelled) return;
    cancelled = true;
    for (const id of timers) clearTimeout(id);
    timers.length = 0;
    for (const ev of abortEvents) window.removeEventListener(ev, onAbort, true);
    root.classList.remove("noesis-restoring-scroll");
    if (activeScrollRestoreCleanup === cleanup) activeScrollRestoreCleanup = null;
  };
  activeScrollRestoreCleanup = cleanup;
  root.classList.add("noesis-restoring-scroll");
  for (const ev of abortEvents) window.addEventListener(ev, onAbort, { capture: true, passive: true, once: true });
  const applyTarget = () => {
    if (cancelled || navToken !== activeNavToken) return;
    let targetY = saved.y;
    if (saved.anchorPath) {
      const el = resolveArticleAnchorPath(saved.anchorPath);
      if (el) {
        targetY = el.getBoundingClientRect().top + window.scrollY - (saved.anchorTop || 0);
      }
    }
    instantScrollTo(targetY);
  };
  applyTarget();
  requestAnimationFrame(applyTarget);
  timers.push(setTimeout(applyTarget, 120));
  timers.push(setTimeout(applyTarget, 360));
  timers.push(setTimeout(applyTarget, 650));
  timers.push(setTimeout(cleanup, 1200));
  if (document.fonts && typeof document.fonts.ready?.then === "function") {
    document.fonts.ready.then(() => { if (!cancelled && navToken === activeNavToken) applyTarget(); });
  }
  if (mermaidPromiseOpt && typeof mermaidPromiseOpt.then === "function") {
    mermaidPromiseOpt.then(() => {
      if (!cancelled && navToken === activeNavToken) requestAnimationFrame(applyTarget);
    });
  }
}
if ("scrollRestoration" in history) history.scrollRestoration = "manual";
if (!history.state || typeof history.state.navKey !== "number") {
  history.replaceState({ ...(history.state || {}), navKey: 0 }, "", location.href);
}
let currentNavKey = history.state.navKey;
navHistorySeq = Math.max(navHistorySeq, currentNavKey);
window.addEventListener("scroll", () => {
  if (activeScrollRestoreCleanup) return;
  clearTimeout(scrollSaveTimer);
  scrollSaveTimer = setTimeout(() => {
    const snap = captureScrollAnchor();
    saveScrollForKey(currentNavKey, snap, false);
    try { sessionStorage.setItem("noesis-scroll:" + location.pathname, JSON.stringify({ y: snap.y, t: Date.now() })); } catch {}
  }, 140);
}, { passive: true });

async function spaNavigate(url, isPop = false, clickedAnchor = null) {
  const target = new URL(url, location.href);
  if (target.origin !== location.origin || target.pathname.startsWith(`${basePath}/static/`)) {
    location.assign(target.href);
    return;
  }
  if (target.pathname === location.pathname) {
    if (target.hash) {
      cancelScrollRestore();
      if (!isPop) {
        saveScrollForKey(currentNavKey, captureScrollAnchor(clickedAnchor), true);
        const nextKey = ++navHistorySeq;
        history.pushState({ navKey: nextKey }, "", target.href);
        currentNavKey = nextKey;
      } else if (typeof history.state?.navKey === "number") {
        saveScrollForKey(currentNavKey, captureScrollAnchor(), true);
        currentNavKey = history.state.navKey;
      }
      scrollToHash(target.hash);
      return;
    }
    if (isPop) {
      const navToken = ++activeNavToken;
      saveScrollForKey(currentNavKey, captureScrollAnchor(), true);
      if (typeof history.state?.navKey === "number") currentNavKey = history.state.navKey;
      const saved = getScrollForKey(currentNavKey);
      if (saved) restoreScrollPosition(saved, navToken);
      else instantScrollTo(0);
      return;
    }
  }
  const navToken = ++activeNavToken;
  cancelScrollRestore();
  saveScrollForKey(currentNavKey, captureScrollAnchor(clickedAnchor), true);
  try { sessionStorage.setItem("noesis-scroll:" + location.pathname, JSON.stringify({ y: Math.max(0, Math.round(window.scrollY)), t: Date.now() })); } catch {}
  const bar = document.querySelector(".navigation-progress");
  if (bar) { bar.style.opacity = "1"; bar.style.width = "65%"; }
  const doc = await fetchPageDoc(target.href);
  if (navToken !== activeNavToken) return;
  if (!doc) {
    if (bar) { bar.style.opacity = "0"; bar.style.width = "0"; }
    location.assign(target.href);
    return;
  }
  const newMain = doc.getElementById("quartz-body");
  const curMain = document.getElementById("quartz-body");
  const newRight = doc.querySelector(".right.sidebar");
  const curRight = document.querySelector(".right.sidebar");
  if (!newMain || !curMain) { location.assign(target.href); return; }
  hidePopover();
  closeActivePicker();
  closeMobileDrawer();
  const oldLocalCanvas = document.getElementById("local-graph-canvas");
  if (oldLocalCanvas) graphControllers.get(oldLocalCanvas)?.stop();
  const restoreCandidate = isPop && typeof history.state?.navKey === "number" ? getScrollForKey(history.state.navKey) : null;
  if (restoreCandidate) document.documentElement.classList.add("noesis-restoring-scroll");
  curMain.replaceWith(document.importNode(newMain, true));
  if (newRight && curRight) curRight.replaceWith(document.importNode(newRight, true));
  document.title = doc.title;
  document.body.dataset.slug = doc.body.dataset.slug || "";
  document.body.dataset.hasMath = doc.body.dataset.hasMath || "false";
  document.body.dataset.hasMermaid = doc.body.dataset.hasMermaid || "false";
  document.body.dataset.hasCode = doc.body.dataset.hasCode || "false";
  if (!isPop) {
    const nextKey = ++navHistorySeq;
    history.pushState({ navKey: nextKey }, "", target.href);
    currentNavKey = nextKey;
  } else if (typeof history.state?.navKey === "number") {
    currentNavKey = history.state.navKey;
  }
  markVisited(document.body.dataset.slug);
  updateExplorerActive();
  const mermaidTask = hydratePage();
  const restoreEntry = isPop ? getScrollForKey(currentNavKey) : null;
  if (restoreEntry !== null) {
    restoreScrollPosition(restoreEntry, navToken, mermaidTask);
  } else if (target.hash) {
    document.documentElement.classList.remove("noesis-restoring-scroll");
    scrollToHash(target.hash);
  } else {
    document.documentElement.classList.remove("noesis-restoring-scroll");
    instantScrollTo(0);
  }
  if (bar) { bar.style.width = "100%"; setTimeout(() => { bar.style.opacity = "0"; bar.style.width = "0"; }, 180); }
}
window.spaNavigate = spaNavigate;

function scrollToHash(hash) {
  if (!hash || hash === "#") return;
  const raw = safeDecode(hash.slice(1));
  const clean = raw.replace(/\u0307/g, "");
  const el = document.getElementById(clean) || document.getElementById(raw) || document.querySelector(`[data-legacy-id="${CSS.escape(raw)}"]`);
  if (el) el.scrollIntoView({ behavior: "smooth" });
}

let visitedSetCache = null;
let visitedArrCache = null;
let visitedDirty = false;
function getVisitedSet() {
  if (!visitedSetCache) {
    try {
      const parsed = JSON.parse(localStorage.getItem("graph-visited") || "[]");
      visitedArrCache = Array.isArray(parsed) ? parsed : [];
    } catch {
      visitedArrCache = [];
    }
    visitedSetCache = new Set(visitedArrCache);
  }
  return visitedSetCache;
}
function flushVisited() {
  if (!visitedDirty || !visitedArrCache) return;
  visitedDirty = false;
  try { localStorage.setItem("graph-visited", JSON.stringify(visitedArrCache.slice(-400))); } catch {}
}
function markVisited(slug) {
  if (!slug) return;
  const set = getVisitedSet();
  if (!set.has(slug)) {
    set.add(slug);
    visitedArrCache.push(slug);
    if (visitedArrCache.length > 440) {
      visitedArrCache = visitedArrCache.slice(-400);
      visitedSetCache = new Set(visitedArrCache);
    }
    visitedDirty = true;
  }
}
window.addEventListener("pagehide", () => { flushScrollMap(); flushVisited(); });
document.addEventListener("visibilitychange", () => {
  if (document.visibilityState === "hidden") { flushScrollMap(); flushVisited(); }
});

let prefetchTimer = null;
document.addEventListener("pointerover", e => {
  const a = e.target?.closest?.("a.internal");
  if (!a || a.dataset.routerIgnore === "true" || a.classList.contains("broken")) return;
  if (a.closest("#explorer-nav, .left.sidebar")) return;
  clearTimeout(prefetchTimer);
  prefetchTimer = setTimeout(() => fetchPageDoc(a.href), 140);
});
document.addEventListener("click", e => {
  if (e.defaultPrevented || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey || e.button !== 0) return;
  const a = e.target?.closest?.("a.internal");
  if (!a || a.dataset.routerIgnore === "true" || a.target === "_blank") return;
  e.preventDefault();
  spaNavigate(a.href, false, a);
});
window.addEventListener("popstate", () => spaNavigate(location.href, true));

const popoverEl = document.getElementById("noesis-popover");
let nestedPopoverEl = null;
let hoverTimer = null;
let closeTimer = null;
let nestedCloseTimer = null;
let popoverSeq = 0;
let nestedPopoverSeq = 0;
let activePopoverAnchor = null;
let pendingPopoverAnchor = null;
let activePopoverHref = "";
let activeNestedAnchor = null;
const canHover = window.matchMedia("(any-hover: hover)");

function isEligiblePopoverAnchor(a) {
  if (!a || a.dataset.noPopover === "true" || a.classList.contains("broken") || a.dataset.routerIgnore === "true") return false;
  if (a.closest("#explorer-nav, .left.sidebar, .breadcrumb-container, .page-title, .mobile-topbar, .module-banner, .popover-footer, .folder-summary, .section-ul")) return false;
  return true;
}

function hideNestedPopover() {
  nestedPopoverSeq++;
  clearTimeout(nestedCloseTimer);
  activeNestedAnchor = null;
  if (nestedPopoverEl) {
    nestedPopoverEl.hidden = true;
    nestedPopoverEl.remove();
    nestedPopoverEl = null;
  }
}

function hidePopover() {
  popoverSeq++;
  clearTimeout(hoverTimer);
  clearTimeout(closeTimer);
  activePopoverAnchor = null;
  pendingPopoverAnchor = null;
  activePopoverHref = "";
  hoveredPopoverInnerLink = null;
  hideNestedPopover();
  if (popoverEl) popoverEl.hidden = true;
}

function positionPopupEl(el, rect, preferSideOf) {
  if (!el || !rect) return;
  const pw = el.offsetWidth || 480;
  const ph = el.offsetHeight || 280;
  let left = rect.left;
  let top = rect.bottom + 8;
  if (preferSideOf) {
    const pr = preferSideOf.getBoundingClientRect();
    if (pr.right + 12 + pw <= window.innerWidth - 12) {
      left = pr.right + 12;
      top = Math.max(12, Math.min(rect.top - 12, window.innerHeight - ph - 12));
    } else if (pr.left - 12 - pw >= 12) {
      left = pr.left - 12 - pw;
      top = Math.max(12, Math.min(rect.top - 12, window.innerHeight - ph - 12));
    } else {
      left = Math.max(12, Math.min(rect.left + 20, window.innerWidth - pw - 12));
      top = Math.max(12, Math.min(rect.bottom + 10, window.innerHeight - ph - 12));
    }
  } else {
    if (left + pw > window.innerWidth - 12) left = Math.max(12, window.innerWidth - pw - 12);
    if (left < 12) left = 12;
    if (top + ph > window.innerHeight - 12 && rect.top - ph - 8 > 12) top = rect.top - ph - 8;
    if (top < 12) top = 12;
  }
  el.style.left = `${Math.round(left)}px`;
  el.style.top = `${Math.round(top)}px`;
}

async function populatePopoverCard(el, anchor, fallbackRect, preferSideOf, token) {
  const isNested = Boolean(preferSideOf);
  const href = anchor?.href || "";
  if (!href) return;
  const u = new URL(href, location.href);
  if (u.origin !== location.origin) return;
  const doc = await fetchPageDoc(u.href);
  if (!doc) return;
  if (isNested ? (token !== nestedPopoverSeq || !el.isConnected) : token !== popoverSeq) return;
  const sliced = sliceSectionFromDoc(doc, u.hash) || sliceSectionFromDoc(doc, "");
  if (!sliced) return;
  const anchorRect = anchor?.isConnected ? anchor.getBoundingClientRect() : fallbackRect;
  el.innerHTML = "";
  const head = document.createElement("div");
  head.className = "popover-head";
  const badge = document.createElement("div");
  badge.className = "popover-badge";
  badge.textContent = sliced.label;
  head.appendChild(badge);
  if (!preferSideOf) {
    const hint = document.createElement("span");
    hint.className = "popover-hint-ctrl";
    hint.textContent = "İç link: Ctrl + üzerine gel";
    head.appendChild(hint);
  }
  el.appendChild(head);
  const body = document.createElement("article");
  body.className = "popover-body";
  body.appendChild(sliced.frag);
  const prefix = preferSideOf ? "npop-" : "pop-";
  body.querySelectorAll("[id]").forEach(node => { node.id = `${prefix}${node.id}`; });
  el.appendChild(body);
  const foot = document.createElement("div");
  foot.className = "popover-footer";
  const openLink = document.createElement("a");
  openLink.className = "internal";
  openLink.href = u.href;
  openLink.dataset.noPopover = "true";
  openLink.textContent = "Tüm notu aç →";
  foot.appendChild(openLink);
  el.appendChild(foot);
  const docHasMath = doc.body?.dataset?.hasMath === "true";
  const docHasMermaid = doc.body?.dataset?.hasMermaid === "true";
  if (docHasMath && typeof window.renderMathInElement === "function") renderMathIn(el);
  el.scrollTop = 0;
  el.hidden = false;
  if (!isNested) activePopoverHref = u.href;
  positionPopupEl(el, anchorRect, preferSideOf);
  if (docHasMath && typeof window.renderMathInElement !== "function") {
    ensureKaTeX().then(ok => {
      if (ok && el.isConnected && !el.hidden) {
        renderMathIn(el);
        const r = anchor?.isConnected ? anchor.getBoundingClientRect() : anchorRect;
        positionPopupEl(el, r, preferSideOf);
      }
    });
  }
  if (docHasMermaid) {
    hydrateMermaid(el)?.then?.(() => {
      if (!el.hidden && el.isConnected) {
        const r = anchor?.isConnected ? anchor.getBoundingClientRect() : anchorRect;
        positionPopupEl(el, r, preferSideOf);
      }
    });
  }
}

async function openPopover(anchor) {
  if (!popoverEl || !anchor?.isConnected) return;
  const insidePrimary = !!anchor.closest("#noesis-popover");
  const rect = anchor.getBoundingClientRect();
  if (insidePrimary) {
    if (activeNestedAnchor === anchor && nestedPopoverEl && !nestedPopoverEl.hidden) return;
    hideNestedPopover();
    activeNestedAnchor = anchor;
    const nToken = ++nestedPopoverSeq;
    nestedPopoverEl = document.createElement("div");
    nestedPopoverEl.className = "popover is-nested-popover";
    nestedPopoverEl.setAttribute("role", "tooltip");
    nestedPopoverEl.hidden = true;
    nestedPopoverEl.addEventListener("pointerover", () => { clearTimeout(closeTimer); clearTimeout(nestedCloseTimer); });
    nestedPopoverEl.addEventListener("pointerout", ev => {
      if (ev.relatedTarget && nestedPopoverEl?.contains(ev.relatedTarget)) return;
      clearTimeout(nestedCloseTimer);
      nestedCloseTimer = setTimeout(() => {
        if (!nestedPopoverEl?.matches(":hover")) hideNestedPopover();
        if (!popoverEl?.matches(":hover") && !activePopoverAnchor?.matches?.(":hover")) hidePopover();
      }, 240);
    });
    document.body.appendChild(nestedPopoverEl);
    await populatePopoverCard(nestedPopoverEl, anchor, rect, popoverEl, nToken);
  } else {
    if (activePopoverAnchor === anchor && activePopoverHref === anchor.href && !popoverEl.hidden) return;
    hideNestedPopover();
    activePopoverAnchor = anchor;
    const pToken = ++popoverSeq;
    await populatePopoverCard(popoverEl, anchor, rect, null, pToken);
  }
}

let hoveredPopoverInnerLink = null;
document.addEventListener("pointerover", e => {
  if (e.pointerType === "touch") return;
  if (!canHover.matches && e.pointerType !== "mouse") return;
  const a = e.target?.closest?.("a.internal");
  if (!isEligiblePopoverAnchor(a)) return;
  if (e.relatedTarget && a.contains(e.relatedTarget)) return;
  const insidePop = !!a.closest(".popover");
  if (insidePop && !a.closest(".is-nested-popover")) {
    hoveredPopoverInnerLink = a;
  }
  if (insidePop && !e.ctrlKey) return;
  if (insidePop && a.closest(".is-nested-popover")) return;
  clearTimeout(closeTimer);
  clearTimeout(nestedCloseTimer);
  if (!insidePop && activePopoverAnchor === a && activePopoverHref === a.href && popoverEl && !popoverEl.hidden) return;
  clearTimeout(hoverTimer);
  pendingPopoverAnchor = a;
  hoverTimer = setTimeout(() => {
    if (pendingPopoverAnchor === a) pendingPopoverAnchor = null;
    openPopover(a);
  }, 85);
});

document.addEventListener("pointerout", e => {
  if (e.pointerType === "touch") return;
  const a = e.target?.closest?.("a.internal");
  if (!a) return;
  if (e.relatedTarget && a.contains(e.relatedTarget)) return;
  if (a === hoveredPopoverInnerLink) hoveredPopoverInnerLink = null;
  if (a === pendingPopoverAnchor || a === activePopoverAnchor || !activePopoverAnchor) {
    clearTimeout(hoverTimer);
    if (a === pendingPopoverAnchor) pendingPopoverAnchor = null;
  }
  clearTimeout(closeTimer);
  closeTimer = setTimeout(() => {
    const onPrimary = popoverEl?.matches(":hover");
    const onNested = nestedPopoverEl?.matches(":hover");
    const onAnchor = activePopoverAnchor?.isConnected && activePopoverAnchor.matches(":hover");
    if (!onPrimary && !onNested && !onAnchor) hidePopover();
  }, 240);
});

document.addEventListener("keydown", e => {
  if (e.key === "Escape" && (nestedPopoverEl || (popoverEl && !popoverEl.hidden))) {
    hidePopover();
    return;
  }
  if (e.key === "Control" && !e.repeat) {
    if (nestedPopoverEl && !nestedPopoverEl.hidden) {
      hideNestedPopover();
      return;
    }
    if (hoveredPopoverInnerLink && popoverEl && !popoverEl.hidden) {
      clearTimeout(closeTimer);
      clearTimeout(nestedCloseTimer);
      openPopover(hoveredPopoverInnerLink);
    }
  }
});

if (popoverEl) {
  popoverEl.addEventListener("pointerover", () => { clearTimeout(closeTimer); clearTimeout(nestedCloseTimer); });
  popoverEl.addEventListener("pointerout", e => {
    if (e.relatedTarget && popoverEl.contains(e.relatedTarget)) return;
    clearTimeout(closeTimer);
    closeTimer = setTimeout(() => {
      const onAnchor = activePopoverAnchor?.isConnected && activePopoverAnchor.matches(":hover");
      if (!nestedPopoverEl?.matches(":hover") && !popoverEl?.matches(":hover") && !onAnchor) hidePopover();
    }, 240);
  });
}

function cleanPreviewNode(node) {
  node.querySelectorAll?.(".heading-anchor, .interactive-lexicon-page-marker").forEach(n => n.remove());
  return node;
}

function sliceSectionFromDoc(doc, hash) {
  const article = doc.querySelector("article.popover-hint");
  if (!article) return null;
  const frag = document.createDocumentFragment();
  if (!hash) {
    let cur = article.firstElementChild;
    let count = 0;
    while (cur && count < 12) {
      frag.appendChild(cleanPreviewNode(cur.cloneNode(true)));
      cur = cur.nextElementSibling;
      count++;
    }
    return { frag, label: "Önizleme" };
  }
  const rawId = safeDecode(hash.replace(/^#/, ""));
  const cleanId = rawId.replace(/\u0307/g, "");
  let target = article.querySelector(`[id="${CSS.escape(cleanId)}"]`)
    || article.querySelector(`[id="${CSS.escape(rawId)}"]`)
    || article.querySelector(`[data-legacy-id="${CSS.escape(rawId)}"]`);
  if (!target) {
    const norm = fastTrLower(rawId.normalize("NFC"));
    const candidates = article.querySelectorAll("[id], [data-legacy-id]");
    for (let i = 0; i < candidates.length; i++) {
      const cid = fastTrLower((candidates[i].id || "").normalize("NFC"));
      const lid = fastTrLower((candidates[i].dataset.legacyId || "").normalize("NFC"));
      if (cid === norm || lid === norm) { target = candidates[i]; break; }
    }
  }
  if (!target) return null;
  const hMatch = target.tagName.match(/^H([1-6])$/);
  if (hMatch) {
    const level = Number(hMatch[1]);
    let cur = target;
    while (cur) {
      frag.appendChild(cleanPreviewNode(cur.cloneNode(true)));
      const next = cur.nextElementSibling;
      if (!next) break;
      const nm = next.tagName.match(/^H([1-6])$/);
      if (nm && Number(nm[1]) <= level) break;
      cur = next;
    }
    return { frag, label: "Bölüm Önizleme" };
  }
  frag.appendChild(cleanPreviewNode(target.cloneNode(true)));
  return { frag, label: "Blok Önizleme" };
}

const explorerPendingChildren = new WeakMap();
let explorerTreeData = [];
let explorerState = {};

function findExplorerAncestorPath(nodes, targetSlug, path = []) {
  const simple = targetSlug.replace(/\/index$/, "");
  for (let i = 0; i < nodes.length; i++) {
    const node = nodes[i];
    if (node.slug === targetSlug || (simple && node.slug === simple)) return path;
    if (node.isFolder && node.children?.length) {
      path.push(node.slug);
      const hit = findExplorerAncestorPath(node.children, targetSlug, path);
      if (hit) return hit;
      path.pop();
    }
  }
  return null;
}

function materializeExplorerFolder(li, state, expandedSet) {
  const children = explorerPendingChildren.get(li);
  if (!children) return;
  explorerPendingChildren.delete(li);
  const sub = document.createElement("ul");
  sub.className = "explorer-list";
  buildExplorerDom(children, sub, state, expandedSet);
  li.appendChild(sub);
}

function buildExplorerDom(nodes, ul, state, expandedSet) {
  for (const node of nodes) {
    const li = document.createElement("li");
    if (node.isFolder) {
      li.className = "explorer-folder";
      li.dataset.folderSlug = node.slug;
      const shouldOpen = Boolean(state[node.slug]) || expandedSet.has(node.slug);
      if (shouldOpen) li.classList.add("is-open");
      const row = document.createElement("div");
      row.className = "explorer-folder-row";
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "explorer-toggle";
      btn.setAttribute("aria-label", `${node.title} klasörünü aç/kapat`);
      btn.textContent = "▸";
      const a = document.createElement("a");
      a.className = "internal explorer-link";
      a.href = slugUrl(node.slug ? `${node.slug}/index` : "index");
      a.dataset.slug = node.slug;
      a.dataset.noPopover = "true";
      a.textContent = node.title;
      row.append(btn, a);
      li.appendChild(row);
      if (node.children?.length) {
        if (shouldOpen) {
          const sub = document.createElement("ul");
          sub.className = "explorer-list";
          buildExplorerDom(node.children, sub, state, expandedSet);
          li.appendChild(sub);
        } else {
          explorerPendingChildren.set(li, node.children);
        }
      }
    } else {
      const a = document.createElement("a");
      a.className = "internal explorer-link";
      a.href = slugUrl(node.slug);
      a.dataset.slug = node.slug;
      a.dataset.noPopover = "true";
      a.textContent = node.title;
      li.appendChild(a);
    }
    ul.appendChild(li);
  }
}

async function initExplorer() {
  const host = document.getElementById("explorer-tree");
  if (!host || host.dataset.populated === "true") { updateExplorerActive(); return; }
  const tree = await fetchExplorerTree();
  explorerTreeData = Array.isArray(tree) ? tree : [];
  try { explorerState = JSON.parse(localStorage.getItem("noesis-explorer-state") || "{}"); } catch { explorerState = {}; }
  const cur = document.body.dataset.slug || "";
  const ancestorPath = cur ? (findExplorerAncestorPath(explorerTreeData, cur) || []) : [];
  const expandedSet = new Set(ancestorPath);
  const ul = document.createElement("ul");
  ul.className = "explorer-list";
  buildExplorerDom(explorerTreeData, ul, explorerState, expandedSet);
  host.innerHTML = "";
  host.appendChild(ul);
  host.dataset.populated = "true";
  if (host.dataset.delegated !== "true") {
    host.dataset.delegated = "true";
    host.addEventListener("click", e => {
      const btn = e.target?.closest?.(".explorer-toggle");
      if (!btn) return;
      const li = btn.closest(".explorer-folder");
      if (!li) return;
      const slug = li.dataset.folderSlug || "";
      const willOpen = !li.classList.contains("is-open");
      if (willOpen) materializeExplorerFolder(li, explorerState, new Set());
      li.classList.toggle("is-open", willOpen);
      explorerState[slug] = willOpen;
      try { localStorage.setItem("noesis-explorer-state", JSON.stringify(explorerState)); } catch {}
    });
  }
  updateExplorerActive();
}

function updateExplorerActive() {
  const cur = document.body.dataset.slug || "";
  const host = document.getElementById("explorer-tree");
  if (!host) return;
  host.querySelectorAll(".explorer-link.is-active").forEach(el => el.classList.remove("is-active"));
  const simple = cur.replace(/\/index$/, "");
  let active = host.querySelector(`.explorer-link[data-slug="${CSS.escape(cur)}"]`)
    || host.querySelector(`.explorer-link[data-slug="${CSS.escape(simple)}"]`);
  if (!active && explorerTreeData.length && cur) {
    const ancestorPath = findExplorerAncestorPath(explorerTreeData, cur);
    if (ancestorPath?.length) {
      const expandedSet = new Set(ancestorPath);
      for (const folderSlug of ancestorPath) {
        const folderLi = host.querySelector(`.explorer-folder[data-folder-slug="${CSS.escape(folderSlug)}"]`);
        if (folderLi) {
          materializeExplorerFolder(folderLi, explorerState, expandedSet);
          folderLi.classList.add("is-open");
        }
      }
      active = host.querySelector(`.explorer-link[data-slug="${CSS.escape(cur)}"]`)
        || host.querySelector(`.explorer-link[data-slug="${CSS.escape(simple)}"]`);
    }
  }
  if (active) {
    active.classList.add("is-active");
    let p = active.closest(".explorer-folder");
    while (p) {
      materializeExplorerFolder(p, explorerState, new Set());
      p.classList.add("is-open");
      p = p.parentElement?.closest(".explorer-folder");
    }
  }
}

const leftSidebar = document.getElementById("left-sidebar");
const mobileScrim = document.getElementById("mobile-scrim");
const mobileMenuBtn = document.getElementById("mobile-menu-btn");
function closeMobileDrawer() {
  leftSidebar?.classList.remove("is-open");
  mobileScrim?.classList.remove("is-open");
  mobileMenuBtn?.setAttribute("aria-expanded", "false");
  document.documentElement.classList.remove("noesis-scroll-lock");
}
mobileMenuBtn?.addEventListener("click", () => {
  leftSidebar?.classList.add("is-open");
  mobileScrim?.classList.add("is-open");
  mobileMenuBtn.setAttribute("aria-expanded", "true");
  document.documentElement.classList.add("noesis-scroll-lock");
});
document.getElementById("mobile-menu-close")?.addEventListener("click", closeMobileDrawer);
mobileScrim?.addEventListener("click", closeMobileDrawer);

function highlightTurkishHtml(text, queryTerms) {
  if (!queryTerms.length || !text) return escapeHtmlStr(text);
  if (COMBINING_MARK_RE.test(text)) text = text.normalize("NFC");
  const len = text.length;
  let hay = "";
  const srcStarts = [];
  const srcEnds = [];
  for (let i = 0; i < len; i++) {
    const code = text.charCodeAt(i);
    if (code >= 0xD800 && code <= 0xDBFF && i + 1 < len) {
      const next = text.charCodeAt(i + 1);
      if (next >= 0xDC00 && next <= 0xDFFF) {
        hay += text[i] + text[i + 1];
        srcStarts.push(i, i);
        srcEnds.push(i + 2, i + 2);
        i++;
        continue;
      }
    }
    const ch = text[i];
    if (code === 73 && i + 1 < len && text.charCodeAt(i + 1) === 0x0307) {
      hay += "i";
      srcStarts.push(i);
      srcEnds.push(i + 2);
      i++;
      continue;
    }
    const mapped = TR_ASCII_MAP[ch];
    if (mapped !== undefined) {
      if (mapped.length === 0) continue;
      hay += mapped;
      srcStarts.push(i);
      srcEnds.push(i + 1);
    } else if (code >= 65 && code <= 90) {
      hay += String.fromCharCode(code + 32);
      srcStarts.push(i);
      srcEnds.push(i + 1);
    } else if (code < 128) {
      hay += ch;
      srcStarts.push(i);
      srcEnds.push(i + 1);
    } else {
      const lower = ch.toLowerCase();
      if (lower.length === 1) {
        hay += lower;
        srcStarts.push(i);
        srcEnds.push(i + 1);
      } else {
        for (let k = 0; k < lower.length; k++) {
          hay += lower[k];
          srcStarts.push(i);
          srcEnds.push(i + 1);
        }
      }
    }
  }
  const ranges = [];
  for (let t = 0; t < queryTerms.length; t++) {
    const term = queryTerms[t];
    if (!term) continue;
    let pos = 0;
    while ((pos = hay.indexOf(term, pos)) !== -1) {
      ranges.push([srcStarts[pos], srcEnds[pos + term.length - 1]]);
      pos += term.length;
    }
  }
  if (!ranges.length) return escapeHtmlStr(text);
  ranges.sort((a, b) => a[0] - b[0]);
  const merged = [];
  for (let i = 0; i < ranges.length; i++) {
    const r = ranges[i];
    const last = merged[merged.length - 1];
    if (last && r[0] <= last[1]) last[1] = Math.max(last[1], r[1]);
    else merged.push([r[0], r[1]]);
  }
  let out = "";
  let cursor = 0;
  for (let i = 0; i < merged.length; i++) {
    const [s, e] = merged[i];
    out += escapeHtmlStr(text.slice(cursor, s));
    out += "<mark>" + escapeHtmlStr(text.slice(s, e)) + "</mark>";
    cursor = e;
  }
  return out + escapeHtmlStr(text.slice(cursor));
}

function escapeHtmlStr(s) {
  return (s || "").replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", "\"": "&quot;", "'": "&#39;" }[c]));
}

const searchDialog = document.getElementById("search-dialog");
const searchInput = document.getElementById("search-input");
const searchResults = document.getElementById("search-results");
const searchPreview = document.getElementById("search-preview");
let searchFocusIdx = 0;
let searchEntries = null;

async function ensureSearchEntries() {
  if (!searchEntries) {
    const idx = await fetchSearchIndex();
    const raw = Object.values(idx || {});
    for (let i = 0; i < raw.length; i++) {
      const e = raw[i];
      const title = e.title || "";
      e.titleTr = fastTrLower(title);
      e.titleAscii = fastTrAscii(title);
      e.bodyTr = null;
      e.bodyAscii = null;
      e.tagsAscii = (e.tags || []).map(t => fastTrAscii(t));
    }
    searchEntries = raw;
  }
  return searchEntries;
}

function saveSearchHistory(q) {
  const clean = q.trim();
  if (!clean) return;
  try {
    const arr = JSON.parse(localStorage.getItem("noesis-search-history") || "[]").filter(x => x !== clean);
    arr.unshift(clean);
    localStorage.setItem("noesis-search-history", JSON.stringify(arr.slice(0, 10)));
  } catch {}
}

function renderSearchHistory() {
  if (!searchResults) return;
  let arr = [];
  try { arr = JSON.parse(localStorage.getItem("noesis-search-history") || "[]"); } catch {}
  if (!arr.length) {
    searchResults.innerHTML = `<p style="padding:12px;color:var(--ink-secondary)">Aramak için yazın veya <code>#etiket</code> ile filtreleyin.</p>`;
    if (searchPreview) searchPreview.innerHTML = "";
    return;
  }
  searchResults.innerHTML = `<div class="search-history-head"><span>Son Aramalar</span><button type="button" class="glass-pill compact-btn" id="clear-history">Temizle</button></div>`;
  for (const q of arr) {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "search-card";
    b.style.width = "100%";
    b.style.textAlign = "left";
    b.style.background = "transparent";
    b.textContent = q;
    b.addEventListener("click", () => { if (searchInput) { searchInput.value = q; runSearch(q); } });
    searchResults.appendChild(b);
  }
  document.getElementById("clear-history")?.addEventListener("click", () => {
    localStorage.removeItem("noesis-search-history");
    renderSearchHistory();
  });
}

async function runSearch(raw) {
  const seq = ++searchSeq;
  const q = (raw || "").normalize("NFC").trim();
  if (!q) { renderSearchHistory(); return; }
  const lowerQ = fastTrLower(q);
  const secretTarget = secretCommands[lowerQ] || null;
  const entries = await ensureSearchEntries();
  if (seq !== searchSeq) return;
  const tagFilters = [];
  const words = [];
  for (const part of q.split(/\s+/)) {
    if (part.startsWith("#") && part.length > 1) tagFilters.push(fastTrAscii(part.slice(1).replace(/\/+$/, "")));
    else words.push(part);
  }
  const termPairs = words.map(w => [fastTrLower(w), fastTrAscii(w)]).filter(([, a]) => a.length > 0);
  const scored = [];
  for (let i = 0; i < entries.length; i++) {
    const e = entries[i];
    if (tagFilters.length) {
      const tagsAscii = e.tagsAscii || [];
      const ok = tagFilters.every(tf => tagsAscii.some(ft => ft === tf || ft.startsWith(tf + "/")));
      if (!ok) continue;
    }
    let score = tagFilters.length ? 20 : 0;
    let titleHit = false;
    let matched = true;
    if (termPairs.length) {
      if (e.bodyTr === null) {
        const content = e.content || "";
        e.bodyTr = fastTrLower(content);
        e.bodyAscii = fastTrAscii(content);
      }
      for (let t = 0; t < termPairs.length; t++) {
        const [tl, ta] = termPairs[t];
        let pts = 0;
        if (e.titleTr.includes(tl)) { pts += 100; titleHit = true; }
        else if (e.titleAscii.includes(ta)) { pts += 60; titleHit = true; }
        if (e.bodyTr.includes(tl)) pts += 25;
        else if (e.bodyAscii.includes(ta)) pts += 15;
        if (pts === 0) { matched = false; break; }
        score += pts;
      }
    }
    if (!matched) continue;
    if (titleHit && e.isConcept) score += 40;
    scored.push({ score, entry: e });
  }
  scored.sort((a, b) => b.score - a.score || a.entry.title.localeCompare(b.entry.title, "tr", { numeric: true }));
  const top = scored.slice(0, 14);
  searchFocusIdx = 0;
  const asciiTerms = termPairs.map(([, a]) => a);
  const cardOffset = secretTarget ? 1 : 0;
  const frag = document.createDocumentFragment();
  if (secretTarget) {
    const modCard = document.createElement("a");
    modCard.className = "search-card is-focus";
    modCard.href = `${basePath}/${secretTarget}`;
    modCard.target = "_blank";
    modCard.rel = "noopener";
    modCard.dataset.routerIgnore = "true";
    modCard.dataset.noPopover = "true";
    modCard.innerHTML = `<div class="search-card-title">Modüle Git → ${escapeHtmlStr(q)}</div><div class="search-card-snippet">Etkileşimli ders modülünü açmak için tıklayın veya Enter'a basın.</div>`;
    modCard.addEventListener("mouseenter", () => setSearchFocus(0, top, asciiTerms, cardOffset));
    frag.appendChild(modCard);
  }
  if (!top.length && !secretTarget) {
    searchResults.innerHTML = `<p style="padding:12px;color:var(--ink-secondary)">Sonuç bulunamadı.</p>`;
    if (searchPreview) searchPreview.innerHTML = "";
    return;
  }
  top.forEach(({ entry }, idx) => {
    const cardIdx = idx + cardOffset;
    const a = document.createElement("a");
    a.className = "internal search-card" + (cardIdx === 0 ? " is-focus" : "");
    a.href = slugUrl(entry.slug);
    a.dataset.slug = entry.slug;
    a.dataset.noPopover = "true";
    const snip = buildSnippet(entry, asciiTerms);
    a.innerHTML = `<div class="search-card-title">${highlightTurkishHtml(entry.title, asciiTerms)}</div><div class="search-card-snippet">${highlightTurkishHtml(snip, asciiTerms)}</div>`;
    a.addEventListener("mouseenter", () => setSearchFocus(cardIdx, top, asciiTerms, cardOffset));
    a.addEventListener("click", () => { saveSearchHistory(q); searchDialog?.close(); });
    frag.appendChild(a);
  });
  searchResults.replaceChildren(frag);
  if (top.length) updateSearchPreview(top[0].entry, asciiTerms);
  else if (searchPreview) searchPreview.innerHTML = "";
}

function buildSnippet(entry, asciiTerms) {
  const content = entry.content || "";
  if (!content) return "";
  if (!asciiTerms.length) return content.slice(0, 140);
  const folded = entry.bodyAscii !== null ? entry.bodyAscii : (entry.bodyAscii = fastTrAscii(content));
  const pos = folded.indexOf(asciiTerms[0]);
  if (pos < 0) return content.slice(0, 140);
  const start = Math.max(0, pos - 45);
  return (start > 0 ? "…" : "") + content.slice(start, start + 150) + (start + 150 < content.length ? "…" : "");
}

function setSearchFocus(idx, top, asciiTerms, offset = 0) {
  searchFocusIdx = idx;
  searchResults.querySelectorAll(".search-card").forEach((el, i) => el.classList.toggle("is-focus", i === idx));
  const hit = top[idx - offset];
  if (hit) updateSearchPreview(hit.entry, asciiTerms);
}

function updateSearchPreview(entry, asciiTerms) {
  if (!searchPreview || !entry) return;
  const tags = (entry.tags || []).map(t => `<span class="glass-pill" style="padding:2px 8px;font-size:0.74rem;margin-right:4px">#${escapeHtmlStr(t)}</span>`).join("");
  searchPreview.innerHTML = `<h3 style="margin:0 0 8px">${highlightTurkishHtml(entry.title, asciiTerms)}</h3><div style="margin-bottom:10px">${tags}</div><p style="white-space:pre-line">${highlightTurkishHtml((entry.content || "").slice(0, 900), asciiTerms)}</p>`;
}

function openSearch(prefill = "") {
  if (!searchDialog) return;
  fetchSearchIndex();
  searchDialog.showModal();
  if (searchInput) {
    searchInput.value = prefill;
    searchInput.focus();
    runSearch(prefill);
  }
}

searchInput?.addEventListener("input", e => {
  const val = e.target.value;
  clearTimeout(searchDebounceTimer);
  searchDebounceTimer = setTimeout(() => runSearch(val), 90);
});
searchInput?.addEventListener("keydown", e => {
  const cards = [...(searchResults?.querySelectorAll(".search-card") || [])];
  if (!cards.length) return;
  if (e.key === "ArrowDown") { e.preventDefault(); searchFocusIdx = (searchFocusIdx + 1) % cards.length; cards.forEach((c, i) => c.classList.toggle("is-focus", i === searchFocusIdx)); cards[searchFocusIdx].scrollIntoView({ block: "nearest" }); }
  else if (e.key === "ArrowUp") { e.preventDefault(); searchFocusIdx = (searchFocusIdx - 1 + cards.length) % cards.length; cards.forEach((c, i) => c.classList.toggle("is-focus", i === searchFocusIdx)); cards[searchFocusIdx].scrollIntoView({ block: "nearest" }); }
  else if (e.key === "Enter") { e.preventDefault(); cards[searchFocusIdx]?.click(); }
});

const graphControllers = new WeakMap();
const layoutCache = new Map();
const LAYOUT_CACHE_MAX = 24;
const dotCanvasCache = new Map();
let graphModelPromise = null;
let graphThemeColors = null;
let graphThemeEpoch = 0;

function readGraphThemeColors() {
  const cs = getComputedStyle(document.documentElement);
  graphThemeColors = {
    colPrimary: cs.getPropertyValue("--navy-primary").trim() || "#102F52",
    colAccent: cs.getPropertyValue("--accent-link").trim() || "#15589E",
    colMuted: cs.getPropertyValue("--ink-secondary").trim() || "#64748B",
    colInk: cs.getPropertyValue("--ink-primary").trim() || "#0E2440",
    colSurface: cs.getPropertyValue("--surface-solid").trim() || "#F3F8FD",
    colRim: cs.getPropertyValue("--rim-bottom").trim() || "rgba(164,193,224,0.48)",
    colHalo: cs.getPropertyValue("--halo-outer").trim() || "rgba(102,178,245,0.34)",
  };
  graphThemeEpoch++;
  return graphThemeColors;
}

function getGraphThemeColors() {
  return graphThemeColors || readGraphThemeColors();
}

function getDotTileCanvas(color, dpr) {
  const key = `${color}|${dpr}`;
  let off = dotCanvasCache.get(key);
  if (off) return off;
  const step = 24;
  const size = Math.max(1, Math.round(step * dpr));
  off = document.createElement("canvas");
  off.width = size;
  off.height = size;
  const octx = off.getContext("2d");
  if (octx) {
    octx.scale(dpr, dpr);
    octx.fillStyle = color;
    octx.globalAlpha = 0.14;
    octx.beginPath();
    octx.arc(step * 0.5, step * 0.5, 0.9, 0, Math.PI * 2);
    octx.fill();
  }
  if (dotCanvasCache.size >= 16) dotCanvasCache.delete(dotCanvasCache.keys().next().value);
  dotCanvasCache.set(key, off);
  return off;
}

const graphThemeObserver = new MutationObserver(muts => {
  for (const m of muts) {
    if (m.attributeName === "saved-theme") {
      readGraphThemeColors();
      const lc = document.getElementById("local-graph-canvas");
      if (lc) graphControllers.get(lc)?.refreshTheme?.();
      const gc = document.getElementById("global-graph-canvas");
      if (gc) graphControllers.get(gc)?.refreshTheme?.();
      break;
    }
  }
});
graphThemeObserver.observe(document.documentElement, { attributes: true, attributeFilter: ["saved-theme"] });

const GRAPH_CATEGORY_PALETTE = [
  ["it-audit", "IT-Audit", "#3B82F6"],
  ["notes", "Notlar", "#0EA5E9"],
  ["ders-notlari", "Ders Notları", "#6366F1"],
  ["genel-notlar", "Genel Notlar", "#8B5CF6"],
  ["enformatik", "Enformatik", "#14B8A6"],
  ["denemeler", "Denemeler", "#F59E0B"],
  ["makale", "Makale", "#EC4899"],
  ["depo", "Depo / Kavram", "#64748B"],
  ["kaynaklar", "Kaynaklar", "#F97316"],
];
const GRAPH_OTHER_COLOR = "#94A3B8";
const GRAPH_CAT_COLORS = [...GRAPH_CATEGORY_PALETTE.map(p => p[2]), GRAPH_OTHER_COLOR];

function classifyGraphSlug(slug) {
  const s = fastTrAscii(slug);
  for (let i = 0; i < GRAPH_CATEGORY_PALETTE.length; i++) {
    const [key, label, color] = GRAPH_CATEGORY_PALETTE[i];
    if (s.includes(key)) return { idx: i, key, label, color };
  }
  return { idx: GRAPH_CATEGORY_PALETTE.length, key: "other", label: "Diğer", color: GRAPH_OTHER_COLOR };
}

function normalizeGraphSlug(raw) {
  let s = safeDecode(raw || "").normalize("NFC").replace(/\\/g, "/");
  if (basePath && s.startsWith(basePath + "/")) s = s.slice(basePath.length + 1);
  s = s.replace(/^\/+|\/+$/g, "");
  if (!s || s === "index") return "index";
  return s.replace(/\/index$/, "");
}

function getDefaultGlobalGraphScope() {
  const slugNow = normalizeGraphSlug(document.body.dataset.slug || "");
  return slugNow && slugNow !== "index" ? "__current_folder__" : "all";
}

function setLayoutCache(key, entry) {
  if (layoutCache.has(key)) layoutCache.delete(key);
  layoutCache.set(key, entry);
  while (layoutCache.size > LAYOUT_CACHE_MAX) {
    layoutCache.delete(layoutCache.keys().next().value);
  }
}

function getGraphModel() {
  if (graphModelPromise) return graphModelPromise;
  graphModelPromise = fetchContentIndex().then(index => {
    const entries = Object.values(index || {});
    if (!entries.length) {
      graphModelPromise = null;
      return {
        nodesMeta: [],
        bySlug: new Map(),
        bySimple: new Map(),
        folderPrefixes: new Set(),
        allEdges: new Int32Array(0),
        catCounts: new Map(),
        totalCount: 0,
      };
    }
    const n = entries.length;
    const nodesMeta = new Array(n);
    const bySlug = new Map();
    const bySimple = new Map();
    const folderPrefixes = new Set();
    const catCounts = new Map();
    for (let i = 0; i < n; i++) {
      const e = entries[i];
      const slug = e.slug || "";
      const simple = slug === "index" ? "/" : slug.replace(/\/index$/, "");
      const slash = slug.lastIndexOf("/");
      const dir = slash >= 0 ? slug.slice(0, slash) : "";
      if (dir) {
        let p = dir;
        while (p) {
          folderPrefixes.add(p);
          const idx = p.lastIndexOf("/");
          p = idx >= 0 ? p.slice(0, idx) : "";
        }
      }
      const title = e.title || slug;
      const cat = classifyGraphSlug(slug);
      const meta = {
        id: i,
        slug,
        simple,
        dir,
        isIndex: slug.endsWith("/index"),
        title,
        shortLabel: title.length > 22 ? title.slice(0, 21) + "…" : title,
        titleAscii: fastTrAscii(title),
        catIdx: cat.idx,
        catKey: cat.key,
        catColor: cat.color,
        deg: 0,
        baseRadius: 3.8,
        neighbors: [],
        labelW11: 0,
      };
      nodesMeta[i] = meta;
      bySlug.set(slug, meta);
      bySlug.set(normalizeGraphSlug(slug), meta);
      bySimple.set(simple, meta);
      bySimple.set(slug, meta);
      bySimple.set(normalizeGraphSlug(slug), meta);
      catCounts.set(cat.key, (catCounts.get(cat.key) || 0) + 1);
    }
    const seen = new Set();
    const edgePairs = [];
    for (let i = 0; i < n; i++) {
      const links = entries[i].links;
      if (!links || !links.length) continue;
      for (let k = 0; k < links.length; k++) {
        const rawLink = links[k];
        const target = bySimple.get(rawLink) || bySimple.get(normalizeGraphSlug(rawLink));
        if (!target || target.id === i) continue;
        const u = i < target.id ? i : target.id;
        const v = i < target.id ? target.id : i;
        const pk = u * n + v;
        if (seen.has(pk)) continue;
        seen.add(pk);
        edgePairs.push(u, v);
        nodesMeta[u].neighbors.push(v);
        nodesMeta[v].neighbors.push(u);
      }
    }
    for (let i = 0; i < n; i++) {
      const m = nodesMeta[i];
      m.deg = m.neighbors.length;
      m.baseRadius = Math.min(9.5, 3.8 + Math.sqrt(m.deg) * 1.15);
    }
    return {
      nodesMeta,
      bySlug,
      bySimple,
      folderPrefixes,
      allEdges: Int32Array.from(edgePairs),
      catCounts,
      totalCount: n,
    };
  }).catch(() => {
    graphModelPromise = null;
    return {
      nodesMeta: [],
      bySlug: new Map(),
      bySimple: new Map(),
      folderPrefixes: new Set(),
      allEdges: new Int32Array(0),
      catCounts: new Map(),
      totalCount: 0,
    };
  });
  return graphModelPromise;
}

function renderForceGraph(canvas, mode, scopeOverride = null) {
  if (!canvas) return;
  const gen = (canvas.__noesisGraphGen = (canvas.__noesisGraphGen || 0) + 1);
  const prev = graphControllers.get(canvas);
  if (prev) prev.stop();
  let stopped = false;
  let rafId = 0;
  let resizeRafId = 0;
  let resizeObs = null;
  let controller = null;

  const stopImpl = () => {
    if (stopped) return;
    stopped = true;
    if (rafId) { cancelAnimationFrame(rafId); rafId = 0; }
    if (resizeRafId) { cancelAnimationFrame(resizeRafId); resizeRafId = 0; }
    resizeObs?.disconnect();
    resizeObs = null;
    canvas.onpointermove = null;
    canvas.onpointerdown = null;
    canvas.onpointerup = null;
    canvas.onpointerleave = null;
    canvas.onpointerenter = null;
    canvas.onwheel = null;
    if (mode === "global") {
      canvas.width = 1;
      canvas.height = 1;
    }
    if (graphControllers.get(canvas) === controller) graphControllers.delete(canvas);
  };

  controller = {
    stop: stopImpl,
    reset: () => {},
    zoomIn: () => {},
    zoomOut: () => {},
    setFilter: () => {},
    refreshTheme: () => {},
  };
  graphControllers.set(canvas, controller);

  getGraphModel().then(model => {
    if (stopped || canvas.__noesisGraphGen !== gen) return;
    if (mode === "global") {
      const hostDlg = canvas.closest("dialog");
      if (hostDlg && !hostDlg.open) {
        stopImpl();
        return;
      }
    }
    const { nodesMeta, bySlug, bySimple, folderPrefixes, allEdges, totalCount } = model;
    if (!totalCount) return;

    const rawCurSlug = document.body.dataset.slug || "";
    const normCurSlug = normalizeGraphSlug(rawCurSlug);
    const curSlug = rawCurSlug.replace(/\/index$/, "");
    const effectiveScope = mode === "global" ? (scopeOverride || "all") : "local";
    if (mode === "global") {
      renderGlobalGraphControls(canvas, model, effectiveScope);
    }

    const visited = getVisitedSet();

    const activeSet = new Set();
    let folderRoot = null;
    const rootMeta = bySimple.get(curSlug) || bySlug.get(rawCurSlug) || bySimple.get(rawCurSlug) || bySimple.get(normCurSlug) || null;
    if (mode === "local") {
      if (rootMeta && !rootMeta.isIndex) {
        activeSet.add(rootMeta.id);
        const nb = rootMeta.neighbors;
        for (let i = 0; i < nb.length; i++) activeSet.add(nb[i]);
      }
      if (activeSet.size <= 1 && curSlug && curSlug !== "index") {
        const prefix = `${curSlug}/`;
        const folderIds = [];
        for (let i = 0; i < totalCount; i++) {
          const m = nodesMeta[i];
          if (!m.isIndex && m.slug.startsWith(prefix)) {
            activeSet.add(i);
            folderIds.push(i);
          }
        }
        if (folderIds.length > 0 && folderIds.length < 4) {
          for (let i = 0; i < folderIds.length; i++) {
            const nb = nodesMeta[folderIds[i]].neighbors;
            for (let j = 0; j < nb.length; j++) {
              const nid = nb[j];
              if (!nodesMeta[nid].isIndex && activeSet.size < 16) activeSet.add(nid);
            }
          }
        }
        if (folderIds.length > 0) folderRoot = curSlug;
      }
      if (activeSet.size === 0 && rootMeta) activeSet.add(rootMeta.id);
      if (activeSet.size === 0) {
        const lim = Math.min(12, totalCount);
        for (let i = 0; i < lim; i++) activeSet.add(i);
      }
    } else if (effectiveScope !== "all") {
      if (effectiveScope === "__current_folder__") {
        const isFolderSlug = curSlug && curSlug !== "index" && folderPrefixes.has(curSlug);
        const slash = curSlug.lastIndexOf("/");
        const dir = isFolderSlug ? curSlug : (slash >= 0 ? curSlug.slice(0, slash) : curSlug);
        const prefix = dir && dir !== "index" ? `${dir}/` : "";
        for (let i = 0; i < totalCount; i++) {
          const m = nodesMeta[i];
          if (!m.isIndex && (!prefix || m.slug.startsWith(prefix))) activeSet.add(i);
        }
        if (rootMeta) {
          activeSet.add(rootMeta.id);
          const nb = rootMeta.neighbors;
          for (let i = 0; i < nb.length; i++) activeSet.add(nb[i]);
        }
      } else {
        for (let i = 0; i < totalCount; i++) {
          if (nodesMeta[i].catKey === effectiveScope) activeSet.add(i);
        }
      }
      if (activeSet.size === 0) {
        for (let i = 0; i < totalCount; i++) activeSet.add(i);
      }
    } else {
      for (let i = 0; i < totalCount; i++) activeSet.add(i);
    }

    const activeIds = Int32Array.from(activeSet);
    activeIds.sort((a, b) => {
      const ma = nodesMeta[a];
      const mb = nodesMeta[b];
      if (ma.catIdx !== mb.catIdx) return ma.catIdx - mb.catIdx;
      return mb.deg - ma.deg;
    });

    const n = activeIds.length;
    const globalToLocal = new Int32Array(totalCount);
    globalToLocal.fill(-1);
    const activeMetas = new Array(n);
    const radii = new Float32Array(n);
    const catIdxArr = new Int16Array(n);
    const isVisArr = new Uint8Array(n);
    let curIdx = -1;
    const curTargetId = folderRoot ? -1 : (rootMeta ? rootMeta.id : -1);

    for (let i = 0; i < n; i++) {
      const gid = activeIds[i];
      const m = nodesMeta[gid];
      globalToLocal[gid] = i;
      activeMetas[i] = m;
      const isCur = gid === curTargetId;
      if (isCur) curIdx = i;
      radii[i] = isCur ? 7.5 : m.baseRadius;
      catIdxArr[i] = m.catIdx;
      isVisArr[i] = visited.has(m.slug) ? 1 : 0;
    }

    const localAdj = new Array(n);
    for (let i = 0; i < n; i++) localAdj[i] = [];
    const edgePairs = [];
    for (let i = 0; i < allEdges.length; i += 2) {
      const lu = globalToLocal[allEdges[i]];
      if (lu === -1) continue;
      const lv = globalToLocal[allEdges[i + 1]];
      if (lv === -1) continue;
      edgePairs.push(lu, lv);
      localAdj[lu].push(lv);
      localAdj[lv].push(lu);
    }
    const edges = Int32Array.from(edgePairs);
    const edgeCount = edges.length >> 1;

    const bucketCount = mode === "global" ? GRAPH_CAT_COLORS.length : 2;
    const colorBuckets = new Array(bucketCount);
    for (let b = 0; b < bucketCount; b++) colorBuckets[b] = [];
    const dimmedList = [];
    const matchMask = new Uint8Array(n);
    const neighborMask = new Uint8Array(n);

    const labelOrder = new Int32Array(n);
    for (let i = 0; i < n; i++) labelOrder[i] = i;
    labelOrder.sort((a, b) => {
      const ca = a === curIdx ? 1 : 0;
      const cb = b === curIdx ? 1 : 0;
      if (ca !== cb) return cb - ca;
      return activeMetas[b].deg - activeMetas[a].deg;
    });

    const host = canvas.parentElement || canvas;
    const dpr = Math.min(window.devicePixelRatio || 1, mode === "global" ? 1.75 : 2);
    let w = 0;
    let h = 0;
    let canvasRect = null;
    const syncCanvasSize = () => {
      const r = host.getBoundingClientRect();
      if (r.width < 40 || r.height < 40) return false;
      const nw = Math.round(r.width);
      const nh = Math.round(r.height);
      const targetW = Math.round(nw * dpr);
      const targetH = Math.round(nh * dpr);
      if (nw !== w || nh !== h || canvas.width !== targetW || canvas.height !== targetH) {
        w = nw;
        h = nh;
        canvas.width = targetW;
        canvas.height = targetH;
        canvasRect = canvas.getBoundingClientRect();
        return true;
      }
      return false;
    };
    if (!syncCanvasSize()) {
      const r = host.getBoundingClientRect();
      w = Math.max(220, Math.round(r.width || 240));
      h = Math.max(200, Math.round(r.height || 236));
      canvas.width = Math.round(w * dpr);
      canvas.height = Math.round(h * dpr);
      canvasRect = canvas.getBoundingClientRect();
    }
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    const xs = new Float32Array(n);
    const ys = new Float32Array(n);
    const cacheKey = `${mode}:${effectiveScope}:${curSlug}`;
    const cached = layoutCache.get(cacheKey);
    let cacheHit = false;
    if (cached && cached.ids.length === n) {
      cacheHit = true;
      for (let i = 0; i < n; i++) {
        if (cached.ids[i] !== activeIds[i]) { cacheHit = false; break; }
      }
    }

    if (cacheHit) {
      xs.set(cached.xs);
      ys.set(cached.ys);
    } else {
      const vxs = new Float32Array(n);
      const vys = new Float32Array(n);
      const spread = Math.max(140, Math.sqrt(n) * (mode === "local" ? 34 : 42));
      const invN = 1 / Math.max(1, n);
      if (mode === "global" && n > 24) {
        const catTotal = new Int32Array(GRAPH_CAT_COLORS.length);
        const catSeen = new Int32Array(GRAPH_CAT_COLORS.length);
        const catStartAngle = new Float64Array(GRAPH_CAT_COLORS.length);
        const catSpanAngle = new Float64Array(GRAPH_CAT_COLORS.length);
        for (let i = 0; i < n; i++) catTotal[catIdxArr[i]]++;
        let cursor = -Math.PI * 0.5;
        for (let c = 0; c < GRAPH_CAT_COLORS.length; c++) {
          catStartAngle[c] = cursor;
          const span = (catTotal[c] / n) * Math.PI * 2;
          catSpanAngle[c] = span;
          cursor += span;
        }
        for (let i = 0; i < n; i++) {
          const c = catIdxArr[i];
          const k = catSeen[c]++;
          const cnt = Math.max(1, catTotal[c]);
          const frac = (k + 0.5) / cnt;
          const angle = catStartAngle[c] + (((k * 2.399963229728653) % 1) * 0.86 + 0.07) * catSpanAngle[c];
          const rad = spread * (0.14 + 0.86 * Math.sqrt(frac));
          xs[i] = Math.cos(angle) * rad;
          ys[i] = Math.sin(angle) * rad;
        }
      } else {
        for (let i = 0; i < n; i++) {
          if (mode === "local" && i === curIdx) {
            xs[i] = 0;
            ys[i] = 0;
            continue;
          }
          const golden = i * 2.399963229728653;
          const rad = spread * Math.sqrt((i + 1) * invN);
          xs[i] = Math.cos(golden) * rad;
          ys[i] = Math.sin(golden) * rad;
        }
      }

      const maxTicks = n <= 80 ? 55 : (n <= 400 ? 36 : 28);
      const grav = mode === "local" ? 0.028 : 0.006;
      const idealDist = 56;
      const repStrength = mode === "local" ? 1850 : 1100;
      const springKBase = mode === "local" ? 0.028 : 0.02;
      const maxSpeedSqCap = 24 * 24;
      const useGrid = n > 80;
      const gridDim = 64;
      const gridHalf = 32;
      const invCell = 1 / 52;
      const maxR2 = 64 * 64;
      const head = useGrid ? new Int32Array(4096) : null;
      const next = useGrid ? new Int32Array(n) : null;

      const applyPair = (a, b, alpha) => {
        let dx = xs[a] - xs[b];
        let dy = ys[a] - ys[b];
        if (dx === 0 && dy === 0) { dx = 0.05; dy = -0.05; }
        const d2 = dx * dx + dy * dy;
        if (useGrid && d2 > maxR2) return;
        const f = (repStrength / (d2 + 80)) * alpha * 0.045;
        const fx = dx * f;
        const fy = dy * f;
        vxs[a] += fx;
        vys[a] += fy;
        vxs[b] -= fx;
        vys[b] -= fy;
      };

      for (let t = 0; t < maxTicks; t++) {
        const alpha = 1 - (t / maxTicks) * 0.88;
        const gAlpha = grav * alpha;
        for (let i = 0; i < n; i++) {
          vxs[i] -= xs[i] * gAlpha;
          vys[i] -= ys[i] * gAlpha;
        }
        if (!useGrid) {
          for (let i = 0; i < n; i++) {
            for (let j = i + 1; j < n; j++) {
              applyPair(i, j, alpha);
            }
          }
        } else {
          head.fill(-1);
          for (let i = 0; i < n; i++) {
            let gx = Math.floor(xs[i] * invCell) + gridHalf;
            let gy = Math.floor(ys[i] * invCell) + gridHalf;
            if (gx < 0) gx = 0; else if (gx > 63) gx = 63;
            if (gy < 0) gy = 0; else if (gy > 63) gy = 63;
            const cell = (gy << 6) | gx;
            next[i] = head[cell];
            head[cell] = i;
          }
          for (let gy = 0; gy < gridDim; gy++) {
            const row = gy << 6;
            const hasDown = gy < 63;
            const nextRow = (gy + 1) << 6;
            for (let gx = 0; gx < gridDim; gx++) {
              let a = head[row | gx];
              if (a === -1) continue;
              while (a !== -1) {
                let b = next[a];
                while (b !== -1) {
                  applyPair(a, b, alpha);
                  b = next[b];
                }
                if (gx < 63) {
                  let c = head[row | (gx + 1)];
                  while (c !== -1) { applyPair(a, c, alpha); c = next[c]; }
                }
                if (hasDown) {
                  if (gx > 0) {
                    let c = head[nextRow | (gx - 1)];
                    while (c !== -1) { applyPair(a, c, alpha); c = next[c]; }
                  }
                  let c = head[nextRow | gx];
                  while (c !== -1) { applyPair(a, c, alpha); c = next[c]; }
                  if (gx < 63) {
                    c = head[nextRow | (gx + 1)];
                    while (c !== -1) { applyPair(a, c, alpha); c = next[c]; }
                  }
                }
                a = next[a];
              }
            }
          }
        }
        const springK = springKBase * alpha;
        for (let e = 0; e < edges.length; e += 2) {
          const a = edges[e];
          const b = edges[e + 1];
          const dx = xs[b] - xs[a];
          const dy = ys[b] - ys[a];
          const d = Math.sqrt(dx * dx + dy * dy) || 1;
          const f = ((d - idealDist) / d) * springK;
          const fx = dx * f;
          const fy = dy * f;
          vxs[a] += fx;
          vys[a] += fy;
          vxs[b] -= fx;
          vys[b] -= fy;
        }
        let maxSpeedSq = 0;
        for (let i = 0; i < n; i++) {
          if (mode === "local" && i === curIdx) {
            xs[i] = 0; ys[i] = 0; vxs[i] = 0; vys[i] = 0;
            continue;
          }
          let vx = vxs[i] * 0.76;
          let vy = vys[i] * 0.76;
          let spSq = vx * vx + vy * vy;
          if (spSq > maxSpeedSqCap) {
            const s = 24 / Math.sqrt(spSq);
            vx *= s;
            vy *= s;
            spSq = maxSpeedSqCap;
          }
          vxs[i] = vx;
          vys[i] = vy;
          xs[i] += vx;
          ys[i] += vy;
          if (spSq > maxSpeedSq) maxSpeedSq = spSq;
        }
        if (t >= 4 && maxSpeedSq < 0.03) break;
      }

      setLayoutCache(cacheKey, {
        ids: activeIds.slice(),
        xs: xs.slice(),
        ys: ys.slice(),
      });
    }

    let scale = 1;
    let tx = 0;
    let ty = 0;
    let hoveredIdx = -1;
    let dragIdx = -1;
    let panning = false;
    let userTransformed = false;
    let panX = 0;
    let panY = 0;
    let downTime = 0;
    let downX = 0;
    let downY = 0;
    let filterQuery = "";
    let hasFilter = false;
    let seenThemeEpoch = -1;
    let themeColors = getGraphThemeColors();
    let dotPattern = null;
    const patternMatrix = typeof DOMMatrix === "function" ? new DOMMatrix() : null;

    function ensureTheme() {
      if (seenThemeEpoch === graphThemeEpoch) return;
      seenThemeEpoch = graphThemeEpoch;
      themeColors = getGraphThemeColors();
      const tile = getDotTileCanvas(themeColors.colMuted, dpr);
      dotPattern = ctx.createPattern(tile, "repeat");
    }

    function setHoverIdx(idx) {
      if (idx === hoveredIdx) return;
      if (hoveredIdx !== -1) {
        neighborMask[hoveredIdx] = 0;
        const oldNb = localAdj[hoveredIdx];
        for (let i = 0; i < oldNb.length; i++) neighborMask[oldNb[i]] = 0;
      }
      hoveredIdx = idx;
      if (hoveredIdx !== -1) {
        neighborMask[hoveredIdx] = 1;
        const newNb = localAdj[hoveredIdx];
        for (let i = 0; i < newNb.length; i++) neighborMask[newNb[i]] = 1;
      }
      canvas.style.cursor = hoveredIdx !== -1 ? "pointer" : "grab";
    }

    function scheduleDraw() {
      if (stopped || rafId) return;
      rafId = requestAnimationFrame(() => {
        rafId = 0;
        if (!stopped) draw();
      });
    }

    function fitView() {
      if (!n) return;
      let minX = Infinity;
      let maxX = -Infinity;
      let minY = Infinity;
      let maxY = -Infinity;
      for (let i = 0; i < n; i++) {
        const r = radii[i];
        const lx = xs[i] - r;
        const rx = xs[i] + r;
        const ty0 = ys[i] - r;
        const by0 = ys[i] + r;
        if (lx < minX) minX = lx;
        if (rx > maxX) maxX = rx;
        if (ty0 < minY) minY = ty0;
        if (by0 > maxY) maxY = by0;
      }
      const pad = 28;
      const bw = Math.max(40, maxX - minX);
      const bh = Math.max(40, maxY - minY);
      const s = Math.min(mode === "local" ? 1.25 : 1.0, (w - pad * 2) / bw, (h - pad * 2) / bh);
      scale = Math.max(0.18, Math.min(2.2, s));
      tx = w * 0.5 - ((minX + maxX) * 0.5) * scale;
      ty = h * 0.5 - ((minY + maxY) * 0.5) * scale;
      userTransformed = false;
      draw();
    }

    function zoomBy(factor) {
      const mx = w * 0.5;
      const my = h * 0.5;
      const nextScale = Math.min(5, Math.max(0.18, scale * factor));
      tx = mx - ((mx - tx) / scale) * nextScale;
      ty = my - ((my - ty) / scale) * nextScale;
      scale = nextScale;
      userTransformed = true;
      scheduleDraw();
    }

    function draw() {
      ensureTheme();
      const { colPrimary, colAccent, colMuted, colInk, colSurface, colRim, colHalo } = themeColors;

      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, w, h);

      if (dotPattern) {
        if (patternMatrix && typeof dotPattern.setTransform === "function") {
          patternMatrix.a = 1 / dpr;
          patternMatrix.b = 0;
          patternMatrix.c = 0;
          patternMatrix.d = 1 / dpr;
          patternMatrix.e = ((tx % 24) + 24) % 24 - 12;
          patternMatrix.f = ((ty % 24) + 24) % 24 - 12;
          dotPattern.setTransform(patternMatrix);
        }
        ctx.fillStyle = dotPattern;
        ctx.fillRect(0, 0, w, h);
      }

      ctx.translate(tx, ty);
      ctx.scale(scale, scale);

      const invScale = 1 / scale;
      const cullPad = 48 * invScale;
      const viewMinX = -tx * invScale - cullPad;
      const viewMaxX = (w - tx) * invScale + cullPad;
      const viewMinY = -ty * invScale - cullPad;
      const viewMaxY = (h - ty) * invScale + cullPad;
      const focusIdx = hoveredIdx;
      const hasFocus = focusIdx !== -1;
      const skipDimEdges = n > 600 && scale < 0.55 && panning;

      if (edgeCount > 0) {
        const hasDim = hasFocus || hasFilter;
        if (hasDim && !skipDimEdges) {
          ctx.beginPath();
          for (let e = 0; e < edges.length; e += 2) {
            const a = edges[e];
            const b = edges[e + 1];
            const ax = xs[a];
            const ay = ys[a];
            const bx = xs[b];
            const by = ys[b];
            if ((ax < viewMinX && bx < viewMinX) || (ax > viewMaxX && bx > viewMaxX) || (ay < viewMinY && by < viewMinY) || (ay > viewMaxY && by > viewMaxY)) continue;
            const hi = hasFocus && (a === focusIdx || b === focusIdx);
            if (hi) continue;
            const dim = hasFocus || (hasFilter && !matchMask[a] && !matchMask[b]);
            if (!dim) continue;
            ctx.moveTo(ax, ay);
            ctx.lineTo(bx, by);
          }
          ctx.strokeStyle = colMuted;
          ctx.globalAlpha = 0.08;
          ctx.lineWidth = invScale;
          ctx.stroke();
        }

        ctx.beginPath();
        for (let e = 0; e < edges.length; e += 2) {
          const a = edges[e];
          const b = edges[e + 1];
          const ax = xs[a];
          const ay = ys[a];
          const bx = xs[b];
          const by = ys[b];
          if ((ax < viewMinX && bx < viewMinX) || (ax > viewMaxX && bx > viewMaxX) || (ay < viewMinY && by < viewMinY) || (ay > viewMaxY && by > viewMaxY)) continue;
          const hi = hasFocus && (a === focusIdx || b === focusIdx);
          if (hi) continue;
          const dim = hasFocus || (hasFilter && !matchMask[a] && !matchMask[b]);
          if (dim) continue;
          ctx.moveTo(ax, ay);
          ctx.lineTo(bx, by);
        }
        ctx.strokeStyle = colMuted;
        ctx.globalAlpha = 0.28;
        ctx.lineWidth = invScale;
        ctx.stroke();

        if (!hasFocus && mode === "global" && curIdx !== -1 && effectiveScope === "__current_folder__") {
          ctx.beginPath();
          for (let e = 0; e < edges.length; e += 2) {
            const a = edges[e];
            const b = edges[e + 1];
            if (a !== curIdx && b !== curIdx) continue;
            ctx.moveTo(xs[a], ys[a]);
            ctx.lineTo(xs[b], ys[b]);
          }
          ctx.strokeStyle = colAccent;
          ctx.globalAlpha = 0.48;
          ctx.lineWidth = 1.4 * invScale;
          ctx.stroke();
        }
        if (hasFocus) {
          ctx.beginPath();
          for (let e = 0; e < edges.length; e += 2) {
            const a = edges[e];
            const b = edges[e + 1];
            if (a !== focusIdx && b !== focusIdx) continue;
            ctx.moveTo(xs[a], ys[a]);
            ctx.lineTo(xs[b], ys[b]);
          }
          ctx.strokeStyle = colAccent;
          ctx.globalAlpha = 0.85;
          ctx.lineWidth = 1.8 * invScale;
          ctx.stroke();
        }
      }

      dimmedList.length = 0;
      for (let b = 0; b < bucketCount; b++) colorBuckets[b].length = 0;
      const drawStrokes = scale >= 0.65 || n <= 120;
      const twoPi = Math.PI * 2;

      for (let i = 0; i < n; i++) {
        const nx = xs[i];
        const ny = ys[i];
        if (nx < viewMinX || nx > viewMaxX || ny < viewMinY || ny > viewMaxY) continue;
        if (i === curIdx || i === hoveredIdx) continue;
        const matched = hasFilter && matchMask[i] === 1;
        if (matched) continue;
        const dimmed = (hasFocus && neighborMask[i] === 0) || hasFilter;
        if (dimmed) {
          dimmedList.push(i);
        } else {
          const bk = mode === "global" ? catIdxArr[i] : isVisArr[i];
          colorBuckets[bk].push(i);
        }
      }

      if (dimmedList.length > 0) {
        ctx.beginPath();
        for (let k = 0; k < dimmedList.length; k++) {
          const i = dimmedList[k];
          const nx = xs[i];
          const ny = ys[i];
          const r = radii[i];
          ctx.moveTo(nx + r, ny);
          ctx.arc(nx, ny, r, 0, twoPi);
        }
        ctx.globalAlpha = 0.16;
        ctx.fillStyle = colMuted;
        ctx.fill();
      }

      ctx.globalAlpha = 1;
      for (let b = 0; b < bucketCount; b++) {
        const list = colorBuckets[b];
        if (!list.length) continue;
        ctx.beginPath();
        for (let k = 0; k < list.length; k++) {
          const i = list[k];
          const nx = xs[i];
          const ny = ys[i];
          const r = radii[i];
          ctx.moveTo(nx + r, ny);
          ctx.arc(nx, ny, r, 0, twoPi);
        }
        ctx.fillStyle = mode === "global" ? GRAPH_CAT_COLORS[b] : (b === 1 ? colAccent : colMuted);
        ctx.fill();
      }

      if (drawStrokes) {
        ctx.beginPath();
        let hasAnyStroke = false;
        for (let b = 0; b < bucketCount; b++) {
          const list = colorBuckets[b];
          for (let k = 0; k < list.length; k++) {
            const i = list[k];
            const nx = xs[i];
            const ny = ys[i];
            const r = radii[i];
            ctx.moveTo(nx + r, ny);
            ctx.arc(nx, ny, r, 0, twoPi);
            hasAnyStroke = true;
          }
        }
        if (hasAnyStroke) {
          ctx.strokeStyle = colSurface;
          ctx.lineWidth = 1.3 * invScale;
          ctx.stroke();
        }
      }

      const drawSpecialNode = i => {
        if (i < 0) return;
        const nx = xs[i];
        const ny = ys[i];
        if (nx < viewMinX || nx > viewMaxX || ny < viewMinY || ny > viewMaxY) return;
        const r = radii[i];
        const isCur = i === curIdx;
        ctx.beginPath();
        ctx.arc(nx, ny, r + 5.5 * invScale, 0, twoPi);
        ctx.fillStyle = colHalo;
        ctx.fill();
        ctx.beginPath();
        ctx.arc(nx, ny, r, 0, twoPi);
        ctx.fillStyle = isCur ? colPrimary : colAccent;
        ctx.fill();
        ctx.strokeStyle = colSurface;
        ctx.lineWidth = (isCur ? 2.2 : 1.3) * invScale;
        ctx.stroke();
      };

      if (hasFilter) {
        for (let i = 0; i < n; i++) {
          if (matchMask[i] === 1 && i !== curIdx && i !== hoveredIdx) drawSpecialNode(i);
        }
      }
      if (curIdx !== -1 && curIdx !== hoveredIdx) drawSpecialNode(curIdx);
      if (hoveredIdx !== -1) drawSpecialNode(hoveredIdx);

      const fontSize = Math.max(8.5, Math.min(12.5, 11 / Math.sqrt(scale)));
      const maxLabels = mode === "local" ? 14 : 36;
      const panMinimalLabels = panning && n > 200;
      const cand = [];
      const seenCand = new Set();
      const pushCand = idx => {
        if (idx < 0 || cand.length >= maxLabels || seenCand.has(idx)) return;
        const nx = xs[idx];
        const ny = ys[idx];
        if (nx < viewMinX || nx > viewMaxX || ny < viewMinY || ny > viewMaxY) return;
        seenCand.add(idx);
        cand.push(idx);
      };

      if (hoveredIdx !== -1) pushCand(hoveredIdx);
      if (curIdx !== -1) pushCand(curIdx);
      if (hasFilter) {
        for (let i = 0; i < n && cand.length < maxLabels; i++) {
          const idx = labelOrder[i];
          if (matchMask[idx] === 1) pushCand(idx);
        }
      }
      if (!panMinimalLabels) {
        if (hasFocus) {
          const nb = localAdj[focusIdx];
          for (let i = 0; i < nb.length && cand.length < maxLabels; i++) pushCand(nb[i]);
        } else if (mode === "global" && curIdx !== -1 && effectiveScope === "__current_folder__") {
          const nb = localAdj[curIdx];
          for (let i = 0; i < nb.length && cand.length < maxLabels; i++) pushCand(nb[i]);
        }
        for (let i = 0; i < n && cand.length < maxLabels; i++) {
          const idx = labelOrder[i];
          if (mode === "local") {
            if (n <= 16) pushCand(idx);
          } else if (scale > 1.35 || activeMetas[idx].deg >= 12) {
            pushCand(idx);
          }
        }
      }

      if (cand.length > 0) {
        let needMeasure = false;
        for (let i = 0; i < cand.length; i++) {
          if (activeMetas[cand[i]].labelW11 <= 0) { needMeasure = true; break; }
        }
        if (needMeasure) {
          ctx.font = '600 11px "Plus Jakarta Sans", sans-serif';
          for (let i = 0; i < cand.length; i++) {
            const m = activeMetas[cand[i]];
            if (m.labelW11 <= 0) m.labelW11 = ctx.measureText(m.shortLabel).width;
          }
        }
        const fontScale = fontSize / 11;
        const px = 6 * invScale;
        const py = 2.5 * invScale;
        const probePadW = 24 * invScale;
        const probePadH = 14 * invScale;
        const placedBoxes = [];
        ctx.font = `600 ${fontSize}px "Plus Jakarta Sans", sans-serif`;
        ctx.textAlign = "center";
        ctx.textBaseline = "middle";
        ctx.lineWidth = 0.8 * invScale;
        for (let i = 0; i < cand.length; i++) {
          const idx = cand[i];
          const m = activeMetas[idx];
          const lx = xs[idx];
          const ly = ys[idx] + radii[idx] + fontSize * 0.95 + 3 * invScale;
          const tw = m.labelW11 * fontScale;
          const pHalfW = (tw + probePadW) * 0.5;
          const pHalfH = (fontSize + probePadH) * 0.5;
          const p0 = lx - pHalfW;
          const p1 = ly - pHalfH;
          const p2 = lx + pHalfW;
          const p3 = ly + pHalfH;
          const force = idx === hoveredIdx || idx === curIdx;
          if (!force) {
            let hit = false;
            for (let j = 0; j < placedBoxes.length; j++) {
              const bx = placedBoxes[j];
              if (!(p2 < bx[0] || p0 > bx[2] || p3 < bx[1] || p1 > bx[3])) { hit = true; break; }
            }
            if (hit) continue;
          }
          const rx = lx - tw * 0.5 - px;
          const ry = ly - fontSize * 0.5 - py;
          const rw = tw + px * 2;
          const rh = fontSize + py * 2;
          const rad = Math.min(6 * invScale, rh * 0.5);
          ctx.beginPath();
          ctx.roundRect(rx, ry, rw, rh, rad);
          ctx.fillStyle = colSurface;
          ctx.fill();
          ctx.strokeStyle = force ? colAccent : colRim;
          ctx.stroke();
          ctx.fillStyle = colInk;
          ctx.fillText(m.shortLabel, lx, ly + 0.4 * invScale);
          placedBoxes.push([rx, ry, rx + rw, ry + rh]);
        }
      }
    }

    function pick(mx, my) {
      const wx = (mx - tx) / scale;
      const wy = (my - ty) / scale;
      const rLimit = 14 / scale;
      let best = -1;
      let bestD2 = rLimit * rLimit;
      for (let i = 0; i < n; i++) {
        const dx = xs[i] - wx;
        const dy = ys[i] - wy;
        const d2 = dx * dx + dy * dy;
        if (d2 < bestD2) {
          best = i;
          bestD2 = d2;
        }
      }
      return best;
    }

    function relaxNeighbors(idx) {
      const nb = localAdj[idx];
      const ideal = 56;
      const ax = xs[idx];
      const ay = ys[idx];
      for (let i = 0; i < nb.length; i++) {
        const j = nb[i];
        const dx = xs[j] - ax;
        const dy = ys[j] - ay;
        const d = Math.sqrt(dx * dx + dy * dy) || 1;
        const pull = (ideal - d) * 0.08;
        xs[j] += (dx / d) * pull;
        ys[j] += (dy / d) * pull;
      }
    }

    function getPointerXY(e) {
      if (!canvasRect) canvasRect = canvas.getBoundingClientRect();
      return [e.clientX - canvasRect.left, e.clientY - canvasRect.top];
    }

    canvas.style.cursor = "grab";
    canvas.onpointerenter = () => {
      canvasRect = canvas.getBoundingClientRect();
    };
    canvas.onpointermove = e => {
      const [mx, my] = getPointerXY(e);
      if (dragIdx !== -1) {
        xs[dragIdx] = (mx - tx) / scale;
        ys[dragIdx] = (my - ty) / scale;
        relaxNeighbors(dragIdx);
        userTransformed = true;
        scheduleDraw();
      } else if (panning) {
        tx += mx - panX;
        ty += my - panY;
        panX = mx;
        panY = my;
        userTransformed = true;
        scheduleDraw();
      } else {
        const nextHover = pick(mx, my);
        if (nextHover !== hoveredIdx) {
          setHoverIdx(nextHover);
          scheduleDraw();
        }
      }
    };
    canvas.onpointerdown = e => {
      canvasRect = canvas.getBoundingClientRect();
      const [mx, my] = getPointerXY(e);
      downTime = Date.now();
      downX = mx;
      downY = my;
      const hit = pick(mx, my);
      if (hit !== -1) {
        dragIdx = hit;
      } else {
        panning = true;
        panX = mx;
        panY = my;
        canvas.style.cursor = "grabbing";
      }
    };
    canvas.onpointerup = e => {
      const [mx, my] = getPointerXY(e);
      const dx = mx - downX;
      const dy = my - downY;
      const movedSq = dx * dx + dy * dy;
      if (dragIdx !== -1 && Date.now() - downTime < 320 && movedSq < 36) {
        const dest = slugUrl(activeMetas[dragIdx].slug);
        document.getElementById("global-graph-dialog")?.close();
        spaNavigate(dest);
      }
      const wasPanning = panning;
      dragIdx = -1;
      panning = false;
      canvas.style.cursor = hoveredIdx !== -1 ? "pointer" : "grab";
      if (wasPanning && n > 200) scheduleDraw();
    };
    canvas.onpointerleave = () => {
      const wasPanning = panning;
      const hadHover = hoveredIdx !== -1;
      setHoverIdx(-1);
      dragIdx = -1;
      panning = false;
      canvas.style.cursor = "grab";
      if (hadHover || (wasPanning && n > 200)) scheduleDraw();
    };
    canvas.onwheel = e => {
      e.preventDefault();
      if (!canvasRect) canvasRect = canvas.getBoundingClientRect();
      const [mx, my] = getPointerXY(e);
      const factor = e.deltaY < 0 ? 1.14 : 0.88;
      const nextScale = Math.min(5, Math.max(0.18, scale * factor));
      tx = mx - ((mx - tx) / scale) * nextScale;
      ty = my - ((my - ty) / scale) * nextScale;
      scale = nextScale;
      userTransformed = true;
      scheduleDraw();
    };

    controller.reset = fitView;
    controller.zoomIn = () => zoomBy(1.25);
    controller.zoomOut = () => zoomBy(0.8);
    controller.refreshTheme = () => scheduleDraw();
    controller.setFilter = q => {
      filterQuery = fastTrAscii((q || "").trim());
      hasFilter = filterQuery.length > 0;
      let firstHit = -1;
      for (let i = 0; i < n; i++) {
        const matched = hasFilter && activeMetas[i].titleAscii.includes(filterQuery);
        matchMask[i] = matched ? 1 : 0;
        if (matched && firstHit === -1) firstHit = i;
      }
      if (firstHit !== -1) {
        scale = Math.max(scale, 1.4);
        tx = w * 0.5 - xs[firstHit] * scale;
        ty = h * 0.5 - ys[firstHit] * scale;
        userTransformed = true;
      }
      scheduleDraw();
    };

    if (typeof ResizeObserver === "function") {
      resizeObs = new ResizeObserver(() => {
        if (stopped || resizeRafId) return;
        resizeRafId = requestAnimationFrame(() => {
          resizeRafId = 0;
          if (stopped) return;
          if (syncCanvasSize()) {
            if (!userTransformed) fitView();
            else scheduleDraw();
          } else {
            canvasRect = canvas.getBoundingClientRect();
          }
        });
      });
      resizeObs.observe(host);
    }

    if (mode === "local") {
      const resetBtn = document.getElementById("local-graph-reset");
      const zIn = document.getElementById("local-graph-zoom-in");
      const zOut = document.getElementById("local-graph-zoom-out");
      if (resetBtn) resetBtn.onclick = () => controller.reset();
      if (zIn) zIn.onclick = () => controller.zoomIn();
      if (zOut) zOut.onclick = () => controller.zoomOut();
    } else {
      const fInput = document.getElementById("global-graph-filter");
      if (fInput) { fInput.value = ""; fInput.oninput = e => controller.setFilter(e.target.value); }
      const zIn = document.getElementById("global-graph-zoom-in");
      const zOut = document.getElementById("global-graph-zoom-out");
      const zRes = document.getElementById("global-graph-reset");
      if (zIn) zIn.onclick = () => controller.zoomIn();
      if (zOut) zOut.onclick = () => controller.zoomOut();
      if (zRes) zRes.onclick = () => controller.reset();
    }

    fitView();
  });
}

const THEMES = [
  ["liquid-light", "Liquid Açık", "#EFF5FB", "#15589E"],
  ["liquid-dark", "Liquid Koyu", "#0D1B2D", "#8AC0FF"],
  ["light", "Klasik Açık", "#FFFFFF", "#1D4ED8"],
  ["dark", "Klasik Koyu", "#0F172A", "#93C5FD"],
  ["linen-light", "Keten", "#F7F3EB", "#3F5747"],
  ["olive-light", "Fıstık Açık", "#C4DCC1", "#82A370"],
  ["library-light", "Kütüphane", "#F3E9D7", "#9A3412"],
  ["nord-light", "Nord", "#ECEFF4", "#3E5D84"],
  ["amoled", "AMOLED Siyah", "#000000", "#8AB4F8"],
  ["carbon-black", "Karbon Siyah", "#111318", "#D4D4D8"],
  ["midnight-ink", "Gece Mürekkebi", "#131B2E", "#8FB4FF"],
  ["espresso-night", "Gece Sepyası", "#1D1712", "#E0A96D"],
  ["deep-sea", "Okyanus", "#06213B", "#38BDF8"],
  ["plum-dusk", "Mürdüm", "#1E1623", "#E2A4B9"],
];
const OFFLINE_FONT_MAP = {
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
const OFFLINE_FONT_LABELS = {
  "system-sans": "Sistem Sans (Varsayılan)",
  "open-sans": "Humanist Sans (Open Sans)",
  "montserrat": "Geometrik Sans (Montserrat)",
  "liberation-sans": "Klasik Sans (Arial)",
  "dejavu-sans": "Geniş Okunaklı (Disleksi)",
  "bookerly": "Kitap Serif (Bookerly)",
  "noto-serif": "Modern Serif (Noto / Georgia)",
  "liberation-serif": "Klasik Serif (Times)",
  "dejavu-serif": "Geniş Serif (Bookman)",
  "jetbrains-mono": "Eş Aralıklı (Mono)",
};
const FONTS = [
  "Plus Jakarta Sans", "Inter", "Source Sans 3", "Lexend", "Lora", "Literata",
  "Poppins", "Lato", "Roboto", "Open Sans", "Quicksand", "Montserrat",
  "Merriweather", "Atkinson Hyperlegible",
];
const EXTRA_OFFLINE_KEYS = [
  "system-sans", "liberation-sans", "dejavu-sans", "bookerly",
  "noto-serif", "liberation-serif", "dejavu-serif", "jetbrains-mono",
];
const FONT_OPTIONS = [
  ...FONTS.map(name => ({ value: name, label: name })),
  ...EXTRA_OFFLINE_KEYS.map(key => ({ value: key, label: OFFLINE_FONT_LABELS[key] || key })),
];
const FONT_SCOPES = [
  { scope: "center", key: "noesis-font-size", cssVar: "--base-font-size", min: 13, max: 22, def: 16, label: "Orta Alan (Notlar)", inputId: "set-size", badgeId: "typo-size-badge", decId: "font-dec", incId: "font-inc" },
  { scope: "left", key: "noesis-left-font-size", cssVar: "--left-font-size", min: 11, max: 19, def: 14, label: "Sol Panel (Gezgin)", inputId: "set-left-size", badgeId: "typo-left-size-badge", decId: "left-font-dec", incId: "left-font-inc" },
  { scope: "right", key: "noesis-right-font-size", cssVar: "--right-font-size", min: 11, max: 19, def: 13, label: "Sağ Panel (Grafik & İçindekiler)", inputId: "set-right-size", badgeId: "typo-right-size-badge", decId: "right-font-dec", incId: "right-font-inc" },
];

let themeSwitchRaf = 0;
let themeMermaidTimer = 0;

function applyThemeChoice(id) {
  localStorage.setItem("noesis-theme", id);
  const root = document.documentElement;
  if (root.getAttribute("saved-theme") === id) return;
  root.classList.add("theme-switching");
  root.setAttribute("saved-theme", id);
  const metaTheme = document.querySelector('meta[name="theme-color"]');
  if (metaTheme && THEME_META_COLORS[id]) metaTheme.setAttribute("content", THEME_META_COLORS[id]);
  renderThemeCanvas();
  cancelAnimationFrame(themeSwitchRaf);
  themeSwitchRaf = requestAnimationFrame(() => {
    themeSwitchRaf = requestAnimationFrame(() => {
      root.classList.remove("theme-switching");
    });
  });
  clearTimeout(themeMermaidTimer);
  themeMermaidTimer = setTimeout(() => {
    reRenderMermaidForTheme();
  }, 80);
}

function updateRangeFill(rangeEl) {
  if (!rangeEl) return;
  const min = Number(rangeEl.min) || 13;
  const max = Number(rangeEl.max) || 22;
  const val = Number(rangeEl.value) || 16;
  const pct = ((val - min) / (max - min)) * 100;
  rangeEl.style.background = `linear-gradient(90deg, var(--navy-gloss) ${pct}%, var(--divider) ${pct}%)`;
}

function applyScopedFontSize(scopeCfg, px) {
  const numeric = Number.isFinite(px) ? px : scopeCfg.def;
  const clamped = Math.min(scopeCfg.max, Math.max(scopeCfg.min, Math.round(numeric)));
  const v = `${clamped}px`;
  localStorage.setItem(scopeCfg.key, v);
  document.documentElement.style.setProperty(scopeCfg.cssVar, v);
  const badge = document.getElementById(scopeCfg.badgeId);
  if (badge) badge.textContent = `${clamped} pt`;
  const slider = document.getElementById(scopeCfg.inputId);
  if (slider) {
    slider.value = String(clamped);
    updateRangeFill(slider);
  }
}

function applyFontSize(px) {
  applyScopedFontSize(FONT_SCOPES[0], px);
}

function applyFontFamilyChoice(f) {
  const badge = document.getElementById("typo-font-badge");
  const lower = String(f || "").toLowerCase();
  const offlineKey = Object.keys(OFFLINE_FONT_MAP).find(k => k.toLowerCase() === lower);
  if (offlineKey) {
    document.documentElement.style.setProperty("--font-sans", OFFLINE_FONT_MAP[offlineKey]);
    if (badge) badge.textContent = OFFLINE_FONT_LABELS[offlineKey] || offlineKey;
  } else {
    const clean = f || "Plus Jakarta Sans";
    document.documentElement.style.setProperty("--font-sans", `"${clean}", "Plus Jakarta Sans", sans-serif`);
    if (badge) badge.textContent = clean;
    if (clean !== "Plus Jakarta Sans") {
      let link = document.getElementById("dynamic-google-font");
      if (!link) { link = document.createElement("link"); link.id = "dynamic-google-font"; link.rel = "stylesheet"; document.head.appendChild(link); }
      link.href = `https://fonts.googleapis.com/css2?family=${encodeURIComponent(clean)}:wght@400;500;600;700&display=swap`;
    }
  }
}

window.addEventListener("storage", e => {
  if (!e.key) return;
  const scopeCfg = FONT_SCOPES.find(s => s.key === e.key);
  if (scopeCfg && e.newValue) {
    const parsed = parseInt(e.newValue, 10);
    if (Number.isFinite(parsed)) {
      const clamped = Math.min(scopeCfg.max, Math.max(scopeCfg.min, parsed));
      document.documentElement.style.setProperty(scopeCfg.cssVar, `${clamped}px`);
      const badge = document.getElementById(scopeCfg.badgeId);
      if (badge) badge.textContent = `${clamped} pt`;
      const slider = document.getElementById(scopeCfg.inputId);
      if (slider) { slider.value = String(clamped); updateRangeFill(slider); }
    }
  } else if (e.key === "noesis-font-family" && e.newValue) {
    applyFontFamilyChoice(e.newValue);
  } else if (e.key === "noesis-theme" && e.newValue) {
    document.documentElement.setAttribute("saved-theme", e.newValue);
    renderThemeCanvas();
  }
});

let activePickerCleanup = null;
function closeActivePicker() {
  if (activePickerCleanup) {
    activePickerCleanup();
    activePickerCleanup = null;
  }
}

function mountLiquidPicker(slot, { title, options, value, compact = false, onChange }) {
  if (!slot) return;
  const selected = options.find(o => o.value === value) || options[0] || { value: "", label: "Seçin" };
  slot.innerHTML = "";
  const anchor = document.createElement("div");
  anchor.className = "cj-mm-picker-anchor";
  const trigger = document.createElement("button");
  trigger.type = "button";
  trigger.className = "cj-mm-picker-trigger" + (compact ? " is-compact" : "");
  trigger.setAttribute("aria-haspopup", "listbox");
  trigger.setAttribute("aria-expanded", "false");
  trigger.innerHTML = `<span>${escapeHtmlStr(selected.label)}</span><svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m6 9 6 6 6-6"/></svg>`;
  trigger.addEventListener("click", e => {
    e.stopPropagation();
    const isSame = trigger.getAttribute("aria-expanded") === "true";
    closeActivePicker();
    if (isSame) return;
    trigger.setAttribute("aria-expanded", "true");
    const isSheet = window.innerWidth < 1024;
    const backdrop = document.createElement("div");
    backdrop.className = "cj-mm-picker-backdrop" + (isSheet ? "" : " is-transparent");
    const panel = document.createElement("div");
    panel.className = isSheet ? "cj-mm-picker-sheet" : "cj-mm-picker-dropdown";
    panel.setAttribute("role", "listbox");
    panel.setAttribute("aria-label", title || "Seçim");
    if (isSheet) {
      const grip = document.createElement("div");
      grip.className = "cj-mm-picker-sheet-grip";
      const head = document.createElement("div");
      head.className = "cj-mm-picker-sheet-head";
      head.innerHTML = `<h3 class="cj-mm-picker-sheet-title">${escapeHtmlStr(title || "Seçim")}</h3><button type="button" class="icon-orb small" aria-label="Kapat"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg></button>`;
      head.querySelector("button").onclick = () => closeActivePicker();
      panel.append(grip, head);
    }
    for (const opt of options) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.role = "option";
      const isActive = opt.value === value;
      btn.className = "cj-mm-picker-option" + (isActive ? " is-active" : "");
      btn.setAttribute("aria-selected", isActive ? "true" : "false");
      btn.innerHTML = `<span>${escapeHtmlStr(opt.label)}</span>${isActive ? `<span class="cj-mm-picker-check" aria-hidden="true"><svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg></span>` : ""}`;
      btn.onclick = () => {
        closeActivePicker();
        onChange?.(opt.value);
      };
      panel.appendChild(btn);
    }
    const hostParent = slot.closest("dialog") || document.body;
    hostParent.append(backdrop, panel);
    if (!isSheet) {
      const r = trigger.getBoundingClientRect();
      const maxW = Math.max(180, window.innerWidth - 24);
      const pw = Math.min(Math.max(r.width, 230), maxW);
      panel.style.width = `${Math.round(pw)}px`;
      let left = Math.min(r.left, window.innerWidth - pw - 12);
      if (left < 12) left = 12;
      const spaceBelow = Math.max(0, window.innerHeight - r.bottom - 20);
      const spaceAbove = Math.max(0, r.top - 20);
      const openAbove = spaceBelow < 220 && spaceAbove > spaceBelow;
      const maxH = Math.max(140, Math.min(340, openAbove ? spaceAbove : spaceBelow));
      panel.style.maxHeight = `${Math.round(maxH)}px`;
      const ph = Math.min(panel.scrollHeight || 260, maxH);
      let top = openAbove ? r.top - ph - 8 : r.bottom + 8;
      if (top + ph > window.innerHeight - 12) top = window.innerHeight - ph - 12;
      if (top < 12) top = 12;
      panel.style.left = `${Math.round(left)}px`;
      panel.style.top = `${Math.round(top)}px`;
    }
    const onKey = ev => { if (ev.key === "Escape") { ev.preventDefault(); ev.stopPropagation(); closeActivePicker(); } };
    const onResize = () => closeActivePicker();
    backdrop.onclick = () => closeActivePicker();
    window.addEventListener("keydown", onKey, true);
    window.addEventListener("resize", onResize, { passive: true });
    activePickerCleanup = () => {
      trigger.setAttribute("aria-expanded", "false");
      backdrop.remove();
      panel.remove();
      window.removeEventListener("keydown", onKey, true);
      window.removeEventListener("resize", onResize);
    };
  });
  anchor.appendChild(trigger);
  slot.appendChild(anchor);
}

function renderGlobalGraphControls(canvas, model, activeScope) {
  const scopeSlot = document.getElementById("global-graph-scope-slot");
  const legendBar = document.getElementById("global-graph-legend");
  const counts = model.catCounts;
  const totalCount = model.totalCount;
  const options = [
    { value: "all", label: `Tüm Notlar (${totalCount})` },
    { value: "__current_folder__", label: "Aktif Klasör & Bağlantılar" },
    ...GRAPH_CATEGORY_PALETTE
      .filter(([key]) => counts.has(key))
      .map(([key, label]) => ({ value: key, label: `${label} (${counts.get(key)})` })),
  ];
  mountLiquidPicker(scopeSlot, {
    title: "Grafik Kategorisi",
    options,
    value: activeScope,
    compact: true,
    onChange: nextScope => renderForceGraph(canvas, "global", nextScope),
  });
  if (legendBar) {
    legendBar.innerHTML = "";
    const allChip = document.createElement("button");
    allChip.type = "button";
    allChip.className = "graph-legend-chip" + (activeScope === "all" ? " is-active" : "");
    allChip.innerHTML = `<span class="graph-legend-dot"></span><span>Tümü (${totalCount})</span>`;
    allChip.onclick = () => renderForceGraph(canvas, "global", "all");
    legendBar.appendChild(allChip);
    for (const [key, label, color] of GRAPH_CATEGORY_PALETTE) {
      if (!counts.has(key)) continue;
      const chip = document.createElement("button");
      chip.type = "button";
      chip.className = "graph-legend-chip" + (activeScope === key ? " is-active" : "");
      chip.style.setProperty("--chip-color", color);
      chip.innerHTML = `<span class="graph-legend-dot"></span><span>${label} (${counts.get(key)})</span>`;
      chip.onclick = () => renderForceGraph(canvas, "global", activeScope === key ? "all" : key);
      legendBar.appendChild(chip);
    }
  }
}

const liquidSliderRegistry = new Map();
let liquidSliderRO = null;
let liquidSliderResizeBound = false;

function getLiquidSliderObserver() {
  if (!liquidSliderRO && typeof ResizeObserver === "function") {
    liquidSliderRO = new ResizeObserver(entries => {
      for (const entry of entries) {
        const state = liquidSliderRegistry.get(entry.target);
        if (!state) continue;
        const active = state.getActive();
        if (active && entry.target.isConnected) {
          syncLiquidSlider(entry.target, active, { ...state.opts, instant: true });
        }
      }
    });
  }
  if (!liquidSliderResizeBound) {
    liquidSliderResizeBound = true;
    window.addEventListener("resize", () => syncAllLiquidSliders(true), { passive: true });
  }
  return liquidSliderRO;
}

function syncAllLiquidSliders(instant = true, root = document) {
  for (const [container, state] of liquidSliderRegistry) {
    if (!container.isConnected) {
      liquidSliderRO?.unobserve(container);
      liquidSliderRegistry.delete(container);
      continue;
    }
    if (root !== document && !root.contains(container)) continue;
    const active = state.getActive();
    if (active) {
      syncLiquidSlider(container, active, { ...state.opts, instant });
    }
  }
}

function syncLiquidSlider(container, activeEl, opts = {}) {
  if (!container) return null;
  container.classList.add("liquid-slider-host");
  const variantClass = opts.variantClass || "";
  let pill = container.querySelector(":scope > .liquid-slider-pill");
  if (!pill) {
    pill = document.createElement("span");
    pill.className = "liquid-slider-pill" + (variantClass ? ` ${variantClass}` : "");
    pill.setAttribute("aria-hidden", "true");
    container.prepend(pill);
  } else if (variantClass && !pill.classList.contains(variantClass)) {
    pill.classList.add(variantClass);
  }
  liquidSliderRegistry.set(container, {
    getActive: () => container.querySelector(":scope > .is-active") || activeEl,
    opts: variantClass ? { variantClass } : {},
  });
  getLiquidSliderObserver()?.observe(container);

  if (!activeEl) {
    pill.style.opacity = "0";
    delete pill.dataset.placed;
    return pill;
  }
  const w = activeEl.offsetWidth;
  const h = activeEl.offsetHeight;
  if (!w || !h) {
    delete pill.dataset.placed;
    return pill;
  }
  let x = activeEl.offsetLeft;
  let y = activeEl.offsetTop;
  if (activeEl.offsetParent !== container) {
    const cr = container.getBoundingClientRect();
    const ar = activeEl.getBoundingClientRect();
    x = ar.left - cr.left + container.scrollLeft - container.clientLeft;
    y = ar.top - cr.top + container.scrollTop - container.clientTop;
  }
  const instant = Boolean(opts.instant) || pill.dataset.placed !== "1";
  if (instant) pill.classList.add("is-instant");
  pill.style.transform = `translate3d(${x}px, ${y}px, 0)`;
  pill.style.width = `${w}px`;
  pill.style.height = `${h}px`;
  pill.style.opacity = "1";
  pill.dataset.placed = "1";
  if (instant) {
    void pill.offsetWidth;
    pill.classList.remove("is-instant");
  }
  return pill;
}

function renderSettingsTab(tab) {
  const body = document.getElementById("settings-body");
  if (!body) return;
  localStorage.setItem("noesis-settings-tab", tab);
  closeActivePicker();
  const tabsWrap = document.querySelector(".segmented-tabs");
  const tabIdx = tab === "typo" ? 1 : (tab === "prefs" ? 2 : 0);
  if (tabsWrap) tabsWrap.style.setProperty("--seg-idx", String(tabIdx));
  body.classList.remove("is-switching");
  void body.offsetWidth;
  body.classList.add("is-switching");
  const curTheme = document.documentElement.getAttribute("saved-theme") || "liquid-light";
  if (tab === "themes") {
    body.innerHTML = `<div class="theme-grid"></div>`;
    const grid = body.firstElementChild;
    for (const [id, label, swatch, accent] of THEMES) {
      const b = document.createElement("button");
      b.type = "button";
      b.dataset.theme = id;
      b.className = "theme-card" + (curTheme === id ? " is-active" : "");
      b.innerHTML = `<span class="theme-swatch" style="background:${swatch}"><span class="theme-swatch-accent" style="background:${accent}"></span></span><span>${label}</span>`;
      b.addEventListener("click", () => {
        applyThemeChoice(id);
        grid.querySelectorAll(".theme-card").forEach(card => {
          card.classList.toggle("is-active", card.dataset.theme === id);
        });
        syncLiquidSlider(grid, b, { variantClass: "is-ring" });
      });
      grid.appendChild(b);
    }
    syncLiquidSlider(grid, grid.querySelector(".theme-card.is-active"), { variantClass: "is-ring", instant: true });
  } else if (tab === "typo") {
    const curFont = localStorage.getItem("noesis-font-family") || "Plus Jakarta Sans";
    const curLh = localStorage.getItem("noesis-line-height") || "1.7";
    const rawW = localStorage.getItem("noesis-content-width") || "balanced";
    const widthNorm = { "68ch": "narrow", narrow: "narrow", "78ch": "balanced", balanced: "balanced", "108ch": "wide", wide: "wide", "100%": "full", full: "full" };
    const curW = widthNorm[rawW] || "balanced";
    const widthShell = { narrow: "680px", balanced: "880px", wide: "1240px", full: "100%" };
    const sizeSlidersHtml = FONT_SCOPES.map(sc => {
      const parsed = parseInt(localStorage.getItem(sc.key) || String(sc.def), 10);
      const val = Number.isFinite(parsed) ? Math.min(sc.max, Math.max(sc.min, parsed)) : sc.def;
      const ticks = "<span></span>".repeat(sc.max - sc.min + 1);
      return `
        <div class="typo-group" data-font-scope="${sc.scope}">
          <div class="typo-group-head"><label class="typo-group-label" for="${sc.inputId}">${sc.label}</label><span id="${sc.badgeId}" class="typo-pill-badge">${val} pt</span></div>
          <div class="typo-stepper">
            <button type="button" class="typo-stepper-btn" id="${sc.decId}" aria-label="${sc.label} küçült">A−</button>
            <div class="typo-range-wrap">
              <div class="typo-range-ticks" aria-hidden="true">${ticks}</div>
              <input id="${sc.inputId}" class="liquid-range" type="range" min="${sc.min}" max="${sc.max}" step="1" value="${val}">
            </div>
            <button type="button" class="typo-stepper-btn" id="${sc.incId}" aria-label="${sc.label} büyüt">A+</button>
          </div>
        </div>`;
    }).join("");
    body.innerHTML = `
      <div class="typo-sheet-stack">
        <div class="typo-group">
          <div class="typo-group-head"><span class="typo-group-label">Yazı Tipi</span><span id="typo-font-badge" class="typo-pill-badge">${escapeHtmlStr(OFFLINE_FONT_LABELS[curFont] || curFont)}</span></div>
          <div id="set-font-slot" class="cj-mm-picker-slot"></div>
        </div>
        ${sizeSlidersHtml}
        <div class="typo-group">
          <div class="typo-group-head"><span class="typo-group-label">Satır Aralığı</span></div>
          <div class="lh-segment" role="group" aria-label="Satır Aralığı">
            <button type="button" class="lh-btn${curLh === "1.45" ? " is-active" : ""}" data-lh="1.45">Sıkı (1.45)</button>
            <button type="button" class="lh-btn${curLh === "1.7" ? " is-active" : ""}" data-lh="1.7">Rahat (1.70)</button>
            <button type="button" class="lh-btn${curLh === "1.95" ? " is-active" : ""}" data-lh="1.95">Geniş (1.95)</button>
          </div>
        </div>
        <div class="typo-group">
          <div class="typo-group-head"><span class="typo-group-label">Metin Genişliği</span></div>
          <div class="lh-segment cols-4" role="group" aria-label="Metin Genişliği">
            <button type="button" class="lh-btn width-btn${curW === "narrow" ? " is-active" : ""}" data-width="narrow">Dar</button>
            <button type="button" class="lh-btn width-btn${curW === "balanced" ? " is-active" : ""}" data-width="balanced">Dengeli</button>
            <button type="button" class="lh-btn width-btn${curW === "wide" ? " is-active" : ""}" data-width="wide">Geniş</button>
            <button type="button" class="lh-btn width-btn${curW === "full" ? " is-active" : ""}" data-width="full">Tam</button>
          </div>
        </div>
        <div class="typo-preview-card">
          <small>Canlı Önizleme</small>
          <p>Okunaklı tipografi, dengeli satır aralığı ve Türkçe karakter desteği (İ, ı, ğ, ş, ö, ü, ç) ile notlarınızı ferah biçimde okuyun.</p>
        </div>
      </div>`;
    const applySelectedFont = f => {
      localStorage.setItem("noesis-font-family", f);
      applyFontFamilyChoice(f);
      mountLiquidPicker(document.getElementById("set-font-slot"), {
        title: "Yazı Tipi",
        options: FONT_OPTIONS,
        value: f,
        onChange: applySelectedFont,
      });
    };
    mountLiquidPicker(document.getElementById("set-font-slot"), {
      title: "Yazı Tipi",
      options: FONT_OPTIONS,
      value: curFont,
      onChange: applySelectedFont,
    });
    for (const sc of FONT_SCOPES) {
      const slider = document.getElementById(sc.inputId);
      updateRangeFill(slider);
      slider?.addEventListener("input", e => applyScopedFontSize(sc, parseInt(e.target.value, 10)));
      document.getElementById(sc.decId)?.addEventListener("click", () => applyScopedFontSize(sc, parseInt(slider?.value || String(sc.def), 10) - 1));
      document.getElementById(sc.incId)?.addEventListener("click", () => applyScopedFontSize(sc, parseInt(slider?.value || String(sc.def), 10) + 1));
    }
    const lhSeg = body.querySelector('.lh-segment[aria-label="Satır Aralığı"]');
    const widthSeg = body.querySelector('.lh-segment[aria-label="Metin Genişliği"]');
    body.querySelectorAll(".lh-btn[data-lh]").forEach(btn => {
      btn.addEventListener("click", () => {
        const lh = btn.dataset.lh || "1.7";
        localStorage.setItem("noesis-line-height", lh);
        document.documentElement.style.setProperty("--line-height", lh);
        body.querySelectorAll(".lh-btn[data-lh]").forEach(b => b.classList.toggle("is-active", b === btn));
        syncLiquidSlider(lhSeg, btn);
      });
    });
    body.querySelectorAll(".width-btn").forEach(btn => {
      btn.addEventListener("click", () => {
        const w = btn.dataset.width || "balanced";
        localStorage.setItem("noesis-content-width", w);
        document.documentElement.setAttribute("data-reading-width", w);
        document.documentElement.style.setProperty("--content-max-width", "100%");
        document.documentElement.style.setProperty("--note-shell-max", widthShell[w] || "880px");
        body.querySelectorAll(".width-btn").forEach(b => b.classList.toggle("is-active", b === btn));
        syncLiquidSlider(widthSeg, btn);
      });
    });
    syncLiquidSlider(lhSeg, lhSeg?.querySelector(".lh-btn.is-active"), { instant: true });
    syncLiquidSlider(widthSeg, widthSeg?.querySelector(".width-btn.is-active"), { instant: true });
  } else {
    const toggles = [
      ["noesis-auto-expand", "Panel Kapanınca Genişlet", "Sol veya sağ panel kapandığında not alanı boşluğu otomatik doldurur.", true],
      ["noesis-walk-mode", "Yürüyüş Modu", "Tek elle yürürken rahat okuma için 2-2.5 kat büyük yazı boyutu.", false],
      ["noesis-code-line-numbers", "Kod Satır Numaraları", "Kod bloklarının sol kenarında satır numaralarını göster.", false],
      ["noesis-code-collapsible", "Uzun Kodları Katla", "18 satırdan uzun kod bloklarını otomatik daralt.", false],
    ];
    body.innerHTML = "";
    for (const [key, title, desc, defVal] of toggles) {
      const row = document.createElement("label");
      row.className = "setting-row";
      const stored = localStorage.getItem(key);
      const checked = stored === null ? defVal : stored === "true";
      row.innerHTML = `
        <span class="setting-row-text"><span class="setting-row-title">${title}</span><span class="setting-row-desc">${desc}</span></span>
        <span class="liquid-switch"><input type="checkbox" role="switch"${checked ? " checked" : ""}><span class="liquid-switch-track" aria-hidden="true"></span></span>`;
      row.querySelector("input").addEventListener("change", e => {
        localStorage.setItem(key, String(e.target.checked));
        if (key === "noesis-auto-expand") {
          document.documentElement.classList.toggle("noesis-no-auto-expand", !e.target.checked);
        } else {
          document.documentElement.classList.toggle(key, e.target.checked);
        }
      });
      body.appendChild(row);
    }
  }
}

let activeModuleGrade = "all";

function gradeLabelFor(g) {
  return g === "all" ? "Tümü" : `${g}. Sınıf`;
}

function renderModulesPortal() {
  const gradeNav = document.getElementById("modules-grade-nav");
  const gradeSec = document.getElementById("modules-grade-section");
  const mobSelects = document.getElementById("modules-mobile-selects");
  const gridHost = document.getElementById("modules-grid");
  const univHead = document.getElementById("modules-univ-heading");
  const gradeHead = document.getElementById("modules-grade-heading");
  if (!gridHost) return;

  const mods = modulesList.map(m => ({
    ...m,
    grade: Number.isFinite(m.grade) ? m.grade : 0,
  }));
  const positiveGrades = [...new Set(mods.map(m => m.grade).filter(g => g > 0))].sort((a, b) => a - b);
  const counts = { all: mods.length };
  for (const g of positiveGrades) {
    counts[String(g)] = mods.filter(m => m.grade === g).length;
  }
  if (activeModuleGrade !== "all" && !counts[activeModuleGrade]) activeModuleGrade = "all";
  const hasGrades = positiveGrades.length > 0;
  const availGrades = hasGrades ? ["all", ...positiveGrades.map(String)] : ["all"];

  if (gradeSec) gradeSec.style.display = hasGrades ? "" : "none";
  if (mobSelects) mobSelects.style.display = hasGrades ? "" : "none";

  if (gradeNav && hasGrades) {
    const existingBtns = new Map(
      [...gradeNav.querySelectorAll(":scope > .modules-grade-btn")].map(el => [el.dataset.grade, el])
    );
    const keep = new Set(availGrades);
    for (const [k, el] of existingBtns) {
      if (!keep.has(k)) el.remove();
    }
    let activeBtn = null;
    for (const g of availGrades) {
      let b = existingBtns.get(g);
      if (!b) {
        b = document.createElement("button");
        b.type = "button";
        b.dataset.grade = g;
        b.className = "modules-grade-btn";
        b.innerHTML = `<span>${gradeLabelFor(g)}</span><span class="modules-grade-count"></span>`;
        b.onclick = () => { activeModuleGrade = g; renderModulesPortal(); };
        gradeNav.appendChild(b);
      }
      const isAct = g === activeModuleGrade;
      b.classList.toggle("is-active", isAct);
      const cntEl = b.querySelector(".modules-grade-count");
      if (cntEl) cntEl.textContent = String(counts[g]);
      if (isAct) activeBtn = b;
    }
    syncLiquidSlider(gradeNav, activeBtn, { variantClass: "is-soft" });
  }

  if (univHead) univHead.textContent = modulesMeta.institution || "Noesis";
  if (gradeHead) {
    const cnt = counts[activeModuleGrade] ?? mods.length;
    gradeHead.textContent = hasGrades
      ? `${gradeLabelFor(activeModuleGrade)} • ${cnt} Modül`
      : `${modulesMeta.subtitle || "Interactive Practice"} • ${cnt}`;
  }

  const mobGradeSlot = document.getElementById("modules-mobile-grade-slot");
  if (hasGrades) {
    mountLiquidPicker(mobGradeSlot, {
      title: "Kategori Seçimi",
      options: availGrades.map(g => ({ value: g, label: `${gradeLabelFor(g)} (${counts[g]})` })),
      value: activeModuleGrade,
      onChange: v => { activeModuleGrade = v; renderModulesPortal(); },
    });
  }

  let filtered = mods;
  if (hasGrades && activeModuleGrade !== "all") {
    const gn = parseInt(activeModuleGrade, 10);
    filtered = filtered.filter(m => m.grade === gn);
  }
  filtered.sort((a, b) => (a.period_order ?? 0) - (b.period_order ?? 0) || a.title.localeCompare(b.title, "tr", { numeric: true }));

  gridHost.innerHTML = "";
  if (!filtered.length) {
    gridHost.innerHTML = `<p style="padding:24px;text-align:center;color:var(--ink-secondary)">Bu kategori için henüz modül bulunmuyor.</p>`;
    return;
  }

  const groups = new Map();
  for (const m of filtered) {
    const key = `${m.period_order ?? 0}-${m.period_label}`;
    if (!groups.has(key)) groups.set(key, { label: m.period_label, items: [] });
    groups.get(key).items.push(m);
  }

  for (const group of groups.values()) {
    const sec = document.createElement("section");
    sec.className = "modules-group";
    if (group.label) {
      const h = document.createElement("h4");
      h.className = "modules-group-title";
      h.textContent = group.label;
      sec.appendChild(h);
    }
    const g = document.createElement("div");
    g.className = "modules-group-grid";
    for (const m of group.items) {
      const a = document.createElement("a");
      a.className = "module-card";
      a.href = `${basePath}/${m.module_url}`;
      a.dataset.routerIgnore = "true";
      a.dataset.noPopover = "true";
      a.target = "_blank";
      a.rel = "noopener noreferrer";
      const icon = MODULE_ICONS[m.icon_type] || MODULE_ICONS.default;
      const codeHtml = m.course_code ? `<span class="module-period" style="margin-bottom:4px;display:inline-block">${escapeHtmlStr(m.course_code)}</span>` : "";
      a.innerHTML = `
        <span class="module-card-icon" aria-hidden="true">${icon}</span>
        <span class="module-card-body">${codeHtml}<strong>${escapeHtmlStr(m.title)}</strong><p>${escapeHtmlStr(m.subtitle || "")}</p></span>
        <span class="module-card-arrow" aria-hidden="true"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M7 17 17 7"/><path d="M7 7h10v10"/></svg></span>`;
      g.appendChild(a);
    }
    sec.appendChild(g);
    gridHost.appendChild(sec);
  }
}

function ensureCodeFont() {
  if (document.querySelector("link[data-noesis-code-font]")) return;
  const link = document.createElement("link");
  link.rel = "stylesheet";
  link.href = "https://fonts.googleapis.com/css2?family=JetBrains+Mono:wght@400;500;600&display=swap";
  link.dataset.noesisCodeFont = "true";
  document.head.appendChild(link);
}

function ensureKaTeX() {
  if (typeof window.renderMathInElement === "function") return Promise.resolve(true);
  if (katexPromise) return katexPromise;
  katexPromise = new Promise(resolve => {
    if (!document.querySelector('link[data-noesis-katex-css], link[href*="katex.min.css"]')) {
      const link = document.createElement("link");
      link.rel = "stylesheet";
      link.href = "https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/katex.min.css";
      link.crossOrigin = "anonymous";
      link.dataset.noesisKatexCss = "true";
      document.head.appendChild(link);
    }
    const existingAuto = document.querySelector('script[data-noesis-katex-auto], script[src*="auto-render.min.js"]');
    if (existingAuto && document.readyState !== "complete") {
      window.addEventListener("load", () => resolve(typeof window.renderMathInElement === "function"), { once: true });
      return;
    }
    const loadScript = (src, attr) => new Promise((res, rej) => {
      const existing = document.querySelector(`script[${attr}][data-noesis-dynamic="true"]`);
      if (existing) {
        if (existing.dataset.loaded === "true") { res(); return; }
        existing.addEventListener("load", res, { once: true });
        existing.addEventListener("error", rej, { once: true });
        return;
      }
      const s = document.createElement("script");
      s.src = src;
      s.crossOrigin = "anonymous";
      s.defer = true;
      s.setAttribute(attr, "true");
      s.dataset.noesisDynamic = "true";
      s.addEventListener("load", () => { s.dataset.loaded = "true"; res(); }, { once: true });
      s.addEventListener("error", rej, { once: true });
      document.head.appendChild(s);
    });
    const loadCore = typeof window.katex !== "undefined"
      ? Promise.resolve()
      : loadScript("https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/katex.min.js", "data-noesis-katex-js");
    loadCore
      .then(() => loadScript("https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/contrib/auto-render.min.js", "data-noesis-katex-auto"))
      .then(() => resolve(typeof window.renderMathInElement === "function"))
      .catch(() => { katexPromise = null; resolve(false); });
  });
  return katexPromise;
}

function renderMathIn(root) {
  if (!root || typeof window.renderMathInElement !== "function") return;
  try {
    window.renderMathInElement(root, {
      delimiters: [
        { left: "$$", right: "$$", display: true },
        { left: "$", right: "$", display: false },
      ],
      throwOnError: false,
      strict: false,
    });
  } catch {}
}

function getMermaidThemeConfig() {
  const cs = getComputedStyle(document.documentElement);
  const dark = cs.colorScheme.includes("dark") && !cs.colorScheme.startsWith("light");
  const get = v => cs.getPropertyValue(v).trim();
  const bg = get("--surface-solid") || (dark ? "#0C1829" : "#F3F8FD");
  const subtle = get("--glass-subtle") || (dark ? "#1D2F46" : "#E8F0F8");
  const ink = get("--ink-primary") || (dark ? "#EFF5FC" : "#0E2440");
  const muted = get("--ink-secondary") || (dark ? "#9DB5D1" : "#435A75");
  const accent = get("--accent-link") || (dark ? "#8AC0FF" : "#15589E");
  const navy = get("--navy-primary") || "#102F52";
  const font = get("--font-sans") || "Plus Jakarta Sans, sans-serif";
  return {
    startOnLoad: false,
    theme: "base",
    securityLevel: "strict",
    flowchart: { htmlLabels: true, useMaxWidth: true, curve: "basis", padding: 18, nodeSpacing: 52, rankSpacing: 56 },
    themeVariables: {
      darkMode: dark,
      fontFamily: font,
      fontSize: "14px",
      background: bg,
      primaryColor: subtle,
      primaryTextColor: ink,
      primaryBorderColor: accent,
      secondaryColor: bg,
      secondaryTextColor: ink,
      secondaryBorderColor: muted,
      tertiaryColor: subtle,
      tertiaryTextColor: ink,
      lineColor: muted,
      textColor: ink,
      mainBkg: subtle,
      nodeBorder: accent,
      clusterBkg: bg,
      clusterBorder: muted,
      edgeLabelBackground: bg,
      actorBkg: subtle,
      actorBorder: accent,
      actorTextColor: ink,
      signalColor: muted,
      signalTextColor: ink,
      noteBkgColor: navy,
      noteTextColor: "#FFFFFF",
      noteBorderColor: accent,
    },
  };
}

function renderIshikawaSvg(src) {
  const lines = String(src || "").split(/\r?\n/).filter(l => l.trim() && !l.trim().startsWith("%%"));
  if (lines.length < 2 || !lines[0].trim().toLowerCase().startsWith("ishikawa")) return null;
  const title = lines[1].trim();
  const cats = [];
  const stack = [];
  for (let i = 2; i < lines.length; i++) {
    const raw = lines[i];
    const trimmed = raw.trim();
    if (!trimmed) continue;
    const indent = raw.match(/^\s*/)[0].replace(/\t/g, "    ").length;
    while (stack.length && stack[stack.length - 1].indent >= indent) stack.pop();
    const node = { label: trimmed, children: [] };
    if (!stack.length) cats.push(node);
    else stack[stack.length - 1].node.children.push(node);
    stack.push({ indent, node });
  }
  if (!cats.length) return null;
  const colCount = Math.max(1, Math.ceil(cats.length / 2));
  const colW = 280;
  const headW = 210;
  const totalW = colCount * colW + headW + 80;
  const totalH = 490;
  const spineY = 245;
  const esc = s => String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
  const parts = [];
  parts.push(`<svg class="pele ishikawa-svg" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${totalW} ${totalH}" width="${totalW}" height="${totalH}" style="max-width:100%;height:auto;font-family:var(--font-sans,sans-serif)">`);
  const spineEnd = totalW - headW - 34;
  parts.push(`<line x1="20" y1="${spineY}" x2="${spineEnd}" y2="${spineY}" stroke="var(--accent-link,#102f52)" stroke-width="3.5" stroke-linecap="round"/>`);
  parts.push(`<polygon points="${spineEnd + 10},${spineY} ${spineEnd - 6},${spineY - 8} ${spineEnd - 6},${spineY + 8}" fill="var(--accent-link,#102f52)"/>`);
  cats.forEach((cat, idx) => {
    const isTop = idx % 2 === 0;
    const pairIdx = Math.floor(idx / 2);
    const x0 = 24 + pairIdx * colW;
    const y0 = isTop ? 16 : spineY + 28;
    const attachX = x0 + 170;
    const tipX = Math.max(28, x0 + 95);
    const tipY = isTop ? 200 : spineY + 46;
    parts.push(`<line x1="${tipX}" y1="${tipY}" x2="${attachX}" y2="${spineY}" stroke="var(--accent-link,#102f52)" stroke-opacity="0.58" stroke-width="2" stroke-linecap="round"/>`);
    parts.push(`<rect x="${x0}" y="${y0}" width="${colW - 24}" height="196" rx="14" fill="var(--glass-card,#ffffff)" stroke="var(--accent-link,#102f52)" stroke-opacity="0.34" stroke-width="1.3"/>`);
    parts.push(`<text x="${x0 + 12}" y="${y0 + 24}" font-size="12.5" font-weight="700" fill="var(--accent-link,#102f52)">${esc(cat.label.slice(0, 36))}</text>`);
    let cy = y0 + 44;
    cat.children.slice(0, 5).forEach(sub => {
      parts.push(`<text x="${x0 + 14}" y="${cy}" font-size="11" fill="var(--ink-primary,#0e2440)">• ${esc(sub.label.slice(0, 38))}</text>`);
      cy += 17;
      sub.children.slice(0, 2).forEach(leaf => {
        if (cy < y0 + 188) {
          parts.push(`<text x="${x0 + 26}" y="${cy}" font-size="10" fill="var(--ink-secondary,#3d526b)">- ${esc(leaf.label.slice(0, 36))}</text>`);
          cy += 15;
        }
      });
    });
  });
  parts.push(`<rect x="${totalW - headW - 24}" y="${spineY - 46}" width="${headW}" height="92" rx="16" fill="var(--danger-bg,#fdf0f2)" stroke="var(--danger,#a31d2d)" stroke-opacity="0.65" stroke-width="1.6"/>`);
  const words = title.split(/\s+/);
  const tLines = [];
  let cur = "";
  words.forEach(w => {
    if ((cur + " " + w).trim().length > 22 && cur) { tLines.push(cur); cur = w; }
    else cur = (cur + " " + w).trim();
  });
  if (cur) tLines.push(cur);
  const startTy = spineY - ((tLines.length - 1) * 9);
  tLines.slice(0, 4).forEach((ln, i) => {
    parts.push(`<text x="${totalW - headW / 2 - 24}" y="${startTy + i * 18}" text-anchor="middle" font-size="13" font-weight="700" fill="var(--danger,#a31d2d)">${esc(ln)}</text>`);
  });
  parts.push(`</svg>`);
  return parts.join("");
}

function openMermaidModal(svg) {
  const stage = document.getElementById("mermaid-stage");
  const dlg = document.getElementById("mermaid-dialog");
  if (!svg || !stage || !dlg) return;
  stage.innerHTML = "";
  const clone = svg.cloneNode(true);
  clone.style.maxWidth = "none";
  clone.style.maxHeight = "none";
  clone.style.touchAction = "none";
  let z = 1, px = 0, py = 0, drag = false, sx = 0, sy = 0;
  let pinchDist = 0, pinchScale = 1;
  const activePtrs = new Map();
  const update = () => { clone.style.transform = `translate(${px}px,${py}px) scale(${z})`; };
  stage.style.touchAction = "none";
  stage.appendChild(clone);
  stage.onwheel = e => { e.preventDefault(); z = Math.min(8, Math.max(0.25, z * (e.deltaY < 0 ? 1.15 : 0.87))); update(); };
  stage.onpointerdown = e => {
    activePtrs.set(e.pointerId, { x: e.clientX, y: e.clientY });
    stage.setPointerCapture?.(e.pointerId);
    if (activePtrs.size === 1) {
      drag = true;
      sx = e.clientX - px;
      sy = e.clientY - py;
    } else if (activePtrs.size === 2) {
      drag = false;
      const pts = [...activePtrs.values()];
      pinchDist = Math.hypot(pts[1].x - pts[0].x, pts[1].y - pts[0].y) || 1;
      pinchScale = z;
    }
  };
  stage.onpointermove = e => {
    if (!activePtrs.has(e.pointerId)) return;
    activePtrs.set(e.pointerId, { x: e.clientX, y: e.clientY });
    if (activePtrs.size === 2) {
      const pts = [...activePtrs.values()];
      const dist = Math.hypot(pts[1].x - pts[0].x, pts[1].y - pts[0].y) || 1;
      z = Math.min(8, Math.max(0.25, pinchScale * (dist / pinchDist)));
      update();
    } else if (drag && activePtrs.size === 1) {
      px = e.clientX - sx;
      py = e.clientY - sy;
      update();
    }
  };
  const endPtr = e => {
    activePtrs.delete(e.pointerId);
    if (activePtrs.size < 2) pinchDist = 0;
    if (activePtrs.size === 0) drag = false;
  };
  stage.onpointerup = endPtr;
  stage.onpointercancel = endPtr;
  const zIn = document.getElementById("mermaid-zoom-in");
  const zOut = document.getElementById("mermaid-zoom-out");
  const zReset = document.getElementById("mermaid-zoom-reset");
  if (zIn) zIn.onclick = () => { z = Math.min(8, z * 1.25); update(); };
  if (zOut) zOut.onclick = () => { z = Math.max(0.25, z * 0.8); update(); };
  if (zReset) zReset.onclick = () => { z = 1; px = 0; py = 0; update(); };
  dlg.showModal();
}

let peleCtxCache = null;
function getPeleMeasurer() {
  if (peleCtxCache === null) {
    try {
      peleCtxCache = document.createElement("canvas").getContext("2d") || false;
    } catch {
      peleCtxCache = false;
    }
  }
  const cs = getComputedStyle(document.documentElement);
  const sans = cs.getPropertyValue("--font-sans").trim() || "Plus Jakarta Sans, sans-serif";
  const mono = cs.getPropertyValue("--font-mono").trim() || "JetBrains Mono, monospace";
  return {
    width(text, size, style) {
      const isBold = (style & 1) !== 0;
      const isMono = (style & 4) !== 0;
      if (peleCtxCache) {
        peleCtxCache.font = `${isBold ? "600" : "500"} ${size}px ${isMono ? mono : sans}`;
        return Math.ceil(peleCtxCache.measureText(text).width + 6);
      }
      return Math.ceil(text.length * size * (isBold ? 0.74 : 0.68));
    },
  };
}

function bindMermaidModalTriggers(root = document) {
  root.querySelectorAll(".mermaid-wrap").forEach(wrap => {
    const open = e => {
      if (e.target?.closest?.("a")) return;
      const svg = wrap.querySelector("svg");
      if (svg) openMermaidModal(svg);
    };
    wrap.onclick = open;
    const btn = wrap.querySelector(".expand-button");
    if (btn) btn.onclick = e => { e.stopPropagation(); open(e); };
  });
}

async function renderWithMermaidFallback(nodes, root = document) {
  if (!nodes.length) return;
  if (!mermaidPromise) {
    mermaidPromise = import("https://cdnjs.cloudflare.com/ajax/libs/mermaid/11.4.0/mermaid.esm.min.mjs")
      .then(m => m.default)
      .catch(() => null);
  }
  const mermaid = await mermaidPromise;
  if (!mermaid) return;
  mermaid.initialize(getMermaidThemeConfig());
  let seq = 0;
  for (const pre of nodes) {
    const src = pre.dataset.mermaidSrc || pre.textContent || "";
    pre.dataset.mermaidSrc = src;
    try {
      const { svg } = await mermaid.render(`mmd-${Date.now()}-${seq++}`, src);
      pre.classList.remove("pele-rendered");
      pre.innerHTML = svg;
      pre.dataset.renderedBy = "mermaid";
      pre.dataset.processed = "true";
    } catch {}
  }
  bindMermaidModalTriggers(root);
}

async function renderMermaidNodes(nodes, root = document) {
  if (!nodes.length) return;
  if (!pelePromise) {
    pelePromise = import("https://cdn.jsdelivr.net/npm/pele@1.13.0/dist/pele.js")
      .then(m => (typeof m.render === "function" ? m.render : null))
      .catch(() => null);
  }
  const renderPele = await pelePromise;
  const fallback = [];
  const remainingNodes = [];
  for (const pre of nodes) {
    const src = pre.dataset.mermaidSrc || pre.textContent || "";
    pre.dataset.mermaidSrc = src;
    const ishikawaSvg = renderIshikawaSvg(src);
    if (ishikawaSvg) {
      pre.innerHTML = ishikawaSvg;
      pre.classList.add("pele-rendered");
      pre.dataset.renderedBy = "ishikawa-native";
      pre.dataset.processed = "true";
    } else {
      remainingNodes.push(pre);
    }
  }
  if (renderPele && remainingNodes.length) {
    const cs = getComputedStyle(document.documentElement);
    const fontFamily = cs.getPropertyValue("--font-sans").trim() || "Plus Jakarta Sans, sans-serif";
    const fontFamilyMono = cs.getPropertyValue("--font-mono").trim() || "JetBrains Mono, monospace";
    const measurer = getPeleMeasurer();
    let seq = 0;
    for (const pre of remainingNodes) {
      const src = pre.dataset.mermaidSrc || pre.textContent || "";
      pre.dataset.mermaidSrc = src;
      try {
        const res = renderPele(src, {
          measurer,
          padding: 28,
          fontFamily,
          fontFamilyMono,
          responsive: true,
          idPrefix: `pele-${Date.now()}-${seq++}-`,
        });
        if (res && typeof res.svg === "string" && res.svg.includes("<svg")) {
          pre.innerHTML = res.svg;
          pre.classList.add("pele-rendered");
          pre.dataset.renderedBy = "pele";
          pre.dataset.processed = "true";
          continue;
        }
      } catch {}
      fallback.push(pre);
    }
  } else {
    fallback.push(...remainingNodes);
  }
  bindMermaidModalTriggers(root);
  if (fallback.length) await renderWithMermaidFallback(fallback, root);
}

function hydrateMermaid(root = document) {
  const nodes = [...root.querySelectorAll(".mermaid-wrap pre.mermaid:not([data-processed])")];
  if (nodes.length) return renderMermaidNodes(nodes, root);
  return Promise.resolve();
}

function reRenderMermaidForTheme() {
  const nodes = [...document.querySelectorAll(".mermaid-wrap pre.mermaid[data-rendered-by=\"mermaid\"][data-mermaid-src]")];
  if (nodes.length) renderWithMermaidFallback(nodes);
}

function hydrateInteractiveWidgets() {
  document.querySelectorAll(".interactive-quiz-widget:not([data-ready])").forEach(el => {
    el.dataset.ready = "true";
    try {
      const data = JSON.parse(new TextDecoder().decode(Uint8Array.from(atob(el.dataset.payload || ""), c => c.charCodeAt(0))));
      const box = document.createElement("div");
      box.className = "interactive-quiz-container";
      let idx = 0, correct = 0;
      const qs = data.questions || [];
      const render = () => {
        const q = qs[idx];
        if (!q) {
          box.innerHTML = `<h3>${escapeHtmlStr(data.title || "Test Tamamlandı")}</h3><p>Skor: <strong>${correct} / ${qs.length}</strong></p><button type="button" class="liquid-btn primary">Tekrar Çöz</button>`;
          box.querySelector("button").onclick = () => { idx = 0; correct = 0; render(); };
          return;
        }
        box.innerHTML = `<div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:8px"><strong>${escapeHtmlStr(data.title || "Quiz")}</strong><span class="meta-chip">${idx + 1} / ${qs.length}</span></div><p style="font-weight:600">${escapeHtmlStr(q.question || "")}</p><div class="quiz-opts"></div><div class="quiz-feedback"></div>`;
        const opts = box.querySelector(".quiz-opts");
        const fb = box.querySelector(".quiz-feedback");
        let answered = false;
        for (const opt of q.options || []) {
          const btn = document.createElement("button");
          btn.type = "button";
          btn.className = "quiz-opt";
          btn.innerHTML = `<strong>${escapeHtmlStr(opt.key || "")}.</strong> ${escapeHtmlStr(opt.text || "")}`;
          btn.onclick = () => {
            if (answered) return;
            answered = true;
            if (opt.isCorrect) { correct++; btn.classList.add("is-correct"); }
            else { btn.classList.add("is-wrong"); }
            fb.innerHTML = `<div class="quiz-exp">${escapeHtmlStr(opt.explanation || "")}</div><button type="button" class="liquid-btn primary" style="margin-top:10px">${idx + 1 < qs.length ? "Sonraki Soru →" : "Sonucu Gör"}</button>`;
            fb.querySelector("button").onclick = () => { idx++; render(); };
          };
          opts.appendChild(btn);
        }
      };
      render();
      el.replaceChildren(box);
    } catch {}
  });

  document.querySelectorAll(".interactive-puzzle-widget:not([data-ready])").forEach(el => {
    el.dataset.ready = "true";
    try {
      const data = JSON.parse(new TextDecoder().decode(Uint8Array.from(atob(el.dataset.payload || ""), c => c.charCodeAt(0))));
      const box = document.createElement("div");
      box.className = "interactive-puzzle-container";
      const grid = data.grid || [];
      const cols = grid[0]?.length || 10;
      const found = new Set();
      box.innerHTML = `<strong>${escapeHtmlStr(data.title || "Kelime Bulmacası")}</strong><div class="puzzle-grid" style="grid-template-columns:repeat(${cols},28px)"></div><div class="puzzle-words"></div>`;
      const gEl = box.querySelector(".puzzle-grid");
      const cells = [];
      grid.forEach((row, r) => row.forEach((ch, c) => {
        const d = document.createElement("div");
        d.className = "puzzle-cell";
        d.dataset.r = r; d.dataset.c = c;
        d.textContent = ch;
        gEl.appendChild(d);
        cells.push(d);
      }));
      const wEl = box.querySelector(".puzzle-words");
      for (const w of data.words || []) {
        const chip = document.createElement("button");
        chip.type = "button";
        chip.className = "puzzle-word";
        chip.textContent = w.word;
        chip.onclick = () => {
          found.add(w.word);
          chip.classList.add("is-found");
          for (const [r, c] of w.path || []) {
            const cell = cells[r * cols + c];
            if (cell) cell.classList.add("is-found");
          }
        };
        wEl.appendChild(chip);
      }
      el.replaceChildren(box);
    } catch {}
  });

  document.querySelector(".lexicon-badge")?.remove();
  if (document.querySelector(".interactive-lexicon-page-marker")) {
    const badge = document.createElement("button");
    badge.type = "button";
    badge.className = "lexicon-badge glass-pill";
    badge.textContent = "Kelime Atlası Aktif";
    badge.onclick = () => showToast("Bir kelimeyi seçip aramada inceleyebilirsiniz.");
    document.body.appendChild(badge);
  }
}

function renderThemeCanvas() {
  const canvas = document.getElementById("theme-canvas");
  if (!canvas) return;
  const theme = document.documentElement.getAttribute("saved-theme");
  if (theme !== "deep-sea" && theme !== "plum-dusk") {
    if (canvas.style.display !== "none") {
      canvas.style.display = "none";
      canvas.width = 1;
      canvas.height = 1;
    }
    return;
  }
  canvas.style.display = "block";
  const w = window.innerWidth;
  const h = window.innerHeight;
  if (canvas.width !== w || canvas.height !== h) {
    canvas.width = w;
    canvas.height = h;
  }
  const ctx = canvas.getContext("2d");
  if (!ctx) return;
  ctx.clearRect(0, 0, w, h);
  ctx.fillStyle = theme === "deep-sea" ? "rgba(125,211,252,0.16)" : "rgba(226,164,185,0.13)";
  ctx.beginPath();
  for (let i = 0; i < 42; i++) {
    const x = (i * 197) % w;
    const y = (i * 313) % h;
    const r = 1 + (i % 3);
    ctx.moveTo(x + r, y);
    ctx.arc(x, y, r, 0, Math.PI * 2);
  }
  ctx.fill();
}

function hydratePage() {
  document.querySelectorAll(".callout.is-collapsible .callout-title").forEach(t => {
    t.onclick = () => t.closest(".callout")?.classList.toggle("is-collapsed");
    t.onkeydown = e => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); t.click(); } };
  });
  document.querySelectorAll(".clipboard-button").forEach(btn => {
    btn.onclick = async () => {
      const code = btn.closest(".code-figure")?.querySelector("code")?.textContent || "";
      try { await navigator.clipboard.writeText(code); btn.textContent = "Kopyalandı"; setTimeout(() => { btn.textContent = "Kopyala"; }, 1600); } catch {}
    };
  });
  document.querySelectorAll(".code-expand-btn").forEach(btn => {
    btn.onclick = () => {
      const pre = btn.closest(".code-figure")?.querySelector(".code-pre");
      if (!pre) return;
      const open = pre.classList.toggle("is-expanded");
      btn.textContent = open ? "Kodu daralt" : "Tüm kodu göster";
    };
  });
  document.querySelectorAll("article img.embed-img").forEach(img => {
    img.onclick = () => {
      const dlg = document.getElementById("lightbox-dialog");
      const target = document.getElementById("lightbox-img");
      if (dlg && target) { target.src = img.dataset.lightboxSrc || img.currentSrc || img.src; target.alt = img.alt; dlg.showModal(); }
    };
  });
  document.querySelectorAll(".noesis-audio-player").forEach(box => {
    const btn = box.querySelector(".audio-play-btn");
    const audio = box.querySelector("audio");
    if (btn && audio) {
      btn.onclick = () => {
        if (audio.paused) { audio.play(); btn.textContent = "❚❚ Duraklat"; }
        else { audio.pause(); btn.textContent = "▶ Dinle"; }
      };
    }
  });
  if (activeTocObserver) {
    if (typeof activeTocObserver === "function") activeTocObserver();
    else activeTocObserver.disconnect?.();
    activeTocObserver = null;
  }
  const tocLinks = [...document.querySelectorAll(".toc-content a")];
  if (tocLinks.length) {
    const headings = tocLinks.map(a => document.getElementById(a.dataset.for || "")).filter(Boolean);
    let lockedId = null;
    let lockTimer = null;
    let spyRaf = 0;
    let lastActiveId = null;
    const setActive = id => {
      if (id === lastActiveId) return;
      lastActiveId = id;
      tocLinks.forEach(a => a.classList.toggle("is-active", a.dataset.for === id));
    };
    const updateTocSpy = () => {
      spyRaf = 0;
      if (lockedId) {
        setActive(lockedId);
        return;
      }
      const threshold = 115;
      let active = headings[0];
      for (const h of headings) {
        if (h.getBoundingClientRect().top <= threshold) active = h;
        else break;
      }
      if (window.innerHeight + window.scrollY >= document.documentElement.scrollHeight - 40 && headings.length) {
        active = headings[headings.length - 1];
      }
      if (active) setActive(active.id);
    };
    const onScroll = () => { if (!spyRaf) spyRaf = requestAnimationFrame(updateTocSpy); };
    tocLinks.forEach(a => {
      a.onclick = () => {
        const id = a.dataset.for || "";
        lockedId = id;
        setActive(id);
        clearTimeout(lockTimer);
        lockTimer = setTimeout(() => { lockedId = null; updateTocSpy(); }, 650);
      };
    });
    window.addEventListener("scroll", onScroll, { passive: true });
    updateTocSpy();
    activeTocObserver = () => {
      window.removeEventListener("scroll", onScroll);
      clearTimeout(lockTimer);
      if (spyRaf) cancelAnimationFrame(spyRaf);
    };
  }
  const article = document.querySelector("article.popover-hint");
  if (document.body.dataset.hasCode === "true") ensureCodeFont();
  if (document.body.dataset.hasMath === "true") {
    if (typeof window.renderMathInElement === "function") renderMathIn(article);
    else if (document.querySelector("script[data-noesis-katex-auto]")) {
      window.addEventListener("load", () => renderMathIn(article), { once: true });
    } else {
      ensureKaTeX().then(ok => { if (ok) renderMathIn(article); });
    }
  }
  let mermaidTask = null;
  if (document.body.dataset.hasMermaid === "true") mermaidTask = hydrateMermaid();
  hydrateInteractiveWidgets();
  renderForceGraph(document.getElementById("local-graph-canvas"), "local");
  const setPanelCollapsed = (side, collapsed) => {
    const key = side === "left" ? "noesis-left-collapsed" : "noesis-right-collapsed";
    localStorage.setItem(key, String(collapsed));
    document.documentElement.classList.toggle(key, collapsed);
    setTimeout(() => {
      graphControllers.get(document.getElementById("local-graph-canvas"))?.reset();
    }, 300);
  };
  const cLeft = document.getElementById("collapse-left-btn");
  const eLeft = document.getElementById("expand-left-btn");
  const cRight = document.getElementById("collapse-right-btn");
  const eRight = document.getElementById("expand-right-btn");
  if (cLeft) cLeft.onclick = () => setPanelCollapsed("left", true);
  if (eLeft) eLeft.onclick = () => setPanelCollapsed("left", false);
  if (cRight) cRight.onclick = () => setPanelCollapsed("right", true);
  if (eRight) eRight.onclick = () => setPanelCollapsed("right", false);
  const gBtn = document.getElementById("global-graph-btn");
  if (gBtn) {
    gBtn.onclick = () => {
      const dlg = document.getElementById("global-graph-dialog");
      if (!dlg) return;
      dlg.showModal();
      const defaultScope = getDefaultGlobalGraphScope();
      requestAnimationFrame(() => {
        if (!dlg.open) return;
        renderForceGraph(document.getElementById("global-graph-canvas"), "global", defaultScope);
      });
    };
  }
  return mermaidTask;
}

document.querySelectorAll("[data-open-search]").forEach(b => {
  b.addEventListener("pointerenter", () => { fetchSearchIndex(); }, { once: true });
  b.addEventListener("focus", () => { fetchSearchIndex(); }, { once: true });
  b.addEventListener("click", () => {
    closeMobileDrawer();
    openSearch("");
  });
});
document.querySelectorAll("[data-open-settings]").forEach(b => b.addEventListener("click", () => {
  closeMobileDrawer();
  const savedTab = localStorage.getItem("noesis-settings-tab") || "themes";
  const tab = ["themes", "typo", "prefs"].includes(savedTab) ? savedTab : "themes";
  document.querySelectorAll(".seg-tab").forEach(t => {
    const on = t.dataset.tab === tab;
    t.classList.toggle("is-active", on);
    t.setAttribute("aria-selected", on ? "true" : "false");
  });
  renderSettingsTab(tab);
  const dlg = document.getElementById("settings-dialog");
  if (dlg) {
    dlg.showModal();
    syncAllLiquidSliders(true, dlg);
    requestAnimationFrame(() => { if (dlg.open) syncAllLiquidSliders(true, dlg); });
  }
}));
document.querySelectorAll("[data-open-modules]").forEach(b => b.addEventListener("click", () => {
  closeMobileDrawer();
  renderModulesPortal();
  const dlg = document.getElementById("modules-dialog");
  if (dlg) {
    dlg.showModal();
    syncAllLiquidSliders(true, dlg);
    requestAnimationFrame(() => { if (dlg.open) syncAllLiquidSliders(true, dlg); });
  }
}));
document.querySelectorAll("[data-close-dialog]").forEach(b => b.addEventListener("click", () => b.closest("dialog")?.close()));
document.querySelectorAll("dialog.liquid-dialog").forEach(d => {
  d.addEventListener("cancel", ev => {
    if (activePickerCleanup) {
      ev.preventDefault();
      closeActivePicker();
    }
  });
  d.addEventListener("close", () => {
    closeActivePicker();
    if (d.id === "global-graph-dialog") {
      const gc = document.getElementById("global-graph-canvas");
      if (gc) graphControllers.get(gc)?.stop();
    }
  });
});
document.querySelectorAll(".seg-tab").forEach(tab => tab.addEventListener("click", () => {
  document.querySelectorAll(".seg-tab").forEach(t => {
    const on = t === tab;
    t.classList.toggle("is-active", on);
    t.setAttribute("aria-selected", on ? "true" : "false");
  });
  renderSettingsTab(tab.dataset.tab);
}));

if (!("closedBy" in HTMLDialogElement.prototype)) {
  const outside = (e, d) => { const r = d.getBoundingClientRect(); return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom; };
  const inPicker = e => Boolean(e.target?.closest?.(".cj-mm-picker-backdrop, .cj-mm-picker-dropdown, .cj-mm-picker-sheet"));
  document.querySelectorAll('dialog[closedby="any"]').forEach(d => {
    let downOut = false;
    d.addEventListener("pointerdown", e => { downOut = !inPicker(e) && outside(e, d); });
    d.addEventListener("pointerup", e => { if (downOut && !inPicker(e) && outside(e, d)) d.close(); });
  });
}

document.addEventListener("keydown", e => {
  if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
    e.preventDefault();
    openSearch(e.shiftKey ? "#" : "");
  } else if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "g") {
    e.preventDefault();
    const dlg = document.getElementById("global-graph-dialog");
    if (dlg) {
      dlg.showModal();
      const defaultScope = getDefaultGlobalGraphScope();
      requestAnimationFrame(() => {
        if (!dlg.open) return;
        renderForceGraph(document.getElementById("global-graph-canvas"), "global", defaultScope);
      });
    }
  }
});

if ("serviceWorker" in navigator) {
  window.addEventListener("load", () => navigator.serviceWorker.register(`${basePath}/sw.js`).catch(() => {}));
}

markVisited(document.body.dataset.slug);
initExplorer();
renderThemeCanvas();
hydratePage();
if ("requestIdleCallback" in window) requestIdleCallback(() => { getGraphModel(); }, { timeout: 1400 });
else setTimeout(() => { getGraphModel(); }, 1200);
