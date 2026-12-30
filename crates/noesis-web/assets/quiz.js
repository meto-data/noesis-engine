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

const DARK_THEMES = new Set([
  "liquid-dark",
  "dark",
  "amoled",
  "carbon-black",
  "midnight-ink",
  "espresso-night",
  "deep-sea",
  "plum-dusk",
]);

const THEME_META_COLORS = {
  "liquid-light": "#EFF5FB",
  "liquid-dark": "#07101C",
  "light": "#F1F5F9",
  "dark": "#0B1120",
  "linen-light": "#F7F3EB",
  "olive-light": "#F8FAFC",
  "library-light": "#FBF6EC",
  "nord-light": "#ECEFF4",
  "amoled": "#000000",
  "carbon-black": "#090A0D",
  "midnight-ink": "#0C111E",
  "espresso-night": "#14100D",
  "deep-sea": "#020D1A",
  "plum-dusk": "#140F17",
};

const FONT_STACKS = [
  ["Plus Jakarta Sans", "Plus Jakarta Sans", '"Plus Jakarta Sans", "Adwaita Sans", "Inter", system-ui, -apple-system, "Segoe UI", sans-serif', "0em", "0em"],
  ["Inter", "Inter", '"Inter", "Plus Jakarta Sans", system-ui, -apple-system, "Segoe UI", sans-serif', "0em", "0em"],
  ["Source Sans 3", "Source Sans 3", '"Source Sans 3", "Open Sans", "Cantarell", "Noto Sans", "Segoe UI", sans-serif', "0em", "0em"],
  ["Lexend", "Lexend", '"Lexend", "DejaVu Sans", "Verdana", sans-serif', "0.01em", "0.02em"],
  ["Lora", "Lora", '"Lora", "Noto Serif", Georgia, "Droid Serif", serif', "0em", "0em"],
  ["Literata", "Literata", '"Literata", "Bookerly", "Charter", "Palatino Linotype", Georgia, serif', "0em", "0em"],
  ["Poppins", "Poppins", '"Poppins", "Montserrat", "Avenir Next", "Segoe UI", sans-serif', "0em", "0em"],
  ["Lato", "Lato", '"Lato", "Open Sans", "Source Sans 3", "Segoe UI", sans-serif', "0em", "0em"],
  ["Roboto", "Roboto", '"Roboto", "Inter", system-ui, -apple-system, "Segoe UI", sans-serif', "0em", "0em"],
  ["Open Sans", "Open Sans", '"Open Sans", "Cantarell", "Source Sans 3", "Noto Sans", "Segoe UI", sans-serif', "0em", "0em"],
  ["Quicksand", "Quicksand", '"Quicksand", "Montserrat", "Avenir Next", "Trebuchet MS", sans-serif', "0.005em", "0em"],
  ["Montserrat", "Montserrat", '"Montserrat", "URW Gothic", "Avenir Next", "Century Gothic", "Trebuchet MS", sans-serif', "0.005em", "0em"],
  ["Merriweather", "Merriweather", '"Merriweather", "DejaVu Serif", "Bookman Old Style", Georgia, serif', "0.005em", "0.01em"],
  ["Atkinson Hyperlegible", "Atkinson Hyperlegible", '"Atkinson Hyperlegible", "DejaVu Sans", "Verdana", "Geneva", sans-serif', "0.015em", "0.03em"],
  ["system-sans", "System Sans", 'system-ui, -apple-system, "Segoe UI", "Adwaita Sans", "Noto Sans", sans-serif', "0em", "0em"],
  ["dejavu-sans", "DejaVu Sans (Geniş Okunaklı)", '"DejaVu Sans", "Verdana", "Geneva", "Atkinson Hyperlegible", sans-serif', "0.025em", "0.06em"],
  ["bookerly", "Bookerly", '"Bookerly", "Literata", "Charter", "Palatino Linotype", "P052", Georgia, serif', "0em", "0em"],
  ["noto-serif", "Noto Serif", '"Noto Serif", "Lora", Georgia, "Droid Serif", serif', "0em", "0em"],
  ["liberation-sans", "Liberation Sans", '"Liberation Sans", "Nimbus Sans", "Helvetica Neue", Arial, sans-serif', "0em", "0em"],
  ["liberation-serif", "Liberation Serif", '"Liberation Serif", "Nimbus Roman", "Times New Roman", Times, serif', "0em", "0em"],
  ["dejavu-serif", "DejaVu Serif", '"DejaVu Serif", "URW Bookman", "Bookman Old Style", Georgia, serif', "0.008em", "0.015em"],
  ["jetbrains-mono", "JetBrains Mono", '"JetBrains Mono", "Fira Code", "Source Code Pro", "Liberation Mono", "DejaVu Sans Mono", "SFMono-Regular", Consolas, monospace', "-0.015em", "0em"],
];

const FONT_ALIASES = {
  "system": "system-sans",
  "open-sans": "Open Sans",
  "serif": "noto-serif",
  "mono": "jetbrains-mono",
};

const FONT_SIZE_SCOPES = {
  center: {
    scope: "center",
    key: "noesis-font-size",
    cssVar: "--base-font-size",
    min: 13,
    max: 22,
    fallback: 16,
    label: "Orta Alan (Sorular)",
    decLabel: "Orta alan yazı boyutunu küçült",
    incLabel: "Orta alan yazı boyutunu büyüt",
  },
  left: {
    scope: "left",
    key: "noesis-left-font-size",
    cssVar: "--left-font-size",
    min: 11,
    max: 19,
    fallback: 14,
    label: "Sol Panel (Bölümler)",
    decLabel: "Sol panel yazı boyutunu küçült",
    incLabel: "Sol panel yazı boyutunu büyüt",
  },
  right: {
    scope: "right",
    key: "noesis-right-font-size",
    cssVar: "--right-font-size",
    min: 11,
    max: 19,
    fallback: 13,
    label: "Sağ Panel (Harita & Analiz)",
    decLabel: "Sağ panel yazı boyutunu küçült",
    incLabel: "Sağ panel yazı boyutunu büyüt",
  },
};

const WIDTH_PRESETS = [
  ["narrow", "Dar"],
  ["balanced", "Dengeli"],
  ["wide", "Geniş"],
  ["full", "Tam"],
];

const GROUP_ORDER = [
  ["vize", "Vize Konuları"],
  ["final", "Final Konuları"],
];

const LETTERS = ["A", "B", "C", "D", "E", "F", "G", "H"];
const SVG_NS = "http://www.w3.org/2000/svg";
const AUTO_ADVANCE_MS = 1800;

const bodyEl = document.body;
const moduleId = bodyEl.dataset.moduleId || "quiz";
const dataUrl = bodyEl.dataset.dataUrl || "./data.json";
const storageKey = `noesis_quiz_v1:${moduleId}`;
const saltStorageKey = `noesis_quiz_salt_v1:${moduleId}`;
const qSaltStorageKey = `noesis_quiz_qsalt_v1:${moduleId}`;

const returnLinkEl = document.getElementById("quiz-return-link");
const drawerReturnLinkEl = document.getElementById("quiz-drawer-return-link");
const workspaceEl = document.getElementById("quiz-workspace");

const drawerBtn = document.getElementById("quiz-drawer-btn");
const mapToggleBtn = document.getElementById("quiz-map-toggle-btn");
const simBtn = document.getElementById("quiz-sim-btn");
const focusBtn = document.getElementById("quiz-focus-btn");
const themeBtn = document.getElementById("quiz-theme-btn");
const settingsBtn = document.getElementById("quiz-settings-btn");

const sidebarTotalEl = document.getElementById("quiz-sidebar-total");
const sectionsListEl = document.getElementById("quiz-sections-list");
const mistakesBtn = document.getElementById("quiz-mistakes-btn");
const mistakesCountEl = document.getElementById("quiz-mistakes-count");

const drawerDialog = document.getElementById("quiz-drawer-dialog");
const drawerSectionsEl = document.getElementById("quiz-drawer-sections");
const drawerMistakesBtn = document.getElementById("quiz-drawer-mistakes-btn");
const drawerMistakesCountEl = document.getElementById("quiz-drawer-mistakes-count");

const stageEl = document.getElementById("quiz-stage");
const bottomDockEl = document.getElementById("quiz-bottom-dock");
const prevBtn = document.getElementById("quiz-prev-btn");
const dockProgressEl = document.getElementById("quiz-dock-progress");
const dockDotsEl = document.getElementById("quiz-dock-dots");
const dockCounterEl = document.getElementById("quiz-dock-counter");
const nextBtn = document.getElementById("quiz-next-btn");

const rightRailEl = document.getElementById("quiz-right-rail");
const rightContentEl = document.getElementById("quiz-right-content");
const analyticsFabBtn = document.getElementById("quiz-analytics-fab");
const analyticsDrawerEl = document.getElementById("quiz-analytics-drawer");
const analyticsDrawerBodyEl = document.getElementById("quiz-analytics-drawer-body");
const analyticsCloseBtn = document.getElementById("quiz-analytics-close");
const mapDialog = document.getElementById("quiz-map-dialog");
const mapTabsEl = document.getElementById("quiz-map-tabs");
const mapDrawerContentEl = document.getElementById("quiz-map-drawer-content");

const simDialog = document.getElementById("quiz-sim-dialog");
const simBodyEl = document.getElementById("quiz-sim-body");
const settingsDialog = document.getElementById("quiz-settings-dialog");
const settingsTabsEl = document.getElementById("quiz-settings-tabs");
const settingsBodyEl = document.getElementById("quiz-settings-body");
let activeSettingsTab = 0;
let activeMapTab = 0;

const confirmDialog = document.getElementById("quiz-confirm-dialog");
const confirmTitleEl = document.getElementById("quiz-confirm-title");
const confirmBodyEl = document.getElementById("quiz-confirm-body");
const confirmCancelBtn = document.getElementById("quiz-confirm-cancel");
const confirmOkBtn = document.getElementById("quiz-confirm-ok");

const tipBackdropEl = document.getElementById("quiz-tip-backdrop");
const tipPopoverEl = document.getElementById("quiz-tip-popover");
const tipTermEl = document.getElementById("quiz-tip-term");
const tipDefEl = document.getElementById("quiz-tip-def");
const tipCloseBtn = document.getElementById("quiz-tip-close");

let quizData = null;
let questionMap = new Map();
let sectionMap = new Map();
let sectionQuestionsMap = new Map();
let activeQuestions = [];
let activeNotice = "";
let activeNoticeIsInfo = false;
let focusedOptionIdx = -1;
let autoAdvanceTimer = 0;
let activeTipButton = null;

let simAnswers = {};
let simFinished = false;
let simSelectedIds = new Set();
let simSeedValue = "";
let simQuestionIds = [];
let simShuffledOrderMap = new Map();
let simRetryMode = false;
let simRetryQuestionIds = [];
let simRetryAnswers = {};

let examFinished = false;
let mistakeQuestionIds = [];
let mistakeFilterSectionId = "";
let mistakeAnswers = {};
let expandedDistractors = new Map();
let confirmHandler = null;
let sessionSalt = "";
let questionShuffleSalt = "";
const sliderRectMemory = new Map();
let sliderResizeRaf = 0;

function measureRelativeRect(container, target) {
  if (target.offsetParent === container) {
    const x = Math.round(target.offsetLeft);
    const y = Math.round(target.offsetTop);
    const w = Math.round(target.offsetWidth);
    const h = Math.round(target.offsetHeight);
    if (w <= 0 || h <= 0) return null;
    return { x, y, w, h };
  }
  const cRect = container.getBoundingClientRect();
  const tRect = target.getBoundingClientRect();
  if (cRect.width === 0 || cRect.height === 0 || tRect.width === 0 || tRect.height === 0) {
    return null;
  }
  return {
    x: tRect.left - cRect.left + container.scrollLeft - container.clientLeft,
    y: tRect.top - cRect.top + container.scrollTop - container.clientTop,
    w: tRect.width,
    h: tRect.height,
  };
}

function applyPillRect(pill, rect) {
  pill.style.width = `${rect.w}px`;
  pill.style.height = `${rect.h}px`;
  pill.style.transform = `translate3d(${rect.x}px, ${rect.y}px, 0)`;
}

let quizSliderRO = null;
function ensureQuizSliderObserver() {
  if (!quizSliderRO && typeof ResizeObserver !== "undefined") {
    quizSliderRO = new ResizeObserver((entries) => {
      for (const entry of entries) {
        const container = entry.target;
        if (!container.isConnected) {
          quizSliderRO.unobserve(container);
          continue;
        }
        const key = container.dataset.sliderKey || "";
        const variantClass = container.dataset.sliderVariant || "";
        const activeEl = findActiveSliderTarget(container);
        if (activeEl) {
          syncLiquidSlider(container, activeEl, { key, variantClass, instant: true });
        }
      }
    });
  }
  return quizSliderRO;
}

function unobserveSliderHostsIn(root) {
  if (!quizSliderRO || !root) return;
  if (root.classList?.contains("quiz-slider-host")) {
    quizSliderRO.unobserve(root);
  }
  root.querySelectorAll?.(".quiz-slider-host").forEach((node) => {
    quizSliderRO.unobserve(node);
  });
}

function releaseInstantNextFrame(pill) {
  requestAnimationFrame(() => {
    if (pill.isConnected) pill.classList.remove("is-instant");
  });
}

function syncLiquidSlider(container, activeEl, options = {}) {
  if (!container) return;
  const { key = "", variantClass = "", instant = false, _retried = false } = options;

  container.classList.add("quiz-slider-host");
  if (key) container.dataset.sliderKey = key;
  if (variantClass) container.dataset.sliderVariant = variantClass;
  ensureQuizSliderObserver()?.observe(container);

  let pill = container.querySelector(":scope > .quiz-slider-pill");
  const isNewPill = !pill;
  if (!pill) {
    pill = el("span", `quiz-slider-pill${variantClass ? ` ${variantClass}` : ""}`);
    pill.setAttribute("aria-hidden", "true");
    pill.dataset.unplaced = "1";
    container.insertBefore(pill, container.firstChild);
  } else if (variantClass && !pill.classList.contains(variantClass)) {
    pill.classList.add(variantClass);
  }

  if (!activeEl || !container.contains(activeEl)) {
    pill.classList.add("is-hidden");
    container.dataset.sliderHidden = "1";
    return;
  }

  if (activeEl.closest("[hidden]")) {
    pill.classList.add("is-hidden");
    container.dataset.sliderHidden = "1";
    return;
  }

  const rect = measureRelativeRect(container, activeEl);
  if (!rect) {
    if (!_retried) {
      requestAnimationFrame(() => {
        syncLiquidSlider(container, activeEl, { key, variantClass, instant, _retried: true });
      });
    }
    return;
  }

  const needsInitialPlace = isNewPill || pill.dataset.unplaced === "1";
  const wasHidden = pill.classList.contains("is-hidden") || container.dataset.sliderHidden === "1";
  const prev = key ? sliderRectMemory.get(key) : null;
  delete pill.dataset.unplaced;
  delete container.dataset.sliderHidden;

  if (instant) {
    pill.classList.add("is-instant");
    pill.classList.remove("is-hidden");
    applyPillRect(pill, rect);
    releaseInstantNextFrame(pill);
  } else if ((needsInitialPlace || wasHidden) && prev) {
    pill.classList.add("is-instant");
    pill.classList.remove("is-hidden");
    applyPillRect(pill, prev);
    void pill.offsetWidth;
    pill.classList.remove("is-instant");
    applyPillRect(pill, rect);
  } else if (needsInitialPlace) {
    pill.classList.add("is-instant");
    pill.classList.remove("is-hidden");
    applyPillRect(pill, rect);
    releaseInstantNextFrame(pill);
  } else {
    pill.classList.remove("is-hidden");
    applyPillRect(pill, rect);
  }

  if (key) sliderRectMemory.set(key, rect);
}

function clearMapSliderMemory() {
  sliderRectMemory.delete("map-rail");
  sliderRectMemory.delete("map-dialog");
}

function findActiveSliderTarget(container) {
  if (!container) return null;
  const variant = container.dataset.sliderVariant || "";
  if (variant === "is-map") return container.querySelector(".quiz-map-cell.is-current");
  if (variant === "is-sec") return container.querySelector(".quiz-section-btn.is-active");
  if (variant === "is-ring") return container.querySelector(".theme-card.is-active");
  return container.querySelector(".lh-btn.is-active, .is-active");
}

function syncAllVisibleSlidersInstant() {
  document.querySelectorAll(".quiz-slider-host").forEach((container) => {
    const key = container.dataset.sliderKey || "";
    const variantClass = container.dataset.sliderVariant || "";
    const activeEl = findActiveSliderTarget(container);
    syncLiquidSlider(container, activeEl, { key, variantClass, instant: true });
  });
}

let state = {
  sectionId: "",
  currentIndex: 0,
  mode: "instant",
  analyticsScope: "all",
  practiceMistakes: false,
  inSimulation: false,
  focusMode: false,
  autoAdvance: false,
  shuffleOptions: true,
  shuffleQuestions: false,
  collapsedGroups: {},
  answers: {},
};

function el(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined && text !== null) node.textContent = String(text);
  return node;
}

function svgEl(tag, attrs) {
  const node = document.createElementNS(SVG_NS, tag);
  if (attrs) {
    for (const [k, v] of Object.entries(attrs)) {
      node.setAttribute(k, String(v));
    }
  }
  return node;
}

function createChevronSvg() {
  const svg = svgEl("svg", {
    class: "quiz-group-chevron",
    width: "16",
    height: "16",
    viewBox: "0 0 24 24",
    fill: "none",
    stroke: "currentColor",
    "stroke-width": "2.2",
    "stroke-linecap": "round",
    "stroke-linejoin": "round",
    "aria-hidden": "true",
  });
  svg.appendChild(svgEl("path", { d: "m6 9 6 6 6-6" }));
  return svg;
}

function trLower(s) {
  return String(s || "")
    .normalize("NFC")
    .replace(/I\u0307/g, "i")
    .replace(/İ/g, "i")
    .replace(/I/g, "ı")
    .toLowerCase();
}

function isWordChar(ch) {
  if (!ch) return false;
  return /[\p{L}\p{N}_]/u.test(ch);
}

function makeRandomSalt() {
  if (window.crypto && typeof window.crypto.getRandomValues === "function") {
    const buf = new Uint32Array(2);
    window.crypto.getRandomValues(buf);
    return `${buf[0].toString(16)}-${buf[1].toString(16)}`;
  }
  return `${Date.now().toString(16)}-${Math.floor(Math.random() * 0xffffffff).toString(16)}`;
}

function getOrCreateSessionSalt() {
  try {
    const existing = sessionStorage.getItem(saltStorageKey);
    if (existing) return existing;
    const salt = makeRandomSalt();
    sessionStorage.setItem(saltStorageKey, salt);
    return salt;
  } catch {
    return `${Date.now().toString(16)}`;
  }
}

function getOrCreateQuestionShuffleSalt() {
  try {
    const existing = sessionStorage.getItem(qSaltStorageKey);
    if (existing) return existing;
    const salt = makeRandomSalt();
    sessionStorage.setItem(qSaltStorageKey, salt);
    return salt;
  } catch {
    return `${Date.now().toString(16)}`;
  }
}

function rotateQuestionShuffleSalt() {
  let next = makeRandomSalt();
  if (next === questionShuffleSalt) {
    next = `${next}-r`;
  }
  questionShuffleSalt = next;
  try {
    sessionStorage.setItem(qSaltStorageKey, next);
  } catch {}
  return next;
}

function hash64(str) {
  let h = 0xcbf29ce484222325n;
  const s = String(str || "");
  for (let i = 0; i < s.length; i++) {
    h ^= BigInt(s.charCodeAt(i));
    h = BigInt.asUintN(64, h * 0x100000001b3n);
  }
  return h;
}

function splitmix64(seed) {
  let s = BigInt.asUintN(64, typeof seed === "bigint" ? seed : BigInt(seed));
  return () => {
    s = BigInt.asUintN(64, s + 0x9e3779b97f4a7c15n);
    let z = s;
    z = BigInt.asUintN(64, (z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n);
    z = BigInt.asUintN(64, (z ^ (z >> 27n)) * 0x94d049bb133111ebn);
    z = z ^ (z >> 31n);
    return Number(z >> 11n) / 9007199254740992;
  };
}

function shuffleArray(items, rng) {
  const arr = items.slice();
  for (let i = arr.length - 1; i > 0; i--) {
    const j = Math.floor(rng() * (i + 1));
    const tmp = arr[i];
    arr[i] = arr[j];
    arr[j] = tmp;
  }
  return arr;
}

function loadState() {
  try {
    const raw = localStorage.getItem(storageKey);
    if (!raw) return;
    const parsed = JSON.parse(raw);
    if (!parsed || typeof parsed !== "object") return;
    if (typeof parsed.sectionId === "string") state.sectionId = parsed.sectionId;
    if (typeof parsed.currentIndex === "number" && Number.isFinite(parsed.currentIndex)) {
      state.currentIndex = Math.max(0, Math.floor(parsed.currentIndex));
    }
    if (parsed.mode === "instant" || parsed.mode === "exam") state.mode = parsed.mode;
    if (parsed.analyticsScope === "all" || parsed.analyticsScope === "vize" || parsed.analyticsScope === "final") {
      state.analyticsScope = parsed.analyticsScope;
    }
    if (typeof parsed.focusMode === "boolean") state.focusMode = parsed.focusMode;
    if (typeof parsed.autoAdvance === "boolean") state.autoAdvance = parsed.autoAdvance;
    if (typeof parsed.shuffleOptions === "boolean") state.shuffleOptions = parsed.shuffleOptions;
    if (typeof parsed.shuffleQuestions === "boolean") state.shuffleQuestions = parsed.shuffleQuestions;
    if (parsed.collapsedGroups && typeof parsed.collapsedGroups === "object" && !Array.isArray(parsed.collapsedGroups)) {
      state.collapsedGroups = parsed.collapsedGroups;
    }
    if (parsed.answers && typeof parsed.answers === "object" && !Array.isArray(parsed.answers)) {
      state.answers = parsed.answers;
    }
  } catch {}
}

function saveState() {
  try {
    const payload = {
      sectionId: state.sectionId,
      currentIndex: state.currentIndex,
      mode: state.mode,
      analyticsScope: state.analyticsScope,
      focusMode: state.focusMode,
      autoAdvance: state.autoAdvance,
      shuffleOptions: state.shuffleOptions,
      shuffleQuestions: state.shuffleQuestions,
      collapsedGroups: state.collapsedGroups,
      answers: state.answers,
    };
    localStorage.setItem(storageKey, JSON.stringify(payload));
  } catch {}
}

function isSimSession() {
  return state.inSimulation || simRetryMode;
}

function currentAnswerMap() {
  if (simRetryMode) return simRetryAnswers;
  if (state.inSimulation) return simAnswers;
  if (state.practiceMistakes) return mistakeAnswers;
  return state.answers;
}

function isExamFlowActive() {
  return !simRetryMode && !state.practiceMistakes && (state.inSimulation || state.mode === "exam");
}

function isSummaryActive() {
  return (state.inSimulation && !simRetryMode && simFinished)
    || (!state.inSimulation && !state.practiceMistakes && state.mode === "exam" && examFinished);
}

function shouldRevealResult(rec) {
  if (!rec) return false;
  if (simRetryMode || state.practiceMistakes) return true;
  if (state.inSimulation) return simFinished;
  return state.mode === "instant" || examFinished;
}

function clearAutoAdvance() {
  if (autoAdvanceTimer) {
    clearTimeout(autoAdvanceTimer);
    autoAdvanceTimer = 0;
  }
}

function getSortedTooltipEntries(tooltips) {
  if (!tooltips || typeof tooltips !== "object") return [];
  const entries = [];
  for (const [term, def] of Object.entries(tooltips)) {
    const cleanTerm = String(term || "").trim().normalize("NFC");
    const cleanDef = String(def || "").trim();
    if (cleanTerm && cleanDef) {
      entries.push({ term: cleanTerm, lower: trLower(cleanTerm), def: cleanDef });
    }
  }
  entries.sort((a, b) => b.lower.length - a.lower.length);
  return entries;
}

function appendTextWithTooltips(parent, segment, tipEntries) {
  if (!segment) return;
  if (!tipEntries || !tipEntries.length) {
    parent.appendChild(document.createTextNode(segment));
    return;
  }
  const normSeg = segment.normalize("NFC");
  const lowerSeg = trLower(normSeg);
  let cursor = 0;
  let plainStart = 0;
  while (cursor < normSeg.length) {
    let matched = null;
    for (let i = 0; i < tipEntries.length; i++) {
      const entry = tipEntries[i];
      if (!lowerSeg.startsWith(entry.lower, cursor)) continue;
      const before = cursor > 0 ? normSeg[cursor - 1] : "";
      const afterIdx = cursor + entry.term.length;
      const after = afterIdx < normSeg.length ? normSeg[afterIdx] : "";
      if (!isWordChar(before) && !isWordChar(after)) {
        matched = entry;
        break;
      }
    }
    if (matched) {
      if (cursor > plainStart) {
        parent.appendChild(document.createTextNode(normSeg.slice(plainStart, cursor)));
      }
      const btn = el("button", "quiz-term-tip", normSeg.slice(cursor, cursor + matched.term.length));
      btn.type = "button";
      btn.dataset.tipTerm = matched.term;
      btn.dataset.tipDef = matched.def;
      parent.appendChild(btn);
      cursor += matched.term.length;
      plainStart = cursor;
    } else {
      cursor += 1;
    }
  }
  if (plainStart < normSeg.length) {
    parent.appendChild(document.createTextNode(normSeg.slice(plainStart)));
  }
}

function formatRichText(text, tooltips) {
  const frag = document.createDocumentFragment();
  const src = String(text || "");
  if (!src) return frag;
  const tipEntries = Array.isArray(tooltips)
    ? tooltips
    : tooltips
      ? getSortedTooltipEntries(tooltips)
      : [];
  const lines = src.split("\n");
  for (let lineIdx = 0; lineIdx < lines.length; lineIdx++) {
    if (lineIdx > 0) frag.appendChild(document.createElement("br"));
    const line = lines[lineIdx];
    let i = 0;
    let buf = "";
    const flush = (target) => {
      if (buf) {
        appendTextWithTooltips(target, buf, tipEntries);
        buf = "";
      }
    };
    while (i < line.length) {
      if (line[i] === "*" && line[i + 1] === "*") {
        const end = line.indexOf("**", i + 2);
        if (end > i + 2) {
          flush(frag);
          const strong = document.createElement("strong");
          appendTextWithTooltips(strong, line.slice(i + 2, end), tipEntries);
          frag.appendChild(strong);
          i = end + 2;
          continue;
        }
      }
      if (line[i] === "_" && !isWordChar(i > 0 ? line[i - 1] : "")) {
        const end = line.indexOf("_", i + 1);
        if (end > i + 1 && !isWordChar(end + 1 < line.length ? line[end + 1] : "")) {
          flush(frag);
          const under = document.createElement("u");
          appendTextWithTooltips(under, line.slice(i + 1, end), tipEntries);
          frag.appendChild(under);
          i = end + 1;
          continue;
        }
      }
      buf += line[i];
      i += 1;
    }
    flush(frag);
  }
  return frag;
}

function isTipOpen() {
  return Boolean(tipPopoverEl && tipPopoverEl.classList.contains("is-open"));
}

function isAnalyticsDrawerOpen() {
  return Boolean(analyticsDrawerEl && analyticsDrawerEl.classList.contains("is-open"));
}

function showTooltip(btn) {
  if (!tipPopoverEl || !tipTermEl || !tipDefEl || !btn) return;
  activeTipButton = btn;
  tipTermEl.textContent = btn.dataset.tipTerm || "";
  tipDefEl.textContent = btn.dataset.tipDef || "";
  tipPopoverEl.removeAttribute("hidden");
  if (tipBackdropEl) tipBackdropEl.removeAttribute("hidden");

  const isMobile = window.innerWidth <= 767;
  if (isMobile) {
    tipPopoverEl.style.left = "";
    tipPopoverEl.style.top = "";
    tipPopoverEl.style.maxHeight = "";
    if (tipBackdropEl) {
      tipBackdropEl.classList.add("is-open");
      tipBackdropEl.setAttribute("aria-hidden", "false");
    }
  } else {
    if (tipBackdropEl) {
      tipBackdropEl.classList.remove("is-open");
      tipBackdropEl.setAttribute("aria-hidden", "true");
    }
    const maxH = Math.max(120, window.innerHeight - 24);
    tipPopoverEl.style.maxHeight = `${maxH}px`;
    const rect = btn.getBoundingClientRect();
    const pw = tipPopoverEl.offsetWidth || 280;
    const ph = Math.min(tipPopoverEl.offsetHeight || 96, maxH);
    let left = rect.left + rect.width / 2 - pw / 2;
    let top = rect.bottom + 8;
    if (left + pw > window.innerWidth - 12) left = window.innerWidth - pw - 12;
    if (left < 12) left = 12;
    if (top + ph > window.innerHeight - 12) {
      if (rect.top - ph - 8 >= 12) {
        top = rect.top - ph - 8;
      } else {
        top = Math.max(12, window.innerHeight - ph - 12);
      }
    }
    tipPopoverEl.style.left = `${Math.round(left)}px`;
    tipPopoverEl.style.top = `${Math.round(top)}px`;
  }
  tipPopoverEl.classList.add("is-open");
  tipPopoverEl.setAttribute("aria-hidden", "false");
}

function hideTooltip() {
  activeTipButton = null;
  if (tipPopoverEl) {
    tipPopoverEl.classList.remove("is-open");
    tipPopoverEl.setAttribute("aria-hidden", "true");
  }
  if (tipBackdropEl) {
    tipBackdropEl.classList.remove("is-open");
    tipBackdropEl.setAttribute("aria-hidden", "true");
  }
}

function applyThemeChoice(id) {
  localStorage.setItem("noesis-theme", id);
  document.documentElement.setAttribute("saved-theme", id);
  const metaTheme = document.querySelector('meta[name="theme-color"]');
  if (metaTheme && THEME_META_COLORS[id]) {
    metaTheme.setAttribute("content", THEME_META_COLORS[id]);
  }
}

function resolveFontStack(key) {
  if (!key) return FONT_STACKS[0];
  const lower = String(key).trim().toLowerCase();
  const direct = FONT_STACKS.find((f) => f[0].toLowerCase() === lower || f[1].toLowerCase() === lower);
  if (direct) return direct;
  const aliasId = FONT_ALIASES[lower];
  if (aliasId) {
    return FONT_STACKS.find((f) => f[0] === aliasId) || FONT_STACKS[0];
  }
  return FONT_STACKS[0];
}

function applyFontVars(key) {
  const match = resolveFontStack(key);
  document.documentElement.style.setProperty("--font-sans", match[2]);
  document.documentElement.style.setProperty("--font-letter-spacing", match[3] || "0em");
  document.documentElement.style.setProperty("--font-word-spacing", match[4] || "0em");
  requestAnimationFrame(() => syncAllVisibleSlidersInstant());
  return match;
}

function applyFontChoice(key) {
  const match = applyFontVars(key);
  try {
    localStorage.setItem("noesis-font-family", match[0]);
  } catch {}
  return match;
}

function normalizeScopedFontSize(scope, raw) {
  const parsed = typeof raw === "number" ? raw : parseInt(String(raw || ""), 10);
  if (!Number.isFinite(parsed)) return scope.fallback;
  return Math.min(scope.max, Math.max(scope.min, Math.round(parsed)));
}

function setScopedFontSizeVar(scope, raw) {
  const clamped = normalizeScopedFontSize(scope, raw);
  document.documentElement.style.setProperty(scope.cssVar, `${clamped}px`);
  requestAnimationFrame(() => syncAllVisibleSlidersInstant());
  return clamped;
}

function applyScopedFontSize(scope, px) {
  const clamped = setScopedFontSizeVar(scope, px);
  try {
    localStorage.setItem(scope.key, `${clamped}px`);
  } catch {}
  return clamped;
}

function readScopedFontSize(scope) {
  const stored = (() => {
    try {
      return localStorage.getItem(scope.key) || "";
    } catch {
      return "";
    }
  })();
  const raw = stored || getComputedStyle(document.documentElement).getPropertyValue(scope.cssVar);
  return normalizeScopedFontSize(scope, raw);
}

function getEffectiveSectionGroup(sec) {
  if (!sec) return "final";
  if (sec.group === "vize") return "vize";
  if (sec.group === "final") return "final";
  const hay = `${sec.id || ""} ${sec.short_title || ""} ${sec.title || ""}`.toLocaleLowerCase("tr-TR");
  if (hay.includes("final")) return "final";
  if (hay.includes("vize")) return "vize";
  return "final";
}

function applyLineHeightChoice(lh) {
  const raw = String(lh);
  const norm = raw === "1.5" ? "1.45" : raw === "1.9" ? "1.95" : raw;
  const allowed = ["1.45", "1.7", "1.95"];
  const val = allowed.includes(norm) ? norm : "1.7";
  localStorage.setItem("noesis-line-height", val);
  document.documentElement.style.setProperty("--line-height", val);
  return val;
}

function applyWidthChoice(val) {
  const allowed = WIDTH_PRESETS.map(([k]) => k);
  const next = allowed.includes(String(val)) ? String(val) : "balanced";
  try {
    localStorage.setItem("noesis-quiz-width", next);
  } catch {}
  document.documentElement.setAttribute("data-quiz-width", next);
  requestAnimationFrame(() => syncAllVisibleSlidersInstant());
  setTimeout(() => syncAllVisibleSlidersInstant(), 260);
  return next;
}

function updateRangeFill(rangeEl) {
  if (!rangeEl) return;
  const min = Number(rangeEl.min) || 13;
  const max = Number(rangeEl.max) || 22;
  const val = Number(rangeEl.value) || 16;
  const pct = ((val - min) / Math.max(1, max - min)) * 100;
  rangeEl.style.background = `linear-gradient(90deg, var(--navy-gloss) ${pct}%, var(--divider) ${pct}%)`;
}

let activePickerCleanup = null;
function closeActivePicker() {
  if (activePickerCleanup) {
    activePickerCleanup();
    activePickerCleanup = null;
  }
}

function createPickerChevronSvg() {
  const svg = svgEl("svg", {
    width: "15",
    height: "15",
    viewBox: "0 0 24 24",
    fill: "none",
    stroke: "currentColor",
    "stroke-width": "2.2",
    "stroke-linecap": "round",
    "stroke-linejoin": "round",
    "aria-hidden": "true",
  });
  svg.appendChild(svgEl("path", { d: "m6 9 6 6 6-6" }));
  return svg;
}

function createPickerCloseSvg() {
  const svg = svgEl("svg", {
    width: "16",
    height: "16",
    viewBox: "0 0 24 24",
    fill: "none",
    stroke: "currentColor",
    "stroke-width": "2.2",
    "stroke-linecap": "round",
    "aria-hidden": "true",
  });
  svg.appendChild(svgEl("path", { d: "M18 6 6 18" }));
  svg.appendChild(svgEl("path", { d: "m6 6 12 12" }));
  return svg;
}

function createPickerCheckSvg() {
  const svg = svgEl("svg", {
    width: "13",
    height: "13",
    viewBox: "0 0 24 24",
    fill: "none",
    stroke: "currentColor",
    "stroke-width": "3",
    "stroke-linecap": "round",
    "stroke-linejoin": "round",
    "aria-hidden": "true",
  });
  svg.appendChild(svgEl("polyline", { points: "20 6 9 17 4 12" }));
  return svg;
}

function openPicker(triggerEl, title, options, currentVal, onSelect) {
  if (!triggerEl) return;
  const isSame = triggerEl.getAttribute("aria-expanded") === "true";
  closeActivePicker();
  if (isSame) return;

  triggerEl.setAttribute("aria-expanded", "true");
  const isSheet = window.innerWidth <= 767;
  const backdrop = el("div", `cj-mm-picker-backdrop${isSheet ? "" : " is-transparent"}`);
  const panel = el("div", isSheet ? "cj-mm-picker-sheet" : "cj-mm-picker-dropdown");
  panel.setAttribute("role", "listbox");
  panel.setAttribute("aria-label", title || "Seçim");

  if (isSheet) {
    const grip = el("div", "cj-mm-picker-sheet-grip");
    const head = el("div", "cj-mm-picker-sheet-head");
    const heading = el("h3", "cj-mm-picker-sheet-title", title || "Seçim");
    const closeBtn = el("button", "icon-orb small");
    closeBtn.type = "button";
    closeBtn.setAttribute("aria-label", "Kapat");
    closeBtn.appendChild(createPickerCloseSvg());
    closeBtn.addEventListener("click", closeActivePicker);
    head.append(heading, closeBtn);
    panel.append(grip, head);
  }

  const optionButtons = [];
  let activeOptionIdx = Math.max(0, options.findIndex((o) => o.value === currentVal));

  for (let i = 0; i < options.length; i++) {
    const opt = options[i];
    const isActive = opt.value === currentVal;
    const btn = el("button", `cj-mm-picker-option${isActive ? " is-active" : ""}`);
    btn.type = "button";
    btn.setAttribute("role", "option");
    btn.setAttribute("aria-selected", isActive ? "true" : "false");
    const labelSpan = el("span", "", opt.label);
    if (opt.previewFont) labelSpan.style.fontFamily = opt.previewFont;
    if (opt.letterSpacing) labelSpan.style.letterSpacing = opt.letterSpacing;
    if (opt.wordSpacing) labelSpan.style.wordSpacing = opt.wordSpacing;
    btn.appendChild(labelSpan);
    if (isActive) {
      const checkWrap = el("span", "cj-mm-picker-check");
      checkWrap.setAttribute("aria-hidden", "true");
      checkWrap.appendChild(createPickerCheckSvg());
      btn.appendChild(checkWrap);
    }
    btn.addEventListener("click", () => {
      closeActivePicker();
      if (typeof onSelect === "function") onSelect(opt.value);
      triggerEl.focus?.({ preventScroll: true });
    });
    optionButtons.push(btn);
    panel.appendChild(btn);
  }

  const hostParent = triggerEl.closest("dialog") || document.body;
  hostParent.append(backdrop, panel);

  if (!isSheet) {
    const r = triggerEl.getBoundingClientRect();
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

  const activeOptEl = optionButtons[activeOptionIdx];
  if (activeOptEl) {
    activeOptEl.scrollIntoView({ block: "nearest" });
    activeOptEl.focus({ preventScroll: true });
  }

  const onKey = (ev) => {
    if (ev.key === "Escape") {
      ev.preventDefault();
      ev.stopPropagation();
      closeActivePicker();
      triggerEl.focus?.({ preventScroll: true });
      return;
    }
    if (!optionButtons.length) return;
    if (ev.key === "ArrowDown" || ev.key === "ArrowUp" || ev.key === "Home" || ev.key === "End") {
      ev.preventDefault();
      ev.stopPropagation();
      if (ev.key === "Home") activeOptionIdx = 0;
      else if (ev.key === "End") activeOptionIdx = optionButtons.length - 1;
      else if (ev.key === "ArrowDown") activeOptionIdx = (activeOptionIdx + 1) % optionButtons.length;
      else activeOptionIdx = (activeOptionIdx - 1 + optionButtons.length) % optionButtons.length;
      const target = optionButtons[activeOptionIdx];
      target.focus({ preventScroll: true });
      target.scrollIntoView({ block: "nearest" });
    }
  };
  const onResize = () => closeActivePicker();
  backdrop.addEventListener("click", closeActivePicker);
  window.addEventListener("keydown", onKey, true);
  window.addEventListener("resize", onResize, { passive: true });
  activePickerCleanup = () => {
    triggerEl.setAttribute("aria-expanded", "false");
    backdrop.remove();
    panel.remove();
    window.removeEventListener("keydown", onKey, true);
    window.removeEventListener("resize", onResize);
  };
}

function openConfirmDialog({ title, body, okLabel, onConfirm }) {
  if (!confirmDialog || !confirmTitleEl || !confirmBodyEl || !confirmOkBtn || !confirmCancelBtn) {
    if (onConfirm) onConfirm();
    return;
  }
  confirmTitleEl.textContent = title || "Onay";
  confirmBodyEl.textContent = body || "Bu işlemi gerçekleştirmek istediğinize emin misiniz?";
  confirmOkBtn.textContent = okLabel || "Onayla";
  confirmHandler = onConfirm || null;
  confirmDialog.showModal();
}

function getDisplayOptions(question) {
  const raw = Array.isArray(question.options) ? question.options : [];
  let ordered = raw.map((opt, idx) => ({
    originalKey: opt.key || LETTERS[idx] || String(idx + 1),
    text: opt.text || "",
    is_correct: Boolean(opt.is_correct || (question.correct_key && opt.key === question.correct_key)),
    explanation: opt.explanation || "",
  }));

  if (isSimSession() && simShuffledOrderMap.has(question.id)) {
    const order = simShuffledOrderMap.get(question.id);
    const byKey = new Map(ordered.map((o) => [o.originalKey, o]));
    const mapped = order.map((k) => byKey.get(k)).filter(Boolean);
    if (mapped.length === ordered.length) {
      ordered = mapped;
    }
  } else if (state.shuffleOptions && !isSimSession()) {
    const rng = splitmix64(hash64(`${sessionSalt}:${moduleId}:opt:${question.id}`));
    ordered = shuffleArray(ordered, rng);
  }

  return ordered.map((opt, idx) => ({
    ...opt,
    displayKey: LETTERS[idx] || String(idx + 1),
  }));
}

function getGlobalWrongQuestionIds() {
  if (!quizData) return [];
  const ids = [];
  for (const q of quizData.questions || []) {
    const rec = state.answers[q.id];
    if (rec && rec.isCorrect === false) ids.push(q.id);
  }
  return ids;
}

function getSectionWrongQuestionIds(secId) {
  const qs = sectionQuestionsMap.get(secId) || [];
  const ids = [];
  for (const q of qs) {
    const rec = state.answers[q.id];
    if (rec && rec.isCorrect === false) ids.push(q.id);
  }
  return ids;
}

function getSimWrongQuestionIds() {
  const ids = [];
  for (const qId of simQuestionIds) {
    const rec = simAnswers[qId];
    if (rec && rec.isCorrect === false) ids.push(qId);
  }
  return ids;
}

function buildActiveQuestions() {
  activeNotice = "";
  activeNoticeIsInfo = false;
  if (!quizData) {
    activeQuestions = [];
    return;
  }

  if (simRetryMode) {
    activeQuestions = simRetryQuestionIds.map((id) => questionMap.get(id)).filter(Boolean);
    if (activeQuestions.length) {
      activeNotice = `Simülasyon yanlışları tekrarı: ${activeQuestions.length} soru listeleniyor. Normal çalışma ilerlemeniz etkilenmez.`;
      activeNoticeIsInfo = true;
    }
    return;
  }

  if (state.inSimulation) {
    activeQuestions = simQuestionIds.map((id) => questionMap.get(id)).filter(Boolean);
    return;
  }

  if (state.practiceMistakes) {
    const baseMistakes = mistakeQuestionIds.map((id) => questionMap.get(id)).filter(Boolean);
    if (state.shuffleQuestions && baseMistakes.length > 1) {
      const rng = splitmix64(hash64(`${questionShuffleSalt}:${moduleId}:m:${mistakeFilterSectionId || "all"}`));
      activeQuestions = shuffleArray(baseMistakes, rng);
    } else {
      activeQuestions = baseMistakes;
    }
    if (activeQuestions.length) {
      const sec = mistakeFilterSectionId ? sectionMap.get(mistakeFilterSectionId) : null;
      activeNotice = sec
        ? `${sec.short_title || sec.title} yanlışları modu: ${activeQuestions.length} soru tekrar ediliyor.`
        : `Yanlışlarım modu aktif: Daha önce yanlış cevapladığınız ${activeQuestions.length} soru listeleniyor.`;
      activeNoticeIsInfo = true;
    }
    return;
  }

  const baseList = (sectionQuestionsMap.get(state.sectionId) || []).slice();
  if (state.shuffleQuestions && baseList.length > 1) {
    const rng = splitmix64(hash64(`${questionShuffleSalt}:${moduleId}:q:${state.sectionId}`));
    activeQuestions = shuffleArray(baseList, rng);
  } else {
    activeQuestions = baseList;
  }
}

function isGroupExpanded(groupKey) {
  if (state.collapsedGroups && typeof state.collapsedGroups[groupKey] === "boolean") {
    return !state.collapsedGroups[groupKey];
  }
  const totalSections = quizData && Array.isArray(quizData.sections) ? quizData.sections.length : 0;
  if (totalSections <= 6) return true;
  const activeSec = sectionMap.get(state.sectionId);
  if (activeSec && getEffectiveSectionGroup(activeSec) === groupKey) return true;
  if (groupKey === "final") return true;
  return false;
}

function ensureGroupExpandedForSection(secId) {
  const sec = sectionMap.get(secId);
  if (!sec) return;
  const effGroup = getEffectiveSectionGroup(sec);
  if (state.collapsedGroups && state.collapsedGroups[effGroup] === true) {
    state.collapsedGroups[effGroup] = false;
  }
}

function jumpToSection(secId, closeDrawerOrMap) {
  if (!sectionMap.has(secId)) return;
  clearAutoAdvance();
  state.practiceMistakes = false;
  mistakeFilterSectionId = "";
  mistakeQuestionIds = [];
  mistakeAnswers = {};
  state.inSimulation = false;
  simRetryMode = false;
  simFinished = false;
  examFinished = false;
  state.sectionId = secId;
  state.currentIndex = 0;
  focusedOptionIdx = -1;
  clearMapSliderMemory();
  ensureGroupExpandedForSection(secId);
  saveState();
  buildActiveQuestions();
  renderAll();
  if (closeDrawerOrMap) {
    if (drawerDialog?.open) drawerDialog.close();
    if (mapDialog?.open) mapDialog.close();
    toggleAnalyticsDrawer(false);
  }
}

function startMistakesRetry(sectionId = "") {
  clearAutoAdvance();
  const ids = sectionId ? getSectionWrongQuestionIds(sectionId) : getGlobalWrongQuestionIds();
  if (!ids.length) return;
  state.inSimulation = false;
  simRetryMode = false;
  simFinished = false;
  examFinished = false;
  state.practiceMistakes = true;
  mistakeFilterSectionId = sectionId;
  mistakeQuestionIds = ids.slice();
  mistakeAnswers = {};
  state.currentIndex = 0;
  focusedOptionIdx = -1;
  clearMapSliderMemory();
  buildActiveQuestions();
  renderAll();
  if (drawerDialog?.open) drawerDialog.close();
  if (mapDialog?.open) mapDialog.close();
}

function exitMistakesMode() {
  clearAutoAdvance();
  state.practiceMistakes = false;
  mistakeFilterSectionId = "";
  mistakeQuestionIds = [];
  mistakeAnswers = {};
  state.currentIndex = 0;
  focusedOptionIdx = -1;
  clearMapSliderMemory();
  buildActiveQuestions();
  renderAll();
}

function exitSimulationMode() {
  clearAutoAdvance();
  state.inSimulation = false;
  simRetryMode = false;
  simRetryQuestionIds = [];
  simRetryAnswers = {};
  simFinished = false;
  state.currentIndex = 0;
  focusedOptionIdx = -1;
  clearMapSliderMemory();
  buildActiveQuestions();
  renderAll();
}

function buildSectionGroupsDom(isDrawer) {
  const frag = document.createDocumentFragment();
  if (!quizData) return frag;

  for (const [groupKey, groupLabel] of GROUP_ORDER) {
    const secs = (quizData.sections || []).filter((s) => getEffectiveSectionGroup(s) === groupKey);
    if (!secs.length) continue;

    const expanded = isGroupExpanded(groupKey);
    const groupEl = el("div", "quiz-group");

    const toggleBtn = el("button", "quiz-group-toggle");
    toggleBtn.type = "button";
    toggleBtn.setAttribute("aria-expanded", expanded ? "true" : "false");

    const titleSpan = el("span", "quiz-group-title", groupLabel);
    const pillText = groupKey === "final" && secs.length === 1 ? "Final" : `${secs.length} bölüm`;
    const pillSpan = el("span", "quiz-group-pill", pillText);
    toggleBtn.append(titleSpan, pillSpan, createChevronSvg());

    const bodyDiv = el("div", "quiz-group-body");
    bodyDiv.hidden = !expanded;

    toggleBtn.addEventListener("click", () => {
      const currentlyExpanded = toggleBtn.getAttribute("aria-expanded") === "true";
      const nextExpanded = !currentlyExpanded;
      toggleBtn.setAttribute("aria-expanded", nextExpanded ? "true" : "false");
      bodyDiv.hidden = !nextExpanded;
      state.collapsedGroups = state.collapsedGroups && typeof state.collapsedGroups === "object"
        ? state.collapsedGroups
        : {};
      state.collapsedGroups[groupKey] = !nextExpanded;
      saveState();
      syncAccordionStates();
    });

    for (const sec of secs) {
      const qs = sectionQuestionsMap.get(sec.id) || [];
      let answered = 0;
      for (const q of qs) {
        if (state.answers[q.id]) answered += 1;
      }
      const isActive = !state.practiceMistakes && !isSimSession() && state.sectionId === sec.id;
      const isDone = qs.length > 0 && answered === qs.length;

      const btn = el("button", `quiz-section-btn${isActive ? " is-active" : ""}${isDone ? " is-done" : ""}`);
      btn.type = "button";
      btn.append(
        el("span", "quiz-section-title", sec.short_title || sec.title),
        el("span", "quiz-section-meta", `${answered}/${qs.length}`),
      );
      btn.addEventListener("click", () => jumpToSection(sec.id, isDrawer));
      bodyDiv.appendChild(btn);
    }

    groupEl.append(toggleBtn, bodyDiv);
    frag.appendChild(groupEl);
  }
  return frag;
}

function syncAccordionStates() {
  [
    [sectionsListEl, "sidebar-desktop"],
    [drawerSectionsEl, "sidebar-drawer"],
  ].forEach(([container, key]) => {
    if (!container) return;
    container.querySelectorAll(".quiz-group").forEach((groupEl) => {
      const toggle = groupEl.querySelector(".quiz-group-toggle");
      const body = groupEl.querySelector(".quiz-group-body");
      const title = toggle?.querySelector(".quiz-group-title")?.textContent || "";
      const match = GROUP_ORDER.find(([, label]) => label === title);
      if (!match || !toggle || !body) return;
      const expanded = isGroupExpanded(match[0]);
      toggle.setAttribute("aria-expanded", expanded ? "true" : "false");
      body.hidden = !expanded;
    });
    syncLiquidSlider(container, container.querySelector(".quiz-section-btn.is-active"), {
      key,
      variantClass: "is-sec",
      instant: true,
    });
  });
}

function renderSidebar(forceDrawer = false) {
  const totalQ = quizData ? (quizData.questions || []).length : 0;
  if (sidebarTotalEl) sidebarTotalEl.textContent = `${totalQ} soru`;

  if (sectionsListEl) {
    unobserveSliderHostsIn(sectionsListEl);
    sectionsListEl.replaceChildren(buildSectionGroupsDom(false));
    syncLiquidSlider(
      sectionsListEl,
      sectionsListEl.querySelector(".quiz-section-btn.is-active"),
      { key: "sidebar-desktop", variantClass: "is-sec" },
    );
  }
  if (drawerSectionsEl && (forceDrawer || drawerDialog?.open)) {
    unobserveSliderHostsIn(drawerSectionsEl);
    drawerSectionsEl.replaceChildren(buildSectionGroupsDom(true));
    syncLiquidSlider(
      drawerSectionsEl,
      drawerSectionsEl.querySelector(".quiz-section-btn.is-active"),
      { key: "sidebar-drawer", variantClass: "is-sec" },
    );
  }

  const wrongCount = getGlobalWrongQuestionIds().length;
  if (mistakesCountEl) mistakesCountEl.textContent = String(wrongCount);
  if (drawerMistakesCountEl) drawerMistakesCountEl.textContent = String(wrongCount);

  const inGlobalMistakes = state.practiceMistakes && !mistakeFilterSectionId;
  [mistakesBtn, drawerMistakesBtn].forEach((btn) => {
    if (!btn) return;
    btn.disabled = wrongCount === 0 && !inGlobalMistakes;
    btn.classList.toggle("is-active", inGlobalMistakes);
    btn.setAttribute("aria-pressed", inGlobalMistakes ? "true" : "false");
  });
}

function renderToolbar() {
  if (simBtn) {
    simBtn.classList.toggle("is-active", isSimSession());
    simBtn.setAttribute("aria-pressed", isSimSession() ? "true" : "false");
  }
  const isFocus = Boolean(state.focusMode);
  document.body.classList.toggle("quiz-focus-mode", isFocus);
  workspaceEl?.classList.toggle("is-focus", isFocus);
  focusBtn?.classList.toggle("is-active", isFocus);
  focusBtn?.setAttribute("aria-pressed", String(isFocus));
}

function deriveRadarShortLabel(sec, idx, usedSet) {
  const rawId = String(sec.id || "").toLowerCase().trim();
  const shortTitle = String(sec.short_title || "").trim();
  let candidate = "";

  const exactShort = shortTitle.match(/^([HVFBK])\s*(\d+)$/i);
  if (exactShort) {
    candidate = `${exactShort[1].toUpperCase()}${exactShort[2]}`;
  } else if (/^(?:hafta|week|h)[-_ ]?(\d+)$/i.test(rawId)) {
    const m = rawId.match(/(\d+)$/);
    candidate = `H${m[1]}`;
  } else if (/^vize[-_ ]?(\d*)$/i.test(rawId)) {
    const m = rawId.match(/(\d+)$/);
    candidate = `V${m ? m[1] : "1"}`;
  } else if (/^final[-_ ]?(\d*)$/i.test(rawId)) {
    const m = rawId.match(/(\d+)$/);
    candidate = `F${m ? m[1] : "1"}`;
  } else if (/^(?:pdf|bolum|bölüm|ch|b)[-_ ]?(\d+)$/i.test(rawId)) {
    const m = rawId.match(/(\d+)$/);
    candidate = `B${m[1]}`;
  } else if (/^(?:karma|deneme|k)[-_ ]?(\d*)$/i.test(rawId)) {
    const m = rawId.match(/(\d+)$/);
    candidate = `K${m ? m[1] : "1"}`;
  } else if (getEffectiveSectionGroup(sec) === "vize") {
    candidate = `V${idx + 1}`;
  } else if (getEffectiveSectionGroup(sec) === "final") {
    candidate = `F${idx + 1}`;
  } else {
    candidate = `B${idx + 1}`;
  }

  if (usedSet.has(candidate)) {
    let n = 2;
    const prefix = candidate.replace(/\d+$/, "") || "B";
    while (usedSet.has(`${prefix}${n}`)) n += 1;
    candidate = `${prefix}${n}`;
  }
  usedSet.add(candidate);
  return candidate;
}

function computeSectionStats(sec) {
  const qs = sectionQuestionsMap.get(sec.id) || [];
  let answered = 0;
  let correct = 0;
  for (const q of qs) {
    const rec = state.answers[q.id];
    if (rec) {
      answered += 1;
      if (rec.isCorrect) correct += 1;
    }
  }
  const accuracy = answered > 0 ? Math.round((correct / answered) * 100) : 0;
  return { sec, total: qs.length, answered, correct, accuracy };
}

function buildRadarSvg(statsList) {
  const n = statsList.length;
  const isDense = n > 10;
  const vbW = isDense ? 304 : 280;
  const vbH = isDense ? 264 : 244;
  const cx = vbW / 2;
  const cy = vbH / 2;
  const maxRadius = 64;
  const offsetRadius = n > 14 ? 92 : n > 10 ? 88 : 84;

  const svg = svgEl("svg", {
    viewBox: `0 0 ${vbW} ${vbH}`,
    width: String(vbW),
    height: String(vbH),
    preserveAspectRatio: "xMidYMid meet",
    class: isDense ? "quiz-radar-svg is-dense" : "quiz-radar-svg",
    role: "img",
    "aria-label": "Bölüm Radarı",
  });
  if (!n) return svg;

  const group = svgEl("g", {
    class: "quiz-radar-group",
    transform: `translate(${cx}, ${cy})`,
  });

  const vertexPoint = (i, r) => {
    const angle = -Math.PI / 2 + (2 * Math.PI * i) / n;
    return [r * Math.cos(angle), r * Math.sin(angle), Math.cos(angle)];
  };

  const levels = [1.0, 0.75, 0.5, 0.25];
  for (const lvl of levels) {
    const r = maxRadius * lvl;
    const pts = [];
    for (let i = 0; i < n; i++) {
      const [x, y] = vertexPoint(i, r);
      pts.push(`${x.toFixed(1)},${y.toFixed(1)}`);
    }
    group.appendChild(
      svgEl("polygon", {
        class: `quiz-radar-ring${lvl === 1.0 ? " is-outer" : ""}`,
        points: pts.join(" "),
      }),
    );
  }

  for (let i = 0; i < n; i++) {
    const [x, y] = vertexPoint(i, maxRadius);
    group.appendChild(
      svgEl("line", {
        class: "quiz-radar-axis",
        x1: "0",
        y1: "0",
        x2: x.toFixed(1),
        y2: y.toFixed(1),
      }),
    );
  }

  const allZero = statsList.every((st) => st.accuracy <= 0);
  const areaPts = [];
  for (let i = 0; i < n; i++) {
    const r = allZero ? 3 : maxRadius * (statsList[i].accuracy / 100);
    const [x, y] = vertexPoint(i, r);
    areaPts.push(`${x.toFixed(1)},${y.toFixed(1)}`);
  }
  group.appendChild(
    svgEl("polygon", {
      class: "quiz-radar-area",
      points: areaPts.join(" "),
    }),
  );

  if (!allZero) {
    for (let i = 0; i < n; i++) {
      if (statsList[i].accuracy <= 0) continue;
      const r = maxRadius * (statsList[i].accuracy / 100);
      const [x, y] = vertexPoint(i, r);
      group.appendChild(
        svgEl("circle", {
          class: "quiz-radar-dot",
          cx: x.toFixed(1),
          cy: y.toFixed(1),
          r: "3",
        }),
      );
    }
  } else {
    group.appendChild(
      svgEl("circle", {
        class: "quiz-radar-dot",
        cx: "0",
        cy: "0",
        r: "2.5",
      }),
    );
  }

  const usedLabels = new Set();
  for (let i = 0; i < n; i++) {
    const st = statsList[i];
    const shortLabel = deriveRadarShortLabel(st.sec, i, usedLabels);
    const [lx, ly, cosA] = vertexPoint(i, offsetRadius);
    let anchor = "middle";
    if (cosA > 0.15) anchor = "start";
    else if (cosA < -0.15) anchor = "end";

    const g = svgEl("g", {
      class: `quiz-radar-node${!isSimSession() && !state.practiceMistakes && state.sectionId === st.sec.id ? " is-active" : ""}`,
      role: "button",
      tabindex: "0",
      "aria-label": `${st.sec.title}: %${st.accuracy} (${st.correct}/${st.answered})`,
    });
    const titleEl = svgEl("title");
    titleEl.textContent = `${st.sec.title}: %${st.accuracy} (${st.correct}/${st.answered})`;
    g.appendChild(titleEl);

    const lbl = svgEl("text", {
      class: "quiz-radar-label",
      x: lx.toFixed(1),
      y: (ly - 2).toFixed(1),
      "text-anchor": anchor,
    });
    lbl.textContent = shortLabel;

    const pct = svgEl("text", {
      class: "quiz-radar-pct",
      x: lx.toFixed(1),
      y: (ly + 10).toFixed(1),
      "text-anchor": anchor,
    });
    pct.textContent = `${st.accuracy}%`;

    g.append(lbl, pct);
    g.addEventListener("click", () => jumpToSection(st.sec.id, true));
    g.addEventListener("keydown", (e) => {
      if (e.key === "Enter" || e.key === " ") {
        e.preventDefault();
        jumpToSection(st.sec.id, true);
      }
    });
    group.appendChild(g);
  }

  svg.appendChild(group);
  return svg;
}

function buildMapCardOnly() {
  const ansMap = currentAnswerMap();
  const isExamFlow = isExamFlowActive();
  const isFinished = isSummaryActive();
  const showResultsInMap = !isExamFlow || isFinished;

  let answered = 0;
  for (const q of activeQuestions) {
    if (ansMap[q.id]) answered += 1;
  }
  const total = activeQuestions.length;

  const mapCard = el("section", "quiz-map-card");
  const mapHead = el("div", "quiz-panel-head");
  mapHead.append(
    el("h3", "", "Soru Haritası"),
    el("span", "quiz-panel-count", `${answered}/${total}`),
  );
  mapCard.appendChild(mapHead);

  const legend = el("div", "quiz-map-legend");
  const addChip = (cls, label) => {
    const chip = el("span", `quiz-legend-chip ${cls}`);
    chip.append(el("span", "quiz-legend-dot"), document.createTextNode(label));
    legend.appendChild(chip);
  };
  addChip("is-ok", "Doğru");
  addChip("is-err", "Yanlış");
  addChip("is-empty", "Boş");
  mapCard.appendChild(legend);

  const grid = el("div", "quiz-map-grid");
  const clampedCurrent = total > 0 ? Math.min(Math.max(0, state.currentIndex), total - 1) : 0;
  for (let i = 0; i < total; i++) {
    const q = activeQuestions[i];
    const rec = ansMap[q.id];
    let cls = "quiz-map-cell";
    let badgeChar = "";
    if (i === clampedCurrent && !isFinished) cls += " is-current";
    if (rec) {
      if (showResultsInMap) {
        cls += rec.isCorrect ? " is-ok" : " is-err";
        badgeChar = rec.isCorrect ? "✓" : "✕";
      } else {
        cls += " is-answered";
        badgeChar = "•";
      }
    } else {
      cls += " is-empty";
    }
    const cell = el("button", cls);
    cell.type = "button";
    cell.setAttribute("aria-label", `${i + 1}. soru`);
    cell.appendChild(el("span", "quiz-map-num", String(i + 1)));
    if (badgeChar) cell.appendChild(el("span", "quiz-map-badge", badgeChar));
    cell.addEventListener("click", () => {
      clearAutoAdvance();
      if (state.inSimulation && simFinished) simFinished = false;
      if (!state.inSimulation && examFinished) examFinished = false;
      state.currentIndex = i;
      focusedOptionIdx = -1;
      if (!isSimSession() && !state.practiceMistakes) saveState();
      renderStage();
      renderDock();
      renderRightPanels();
      if (mapDialog?.open) mapDialog.close();
    });
    grid.appendChild(cell);
  }
  mapCard.appendChild(grid);

  const mapActions = el("div", "quiz-map-actions");
  if (isExamFlow && !isFinished && total > 0) {
    const finishBtn = el("button", "quiz-action-btn is-primary", "Testi Bitir");
    finishBtn.type = "button";
    finishBtn.addEventListener("click", () => {
      clearAutoAdvance();
      if (state.inSimulation) simFinished = true;
      else examFinished = true;
      renderStage();
      renderDock();
      renderRightPanels();
      if (mapDialog?.open) mapDialog.close();
    });
    mapActions.appendChild(finishBtn);
  } else if (state.inSimulation && !simRetryMode && isFinished) {
    const exitBtn = el("button", "quiz-action-btn is-primary", "Simülasyondan Çık");
    exitBtn.type = "button";
    exitBtn.addEventListener("click", () => {
      exitSimulationMode();
      if (mapDialog?.open) mapDialog.close();
    });
    mapActions.appendChild(exitBtn);
  } else if (!isSimSession() && !state.practiceMistakes && state.sectionId) {
    const resetSecBtn = el("button", "quiz-action-btn", "Bölümü Sıfırla");
    resetSecBtn.type = "button";
    resetSecBtn.addEventListener("click", () => {
      const sec = sectionMap.get(state.sectionId);
      const secTitle = sec ? sec.title : "Bu bölüm";
      openConfirmDialog({
        title: "Bölümü Sıfırla",
        body: `"${secTitle}" bölümündeki tüm cevaplarınız silinecek. Devam etmek istiyor musunuz?`,
        okLabel: "Evet, Sıfırla",
        onConfirm: () => {
          const qs = sectionQuestionsMap.get(state.sectionId) || [];
          for (const q of qs) {
            delete state.answers[q.id];
            expandedDistractors.delete(q.id);
          }
          state.currentIndex = 0;
          examFinished = false;
          focusedOptionIdx = -1;
          saveState();
          buildActiveQuestions();
          renderAll();
          if (mapDialog?.open) mapDialog.close();
        },
      });
    });
    mapActions.appendChild(resetSecBtn);
  } else if (simRetryMode) {
    const backSimBtn = el("button", "quiz-action-btn", "Simülasyon Özetine Dön");
    backSimBtn.type = "button";
    backSimBtn.addEventListener("click", () => {
      simRetryMode = false;
      simRetryQuestionIds = [];
      simRetryAnswers = {};
      simFinished = true;
      state.currentIndex = 0;
      buildActiveQuestions();
      renderAll();
      if (mapDialog?.open) mapDialog.close();
    });
    mapActions.appendChild(backSimBtn);
  } else if (state.practiceMistakes) {
    const exitMistakesBtn = el("button", "quiz-action-btn", "Yanlışlardan Çık");
    exitMistakesBtn.type = "button";
    exitMistakesBtn.addEventListener("click", () => {
      exitMistakesMode();
      if (mapDialog?.open) mapDialog.close();
    });
    mapActions.appendChild(exitMistakesBtn);
  }

  if (!isSimSession() && !state.practiceMistakes && state.sectionId) {
    const secWrongIds = getSectionWrongQuestionIds(state.sectionId);
    if (secWrongIds.length > 0 && (showResultsInMap || isFinished)) {
      const retrySecBtn = el("button", "quiz-action-btn", `Bölüm Yanlışlarını Çöz (${secWrongIds.length})`);
      retrySecBtn.type = "button";
      retrySecBtn.addEventListener("click", () => startMistakesRetry(state.sectionId));
      mapActions.appendChild(retrySecBtn);
    }
  } else if (state.inSimulation && !simRetryMode && isFinished) {
    const simWrongIds = getSimWrongQuestionIds();
    if (simWrongIds.length > 0) {
      const retrySimBtn = el("button", "quiz-action-btn", `Yanlışları Tekrarla (${simWrongIds.length})`);
      retrySimBtn.type = "button";
      retrySimBtn.addEventListener("click", () => startSimMistakeRetry());
      mapActions.appendChild(retrySimBtn);
    }
  }

  if (mapActions.childNodes.length) {
    mapCard.appendChild(mapActions);
  }
  return mapCard;
}

function buildAnalyticsCardOnly(includeHeader = false) {
  const ansMap = currentAnswerMap();
  const isExamFlow = isExamFlowActive();
  const isFinished = isSummaryActive();
  const showResultsInMap = !isExamFlow || isFinished;

  let answered = 0;
  let correct = 0;
  let wrong = 0;
  for (const q of activeQuestions) {
    const rec = ansMap[q.id];
    if (rec) {
      answered += 1;
      if (rec.isCorrect) correct += 1;
      else wrong += 1;
    }
  }
  const total = activeQuestions.length;
  const accuracy = answered > 0 ? Math.round((correct / answered) * 100) : 0;
  const progress = total > 0 ? Math.round((answered / total) * 100) : 0;

  const analyticsCard = el("section", "quiz-analytics-card");
  if (includeHeader) {
    const aHead = el("div", "quiz-panel-head");
    aHead.appendChild(el("h3", "", "Performans & Analiz"));
    analyticsCard.appendChild(aHead);
  }

  const curSec = sectionMap.get(state.sectionId);
  const subtitle = simRetryMode
    ? "Simülasyon Yanlışları Analizi"
    : state.inSimulation
      ? "Simülasyon Analizi"
      : state.practiceMistakes
        ? "Yanlışlarım Analizi"
        : `${curSec ? (curSec.short_title || curSec.title) : quizData.title} Analizi`;
  analyticsCard.appendChild(el("div", "quiz-analytics-subtitle", subtitle));

  const metricGrid = el("div", "quiz-metric-grid");
  const accBox = el("div", "quiz-metric-box");
  accBox.append(
    el("div", "quiz-metric-label", "Doğruluk"),
    el("div", "quiz-metric-value", showResultsInMap ? `${accuracy}%` : "-"),
    el("div", "quiz-metric-sub", showResultsInMap ? `${correct} / ${answered} doğru` : "Sınav sonunda görünür"),
  );
  const progBox = el("div", "quiz-metric-box");
  progBox.append(
    el("div", "quiz-metric-label", "İlerleme"),
    el("div", "quiz-metric-value", `${progress}%`),
    el("div", "quiz-metric-sub", `${answered} / ${total} çözüldü`),
  );
  metricGrid.append(accBox, progBox);
  analyticsCard.appendChild(metricGrid);

  const metricFooter = el("div", "quiz-metric-footer");
  metricFooter.append(
    el("span", "quiz-metric-ok", `Doğru: ${showResultsInMap ? correct : "-"}`),
    el("span", "quiz-metric-err", `Yanlış: ${showResultsInMap ? wrong : "-"}`),
  );
  analyticsCard.appendChild(metricFooter);

  const radarSec = el("div", "quiz-radar-section");
  const radarHead = el("div", "quiz-panel-head");
  radarHead.appendChild(el("div", "quiz-radar-title", "Bölüm Radarı"));
  const allSections = quizData?.sections || [];
  const filteredSections = state.analyticsScope === "all"
    ? allSections
    : allSections.filter((s) => getEffectiveSectionGroup(s) === state.analyticsScope);
  const scopeLabels = { all: "Tümü", vize: "Sadece Vize", final: "Sadece Final" };
  if (state.analyticsScope !== "all") {
    const scopeText = filteredSections.length
      ? (scopeLabels[state.analyticsScope] || "Tümü")
      : "Tümü (filtre boş)";
    radarHead.appendChild(el("span", "quiz-count-pill", scopeText));
  }
  radarSec.appendChild(radarHead);
  const sections = filteredSections.length ? filteredSections : allSections;
  const allStats = sections.map((s) => computeSectionStats(s));

  if (sections.length >= 3) {
    const radarWrap = el("div", "quiz-radar-wrap");
    radarWrap.appendChild(buildRadarSvg(allStats));
    radarSec.appendChild(radarWrap);
  } else {
    const bars = el("div", "quiz-perf-bars");
    for (const st of allStats) {
      const row = el("button", "quiz-perf-bar-row");
      row.type = "button";
      const rowHead = el("div", "quiz-perf-bar-head");
      rowHead.append(
        el("span", "quiz-perf-bar-label", st.sec.short_title || st.sec.title),
        el("span", "quiz-perf-bar-pct", `${st.accuracy}% (${st.correct}/${st.answered})`),
      );
      const track = el("div", "quiz-perf-bar-track");
      const fill = el("div", "quiz-perf-bar-fill");
      fill.style.width = `${st.accuracy}%`;
      track.appendChild(fill);
      row.append(rowHead, track);
      row.addEventListener("click", () => {
        jumpToSection(st.sec.id, true);
      });
      bars.appendChild(row);
    }
    radarSec.appendChild(bars);
  }

  analyticsCard.appendChild(radarSec);
  return analyticsCard;
}

function renderMapDialogBody() {
  if (!mapDrawerContentEl) return;
  if (mapTabsEl) {
    mapTabsEl.style.setProperty("--seg-idx", String(activeMapTab));
    mapTabsEl.querySelectorAll(".seg-tab").forEach((b) => {
      const isAct = Number(b.dataset.qmtab) === activeMapTab;
      b.classList.toggle("is-active", isAct);
      b.setAttribute("aria-selected", String(isAct));
    });
  }
  unobserveSliderHostsIn(mapDrawerContentEl);
  mapDrawerContentEl.replaceChildren(
    activeMapTab === 0 ? buildMapCardOnly() : buildAnalyticsCardOnly(false),
  );
  if (activeMapTab === 0) {
    const dlgGrid = mapDrawerContentEl.querySelector(".quiz-map-grid");
    if (dlgGrid) {
      syncLiquidSlider(dlgGrid, dlgGrid.querySelector(".quiz-map-cell.is-current"), {
        key: "map-dialog",
        variantClass: "is-map",
      });
    }
  }
}

function renderRightPanels() {
  if (rightContentEl) {
    unobserveSliderHostsIn(rightContentEl);
    rightContentEl.replaceChildren(buildMapCardOnly());
    const railGrid = rightContentEl.querySelector(".quiz-map-grid");
    if (railGrid) {
      syncLiquidSlider(railGrid, railGrid.querySelector(".quiz-map-cell.is-current"), {
        key: "map-rail",
        variantClass: "is-map",
      });
    }
  }
  if (analyticsDrawerBodyEl && isAnalyticsDrawerOpen()) {
    analyticsDrawerBodyEl.replaceChildren(buildAnalyticsCardOnly(false));
  }
  if (mapDialog?.open) {
    renderMapDialogBody();
  }
}

function toggleAnalyticsDrawer(forceState) {
  if (!analyticsDrawerEl) return;
  const currentlyOpen = isAnalyticsDrawerOpen();
  const nextOpen = typeof forceState === "boolean" ? forceState : !currentlyOpen;
  analyticsDrawerEl.removeAttribute("hidden");

  analyticsDrawerEl.classList.toggle("is-open", nextOpen);
  analyticsDrawerEl.setAttribute("aria-hidden", nextOpen ? "false" : "true");

  if (analyticsFabBtn) {
    analyticsFabBtn.setAttribute("aria-expanded", String(nextOpen));
    analyticsFabBtn.classList.toggle("is-active", nextOpen);
  }
  if (nextOpen && analyticsDrawerBodyEl) {
    analyticsDrawerBodyEl.replaceChildren(buildAnalyticsCardOnly(false));
  }
}

function renderDock() {
  if (!bottomDockEl) return;
  const total = activeQuestions.length;
  const isFinished = isSummaryActive();
  const isExamFlow = isExamFlowActive();
  const index = total > 0 ? Math.min(Math.max(0, state.currentIndex), total - 1) : 0;

  if (prevBtn) {
    prevBtn.disabled = total === 0 || isFinished || index <= 0;
    prevBtn.setAttribute("aria-label", "Önceki Soru");
    prevBtn.setAttribute("title", "Önceki Soru");
  }

  if (dockDotsEl) {
    dockDotsEl.replaceChildren();
    const litCount = total > 0 ? Math.ceil(((index + 1) / Math.max(total, 1)) * 5) : 0;
    for (let i = 0; i < 5; i++) {
      dockDotsEl.appendChild(el("span", `quiz-dock-dot${i < litCount ? " is-lit is-active" : ""}`));
    }
  }

  if (dockCounterEl) {
    dockCounterEl.textContent = total > 0 ? `${index + 1} / ${total}` : "0 / 0";
  }

  if (nextBtn) {
    const isLast = total > 0 && index >= total - 1;
    if (total === 0 || isFinished) {
      nextBtn.disabled = true;
      nextBtn.setAttribute("aria-label", "Sonraki Soru");
      nextBtn.setAttribute("title", "Sonraki Soru");
      nextBtn.classList.remove("is-finish");
    } else if (isLast && isExamFlow) {
      nextBtn.disabled = false;
      nextBtn.setAttribute("aria-label", "Testi Bitir");
      nextBtn.setAttribute("title", "Testi Bitir");
      nextBtn.classList.add("is-finish");
    } else if (isLast) {
      nextBtn.disabled = true;
      nextBtn.setAttribute("aria-label", "Sonraki Soru");
      nextBtn.setAttribute("title", "Sonraki Soru");
      nextBtn.classList.remove("is-finish");
    } else {
      nextBtn.disabled = false;
      nextBtn.setAttribute("aria-label", "Sonraki Soru");
      nextBtn.setAttribute("title", "Sonraki Soru");
      nextBtn.classList.remove("is-finish");
    }
  }
}

function startSimMistakeRetry() {
  const wrongIds = getSimWrongQuestionIds();
  if (!wrongIds.length) return;
  clearAutoAdvance();
  simRetryMode = true;
  simRetryQuestionIds = wrongIds.slice();
  simRetryAnswers = {};
  simFinished = false;
  state.currentIndex = 0;
  focusedOptionIdx = -1;
  buildActiveQuestions();
  renderAll();
  if (mapDialog?.open) mapDialog.close();
}

function restartCurrentExamOrSim() {
  clearAutoAdvance();
  if (state.inSimulation) {
    simAnswers = {};
    simRetryMode = false;
    simRetryQuestionIds = [];
    simRetryAnswers = {};
    simFinished = false;
    state.currentIndex = 0;
    focusedOptionIdx = -1;
    buildActiveQuestions();
    renderAll();
  } else {
    for (const q of activeQuestions) {
      delete state.answers[q.id];
      expandedDistractors.delete(q.id);
    }
    examFinished = false;
    state.currentIndex = 0;
    focusedOptionIdx = -1;
    saveState();
    buildActiveQuestions();
    renderAll();
  }
}

function renderSummaryCard() {
  const ansMap = currentAnswerMap();
  let correct = 0;
  let wrong = 0;
  let empty = 0;
  const perSection = new Map();

  for (const q of activeQuestions) {
    if (!perSection.has(q.section_id)) {
      perSection.set(q.section_id, { total: 0, correct: 0, wrong: 0, empty: 0 });
    }
    const bucket = perSection.get(q.section_id);
    bucket.total += 1;
    const rec = ansMap[q.id];
    if (!rec) {
      empty += 1;
      bucket.empty += 1;
    } else if (rec.isCorrect) {
      correct += 1;
      bucket.correct += 1;
    } else {
      wrong += 1;
      bucket.wrong += 1;
    }
  }

  const total = activeQuestions.length;
  const pct = total > 0 ? Math.round((correct / total) * 100) : 0;

  const card = el("section", "quiz-summary-card glass-surface");
  card.appendChild(el("h2", "", state.inSimulation ? "Simülasyon Özeti" : "Sınav Özeti"));
  card.appendChild(el("div", "quiz-summary-score", `%${pct}`));

  const statsGrid = el("div", "quiz-summary-grid");
  const makeBox = (val, label, cls) => {
    const box = el("div", `quiz-summary-stat${cls ? " " + cls : ""}`);
    box.append(el("strong", "", String(val)), el("span", "", label));
    return box;
  };
  statsGrid.append(
    makeBox(correct, "Doğru", "is-ok"),
    makeBox(wrong, "Yanlış", "is-err"),
    makeBox(empty, "Boş", "is-empty"),
  );
  card.appendChild(statsGrid);

  if (perSection.size > 0) {
    const breakdown = el("div", "quiz-summary-breakdown");
    breakdown.appendChild(el("h3", "quiz-summary-subhead", "Bölüm Dağılımı"));
    for (const [secId, b] of perSection.entries()) {
      const sec = sectionMap.get(secId);
      const secPct = b.total > 0 ? Math.round((b.correct / b.total) * 100) : 0;
      const row = el("div", "quiz-breakdown-row");
      const head = el("div", "quiz-breakdown-head");
      head.append(
        el("span", "quiz-breakdown-title", sec ? (sec.short_title || sec.title) : secId),
        el("span", "quiz-breakdown-meta", `${b.correct}/${b.total} (%${secPct})`),
      );
      const track = el("div", "quiz-perf-bar-track");
      const fill = el("div", "quiz-perf-bar-fill");
      fill.style.width = `${secPct}%`;
      track.appendChild(fill);
      row.append(head, track);
      breakdown.appendChild(row);
    }
    card.appendChild(breakdown);
  }

  const actions = el("div", "quiz-summary-actions");
  if (wrong > 0) {
    const retryWrongBtn = el("button", "quiz-action-btn is-primary", `Yanlışları Tekrarla (${wrong})`);
    retryWrongBtn.type = "button";
    retryWrongBtn.addEventListener("click", () => {
      if (state.inSimulation) {
        startSimMistakeRetry();
      } else {
        startMistakesRetry(state.sectionId);
      }
    });
    actions.appendChild(retryWrongBtn);
  }

  const redoBtn = el("button", "quiz-action-btn", "Tekrar Çöz");
  redoBtn.type = "button";
  redoBtn.addEventListener("click", restartCurrentExamOrSim);
  actions.appendChild(redoBtn);

  if (state.inSimulation) {
    const exitBtn = el("button", "quiz-action-btn", "Normal Çalışmaya Dön");
    exitBtn.type = "button";
    exitBtn.addEventListener("click", exitSimulationMode);
    actions.appendChild(exitBtn);
  }
  card.appendChild(actions);

  const reviewList = el("div", "quiz-review-list");
  reviewList.appendChild(el("h3", "quiz-summary-subhead", "Soru İncelemesi"));
  for (let i = 0; i < activeQuestions.length; i++) {
    const q = activeQuestions[i];
    const rec = ansMap[q.id];
    const itemCls = rec ? (rec.isCorrect ? "is-ok" : "is-err") : "is-empty";
    const statusLabel = rec ? (rec.isCorrect ? "Doğru" : "Yanlış") : "Boş";
    const item = el("article", `quiz-review-item ${itemCls}`);

    const head = el("div", "quiz-review-head");
    head.append(
      el("span", "quiz-review-num", `Soru ${i + 1}`),
      el("span", `quiz-review-status ${itemCls}`, statusLabel),
    );
    item.appendChild(head);

    const stemEl = el("div", "quiz-review-stem");
    stemEl.appendChild(formatRichText(q.stem, q.tooltips));
    item.appendChild(stemEl);

    const displayOpts = getDisplayOptions(q);
    const chosenOpt = rec ? displayOpts.find((o) => o.originalKey === rec.selectedKey) : null;
    const correctOpt = displayOpts.find((o) => o.is_correct);

    if (chosenOpt && !rec.isCorrect) {
      const wrongBox = el("div", "quiz-opt-inline-exp is-wrong");
      wrongBox.appendChild(el("div", "quiz-opt-exp-label", `SEÇİMİNİZ (${chosenOpt.displayKey})`));
      const t = el("div", "quiz-opt-exp-text");
      t.appendChild(formatRichText(chosenOpt.text, null));
      if (chosenOpt.explanation && chosenOpt.explanation.trim()) {
        t.appendChild(document.createElement("br"));
        t.appendChild(formatRichText(chosenOpt.explanation, q.tooltips));
      }
      wrongBox.appendChild(t);
      item.appendChild(wrongBox);
    }

    if (correctOpt) {
      const okBox = el("div", "quiz-opt-inline-exp is-correct");
      okBox.appendChild(el("div", "quiz-opt-exp-label", `DOĞRU CEVAP (${correctOpt.displayKey})`));
      const t = el("div", "quiz-opt-exp-text");
      t.appendChild(formatRichText(correctOpt.text, null));
      if (correctOpt.explanation && correctOpt.explanation.trim()) {
        t.appendChild(document.createElement("br"));
        t.appendChild(formatRichText(correctOpt.explanation, q.tooltips));
      }
      okBox.appendChild(t);
      item.appendChild(okBox);
    }

    if (q.overall_explanation && q.overall_explanation.trim()) {
      item.appendChild(buildOverallExplanationCard(q.overall_explanation, q.tooltips));
    }

    reviewList.appendChild(item);
  }
  card.appendChild(reviewList);

  return card;
}

function buildOverallExplanationCard(text, tooltips) {
  const ov = el("section", "quiz-overall-card");
  const head = el("div", "quiz-overall-head");
  const iconWrap = el("span", "quiz-overall-icon");
  const bookIcon = svgEl("svg", {
    width: "15",
    height: "15",
    viewBox: "0 0 24 24",
    fill: "none",
    stroke: "currentColor",
    "stroke-width": "2",
    "stroke-linecap": "round",
    "stroke-linejoin": "round",
    "aria-hidden": "true",
  });
  bookIcon.append(
    svgEl("path", { d: "M2 3h6a4 4 0 0 1 4 4v14a3 3 0 0 0-3-3H2z" }),
    svgEl("path", { d: "M22 3h-6a4 4 0 0 0-4 4v14a3 3 0 0 1 3-3h7z" }),
  );
  iconWrap.appendChild(bookIcon);
  head.append(iconWrap, el("span", "quiz-overall-title", "Genel Değerlendirme"));
  const ovText = el("div", "quiz-overall-text");
  ovText.appendChild(formatRichText(text, tooltips));
  ov.append(head, ovText);
  return ov;
}

function buildInlineExpNode(kind, labelText, explanationText, tooltips) {
  const exp = el("div", `quiz-opt-inline-exp ${kind}`);
  exp.appendChild(el("div", "quiz-opt-exp-label", labelText));
  const body = el("div", "quiz-opt-exp-text");
  body.appendChild(formatRichText(explanationText, tooltips));
  exp.appendChild(body);
  return exp;
}

function submitAnswer(question, option) {
  if (!question || !option) return;
  const ansMap = currentAnswerMap();
  const isExamFlow = isExamFlowActive();
  if (!isExamFlow && ansMap[question.id]) return;

  const record = {
    selectedKey: option.originalKey,
    isCorrect: Boolean(option.is_correct),
    answeredAt: Date.now(),
  };

  ansMap[question.id] = record;

  if (state.practiceMistakes && !isSimSession()) {
    state.answers[question.id] = record;
  }

  if (!isSimSession()) {
    saveState();
  }

  renderSidebar();
  renderStage();
  renderDock();
  renderRightPanels();

  if (!isExamFlow && !simRetryMode && state.autoAdvance && record.isCorrect && state.currentIndex < activeQuestions.length - 1) {
    clearAutoAdvance();
    autoAdvanceTimer = setTimeout(() => {
      autoAdvanceTimer = 0;
      if (state.currentIndex < activeQuestions.length - 1 && !isSummaryActive()) {
        state.currentIndex += 1;
        focusedOptionIdx = -1;
        if (!isSimSession() && !state.practiceMistakes) saveState();
        renderStage();
        renderDock();
        renderRightPanels();
      }
    }, AUTO_ADVANCE_MS);
  }
}

function updateFocusedOptionClass() {
  if (!stageEl) return;
  const cards = stageEl.querySelectorAll(".quiz-option-card");
  cards.forEach((card, idx) => {
    card.classList.toggle("is-focused", idx === focusedOptionIdx);
    const btn = card.querySelector(".quiz-option-btn");
    if (btn) btn.classList.toggle("is-focused", idx === focusedOptionIdx);
  });
}

function renderStage() {
  if (!stageEl) return;
  hideTooltip();
  stageEl.replaceChildren();

  if (!quizData) {
    const empty = el("div", "quiz-empty-state glass-surface");
    empty.appendChild(el("p", "", "Soru bankası yüklenemedi."));
    stageEl.appendChild(empty);
    return;
  }

  if (!activeQuestions.length) {
    const empty = el("div", "quiz-empty-state glass-surface");
    empty.appendChild(
      el(
        "h2",
        "",
        state.practiceMistakes || simRetryMode
          ? "Harika! Yanlış soru bulunmuyor."
          : "Bu bölümde soru bulunmuyor.",
      ),
    );
    if (state.practiceMistakes) {
      const backBtn = el("button", "quiz-action-btn is-primary", "Bölümlere Dön");
      backBtn.type = "button";
      backBtn.addEventListener("click", exitMistakesMode);
      empty.appendChild(backBtn);
    } else if (simRetryMode) {
      const backBtn = el("button", "quiz-action-btn is-primary", "Simülasyondan Çık");
      backBtn.type = "button";
      backBtn.addEventListener("click", exitSimulationMode);
      empty.appendChild(backBtn);
    }
    stageEl.appendChild(empty);
    return;
  }

  if (isSummaryActive()) {
    stageEl.appendChild(renderSummaryCard());
    return;
  }

  if (state.currentIndex >= activeQuestions.length) state.currentIndex = activeQuestions.length - 1;
  if (state.currentIndex < 0) state.currentIndex = 0;

  const ansMap = currentAnswerMap();
  const isExamFlow = isExamFlowActive();

  if (activeNotice) {
    stageEl.appendChild(el("div", `quiz-mode-notice${activeNoticeIsInfo ? " is-info" : ""}`, activeNotice));
  }

  const question = activeQuestions[state.currentIndex];
  const rec = ansMap[question.id] || null;
  const revealResult = shouldRevealResult(rec);
  const displayOptions = getDisplayOptions(question);
  const tooltips = question.tooltips && typeof question.tooltips === "object" ? question.tooltips : {};
  const tooltipEntries = getSortedTooltipEntries(tooltips);
  const activeTipEntries = tooltipEntries.length ? tooltipEntries : null;

  const card = el("article", "quiz-card glass-surface");
  const cardMeta = el("div", "quiz-card-meta");
  const badges = el("div", "quiz-q-badges");
  if (question.highlighted) {
    badges.appendChild(el("span", "quiz-q-pill is-core", "Önemli"));
  }
  if (state.shuffleQuestions && !isSimSession() && activeQuestions.length > 1) {
    badges.appendChild(el("span", "quiz-q-pill", "Karışık sıra"));
  }
  if (isExamFlow) {
    badges.appendChild(el("span", "quiz-q-pill is-mode", state.inSimulation ? "Simülasyon" : "Sınav Modu"));
  }
  if (revealResult) {
    badges.appendChild(
      el("span", `quiz-q-pill ${rec.isCorrect ? "is-correct" : "is-wrong"}`, rec.isCorrect ? "Doğru" : "Yanlış"),
    );
  }
  if (badges.childNodes.length) {
    cardMeta.appendChild(badges);
  }

  if (state.inSimulation && !simRetryMode) {
    const exitSimBtn = el("button", "quiz-chip-btn", "Simülasyondan Çık");
    exitSimBtn.type = "button";
    exitSimBtn.addEventListener("click", exitSimulationMode);
    cardMeta.appendChild(exitSimBtn);
  } else if (simRetryMode) {
    const backBtn = el("button", "quiz-chip-btn", "Özete Dön");
    backBtn.type = "button";
    backBtn.addEventListener("click", () => {
      simRetryMode = false;
      simRetryQuestionIds = [];
      simRetryAnswers = {};
      simFinished = true;
      state.currentIndex = 0;
      buildActiveQuestions();
      renderAll();
    });
    cardMeta.appendChild(backBtn);
  } else if (state.practiceMistakes) {
    const exitMisBtn = el("button", "quiz-chip-btn", "Yanlışlardan Çık");
    exitMisBtn.type = "button";
    exitMisBtn.addEventListener("click", exitMistakesMode);
    cardMeta.appendChild(exitMisBtn);
  }
  if (cardMeta.childNodes.length) {
    card.appendChild(cardMeta);
  }

  const stemEl = el("h2", "quiz-stem");
  stemEl.appendChild(formatRichText(question.stem, activeTipEntries));
  card.appendChild(stemEl);

  const optsList = el("div", "quiz-options-list");
  const openSet = expandedDistractors.get(question.id) || new Set();

  for (let idx = 0; idx < displayOptions.length; idx++) {
    const opt = displayOptions[idx];
    const isChosen = Boolean(rec && rec.selectedKey === opt.originalKey);
    const hasExp = Boolean(opt.explanation && opt.explanation.trim());
    const isDistractor = revealResult && !opt.is_correct && !isChosen;
    const isDistractorOpen = isDistractor && openSet.has(opt.originalKey);

    let cardCls = "quiz-option-card";
    let btnCls = "quiz-option-btn";
    if (idx === focusedOptionIdx) {
      cardCls += " is-focused";
      btnCls += " is-focused";
    }
    let badgeText = opt.displayKey;

    if (revealResult) {
      cardCls += " is-revealed";
      if (opt.is_correct) {
        cardCls += " is-correct";
        btnCls += " is-correct";
        badgeText = "✓";
      } else if (isChosen) {
        cardCls += " is-wrong";
        btnCls += " is-wrong";
        badgeText = "✕";
      }
    } else if (isChosen) {
      cardCls += " is-selected";
      btnCls += " is-selected";
    }

    const optCard = el("div", cardCls);
    const optRow = el("div", "quiz-option-row");

    const optBtn = el("button", btnCls);
    optBtn.type = "button";
    optBtn.disabled = revealResult;
    optBtn.appendChild(el("span", "quiz-opt-badge", badgeText));

    const optText = el("span", "quiz-opt-text");
    optText.appendChild(formatRichText(opt.text, null));
    optBtn.appendChild(optText);

    optBtn.addEventListener("click", () => {
      focusedOptionIdx = idx;
      submitAnswer(question, opt);
    });
    optRow.appendChild(optBtn);

    let inlineExpEl = null;
    if (revealResult && opt.is_correct && hasExp) {
      inlineExpEl = buildInlineExpNode("is-correct", "DOĞRU CEVAP", opt.explanation, activeTipEntries);
    } else if (revealResult && isChosen && !opt.is_correct && hasExp) {
      inlineExpEl = buildInlineExpNode("is-wrong", "YANLIŞ CEVAP", opt.explanation, activeTipEntries);
    } else if (isDistractor && hasExp) {
      const makeEyeIcon = (open) => {
        const s = svgEl("svg", {
          width: "16",
          height: "16",
          viewBox: "0 0 24 24",
          fill: "none",
          stroke: "currentColor",
          "stroke-width": "2",
          "stroke-linecap": "round",
          "stroke-linejoin": "round",
          "aria-hidden": "true",
        });
        if (open) {
          s.append(
            svgEl("path", { d: "M17.94 17.94A10.07 10.07 0 0 1 12 20c-7 0-11-8-11-8a18.45 18.45 0 0 1 5.06-5.94" }),
            svgEl("path", { d: "M9.9 4.24A9.12 9.12 0 0 1 12 4c7 0 11 8 11 8a18.5 18.5 0 0 1-2.16 3.19" }),
            svgEl("line", { x1: "1", y1: "1", x2: "23", y2: "23" }),
          );
        } else {
          s.append(
            svgEl("path", { d: "M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z" }),
            svgEl("circle", { cx: "12", cy: "12", r: "3" }),
          );
        }
        return s;
      };
      const toggleExpBtn = el("button", "quiz-opt-exp-toggle");
      toggleExpBtn.type = "button";
      const syncEyeBtn = (open) => {
        toggleExpBtn.replaceChildren(makeEyeIcon(open));
        toggleExpBtn.setAttribute("aria-expanded", open ? "true" : "false");
        toggleExpBtn.setAttribute("aria-label", open ? "Açıklamayı Gizle" : "Açıklamayı Göster");
        toggleExpBtn.title = open ? "Açıklamayı Gizle" : "Açıklamayı Göster";
      };
      syncEyeBtn(isDistractorOpen);
      toggleExpBtn.addEventListener("click", (e) => {
        e.stopPropagation();
        let set = expandedDistractors.get(question.id);
        if (!set) {
          set = new Set();
          expandedDistractors.set(question.id, set);
        }
        const existingExp = optCard.querySelector(".quiz-opt-inline-exp");
        if (set.has(opt.originalKey)) {
          set.delete(opt.originalKey);
          syncEyeBtn(false);
          if (existingExp) existingExp.remove();
        } else {
          set.add(opt.originalKey);
          syncEyeBtn(true);
          if (!existingExp) {
            optCard.appendChild(
              buildInlineExpNode("is-neutral", "NEDEN YANLIŞ?", opt.explanation, activeTipEntries),
            );
          }
        }
      });
      optRow.appendChild(toggleExpBtn);

      if (isDistractorOpen) {
        inlineExpEl = buildInlineExpNode("is-neutral", "NEDEN YANLIŞ?", opt.explanation, activeTipEntries);
      }
    }

    optCard.appendChild(optRow);
    if (inlineExpEl) optCard.appendChild(inlineExpEl);
    optsList.appendChild(optCard);
  }
  card.appendChild(optsList);

  if (revealResult && question.overall_explanation && question.overall_explanation.trim()) {
    card.appendChild(
      buildOverallExplanationCard(question.overall_explanation, activeTipEntries),
    );
  }

  stageEl.appendChild(card);

  const kbd = el("div", "quiz-kbd-hint");
  const maxKey = Math.min(displayOptions.length, LETTERS.length);
  const maxLetter = LETTERS[Math.max(0, maxKey - 1)] || "A";
  const appendKbd = (keyText, label) => {
    kbd.appendChild(el("kbd", "", keyText));
    kbd.appendChild(document.createTextNode(` ${label} `));
  };
  appendKbd(maxKey > 1 ? `1-${maxKey} / A-${maxLetter}` : "1 / A", "Seç");
  appendKbd("↑/↓", "Odak");
  appendKbd("←/→", "Soru");
  appendKbd("Enter", "Onayla / İlerle");
  stageEl.appendChild(kbd);
}

function renderAll() {
  renderSidebar();
  renderToolbar();
  renderStage();
  renderDock();
  renderRightPanels();
}

function startSimulation(selectedSectionIds, requestedTotal, requestedCore, shuffleOpts, seedText) {
  if (!quizData) return;
  const secSet = new Set(selectedSectionIds);
  const pool = (quizData.questions || []).filter((q) => secSet.has(q.section_id));
  if (!pool.length) return;

  const seedStr = String(seedText || "").trim() || `${sessionSalt}:${Date.now()}`;
  const rng = splitmix64(hash64(`sim:${moduleId}:${seedStr}`));

  const simCfg = quizData.simulation;
  const coreSecSet = new Set(simCfg ? simCfg.core_section_ids : []);
  const corePool = [];
  const advPool = [];
  for (const q of pool) {
    if (coreSecSet.has(q.section_id) || (!coreSecSet.size && q.highlighted)) {
      corePool.push(q);
    } else {
      advPool.push(q);
    }
  }

  const shuffledCore = shuffleArray(corePool, rng);
  const shuffledAdv = shuffleArray(advPool, rng);
  const targetTotal = Math.max(1, Math.floor(requestedTotal));
  const targetCore = Math.max(0, Math.min(targetTotal, Math.floor(requestedCore)));

  const chosen = [];
  const usedIds = new Set();
  const pushUnique = (list, limit) => {
    for (const q of list) {
      if (chosen.length >= limit) break;
      if (!usedIds.has(q.id)) {
        usedIds.add(q.id);
        chosen.push(q);
      }
    }
  };

  pushUnique(shuffledCore, targetCore);
  pushUnique(shuffledAdv, targetTotal);
  pushUnique(shuffledCore, targetTotal);
  pushUnique(shuffledAdv, targetTotal);

  const finalOrder = shuffleArray(chosen, rng);
  simQuestionIds = finalOrder.map((q) => q.id);
  simAnswers = {};
  simRetryMode = false;
  simRetryQuestionIds = [];
  simRetryAnswers = {};
  simFinished = false;
  simShuffledOrderMap = new Map();

  if (shuffleOpts) {
    for (const q of finalOrder) {
      const qRng = splitmix64(hash64(`simopt:${seedStr}:${q.id}`));
      const keys = (q.options || []).map((o, i) => o.key || LETTERS[i] || String(i + 1));
      simShuffledOrderMap.set(q.id, shuffleArray(keys, qRng));
    }
  }

  state.inSimulation = true;
  state.practiceMistakes = false;
  state.currentIndex = 0;
  focusedOptionIdx = -1;
  clearMapSliderMemory();
  buildActiveQuestions();

  if (pool.length < targetTotal) {
    activeNotice = `Seçili bölümlerde ${pool.length} soru bulunduğu için istenen ${targetTotal} yerine ${finalOrder.length} soru ile simülasyon başlatıldı. Normal ilerlemeniz etkilenmez.`;
    activeNoticeIsInfo = false;
  } else {
    activeNotice = `Sınav simülasyonu hazır (${finalOrder.length} soru). Normal çalışma ilerlemenizden tamamen ayrıdır.`;
    activeNoticeIsInfo = true;
  }

  if (simDialog?.open) simDialog.close();
  renderAll();
}

function openSimDialog() {
  if (!quizData || !simDialog || !simBodyEl) return;
  if (!simSelectedIds.size) {
    for (const s of quizData.sections || []) {
      if ((sectionQuestionsMap.get(s.id) || []).length > 0) simSelectedIds.add(s.id);
    }
  }
  simBodyEl.replaceChildren();
  const simCfg = quizData.simulation;

  const groupedSections = [];
  for (const [groupKey, groupLabel] of GROUP_ORDER) {
    const secs = (quizData.sections || []).filter(
      (s) => getEffectiveSectionGroup(s) === groupKey && (sectionQuestionsMap.get(s.id) || []).length > 0,
    );
    if (secs.length) groupedSections.push({ groupKey, groupLabel, secs });
  }

  const toolbarCard = el("div", "setting-card quiz-sim-toolbar-card");
  const toolbarHead = el("div", "setting-card-head");
  const poolBadge = el("span", "setting-card-badge quiz-sim-pool-badge");
  toolbarHead.append(
    el("span", "setting-card-label", "Hızlı Seçim"),
    poolBadge,
  );
  const presetRow = el("div", "lh-segment cols-4");
  presetRow.setAttribute("role", "group");
  presetRow.setAttribute("aria-label", "Hızlı Seçim");
  const errorBox = el("div", "quiz-form-error");
  errorBox.hidden = true;
  const shortfallBox = el("div", "quiz-mode-notice");
  shortfallBox.hidden = true;

  const controlsCard = el("div", "setting-card");
  const fieldRow = el("div", "quiz-field-row");
  const totalField = el("div", "quiz-field");
  const totalLabel = el("label", "", "Toplam Soru");
  totalLabel.htmlFor = "quiz-sim-total-input";
  const totalInput = el("input", "liquid-input");
  totalInput.id = "quiz-sim-total-input";
  totalInput.type = "number";
  totalInput.min = "1";
  totalField.append(totalLabel, totalInput);

  const coreField = el("div", "quiz-field");
  const coreLabel = el("label", "", "Çekirdek Soru");
  coreLabel.htmlFor = "quiz-sim-core-input";
  const coreInput = el("input", "liquid-input");
  coreInput.id = "quiz-sim-core-input";
  coreInput.type = "number";
  coreInput.min = "0";
  coreField.append(coreLabel, coreInput);
  fieldRow.append(totalField, coreField);

  const startBtn = el("button", "liquid-btn primary quiz-sim-start-btn", "Simülasyonu Başlat");
  startBtn.type = "button";

  const groupToggleButtons = [];
  const allNonEmptySecs = (quizData.sections || []).filter((s) => (sectionQuestionsMap.get(s.id) || []).length > 0);
  const vizeSecs = allNonEmptySecs.filter((s) => getEffectiveSectionGroup(s) === "vize");
  const finalSecs = allNonEmptySecs.filter((s) => getEffectiveSectionGroup(s) === "final");
  const presetButtons = new Map();

  const computeAvailableCount = () => {
    let count = 0;
    for (const id of simSelectedIds) {
      count += (sectionQuestionsMap.get(id) || []).length;
    }
    return count;
  };

  const getActivePresetKey = () => {
    if (simSelectedIds.size === 0) return "clear";
    if (allNonEmptySecs.length > 0 && simSelectedIds.size === allNonEmptySecs.length && allNonEmptySecs.every((s) => simSelectedIds.has(s.id))) {
      return "all";
    }
    if (vizeSecs.length > 0 && simSelectedIds.size === vizeSecs.length && vizeSecs.every((s) => simSelectedIds.has(s.id))) {
      return "vize";
    }
    if (finalSecs.length > 0 && simSelectedIds.size === finalSecs.length && finalSecs.every((s) => simSelectedIds.has(s.id))) {
      return "final";
    }
    return "";
  };

  const syncPresetHighlight = (instant = false) => {
    const activeKey = getActivePresetKey();
    let activeBtn = null;
    for (const [k, btn] of presetButtons.entries()) {
      const isAct = k === activeKey;
      btn.classList.toggle("is-active", isAct);
      btn.setAttribute("aria-pressed", isAct ? "true" : "false");
      if (isAct) activeBtn = btn;
    }
    syncLiquidSlider(presetRow, activeBtn, { key: "sim-presets", instant });
  };

  const syncGroupToggles = () => {
    for (const { secs, toggleBtn } of groupToggleButtons) {
      const allSelected = secs.every((s) => simSelectedIds.has(s.id));
      toggleBtn.textContent = allSelected ? "Temizle" : "Tümü";
      toggleBtn.setAttribute("aria-label", allSelected ? "Gruptaki seçimleri temizle" : "Gruptaki tüm bölümleri seç");
    }
  };

  const syncBounds = (clampValues = false, instantPreset = false) => {
    const avail = computeAvailableCount();
    const maxVal = Math.max(1, avail);
    totalInput.max = String(maxVal);
    coreInput.max = String(Math.max(0, avail));
    poolBadge.textContent = `Seçili havuz: ${avail} soru`;

    if (clampValues && avail > 0) {
      const curTotal = parseInt(totalInput.value, 10) || 0;
      if (curTotal > avail) totalInput.value = String(avail);
      const nextTotal = parseInt(totalInput.value, 10) || 0;
      const curCore = parseInt(coreInput.value, 10) || 0;
      if (curCore > nextTotal) coreInput.value = String(nextTotal);
    }

    const reqTotal = parseInt(totalInput.value, 10) || 0;
    if (avail === 0) {
      errorBox.textContent = "Lütfen en az bir bölüm seçin.";
      errorBox.hidden = false;
      shortfallBox.hidden = true;
      startBtn.disabled = true;
    } else {
      errorBox.hidden = true;
      startBtn.disabled = false;
      if (reqTotal > avail) {
        shortfallBox.textContent = `Seçili havuzda yalnızca ${avail} soru var; ${reqTotal} yerine ${avail} soru ile başlatılacak.`;
        shortfallBox.hidden = false;
      } else {
        shortfallBox.hidden = true;
      }
    }
    syncGroupToggles();
    syncPresetHighlight(instantPreset);
  };

  const syncChecks = () => {
    simBodyEl.querySelectorAll("input[data-sec-id]").forEach((cb) => {
      cb.checked = simSelectedIds.has(cb.dataset.secId);
    });
    syncBounds(false);
  };

  const makePreset = (key, label, fn, disabled = false) => {
    const b = el("button", "lh-btn", label);
    b.type = "button";
    b.disabled = disabled;
    b.dataset.simPreset = key;
    b.setAttribute("aria-pressed", "false");
    b.addEventListener("click", fn);
    presetButtons.set(key, b);
    return b;
  };

  presetRow.append(
    makePreset("all", "Tümü", () => {
      simSelectedIds = new Set(allNonEmptySecs.map((s) => s.id));
      syncChecks();
    }),
    makePreset("vize", "Vize", () => {
      simSelectedIds = new Set(vizeSecs.map((s) => s.id));
      syncChecks();
    }, !vizeSecs.length),
    makePreset("final", "Final", () => {
      simSelectedIds = new Set(finalSecs.map((s) => s.id));
      syncChecks();
    }, !finalSecs.length),
    makePreset("clear", "Temizle", () => {
      simSelectedIds.clear();
      syncChecks();
    }),
  );
  toolbarCard.append(toolbarHead, presetRow);
  simBodyEl.appendChild(toolbarCard);

  for (const { groupLabel, secs } of groupedSections) {
    const groupCard = el("div", "setting-card quiz-sim-group");
    const groupHead = el("div", "quiz-sim-group-head");
    const groupTitle = el("span", "setting-card-label", groupLabel);
    const groupToggleBtn = el("button", "liquid-btn secondary quiz-sim-group-toggle", "Tümü");
    groupToggleBtn.type = "button";
    groupToggleBtn.addEventListener("click", () => {
      const allSelected = secs.every((s) => simSelectedIds.has(s.id));
      for (const s of secs) {
        if (allSelected) simSelectedIds.delete(s.id);
        else simSelectedIds.add(s.id);
      }
      syncChecks();
    });
    groupToggleButtons.push({ secs, toggleBtn: groupToggleBtn });
    groupHead.append(groupTitle, groupToggleBtn);

    const groupGrid = el("div", "quiz-sim-group-grid");
    for (const s of secs) {
      const count = (sectionQuestionsMap.get(s.id) || []).length;
      const item = el("label", "quiz-check-item");
      item.title = s.title;
      const left = el("span", "quiz-check-left");
      const cb = document.createElement("input");
      cb.type = "checkbox";
      cb.dataset.secId = s.id;
      cb.checked = simSelectedIds.has(s.id);
      cb.addEventListener("change", () => {
        if (cb.checked) simSelectedIds.add(s.id);
        else simSelectedIds.delete(s.id);
        syncBounds(false);
      });
      left.append(cb, el("span", "", s.short_title || s.title));
      item.append(left, el("span", "quiz-section-meta", `${count} soru`));
      groupGrid.appendChild(item);
    }

    groupCard.append(groupHead, groupGrid);
    simBodyEl.appendChild(groupCard);
  }

  const initAvail = Math.max(1, computeAvailableCount());
  const defaultTotal = Math.min(initAvail, simCfg ? simCfg.total_questions : 20);
  const defaultCore = Math.min(defaultTotal, simCfg ? simCfg.core_question_count : Math.floor(defaultTotal / 2));
  totalInput.value = String(defaultTotal);
  coreInput.value = String(defaultCore);
  totalInput.addEventListener("input", () => syncBounds(false));
  coreInput.addEventListener("input", () => syncBounds(false));

  const seedField = el("div", "quiz-field");
  const seedLabel = el("label", "", "Rastgelelik Tohumu (opsiyonel)");
  seedLabel.htmlFor = "quiz-sim-seed-input";
  const seedInput = el("input", "liquid-input");
  seedInput.id = "quiz-sim-seed-input";
  seedInput.type = "text";
  seedInput.placeholder = "Boş bırakılırsa oturuma özel rastgele";
  seedInput.value = simSeedValue;
  seedField.append(seedLabel, seedInput);

  const shuffleRow = el("label", "setting-row");
  const shuffleText = el("div", "setting-row-text");
  shuffleText.append(
    el("span", "setting-row-title", "Şıkları Karıştır"),
    el("span", "setting-row-desc", "Simülasyon seçenek sırasını deterministik olarak karıştırır."),
  );
  const shuffleSw = el("span", "liquid-switch");
  const shuffleCb = document.createElement("input");
  shuffleCb.type = "checkbox";
  shuffleCb.checked = state.shuffleOptions;
  shuffleSw.append(shuffleCb, el("span", "liquid-switch-track"));
  shuffleRow.append(shuffleText, shuffleSw);

  controlsCard.append(fieldRow, seedField, shuffleRow);
  simBodyEl.append(controlsCard, errorBox, shortfallBox);

  startBtn.addEventListener("click", () => {
    simSeedValue = seedInput.value;
    if (!simSelectedIds.size) {
      syncBounds(false);
      return;
    }
    const reqTotal = Math.max(1, parseInt(totalInput.value, 10) || defaultTotal);
    const reqCore = Math.max(0, Math.min(reqTotal, parseInt(coreInput.value, 10) || 0));
    startSimulation(
      Array.from(simSelectedIds),
      reqTotal,
      reqCore,
      shuffleCb.checked,
      seedInput.value,
    );
  });
  simBodyEl.appendChild(startBtn);

  syncBounds(false, true);
  simDialog.showModal();
  syncPresetHighlight(true);
}

function renderSettingsBody() {
  if (!settingsBodyEl) return;
  closeActivePicker();
  if (settingsTabsEl) {
    settingsTabsEl.style.setProperty("--seg-idx", String(activeSettingsTab));
    settingsTabsEl.querySelectorAll(".seg-tab").forEach((b) => {
      const isAct = Number(b.dataset.qstab) === activeSettingsTab;
      b.classList.toggle("is-active", isAct);
      b.setAttribute("aria-selected", String(isAct));
    });
  }
  settingsBodyEl.classList.remove("is-switching");
  void settingsBodyEl.offsetWidth;
  settingsBodyEl.classList.add("is-switching");
  unobserveSliderHostsIn(settingsBodyEl);
  settingsBodyEl.replaceChildren();

  if (activeSettingsTab === 0) {
    const modeCard = el("div", "setting-card");
    modeCard.appendChild(el("span", "setting-card-label", "Quiz Modu"));
    const modeRow = el("div", "lh-segment is-two");
    modeRow.setAttribute("role", "group");
    modeRow.setAttribute("aria-label", "Quiz Modu");
    const instantBtn = el("button", `lh-btn${state.mode === "instant" ? " is-active" : ""}`, "Anında Dönüt");
    instantBtn.type = "button";
    instantBtn.setAttribute("aria-pressed", state.mode === "instant" ? "true" : "false");
    const examBtn = el("button", `lh-btn${state.mode === "exam" ? " is-active" : ""}`, "Sınav Modu");
    examBtn.type = "button";
    examBtn.setAttribute("aria-pressed", state.mode === "exam" ? "true" : "false");
    const setMode = (nextMode) => {
      if (state.mode === nextMode) return;
      clearAutoAdvance();
      state.mode = nextMode;
      examFinished = false;
      state.inSimulation = false;
      simRetryMode = false;
      simFinished = false;
      saveState();
      instantBtn.classList.toggle("is-active", nextMode === "instant");
      instantBtn.setAttribute("aria-pressed", nextMode === "instant" ? "true" : "false");
      examBtn.classList.toggle("is-active", nextMode === "exam");
      examBtn.setAttribute("aria-pressed", nextMode === "exam" ? "true" : "false");
      syncLiquidSlider(modeRow, nextMode === "instant" ? instantBtn : examBtn, { key: "settings-mode" });
      buildActiveQuestions();
      renderAll();
    };
    instantBtn.addEventListener("click", () => setMode("instant"));
    examBtn.addEventListener("click", () => setMode("exam"));
    modeRow.append(instantBtn, examBtn);
    modeCard.appendChild(modeRow);
    settingsBodyEl.appendChild(modeCard);
    syncLiquidSlider(modeRow, state.mode === "instant" ? instantBtn : examBtn, { key: "settings-mode", instant: true });

    const scopeCard = el("div", "setting-card");
    scopeCard.appendChild(el("span", "setting-card-label", "Performans & Analiz Kapsamı"));
    const scopeRow = el("div", "lh-segment");
    scopeRow.setAttribute("role", "group");
    scopeRow.setAttribute("aria-label", "Performans & Analiz Kapsamı");
    const scopeChoices = [
      ["all", "Tümü"],
      ["vize", "Sadece Vize"],
      ["final", "Sadece Final"],
    ];
    let activeScopeBtn = null;
    for (const [val, lbl] of scopeChoices) {
      const isAct = state.analyticsScope === val;
      const sb = el("button", `lh-btn${isAct ? " is-active" : ""}`, lbl);
      sb.type = "button";
      sb.setAttribute("aria-pressed", isAct ? "true" : "false");
      if (isAct) activeScopeBtn = sb;
      sb.addEventListener("click", () => {
        if (state.analyticsScope === val) return;
        state.analyticsScope = val;
        saveState();
        scopeRow.querySelectorAll(".lh-btn").forEach((b) => {
          b.classList.remove("is-active");
          b.setAttribute("aria-pressed", "false");
        });
        sb.classList.add("is-active");
        sb.setAttribute("aria-pressed", "true");
        syncLiquidSlider(scopeRow, sb, { key: "settings-scope" });
        renderRightPanels();
      });
      scopeRow.appendChild(sb);
    }
    scopeCard.appendChild(scopeRow);
    settingsBodyEl.appendChild(scopeCard);
    syncLiquidSlider(scopeRow, activeScopeBtn, { key: "settings-scope", instant: true });

    const makeToggle = (title, desc, checked, onChange) => {
      const row = el("label", "setting-row");
      const txt = el("div", "setting-row-text");
      txt.append(el("span", "setting-row-title", title), el("span", "setting-row-desc", desc));
      const sw = el("span", "liquid-switch");
      const cb = document.createElement("input");
      cb.type = "checkbox";
      cb.checked = Boolean(checked);
      cb.addEventListener("change", () => onChange(cb.checked, cb));
      sw.append(cb, el("span", "liquid-switch-track"));
      row.append(txt, sw);
      return { row, cb };
    };

    const optShuffleToggle = makeToggle(
      "Şıkları Karıştır",
      "Çalışma sırasında seçenek sırasını oturum boyunca sabit şekilde karıştırır.",
      state.shuffleOptions,
      (v) => {
        clearAutoAdvance();
        state.shuffleOptions = v;
        saveState();
        renderStage();
      },
    );
    settingsBodyEl.appendChild(optShuffleToggle.row);

    const shuffleNote = el("div", "quiz-shuffle-meta");
    const shuffleStatusEl = el("span", "quiz-shuffle-status");
    const reshuffleBtn = el("button", "quiz-chip-btn", "Yeniden Karıştır");
    reshuffleBtn.type = "button";

    const syncShuffleStatus = (customText = "") => {
      if (isSimSession()) {
        shuffleStatusEl.textContent = "Simülasyonda soru sırası simülasyon tohumuyla yönetilir.";
        reshuffleBtn.disabled = true;
      } else if (activeQuestions.length <= 1) {
        shuffleStatusEl.textContent = "Bu bölümde karıştırılacak birden fazla soru yok.";
        reshuffleBtn.disabled = true;
      } else if (customText) {
        shuffleStatusEl.textContent = customText;
        reshuffleBtn.disabled = false;
      } else {
        shuffleStatusEl.textContent = state.shuffleQuestions
          ? "Karışık soru sırası aktif."
          : "Orijinal soru sırası aktif.";
        reshuffleBtn.disabled = false;
      }
    };

    const qShuffleToggle = makeToggle(
      "Soruları Karıştır",
      "Bölüm ve yanlışlar modundaki soru sırasını karıştırır.",
      state.shuffleQuestions,
      (v) => {
        clearAutoAdvance();
        state.shuffleQuestions = v;
        if (!isSimSession()) {
          if (v) rotateQuestionShuffleSalt();
          examFinished = false;
          state.currentIndex = 0;
          focusedOptionIdx = -1;
          clearMapSliderMemory();
        }
        saveState();
        buildActiveQuestions();
        renderAll();
        syncShuffleStatus(
          !isSimSession() && activeQuestions.length > 1
            ? (v ? "Sorular karıştırıldı." : "Orijinal sıra geri yüklendi.")
            : "",
        );
      },
    );
    reshuffleBtn.addEventListener("click", () => {
      if (isSimSession() || activeQuestions.length <= 1) return;
      clearAutoAdvance();
      state.shuffleQuestions = true;
      qShuffleToggle.cb.checked = true;
      rotateQuestionShuffleSalt();
      examFinished = false;
      state.currentIndex = 0;
      focusedOptionIdx = -1;
      clearMapSliderMemory();
      saveState();
      buildActiveQuestions();
      renderAll();
      syncShuffleStatus("Soru sırası yeniden karıştırıldı.");
    });
    shuffleNote.append(shuffleStatusEl, reshuffleBtn);
    syncShuffleStatus();
    settingsBodyEl.append(qShuffleToggle.row, shuffleNote);

    const autoAdvToggle = makeToggle(
      "Otomatik İlerleme",
      "Anında modda doğru cevaptan 1,8 sn sonra sonraki soruya geçer.",
      state.autoAdvance,
      (v) => {
        state.autoAdvance = v;
        if (!v) clearAutoAdvance();
        saveState();
      },
    );
    settingsBodyEl.appendChild(autoAdvToggle.row);

    const resetCard = el("div", "setting-card");
    resetCard.appendChild(el("span", "setting-card-label", "İlerleme Yönetimi"));
    const resetAllBtn = el("button", "quiz-action-btn", "Tüm İlerlemeyi Sıfırla");
    resetAllBtn.type = "button";
    resetAllBtn.addEventListener("click", () => {
      settingsDialog.close();
      openConfirmDialog({
        title: "Tüm İlerlemeyi Sıfırla",
        body: "Bu modüldeki tüm bölümlere ait cevaplarınız ve ilerlemeniz kalıcı olarak silinecek. Emin misiniz?",
        okLabel: "Tümünü Sıfırla",
        onConfirm: () => {
          clearAutoAdvance();
          state.answers = {};
          simAnswers = {};
          simRetryAnswers = {};
          mistakeAnswers = {};
          mistakeQuestionIds = [];
          mistakeFilterSectionId = "";
          state.practiceMistakes = false;
          state.inSimulation = false;
          simRetryMode = false;
          expandedDistractors.clear();
          state.currentIndex = 0;
          examFinished = false;
          simFinished = false;
          focusedOptionIdx = -1;
          saveState();
          buildActiveQuestions();
          renderAll();
        },
      });
    });
    resetCard.appendChild(resetAllBtn);
    settingsBodyEl.appendChild(resetCard);
    return;
  }

  if (activeSettingsTab === 1) {
    const themeGrid = el("div", "theme-grid");
    const curTheme = document.documentElement.getAttribute("saved-theme") || "liquid-light";
    let activeThemeBtn = null;
    for (const [id, label, bg, accent] of THEMES) {
      const isAct = id === curTheme;
      const b = el("button", `theme-card${isAct ? " is-active" : ""}`);
      b.type = "button";
      b.setAttribute("aria-pressed", isAct ? "true" : "false");
      if (isAct) activeThemeBtn = b;
      const sw = el("span", "theme-swatch");
      sw.style.background = bg;
      const acc = el("span", "theme-swatch-accent");
      acc.style.background = accent;
      sw.appendChild(acc);
      b.append(sw, el("span", "", label));
      b.addEventListener("click", () => {
        applyThemeChoice(id);
        themeGrid.querySelectorAll(".theme-card").forEach((btn) => {
          btn.classList.remove("is-active");
          btn.setAttribute("aria-pressed", "false");
        });
        b.classList.add("is-active");
        b.setAttribute("aria-pressed", "true");
        syncLiquidSlider(themeGrid, b, { key: "settings-theme", variantClass: "is-ring" });
      });
      themeGrid.appendChild(b);
    }
    settingsBodyEl.appendChild(themeGrid);
    syncLiquidSlider(themeGrid, activeThemeBtn, { key: "settings-theme", variantClass: "is-ring", instant: true });
    return;
  }

  const curFontMatch = resolveFontStack(localStorage.getItem("noesis-font-family") || FONT_STACKS[0][0]);
  const curCenterSize = readScopedFontSize(FONT_SIZE_SCOPES.center);
  const rawLhStored = localStorage.getItem("noesis-line-height") || "1.7";
  const normLh = rawLhStored === "1.5" ? "1.45" : rawLhStored === "1.9" ? "1.95" : rawLhStored;
  const curLh = ["1.45", "1.7", "1.95"].includes(normLh) ? normLh : "1.7";

  const typoStack = el("div", "typo-sheet-stack");
  const previewCard = el("div", "typo-preview-card");
  const previewLabel = el("small", "", "Canlı Önizleme");
  const previewText = el(
    "p",
    "",
    "Soru içerikleri ve şık açıklamaları; Türkçe karakter desteği (İ, ı, ğ, ş, ö, ü, ç), seçili yazı tipi, boyut ve satır yüksekliğiyle anlık olarak görüntülenir.",
  );
  const syncPreview = (fontEntry, sizePx, lh) => {
    previewText.style.fontFamily = fontEntry[2];
    previewText.style.letterSpacing = fontEntry[3] || "0em";
    previewText.style.wordSpacing = fontEntry[4] || "0em";
    previewText.style.fontSize = `${sizePx}px`;
    previewText.style.lineHeight = String(lh);
  };
  let activeFontMatch = curFontMatch;
  let activeSizeVal = curCenterSize;
  let activeLhVal = curLh;
  syncPreview(activeFontMatch, activeSizeVal, activeLhVal);
  previewCard.append(previewLabel, previewText);

  const fontGroup = el("div", "typo-group");
  const fontHead = el("div", "typo-group-head");
  const fontBadge = el("span", "typo-pill-badge", curFontMatch[1]);
  fontHead.append(el("span", "typo-group-label", "Yazı Tipi"), fontBadge);
  const fontSlot = el("div", "cj-mm-picker-slot");
  const fontAnchor = el("div", "cj-mm-picker-anchor");
  const fontTrigger = el("button", "cj-mm-picker-trigger");
  fontTrigger.type = "button";
  fontTrigger.setAttribute("aria-haspopup", "listbox");
  fontTrigger.setAttribute("aria-expanded", "false");
  const fontTriggerText = el("span", "", curFontMatch[1]);
  fontTriggerText.style.fontFamily = curFontMatch[2];
  fontTrigger.append(fontTriggerText, createPickerChevronSvg());
  const pickerOptions = FONT_STACKS.map(([value, label, previewFont, letterSpacing, wordSpacing]) => ({
    value,
    label,
    previewFont,
    letterSpacing,
    wordSpacing,
  }));
  fontTrigger.addEventListener("click", (e) => {
    e.stopPropagation();
    openPicker(fontTrigger, "Yazı Tipi", pickerOptions, activeFontMatch[0], (nextKey) => {
      const match = applyFontChoice(nextKey);
      activeFontMatch = match;
      fontBadge.textContent = match[1];
      fontTriggerText.textContent = match[1];
      fontTriggerText.style.fontFamily = match[2];
      syncPreview(activeFontMatch, activeSizeVal, activeLhVal);
    });
  });
  fontAnchor.appendChild(fontTrigger);
  fontSlot.appendChild(fontAnchor);
  fontGroup.append(fontHead, fontSlot);
  typoStack.appendChild(fontGroup);

  const buildScopedSizeControl = (scope, onUpdate) => {
    let val = readScopedFontSize(scope);
    const group = el("div", "typo-group");
    if (scope.scope) group.dataset.fontScope = scope.scope;
    const head = el("div", "typo-group-head");
    const badge = el("span", "typo-pill-badge", `${val} pt`);
    head.append(el("span", "typo-group-label", scope.label), badge);
    const stepperRow = el("div", "typo-stepper");
    const decBtn = el("button", "typo-stepper-btn", "A−");
    decBtn.type = "button";
    decBtn.setAttribute("aria-label", scope.decLabel);
    const rangeWrap = el("div", "typo-range-wrap");
    const ticksEl = el("div", "typo-range-ticks");
    ticksEl.setAttribute("aria-hidden", "true");
    for (let i = scope.min; i <= scope.max; i++) ticksEl.appendChild(el("span"));
    const range = el("input", "liquid-range");
    range.type = "range";
    range.min = String(scope.min);
    range.max = String(scope.max);
    range.step = "1";
    range.value = String(val);
    range.setAttribute("aria-label", scope.label);
    rangeWrap.append(ticksEl, range);
    const incBtn = el("button", "typo-stepper-btn", "A+");
    incBtn.type = "button";
    incBtn.setAttribute("aria-label", scope.incLabel);
    updateRangeFill(range);
    const setVal = (px) => {
      const next = applyScopedFontSize(scope, px);
      val = next;
      range.value = String(next);
      badge.textContent = `${next} pt`;
      updateRangeFill(range);
      if (typeof onUpdate === "function") onUpdate(next);
    };
    range.addEventListener("input", () => setVal(parseInt(range.value, 10)));
    decBtn.addEventListener("click", () => setVal(val - 1));
    incBtn.addEventListener("click", () => setVal(val + 1));
    stepperRow.append(decBtn, rangeWrap, incBtn);
    group.append(head, stepperRow);
    return group;
  };

  typoStack.appendChild(buildScopedSizeControl(FONT_SIZE_SCOPES.center, (next) => {
    activeSizeVal = next;
    syncPreview(activeFontMatch, activeSizeVal, activeLhVal);
  }));
  typoStack.appendChild(buildScopedSizeControl(FONT_SIZE_SCOPES.left));
  typoStack.appendChild(buildScopedSizeControl(FONT_SIZE_SCOPES.right));

  const lhGroup = el("div", "typo-group");
  const lhHead = el("div", "typo-group-head");
  lhHead.append(el("span", "typo-group-label", "Satır Aralığı"));
  const lhRow = el("div", "lh-segment quiz-lh-row");
  lhRow.setAttribute("role", "group");
  lhRow.setAttribute("aria-label", "Satır Aralığı");
  const lhChoices = [
    ["1.45", "Sıkı (1.45)"],
    ["1.7", "Rahat (1.70)"],
    ["1.95", "Geniş (1.95)"],
  ];
  const lhButtons = [];
  let activeLhBtn = null;
  for (const [val, label] of lhChoices) {
    const isAct = curLh === val;
    const btn = el("button", `lh-btn${isAct ? " is-active" : ""}`, label);
    btn.type = "button";
    btn.dataset.lh = val;
    btn.setAttribute("aria-pressed", isAct ? "true" : "false");
    if (isAct) activeLhBtn = btn;
    btn.addEventListener("click", () => {
      const nextLh = applyLineHeightChoice(val);
      activeLhVal = nextLh;
      let nextBtn = null;
      for (const b of lhButtons) {
        const isBtnAct = b.dataset.lh === nextLh;
        b.classList.toggle("is-active", isBtnAct);
        b.setAttribute("aria-pressed", isBtnAct ? "true" : "false");
        if (isBtnAct) nextBtn = b;
      }
      syncLiquidSlider(lhRow, nextBtn, { key: "settings-lh" });
      syncPreview(activeFontMatch, activeSizeVal, activeLhVal);
    });
    lhButtons.push(btn);
    lhRow.appendChild(btn);
  }
  lhGroup.append(lhHead, lhRow);
  typoStack.appendChild(lhGroup);

  const curWidth = (() => {
    try {
      const saved = localStorage.getItem("noesis-quiz-width") || document.documentElement.getAttribute("data-quiz-width") || "balanced";
      return WIDTH_PRESETS.some(([k]) => k === saved) ? saved : "balanced";
    } catch {
      return "balanced";
    }
  })();
  const widthGroup = el("div", "typo-group");
  const widthHead = el("div", "typo-group-head");
  widthHead.append(el("span", "typo-group-label", "Metin Genişliği"));
  const widthRow = el("div", "lh-segment cols-4");
  widthRow.setAttribute("role", "group");
  widthRow.setAttribute("aria-label", "Metin Genişliği");
  const widthButtons = [];
  let activeWidthBtn = null;
  for (const [val, label] of WIDTH_PRESETS) {
    const isAct = curWidth === val;
    const btn = el("button", `lh-btn width-btn${isAct ? " is-active" : ""}`, label);
    btn.type = "button";
    btn.dataset.quizWidth = val;
    btn.setAttribute("aria-pressed", isAct ? "true" : "false");
    if (isAct) activeWidthBtn = btn;
    btn.addEventListener("click", () => {
      const nextWidth = applyWidthChoice(val);
      let nextBtn = null;
      for (const b of widthButtons) {
        const isBtnAct = b.dataset.quizWidth === nextWidth;
        b.classList.toggle("is-active", isBtnAct);
        b.setAttribute("aria-pressed", isBtnAct ? "true" : "false");
        if (isBtnAct) nextBtn = b;
      }
      syncLiquidSlider(widthRow, nextBtn, { key: "settings-width" });
    });
    widthButtons.push(btn);
    widthRow.appendChild(btn);
  }
  widthGroup.append(widthHead, widthRow);
  typoStack.appendChild(widthGroup);

  typoStack.appendChild(previewCard);
  settingsBodyEl.appendChild(typoStack);
  syncLiquidSlider(lhRow, activeLhBtn, { key: "settings-lh", instant: true });
  syncLiquidSlider(widthRow, activeWidthBtn, { key: "settings-width", instant: true });
}

function openSettingsDialog() {
  if (!settingsDialog || !settingsBodyEl) return;
  activeSettingsTab = 0;
  renderSettingsBody();
  settingsDialog.showModal();
}

function goPrevQuestion() {
  clearAutoAdvance();
  if (isSummaryActive() || state.currentIndex <= 0) return;
  state.currentIndex -= 1;
  focusedOptionIdx = -1;
  if (!isSimSession() && !state.practiceMistakes) saveState();
  renderStage();
  renderDock();
  renderRightPanels();
}

function goNextOrFinish() {
  clearAutoAdvance();
  const total = activeQuestions.length;
  if (!total || isSummaryActive()) return;
  const isLast = state.currentIndex >= total - 1;
  if (isLast) {
    if (isExamFlowActive()) {
      if (state.inSimulation) simFinished = true;
      else examFinished = true;
      renderStage();
      renderDock();
      renderRightPanels();
    }
    return;
  }
  state.currentIndex += 1;
  focusedOptionIdx = -1;
  if (!isSimSession() && !state.practiceMistakes) saveState();
  renderStage();
  renderDock();
  renderRightPanels();
}

function wireEvents() {
  document.querySelectorAll("[data-close-quiz-dialog]").forEach((btn) => {
    btn.addEventListener("click", () => btn.closest("dialog")?.close());
  });

  [drawerDialog, mapDialog, simDialog, settingsDialog, confirmDialog].forEach((dlg) => {
    if (!dlg) return;
    dlg.addEventListener("click", (e) => {
      if (e.target === dlg) dlg.close();
    });
  });

  confirmCancelBtn?.addEventListener("click", () => {
    confirmHandler = null;
    confirmDialog?.close();
  });
  confirmOkBtn?.addEventListener("click", () => {
    const fn = confirmHandler;
    confirmHandler = null;
    confirmDialog?.close();
    if (typeof fn === "function") fn();
  });

  settingsDialog?.addEventListener("cancel", (ev) => {
    if (activePickerCleanup) {
      ev.preventDefault();
      closeActivePicker();
    }
  });
  settingsDialog?.addEventListener("close", closeActivePicker);

  tipCloseBtn?.addEventListener("click", hideTooltip);
  tipBackdropEl?.addEventListener("click", hideTooltip);

  drawerBtn?.addEventListener("click", () => {
    renderSidebar(true);
    drawerDialog?.showModal();
  });

  mapToggleBtn?.addEventListener("click", () => {
    activeMapTab = 0;
    renderMapDialogBody();
    if (window.innerWidth < 1200 && mapDialog) {
      mapDialog.showModal();
    } else if (rightRailEl) {
      rightRailEl.scrollIntoView({ behavior: "smooth", block: "nearest" });
    }
  });

  const handleReturnLinkClick = (e) => {
    try {
      if (!document.referrer || window.history.length <= 1) return;
      const refUrl = new URL(document.referrer, window.location.href);
      if (refUrl.origin !== window.location.origin) return;
      if (refUrl.pathname === window.location.pathname || refUrl.pathname.includes("-module/")) return;
      e.preventDefault();
      window.history.back();
    } catch {}
  };
  returnLinkEl?.addEventListener("click", handleReturnLinkClick);
  drawerReturnLinkEl?.addEventListener("click", handleReturnLinkClick);

  analyticsFabBtn?.addEventListener("click", (e) => {
    e.stopPropagation();
    toggleAnalyticsDrawer();
  });
  analyticsCloseBtn?.addEventListener("click", () => toggleAnalyticsDrawer(false));

  settingsTabsEl?.addEventListener("click", (e) => {
    const tab = e.target && e.target.closest ? e.target.closest("[data-qstab]") : null;
    if (!tab) return;
    const idx = Number(tab.dataset.qstab);
    if (Number.isFinite(idx) && idx !== activeSettingsTab) {
      activeSettingsTab = idx;
      renderSettingsBody();
    }
  });

  mapTabsEl?.addEventListener("click", (e) => {
    const tab = e.target && e.target.closest ? e.target.closest("[data-qmtab]") : null;
    if (!tab) return;
    const idx = Number(tab.dataset.qmtab);
    if (Number.isFinite(idx)) {
      activeMapTab = idx;
      renderMapDialogBody();
    }
  });

  simBtn?.addEventListener("click", openSimDialog);

  const toggleGlobalMistakes = () => {
    if (state.practiceMistakes && !mistakeFilterSectionId) {
      exitMistakesMode();
    } else {
      startMistakesRetry("");
    }
  };
  mistakesBtn?.addEventListener("click", toggleGlobalMistakes);
  drawerMistakesBtn?.addEventListener("click", toggleGlobalMistakes);

  focusBtn?.addEventListener("click", () => {
    state.focusMode = !state.focusMode;
    if (state.focusMode) {
      toggleAnalyticsDrawer(false);
    }
    saveState();
    renderToolbar();
  });

  themeBtn?.addEventListener("click", () => {
    const cur = document.documentElement.getAttribute("saved-theme") || "liquid-light";
    applyThemeChoice(DARK_THEMES.has(cur) ? "liquid-light" : "liquid-dark");
  });

  settingsBtn?.addEventListener("click", openSettingsDialog);

  prevBtn?.addEventListener("click", goPrevQuestion);
  nextBtn?.addEventListener("click", goNextOrFinish);
  dockProgressEl?.addEventListener("click", () => {
    if (window.innerWidth < 1200 && mapDialog) {
      activeMapTab = 0;
      renderMapDialogBody();
      mapDialog.showModal();
    } else if (analyticsDrawerEl) {
      toggleAnalyticsDrawer();
    } else if (rightRailEl) {
      rightRailEl.scrollIntoView({ behavior: "smooth", block: "nearest" });
    }
  });

  bottomDockEl?.addEventListener(
    "wheel",
    (e) => {
      if (e.deltaY !== 0) {
        e.preventDefault();
        window.scrollBy({ top: e.deltaY, left: 0, behavior: "auto" });
      }
    },
    { passive: false },
  );

  window.addEventListener("storage", (e) => {
    if (e.key === "noesis-theme" && e.newValue && THEME_META_COLORS[e.newValue]) {
      document.documentElement.setAttribute("saved-theme", e.newValue);
      const metaTheme = document.querySelector('meta[name="theme-color"]');
      if (metaTheme) metaTheme.setAttribute("content", THEME_META_COLORS[e.newValue]);
    } else if (e.key === "noesis-font-family" && e.newValue) {
      applyFontVars(e.newValue);
    } else if (e.key === FONT_SIZE_SCOPES.center.key && e.newValue) {
      setScopedFontSizeVar(FONT_SIZE_SCOPES.center, e.newValue);
    } else if (e.key === FONT_SIZE_SCOPES.left.key && e.newValue) {
      setScopedFontSizeVar(FONT_SIZE_SCOPES.left, e.newValue);
    } else if (e.key === FONT_SIZE_SCOPES.right.key && e.newValue) {
      setScopedFontSizeVar(FONT_SIZE_SCOPES.right, e.newValue);
    } else if (e.key === "noesis-line-height" && e.newValue) {
      document.documentElement.style.setProperty("--line-height", e.newValue);
    } else if (e.key === "noesis-quiz-width" && e.newValue) {
      if (WIDTH_PRESETS.some(([k]) => k === e.newValue)) {
        document.documentElement.setAttribute("data-quiz-width", e.newValue);
        requestAnimationFrame(() => syncAllVisibleSlidersInstant());
      }
    }
  });

  document.addEventListener("click", (e) => {
    const tipBtn = e.target && e.target.closest ? e.target.closest(".quiz-term-tip") : null;
    if (tipBtn) {
      e.preventDefault();
      e.stopPropagation();
      if (activeTipButton === tipBtn && isTipOpen()) hideTooltip();
      else showTooltip(tipBtn);
      return;
    }
    if (
      isTipOpen() &&
      !tipPopoverEl.contains(e.target)
    ) {
      hideTooltip();
    }
    if (
      isAnalyticsDrawerOpen() &&
      !analyticsDrawerEl.contains(e.target) &&
      !(analyticsFabBtn && analyticsFabBtn.contains(e.target)) &&
      !(dockProgressEl && dockProgressEl.contains(e.target))
    ) {
      toggleAnalyticsDrawer(false);
    }
  });

  window.addEventListener("scroll", () => {
    if (window.innerWidth >= 768 && isTipOpen()) hideTooltip();
  }, { passive: true });

  window.addEventListener("resize", () => {
    if (sliderResizeRaf) cancelAnimationFrame(sliderResizeRaf);
    sliderResizeRaf = requestAnimationFrame(() => {
      sliderResizeRaf = 0;
      syncAllVisibleSlidersInstant();
    });
  }, { passive: true });

  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      if (isTipOpen()) {
        hideTooltip();
      }
      if (isAnalyticsDrawerOpen()) {
        toggleAnalyticsDrawer(false);
      }
      return;
    }

    const target = e.target;
    const tag = target && target.tagName ? target.tagName : "";
    if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT" || (target && target.isContentEditable)) return;
    if (document.querySelector("dialog[open]")) return;
    if (!activeQuestions.length || isSummaryActive()) return;

    const question = activeQuestions[state.currentIndex];
    if (!question) return;
    const displayOptions = getDisplayOptions(question);
    const optCount = displayOptions.length;
    if (!optCount) return;

    if (e.key === "ArrowLeft") {
      e.preventDefault();
      goPrevQuestion();
      return;
    }
    if (e.key === "ArrowRight") {
      e.preventDefault();
      if (state.currentIndex < activeQuestions.length - 1) goNextOrFinish();
      return;
    }
    if (e.key === "ArrowDown") {
      e.preventDefault();
      focusedOptionIdx = (focusedOptionIdx + 1 + optCount) % optCount;
      updateFocusedOptionClass();
      return;
    }
    if (e.key === "ArrowUp") {
      e.preventDefault();
      focusedOptionIdx = (focusedOptionIdx - 1 + optCount) % optCount;
      updateFocusedOptionClass();
      return;
    }

    if (/^[1-9]$/.test(e.key) && !e.ctrlKey && !e.metaKey && !e.altKey) {
      const idx = parseInt(e.key, 10) - 1;
      if (idx >= 0 && idx < optCount) {
        e.preventDefault();
        focusedOptionIdx = idx;
        submitAnswer(question, displayOptions[idx]);
      }
      return;
    }

    if (!e.ctrlKey && !e.metaKey && !e.altKey && e.key.length === 1) {
      const letterIdx = LETTERS.indexOf(e.key.toUpperCase());
      if (letterIdx >= 0 && letterIdx < optCount) {
        e.preventDefault();
        focusedOptionIdx = letterIdx;
        submitAnswer(question, displayOptions[letterIdx]);
        return;
      }
    }

    if (e.key === "Enter") {
      const activeEl = document.activeElement;
      if (
        activeEl &&
        activeEl.tagName === "BUTTON" &&
        !activeEl.classList.contains("quiz-option-btn")
      ) {
        return;
      }
      e.preventDefault();
      clearAutoAdvance();
      const ansMap = currentAnswerMap();
      const rec = ansMap[question.id];
      const revealed = shouldRevealResult(rec);
      if (!revealed && focusedOptionIdx >= 0 && focusedOptionIdx < optCount) {
        submitAnswer(question, displayOptions[focusedOptionIdx]);
      } else {
        goNextOrFinish();
      }
    }
  });
}

async function init() {
  sessionSalt = getOrCreateSessionSalt();
  questionShuffleSalt = getOrCreateQuestionShuffleSalt();
  loadState();
  try {
    const savedFont = localStorage.getItem("noesis-font-family");
    if (savedFont) applyFontVars(savedFont);
    for (const scope of Object.values(FONT_SIZE_SCOPES)) {
      const savedScoped = localStorage.getItem(scope.key);
      if (savedScoped) setScopedFontSizeVar(scope, savedScoped);
    }
    const savedLh = localStorage.getItem("noesis-line-height");
    if (savedLh) applyLineHeightChoice(savedLh);
    const savedWidth = localStorage.getItem("noesis-quiz-width") || "balanced";
    applyWidthChoice(savedWidth);
  } catch {
    applyWidthChoice("balanced");
  }
  [analyticsDrawerEl, tipPopoverEl, tipBackdropEl].forEach((node) => {
    if (node) {
      node.removeAttribute("hidden");
      if (!node.classList.contains("is-open")) node.setAttribute("aria-hidden", "true");
    }
  });
  wireEvents();
  try {
    const res = await fetch(dataUrl);
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    quizData = await res.json();
    questionMap = new Map();
    sectionMap = new Map();
    sectionQuestionsMap = new Map();
    for (const s of quizData.sections || []) {
      sectionMap.set(s.id, s);
      sectionQuestionsMap.set(s.id, []);
    }
    for (const q of quizData.questions || []) {
      questionMap.set(q.id, q);
      if (!sectionQuestionsMap.has(q.section_id)) sectionQuestionsMap.set(q.section_id, []);
      sectionQuestionsMap.get(q.section_id).push(q);
    }
    if (!sectionMap.has(state.sectionId) && quizData.sections && quizData.sections.length) {
      state.sectionId = quizData.sections[0].id;
      state.currentIndex = 0;
    }
  } catch {
    quizData = null;
  }
  buildActiveQuestions();
  renderAll();
}

init();
