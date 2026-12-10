// Markdown reader: Space on a .md file (or Read in the menu / Info panel)
// opens it rendered, over the panes, in Fathom's own colours.
//   GitHub-style Markdown (tables, task lists, strikethrough), sanitised.
//   Outline of the headings on the left; click to jump. Long documents only.
//   Links: web links open in the browser; links to other Markdown files open
//   here (⌘[ / ⌫ goes back); links to other files select them in the pane;
//   #anchors scroll. Pictures next to the file are loaded from disk.
//   Reloads by itself when the file changes (keeps your place).
//   Space / Esc closes. ↑ ↓ PgUp PgDn Home End scroll.

import { app, invoke, listen, el, fmtSize, fmtDate } from "./core.js";
import { isRemote } from "./loc.js";
import { prefs, saveSettings } from "./settings.js";

export const MD_RE = /\.(md|markdown|mdown|mkd|mkdn|mdx)$/i;
export const isMarkdown = (e) => !!e && !e.is_dir && MD_RE.test(e.name || e.path || "");

let libs = null;
async function load() {
  if (!libs) libs = Promise.all([import("../vendor/markdown/marked.js"), import("../vendor/markdown/purify.js")])
    .then(([m, p]) => ({ marked: new m.Marked({ gfm: true }), purify: p.default }));
  return libs;
}

const dirOf = (p) => p.replace(/\/[^/]+$/, "") || "/";

/** Resolve a link target written in a document at `docPath`. */
function resolve(docPath, href) {
  let h = href.split("#")[0].split("?")[0];
  try { h = decodeURIComponent(h); } catch {}
  if (!h) return docPath;
  if (h.startsWith("file://")) h = h.slice(7);
  if (h.startsWith("~/")) h = app.home + h.slice(1);
  const parts = (h.startsWith("/") ? h : dirOf(docPath) + "/" + h).split("/");
  const out = [];
  parts.forEach((s) => { if (s === "..") out.pop(); else if (s && s !== ".") out.push(s); });
  return "/" + out.join("/");
}

const slugify = (t) => t.toLowerCase().trim().replace(/[^\p{L}\p{N}\s-]/gu, "").replace(/\s+/g, "-");

/** Render markdown text to a sanitised fragment, with heading ids. */
export async function renderMarkdown(text) {
  const { marked, purify } = await load();
  // Front matter (--- yaml ---) isn't part of the document: show it as a code block.
  let front = "";
  const fm = /^---\r?\n([\s\S]*?)\r?\n---\r?\n/.exec(text);
  if (fm) { front = fm[1]; text = text.slice(fm[0].length); }
  const html = purify.sanitize(marked.parse(text), { USE_PROFILES: { html: true }, FORBID_TAGS: ["style", "form"] });
  const tpl = document.createElement("template");
  tpl.innerHTML = html;
  const frag = tpl.content;
  if (front) { const pre = el("pre", "md-front"); pre.append(el("code", null, front)); frag.prepend(pre); }
  const seen = new Map();
  frag.querySelectorAll("h1,h2,h3,h4,h5,h6").forEach((h) => {
    let id = slugify(h.textContent) || "section";
    const n = seen.get(id) || 0; seen.set(id, n + 1);
    if (n) id += "-" + n;
    h.id = id;
  });
  frag.querySelectorAll("input").forEach((i) => { if (i.type !== "checkbox") i.remove(); else i.disabled = true; });
  return frag;
}

/** Swap relative <img> sources for data from disk (the webview can't read files). */
function loadImages(root, docPath) {
  root.querySelectorAll("img[src]").forEach((img) => {
    const src = img.getAttribute("src");
    if (/^(https?:|data:)/i.test(src)) return;
    img.removeAttribute("src");
    img.classList.add("md-img-wait");
    invoke("image_data_uri", { path: resolve(docPath, src) })
      .then((d) => { img.src = d; img.classList.remove("md-img-wait"); })
      .catch(() => { img.classList.replace("md-img-wait", "md-img-missing"); img.title = `Can't show ${src}`; });
  });
}

// ---------------------------------------------------------------- the view
let root, art, outline, title, sub, scroller;
let cur = null;         // { path, P, text }
let history = [];       // earlier documents, for ⌘[
let gen = 0;

function build() {
  root = el("section", "mdr"); root.hidden = true; root.setAttribute("aria-label", "Markdown reader");
  const bar = el("div", "mdr-bar");
  const back = barBtn("‹", "Back (⌘[)", () => goBack()); back.classList.add("mdr-back");
  const tt = el("div", "mdr-tt");
  title = el("div", "mdr-title"); sub = el("div", "mdr-sub");
  tt.append(title, sub);
  const out = barBtn("☰", "Outline", () => { root.classList.toggle("no-outline"); prefs.mdOutline = !root.classList.contains("no-outline"); saveSettings(); });
  const open = barBtn("Open", "Open in its app", () => cur && invoke("open_path", { path: cur.path }));
  const show = barBtn("Show", "Select it in the pane", () => { const c = cur; closeReader(); c && selectIn(c.P, c.path); });
  const close = barBtn("✕", "Close (Space / Esc)", () => closeReader());
  bar.append(back, tt, out, open, show, close);
  const main = el("div", "mdr-main");
  outline = el("nav", "mdr-outline"); outline.setAttribute("aria-label", "Outline");
  scroller = el("div", "mdr-scroll"); scroller.tabIndex = -1;
  art = el("article", "md");
  scroller.append(art);
  main.append(outline, scroller);
  root.append(bar, main);
  document.querySelector(".body").append(root);
  if (prefs.mdOutline === false) root.classList.add("no-outline");

  art.addEventListener("click", onLink);
  window.addEventListener("keydown", onKey, true);
  window.addEventListener("focus", () => app.mdOpen && reload());
  document.getElementById("tabbar")?.addEventListener("mousedown", () => closeReader());
  if (listen) listen("fs-changed", (ev) => { if (app.mdOpen && cur && ev.payload === dirOf(cur.path)) reload(); });
}

function barBtn(label, tip, fn) {
  const b = el("button", "mdr-btn", label); b.type = "button"; b.title = tip; b.setAttribute("aria-label", tip);
  b.addEventListener("click", fn);
  return b;
}

async function selectIn(P, path) {
  if (!P) return;
  if (P.cwd !== dirOf(path) && !(await P.navigate(dirOf(path)))) return;
  P.selectPaths([path]);
}

/** Open the reader on `path` (a local Markdown file). */
export async function openReader(P, path, { push = false } = {}) {
  if (!invoke) return;
  if (isRemote(path)) { P && P.flash("The Markdown reader can't read files on servers yet"); return; }
  if (!root) build();
  if (push && cur && cur.path !== path) history.push(cur.path);
  if (!push) history = [];
  cur = { path, P, text: null };
  root.hidden = false; app.mdOpen = true;
  root.classList.toggle("can-back", history.length > 0);
  await show(false);
  scroller.focus({ preventScroll: true });
}

async function show(keepPlace) {
  const g = ++gen, c = cur;
  let f;
  try { f = await invoke("read_text", { path: c.path }); }
  catch (e) { if (g !== gen) return; art.replaceChildren(el("p", "md-err", "⚠ " + e)); outline.replaceChildren(); title.textContent = c.path.split("/").pop(); sub.textContent = ""; return; }
  if (g !== gen) return;
  if (keepPlace && f.text === c.text) return; // nothing changed
  c.text = f.text;
  const frag = await renderMarkdown(f.text);
  if (g !== gen) return;
  const top = scroller.scrollTop;
  loadImages(frag, c.path);
  art.replaceChildren(frag);
  if (f.truncated) art.append(el("p", "md-err", "Only the first 4 MB are shown."));
  title.textContent = c.path.split("/").pop();
  const words = (f.text.match(/\S+/g) || []).length;
  sub.textContent = `${dirOf(c.path).replace(app.home, "~")} · ${words.toLocaleString()} words · ${Math.max(1, Math.round(words / 230))} min read · ${fmtDate(f.modified)}`;
  sub.title = `${c.path} · ${fmtSize(new Blob([f.text]).size, false)}`;
  drawOutline();
  scroller.scrollTop = keepPlace ? top : 0;
}

function drawOutline() {
  outline.replaceChildren();
  const hs = [...art.querySelectorAll("h1,h2,h3,h4")];
  root.classList.toggle("short", hs.length < 3);
  if (hs.length < 3) return;
  const min = Math.min(...hs.map((h) => +h.tagName[1]));
  hs.forEach((h) => {
    const a = el("button", "mdr-oi l" + (+h.tagName[1] - min), h.textContent); a.type = "button"; a.title = h.textContent;
    a.addEventListener("click", () => jumpTo(h));
    outline.append(a);
  });
}

function jumpTo(h) { scroller.scrollTo({ top: h.offsetTop - 12, behavior: "smooth" }); }

const reload = () => cur && show(true);

function goBack() {
  if (!history.length) return;
  const prev = history.pop();
  cur = { path: prev, P: cur.P, text: null };
  root.classList.toggle("can-back", history.length > 0);
  show(false);
}

export function closeReader() {
  if (!root || root.hidden) return;
  root.hidden = true; app.mdOpen = false; gen++;
  history = []; art.replaceChildren(); outline.replaceChildren();
  const P = cur && cur.P; cur = null;
  P && P.els && P.els.listing && P.els.listing.focus && P.els.listing.focus({ preventScroll: true });
}

function onLink(ev) {
  const a = ev.target.closest("a[href]"); if (!a) return;
  ev.preventDefault();
  const href = a.getAttribute("href");
  if (href.startsWith("#")) {
    const t = art.querySelector(`[id="${CSS.escape(decodeURIComponent(href.slice(1)))}"]`);
    if (t) jumpTo(t);
    return;
  }
  if (/^(https?|mailto):/i.test(href)) { invoke("open_path", { path: href }).catch(() => {}); return; }
  if (/^[a-z][a-z0-9+.-]*:/i.test(href) && !href.startsWith("file:")) return; // other schemes: ignore
  const path = resolve(cur.path, href);
  if (MD_RE.test(path)) { openReader(cur.P, path, { push: true }); return; }
  const c = cur; closeReader(); selectIn(c.P, path);
}

function onKey(e) {
  if (!app.mdOpen || app.modalOpen) return;
  const t = e.target;
  if (t && (t.tagName === "INPUT" || t.tagName === "TEXTAREA" || t.isContentEditable)) return;
  if (t && t.closest && t.closest(".termp")) return; // the terminal panel keeps its keys
  const step = (n) => { e.preventDefault(); e.stopImmediatePropagation(); scroller.scrollBy({ top: n }); };
  const page = scroller.clientHeight * 0.85;
  if ((e.key === " " && !e.shiftKey) || e.key === "Escape") { e.preventDefault(); e.stopImmediatePropagation(); closeReader(); return; }
  if (e.key === "ArrowDown") return step(48);
  if (e.key === "ArrowUp") return step(-48);
  if (e.key === "PageDown") return step(page);
  if (e.key === "PageUp" || (e.key === " " && e.shiftKey)) return step(-page);
  if (e.key === "Home" || (e.metaKey && e.key === "ArrowUp")) { e.preventDefault(); e.stopImmediatePropagation(); scroller.scrollTop = 0; return; }
  if (e.key === "End" || (e.metaKey && e.key === "ArrowDown")) { e.preventDefault(); e.stopImmediatePropagation(); scroller.scrollTop = scroller.scrollHeight; return; }
  if ((e.metaKey && e.key === "[") || e.key === "Backspace") { e.preventDefault(); e.stopImmediatePropagation(); goBack(); return; }
  if (e.metaKey && e.key === "w") { e.preventDefault(); e.stopImmediatePropagation(); closeReader(); return; }
  // Anything else that isn't a global shortcut stays out of the panes.
  if (!e.metaKey && !e.ctrlKey && !/^F\d+$/.test(e.key)) { e.stopImmediatePropagation(); }
}
