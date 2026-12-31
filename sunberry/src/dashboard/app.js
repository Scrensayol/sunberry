"use strict";
const $ = (id) => document.getElementById(id);
const main = $("main");

// ---- talking to the server ----

let key = null; // this session's, agreed on when signing in: everything is sealed with it
const store = { get() { try { return sessionStorage.getItem("sunberry") || localStorage.getItem("sunberry"); } catch { return null; } },
  set(text, stay) { try { (stay ? localStorage : sessionStorage).setItem("sunberry", text); } catch {} },
  clear() { try { sessionStorage.removeItem("sunberry"); localStorage.removeItem("sunberry"); } catch {} } };
const utf8 = new TextEncoder();

class SignedOut extends Error {}
const said = (text) => text.replace(/^-- sunberry: /, "").trim();

async function send(path, sent, withKey) {
  const answer = await fetch(path, { method: "POST", body: sent.body }), text = await answer.text();
  if (answer.status === 401) throw new SignedOut(said(text));
  if (!answer.ok) throw new Error(said(text) || "The server answered " + answer.status);
  const opened = Sealed.open(withKey, sent.salt, text);
  if (!opened) throw new Error("That answer didn't come from the server, or was changed on the way.");
  return new TextDecoder().decode(opened);
}
function unwrap(text) {
  let answer;
  try { answer = JSON.parse(text); } catch { throw new Error(said(text)); }
  if (answer.error !== undefined) throw new Error(answer.error);
  return answer.ok;
}
const ask = async (what, more) => unwrap(await send("/api/dashboard", Sealed.request(key, utf8.encode(JSON.stringify({ ask: what, ...more }))), key));
const decompile = (options, bytes) => send("/api/decompile", Sealed.request(key, Sealed.join(utf8.encode(new URLSearchParams(options) + "\n"), bytes)), key);

async function hello() {
  const answer = await fetch("/api/hello"), text = await answer.text();
  if (!answer.ok) throw new Error(said(text));
  return JSON.parse(text);
}
// "what" is how to get in, as session.rs and serve.rs have it
async function enter(what, apiKey) {
  const agreed = Sealed.agree(Sealed.unbase64((await hello()).key), apiKey);
  unwrap(await send("/api/sign-in", Sealed.enter(agreed, utf8.encode(JSON.stringify(what))), agreed.key));
  key = agreed.key;
  store.clear(); store.set(Sealed.base64(key), what.stay);
}

// ---- what's known ----

const OUTCOMES = {
  exact: { name: "Exact", color: "var(--c1)", about: "From the new core, which refuses what it can't do exactly" },
  old: { name: "Old core", color: "var(--c3)", about: "From the original core: readable, but may not be exact" },
  refused: { name: "Refused", color: "var(--c5)", about: "The bytecode is broken, so there's no source" },
};
let all = [], info = null, boot = null, sourceFrom = null, skew = 0, timer = 0, failing = false;

// (one at a time, or two would add the same scripts)
let refreshing = Promise.resolve();
const refresh = () => (refreshing = refreshing.catch(() => {}).then(refreshNow));
async function refreshNow() {
  const last = all.length ? all[all.length - 1].id : 0, mine = key;
  if (!mine) return false;
  const data = await ask("data", { after: last });
  // (signed out meanwhile)
  if (key !== mine) return false;
  if (boot !== null && data.boot !== boot) { boot = null; all = []; return refreshNow(); }
  const fresh = boot === null || data.entries.length > 0;
  boot = data.boot; info = data.server; info.started = data.started; info.active = data.active; sourceFrom = data.source_from;
  skew = data.now - Date.now() / 1000;
  for (const [id, time, name, lines, bytesIn, bytesOut, ms, outcome, named, here, account, game] of data.entries) all.push({ id, time, name: name || "(no name)", lines, bytesIn, bytesOut, ms, outcome, named, here, account, game });
  if (all.length > 20000) all = all.slice(-20000);
  showMe();
  return fresh;
}

function status(kind, text) { const live = $("live"); live.className = "live " + kind; live.lastElementChild.textContent = text; }

async function tick() {
  clearTimeout(timer);
  const mine = key;
  try {
    const fresh = await refresh();
    if (key !== mine || !info) return;
    status(info.active ? "busy" : "on", info.active ? "Decompiling " + info.active : "Listening");
    const alone = all.reduce((n, e) => n + !e.game, 0), count = alone ? amount(alone) : "";
    if (count && $("count").textContent && $("count").textContent !== count) move($("count"), [{ transform: "scale(1)" }, { transform: "scale(1.18)", background: "var(--c4)" }, { transform: "scale(1)" }], 400);
    $("count").textContent = count;
    $("foot").textContent = "sunberry " + info.version;
    $("people").hidden = $("settings").hidden = !info.me.master;
    if ((fresh || failing) && (route().page === "overview" || route().page === "scripts")) render(true);
    failing = false;
  } catch (e) {
    if (key !== mine) return;
    if (e instanceof SignedOut) return signIn("You've been signed out.");
    failing = true;
    status("off", "Can't reach the server");
  }
  clearTimeout(timer);
  timer = setTimeout(tick, document.hidden ? 15000 : info && info.active ? 1000 : 2500);
}
document.addEventListener("visibilitychange", () => { if (!document.hidden && info) tick(); });

// ---- words ----

const plural = (n, one, many) => amount(n) + " " + (n === 1 ? one : many || one + "s");
const size = (n) => (n < 1000 ? n + " B" : n < 1e6 ? (n / 1e3).toFixed(n < 1e4 ? 1 : 0) + " KB" : n < 1e9 ? (n / 1e6).toFixed(n < 1e8 ? 1 : 0) + " MB" : (n / 1e9).toFixed(1) + " GB");
const took = (ms) => (ms < 10 ? ms.toFixed(1) + " ms" : ms < 1000 ? Math.round(ms) + " ms" : (ms / 1000).toFixed(ms < 10000 ? 2 : 1) + " s");
const clock = new Intl.DateTimeFormat(undefined, { hour: "2-digit", minute: "2-digit", second: "2-digit", hour12: false });
const dated = new Intl.DateTimeFormat(undefined, { month: "short", day: "numeric", hour: "2-digit", minute: "2-digit", hour12: false });
const dayName = new Intl.DateTimeFormat(undefined, { weekday: "long", month: "long", day: "numeric" });
const dayShort = new Intl.DateTimeFormat(undefined, { month: "short", day: "numeric" });
function when(time) { const d = new Date(time * 1000); return d.toDateString() === new Date().toDateString() ? clock.format(d) : dated.format(d); }
function lasting(seconds) {
  const d = Math.floor(seconds / 86400), h = Math.floor((seconds % 86400) / 3600), m = Math.floor((seconds % 3600) / 60);
  return d ? d + " d " + h + " h" : h ? h + " h " + m + " min" : m ? m + " min" : "under a minute";
}

function toast(text, bad) {
  document.querySelector(".toast")?.remove();
  const note = el("div", { class: bad ? "toast bad" : "toast", role: "status" }, text);
  document.body.append(note);
  move(note, [{ opacity: 0, transform: "translateX(24px)" }, { opacity: 1, transform: "none" }], 240);
  setTimeout(() => move(note, [{ opacity: 1 }, { opacity: 0, transform: "translateX(24px)" }], 110).then(() => note.remove()), 3500);
}
async function copy(text) {
  // (navigator.clipboard is another thing browsers keep to https)
  try { await navigator.clipboard.writeText(text); }
  catch {
    const area = el("textarea", { style: "position:fixed;opacity:0" });
    area.value = text; document.body.append(area); area.select(); document.execCommand("copy"); area.remove();
  }
  toast("Copied");
}
function save(name, text, kind) {
  const url = URL.createObjectURL(new Blob([text], { type: kind || "text/plain" }));
  el("a", { href: url, download: name }).click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}
const icon = (d) => el("svg", { viewBox: "0 0 16 16", "aria-hidden": "true" }, el("path", { d }));
const ICON = { save: "M8 2v8M4.5 7L8 10.5 11.5 7M2.5 13.5h11", copy: "M5.5 5.5h8v8h-8zM3 10.5H2.5v-8h8V3", table: "M2 4h1M5 4h9M2 8h1M5 8h9M2 12h1M5 12h9", add: "M8 3v10M3 8h10", name: "M10.5 3l2.5 2.5L5.5 13H3v-2.5z", back: "M9.5 3.5L5 8l4.5 4.5", screen: "M2 3h12v8H2zM6 13.5h4" };

function choose(label, value, options, change) {
  const select = el("select", { "aria-label": label, onchange: () => change(select.value) }, options.map(([v, name]) => el("option", { value: v }, name)));
  select.value = value;
  return el("div", { class: "select" }, select);
}

// ---- overview ----

const show = { range: "week", outcome: "", from: "", who: "", turn: "lines", tables: new Set() };
const RANGES = { day: ["Last 24 hours", 86400], week: ["Last 7 days", 7 * 86400], month: ["Last 30 days", 30 * 86400], all: ["Everything", 0] };
const TURNS = {
  lines: ["Lines of source", (n) => whole.format(n), "Every line, counted"],
  pages: ["Printed pages", (n) => whole.format(Math.ceil(n / 50)), "At 50 lines on a page"],
  paper: ["Metres of paper", (n) => whole.format(Math.ceil((n / 50) * 0.297)), "A4, 50 lines on a page, laid end to end"],
  hamlets: ["Copies of Hamlet", (n) => (n / 4000).toFixed(n < 400000 ? 1 : 0), "At about 4,000 lines each"],
};
const DAYS = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

const fits = (e) => (!show.outcome || e.outcome === show.outcome) && (!show.from || (e.game ? "game" : e.here ? "here" : "out") === show.from) && (!show.who || e.account === show.who);
const several = () => info.me.master && (Object.keys(info.people).length > 1 || all.some((e) => e.account !== info.me.id));
const whose = (e) => info.people[e.account] || (e.account ? "Someone removed" : "From before");
const whoFilter = () => (several() ? choose("Who", show.who, [["", "Everyone"], ...Object.entries(info.people)], (v) => { show.who = v; table.page = 0; render(true); }) : null);

function buckets(list, now) {
  const start = new Date(now * 1000), out = [];
  if (show.range === "day") {
    start.setMinutes(0, 0, 0); start.setHours(start.getHours() - 23);
    for (let i = 0; i < 24; i++) { const d = new Date(+start + i * 3600000), h = String(d.getHours()).padStart(2, "0") + ":00"; out.push({ from: +d / 1000, label: h, full: dayShort.format(d) + ", " + h, value: 0 }); }
  } else {
    start.setHours(0, 0, 0, 0);
    let days = show.range === "week" ? 7 : show.range === "month" ? 30 : 7;
    if (show.range === "all" && list.length) days = Math.max(7, Math.round((start - new Date(list[0].time * 1000).setHours(0, 0, 0, 0)) / 86400000) + 1);
    const step = days <= 62 ? 1 : days <= 370 ? 7 : 30;
    for (let i = Math.ceil(days / step) - 1; i >= 0; i--) {
      const d = new Date(start); d.setDate(d.getDate() - i * step - (step - 1));
      out.push({ from: +d / 1000, label: dayShort.format(d), full: step === 1 ? dayName.format(d) : step + " days from " + dayShort.format(d), value: 0 });
    }
  }
  let at = 0;
  for (const e of list) { while (at + 1 < out.length && e.time >= out[at + 1].from) at++; if (e.time >= out[at].from) out[at].value++; }
  return out;
}

function card(id, title, width, chart, table, below) {
  const open = show.tables.has(id);
  const toggle = el("button", { class: "tool", "aria-pressed": open, "aria-label": "Show as a table", title: "Show as a table", onclick: () => { open ? show.tables.delete(id) : show.tables.add(id); render(true); document.querySelector('[data-card="' + id + '"] .tool').focus(); } }, icon(ICON.table));
  return el("section", { class: "card " + width, "data-card": id }, el("header", null, el("h2", null, title), toggle),
    open ? el("div", { class: "scroll small-table" }, el("table", null, el("thead", null, el("tr", null, table[0].map((h, i) => el("th", { class: i ? "plain num" : "plain" }, h)))), el("tbody", null, table.slice(1).map((row) => el("tr", null, row.map((c, i) => el("td", { class: i ? "num" : "" }, c))))))) : chart, open && below && below.className !== "turn" ? null : below);
}
const legend = (parts, value) => el("ul", { class: "legend" }, parts.map((p) => el("li", { title: p.about }, el("i", { style: "background:" + p.color }), p.name, el("span", null, value(p)))));

function overview() {
  const now = Date.now() / 1000 + skew, span = RANGES[show.range][1];
  const matching = all.filter(fits), points = buckets(matching, now), since = span ? points[0].from : -1;
  const list = matching.filter((e) => e.time >= since), lines = list.reduce((n, e) => n + e.lines, 0);

  // compared with the same length of time before it, when there's history that far back
  let change = null;
  if (span && all.length && all[0].time <= since - span) {
    const before = matching.filter((e) => e.time >= since - span && e.time < since - span + (now - since)).length;
    if (before) change = (list.length - before) / before;
  }
  const head = [el("div", null, el("div", { class: "figure", "data-count": list.length }, amount(list.length)), el("div", { class: "caption" }, list.length === 1 ? "Script" : "Scripts"))];
  if (change !== null) head.push(el("div", null, el("div", { class: "figure lesser" }, el("svg", { viewBox: "0 0 14 12", "aria-hidden": "true" }, el("path", { d: change < 0 ? "M0 1h14L7 11z" : "M0 11h14L7 1z", fill: "var(--c3)" })), change >= 2 ? "×" + (change + 1).toFixed(change < 9 ? 1 : 0) : percent(Math.abs(change))), el("div", { class: "caption" }, (change >= 2 ? "Compared with" : change < 0 ? "Fewer than" : "More than") + " the " + RANGES[show.range][0].toLowerCase().replace("last ", "") + " before")));
  if (list.length) {
    const times = list.map((e) => e.ms).sort((a, b) => a - b);
    head.push(el("div", null, el("div", { class: "figure lesser" }, took(times[Math.floor(times.length / 2)])), el("div", { class: "caption" }, "For a typical one")));
  }
  const [, turned, how] = TURNS[show.turn];
  const total = card("total", "Decompiled", "w8",
    el("div", null, el("div", { class: "figures" }, head), el("div", { class: "chart", id: "area" }, Charts.area(points, { partial: true, unit: ["script", "scripts"], width: show.wide || 720 }))),
    [["When", "Scripts"], ...points.slice().reverse().map((p) => [p.full, whole.format(p.value)])],
    el("div", { class: "turn", title: how }, "That comes to ", el("b", null, turned(lines)), choose("Show as", show.turn, Object.entries(TURNS).map(([k, t]) => [k, t[0].toLowerCase()]), (v) => { show.turn = v; render(true); })));

  const results = Object.entries(OUTCOMES).map(([id, o]) => ({ ...o, value: list.filter((e) => e.outcome === id).length }));
  const ring = card("result", "By result", "w4",
    el("div", { class: "chart middle" }, Charts.ring(results, list.length ? [percent(results[0].value / list.length), "exact"] : null)),
    [["Result", "Scripts"], ...results.map((r) => [r.name, whole.format(r.value)])], legend(results, (p) => amount(p.value)));

  const speeds = [["Under 1 ms", 1], ["1 to 5 ms", 5], ["5 to 25 ms", 25], ["25 to 250 ms", 250], ["Over 250 ms", Infinity]];
  const colors = ["var(--c1)", "var(--c2)", "var(--c3)", "var(--c4)", "var(--c5)"];
  const speed = speeds.map(([name, to], i) => ({ name, color: colors[i], value: list.filter((e) => e.ms < to && e.ms >= (i ? speeds[i - 1][1] : 0)).length }));
  const bars = card("speed", "How long they took", "w4", el("div", { class: "chart" }, Charts.bars(speed, ["script", "scripts"])), [["Time", "Scripts"], ...speed.map((s) => [s.name, whole.format(s.value)])], legend(speed, (p) => amount(p.value)));

  const week = DAYS.map(() => new Array(24).fill(0));
  for (const e of list) { const d = new Date(e.time * 1000); week[(d.getDay() + 6) % 7][d.getHours()]++; }
  const busiest = week.flatMap((row, d) => row.map((n, h) => [DAYS[d] + ", " + String(h).padStart(2, "0") + ":00", n])).filter((r) => r[1]).sort((a, b) => b[1] - a[1]);
  const heat = card("week", "When you decompile", "w8", el("div", { class: "chart wide" }, Charts.week(week, DAYS)), [["Hour", "Scripts"], ...busiest.map(([h, n]) => [h, whole.format(n)])], el("div", { class: "scale" }, el("i"), "Few to many scripts"));

  const drop = dropTile("Drop a script here to decompile it", "A .luauc file, raw or base64. Or click to pick one.", "w12");

  const save_ = el("button", { class: "button", disabled: !list.length, onclick: () => exportList(list) }, "Export", icon(ICON.save));
  return [
    el("div", { class: "head" }, el("h1", null, "Overview"), el("a", { href: "/dashboard/server" }, "Connect an executor"), save_),
    el("div", { class: "filters" },
      choose("Time", show.range, Object.entries(RANGES).map(([k, r]) => [k, r[0]]), (v) => { show.range = v; render(true); }),
      choose("Result", show.outcome, [["", "Every result"], ...Object.entries(OUTCOMES).map(([k, o]) => [k, o.name])], (v) => { show.outcome = v; render(true); }),
      choose("Sent from", show.from, [["", "Sent from anywhere"], ["out", "Sent by a script"], ["here", "Sent from this page"], ["game", "In a game"]], (v) => { show.from = v; render(true); }), whoFilter()),
    el("div", { class: "grid" }, total, ring, bars, heat, drop),
  ];
}

function exportList(list) {
  // (a name that starts like a formula would run in a spreadsheet)
  const cell = (v) => { v = String(v); if (/^[=+\-@\t\r]/.test(v)) v = "'" + v; return /[",\n\r]/.test(v) ? '"' + v.replace(/"/g, '""') + '"' : v; };
  const rows = list.map((e) => [new Date(e.time * 1000).toISOString(), e.name, OUTCOMES[e.outcome].name, e.lines, e.bytesIn, e.bytesOut, e.ms, e.named].map(cell).join(","));
  save("sunberry-history.csv", "time,name,result,lines,bytes in,bytes out,ms,variables named by a model\n" + rows.join("\n") + "\n", "text/csv");
}

// ---- dropping files ----

function sunArt() {
  const rays = [];
  for (let i = 0; i < 48; i++) rays.push(el("line", { x1: 170, y1: i % 2 ? 58 : 46, x2: 170, y2: i % 4 === 0 ? 4 : i % 2 ? 26 : 16, transform: "rotate(" + i * 7.5 + " 170 170)" }));
  return el("svg", { class: "sun", viewBox: "0 0 340 340", "aria-hidden": "true" }, el("g", null, rays), [104, 92, 78, 62, 44].map((r) => el("circle", { cx: 170, cy: 170, r })));
}
function dropTile(title, text, width) {
  const input = el("input", { type: "file", multiple: true, hidden: true, onchange: () => take(input.files) });
  const tile = el("button", { class: "drop", type: "button", onclick: () => input.click() }, sunArt(), el("svg", { class: "mark", viewBox: "0 0 36 36", "aria-hidden": "true" }, el("path", { d: "M18 24V6M11 13l7-7 7 7M5 22v8h26v-8" })), el("strong", null, title), el("small", null, text));
  return el("div", { class: width || "w8", style: "display:grid" }, tile, input);
}
for (const kind of ["dragover", "dragleave", "drop"]) addEventListener(kind, (e) => {
  if (!e.dataTransfer || !e.dataTransfer.types.includes("Files")) return;
  e.preventDefault();
  document.querySelector(".drop")?.classList.toggle("over", kind === "dragover");
  if (kind === "drop" && info) take(e.dataTransfer.files);
});

const work = { rename: true, busy: false };
async function take(files) {
  files = [...files];
  const games = files.filter((f) => /\.sbgame$/i.test(f.name));
  if (games.length) { files = files.filter((f) => !games.includes(f)); if (!files.length) return Games.take(games); toast("Drop games and scripts one after the other", true); return; }
  if (!files.length) return;
  if (work.busy) return toast("The last file isn't done yet", true);
  work.busy = true;
  status("busy", "Decompiling " + files.length);
  let last = null;
  const before = all.length ? all[all.length - 1].id : 0;
  for (const f of files) {
    try {
      const name = f.name.replace(/\.(luauc?|lua|txt|bin|b64)$/i, ""), query = { name };
      if (info.model) query.rename = work.rename;
      last = await decompile(query, new Uint8Array(await f.arrayBuffer()));
    } catch (e) {
      if (e instanceof SignedOut) { work.busy = false; return signIn("You've been signed out."); }
      toast(f.name + ": " + e.message, true);
    }
  }
  work.busy = false;
  if (last === null) return;
  await tick();
  const newest = all.findLast((e) => !e.game);
  if (!newest || newest.id === before) { toast(said(last), true); return; }
  if (files.length === 1 && newest.here) go("/dashboard/script/" + newest.id);
  else { toast(plural(files.length, "script") + " decompiled"); go("/dashboard/scripts"); }
}

function decompilePage() {
  const named = info.model ? el("label", { class: "check" }, el("input", { type: "checkbox", checked: work.rename, onchange: (e) => (work.rename = e.target.checked) }), "Let " + info.model + " name the leftover variables") : null;
  const pasted = el("textarea", { id: "paste", style: "height:120px;padding:12px 16px;resize:vertical", class: "mono", spellcheck: "false" });
  const go = el("button", { class: "button", type: "submit" }, "Decompile");
  return [
    el("div", { class: "head" }, el("h1", null, "Decompile")),
    el("div", { class: "grid" }, dropTile("Drop scripts here", "One or many .luauc files, raw or base64. Or click to pick them."),
      el("form", { class: "card w4 form", style: "align-content:start", onsubmit: (e) => { e.preventDefault(); if (pasted.value.trim()) take([new File([pasted.value.trim()], "Pasted")]); else pasted.focus(); } },
        named, el("div", { class: "field" }, el("label", { for: "paste" }, "Or paste base64"), pasted), go)),
  ];
}

// ---- scripts ----

let newestSeen = Infinity; // a script that came in since the table was last drawn lights up
const table = { by: "time", down: true, page: 0, per: 50 };
const COLUMNS = [["name", "Name"], ["outcome", "Result"], ["who", "Who"], ["lines", "Lines", 1], ["bytesIn", "Bytecode", 1], ["ms", "Took", 1], ["time", "When", 1]];

function scripts() {
  const what = $("search").value.trim().toLowerCase();
  const list = all.filter((e) => fits(e) && (show.from === "game" || !e.game) && (!what || e.name.toLowerCase().includes(what)));
  const by = table.by;
  const words = { name: (e) => e.name, outcome: (e) => e.outcome, who: whose }[by], many = several();
  list.sort((a, b) => (words ? words(a).localeCompare(words(b)) : a[by] - b[by]) || a.id - b.id);
  if (table.down) list.reverse();
  const pages = Math.max(1, Math.ceil(list.length / table.per));
  table.page = Math.min(table.page, pages - 1);
  const from = table.page * table.per, rows = list.slice(from, from + table.per);
  const heads = COLUMNS.filter((c) => many || c[0] !== "who").map(([id, name, number]) => el("th", { class: "c-" + id + (number ? " num" : ""), "aria-sort": by === id ? (table.down ? "descending" : "ascending") : null }, el("button", { onclick: () => { if (table.by === id) table.down = !table.down; else { table.by = id; table.down = !["name", "outcome", "who"].includes(id); } table.page = 0; render(true); } }, name + (by === id ? (table.down ? " ↓" : " ↑") : ""))));
  const body = rows.map((e) => {
    const kept = !e.game && sourceFrom !== null && e.id >= sourceFrom, open_ = () => go("/dashboard/script/" + e.id);
    const row = e.id > newestSeen ? "new " : "";
    return el("tr", kept ? { class: row + "open", onclick: open_ } : { class: row, title: e.game ? "Its source is with the game" : "Its source isn't kept anymore" },
      el("td", { class: "name", title: e.name }, kept ? el("a", { href: "/dashboard/script/" + e.id }, e.name) : e.name),
      el("td", null, el("span", { class: "state", title: OUTCOMES[e.outcome].about }, el("i", { style: "background:" + OUTCOMES[e.outcome].color }), OUTCOMES[e.outcome].name)), many ? el("td", null, person(e.account, whose(e))) : null,
      el("td", { class: "num c-lines" }, whole.format(e.lines)), el("td", { class: "num c-bytesIn" }, size(e.bytesIn)), el("td", { class: "num c-ms" }, took(e.ms)), el("td", { class: "num" }, when(e.time)));
  });
  newestSeen = all.length ? all[all.length - 1].id : 0;
  const turn = (n, label, text) => el("button", { "aria-label": label, disabled: n < 0 ? table.page === 0 : table.page >= pages - 1, onclick: () => { table.page += n; render(true); scrollTo(0, 0); } }, text);
  return [
    el("div", { class: "head" }, el("h1", null, what ? "Scripts matching “" + $("search").value.trim() + "”" : "Scripts"), el("button", { class: "button", disabled: !list.length, onclick: () => exportList(list) }, "Export", icon(ICON.save))),
    el("div", { class: "filters" },
      choose("Result", show.outcome, [["", "Every result"], ...Object.entries(OUTCOMES).map(([k, o]) => [k, o.name])], (v) => { show.outcome = v; table.page = 0; render(true); }),
      choose("Sent from", show.from, [["", "Everything but games"], ["out", "Sent by a script"], ["here", "Sent from this page"], ["game", "In a game"]], (v) => { show.from = v; table.page = 0; render(true); }), whoFilter()),
    list.length
      ? el("div", { class: "scripts" }, el("div", { class: "scroll", style: "background:var(--layer)" }, el("table", null, el("thead", null, el("tr", null, heads)), el("tbody", null, body))),
          el("div", { class: "pager" }, whole.format(from + 1) + " to " + whole.format(from + rows.length) + " of " + whole.format(list.length), turn(-1, "Previous page", "‹"), turn(1, "Next page", "›")))
      : el("div", { class: "card", style: "min-height:260px" }, el("p", { class: "empty" }, all.length ? "Nothing matches that." : ["Nothing decompiled yet. ", el("a", { href: "/dashboard/server" }, "Connect an executor"), " or ", el("a", { href: "/dashboard/decompile" }, "drop a script"), "."])),
  ];
}

const DOES = { to_server: "Fires to the server", from_server: "Listens to the server", to_players: "Fires to players", from_players: "Listens to players", through: "Fires through a module", fires: "Fires in here", listens: "Listens in here", loads: "Loads", web: "Asks the web", purchases: "Offers to buy", teleports: "Teleports" };
let doesOpen = true; // as someone left it
// the way there is dimmer than what it leads to
const parted = (path) => { const at = path.lastIndexOf("/") + 1; return [at ? el("small", null, path.slice(0, at)) : null, path.slice(at)]; };
// what a script fires, listens to and loads. `to`: a line's link or button, `which`: where a remote or module goes
function doesBox(does, to, which) {
  if (!does.length) return null;
  const by = new Map();
  for (const d of does) { if (!by.has(d[0])) by.set(d[0], []); by.get(d[0]).push(d); }
  const remotes = does.filter((d) => /_(server|players)$|^through$/.test(d[0])).length, loads = (by.get("loads") || []).length, more = does.length - remotes - loads;
  const said = [remotes ? plural(remotes, by.has("through") ? "remote or signal" : "remote", by.has("through") ? "remotes and signals" : null) : null, loads ? plural(loads, "module") : null, more ? plural(more, "other thing") : null].filter(Boolean).join(", ");
  return el("details", { class: "used does", open: doesOpen, ontoggle: (e) => { doesOpen = e.target.open; } }, el("summary", null, "Uses " + said),
    el("dl", null, [...by].flatMap(([what, list]) => [el("dt", null, DOES[what] || what), el("dd", null, list.map(([, name, node, lines, count]) =>
      el("div", null, node !== null && which ? el("a", { href: which(what, node, name) }, ...parted(name)) : el("span", { title: name === "?" ? "The script works out which one while it runs" : null }, name === "?" ? "one it picks while it runs" : what === "web" ? name : parted(name)), " ", lines.slice(0, 12).flatMap((l) => [to(l), " "]), count > 12 ? "and " + (count - 12) + " more" : null)))])));
}

async function scriptPage(id) {
  const e = all.find((x) => x.id === id);
  const back = el("a", { href: "/dashboard/scripts", class: "button quiet small" }, icon(ICON.back), "Scripts");
  const title = el("div", { class: "head" }, el("h1", null, e ? e.name : "Script"), back);
  let text, naming, can, does;
  try { ({ text, does, naming, can_name: can } = await ask("source", { id })); }
  catch (x) {
    if (x instanceof SignedOut) throw x;
    return [title, el("div", { class: "card", style: "min-height:260px" }, el("p", { class: "empty" }, "Its source isn't kept anymore. Decompile it again to see it."))];
  }
  if (!e || (sourceFrom !== null && id < sourceFrom)) return [title, el("div", { class: "card", style: "min-height:260px" }, el("p", { class: "empty" }, "Its source isn't kept anymore. Decompile it again to see it."))];
  const file = e.name.replace(/[^\w.-]+/g, "_").slice(0, 80) + ".lua";
  const uses = () => doesBox(does, (l) => el("button", { class: "link", onclick: () => view.go(l) }, ":" + (l + 1))) || el("div", { hidden: true });
  let view = Luau.viewer(text);
  title.append(el("button", { class: "button quiet small", onclick: () => copy(text) }, "Copy", icon(ICON.copy)), el("button", { class: "button small", onclick: () => save(file, text) }, "Save", icon(ICON.save)));
  const found = el("span", { role: "status" });
  const input = el("input", { type: "search", placeholder: "Find in this script", "aria-label": "Find in this script", id: "find", spellcheck: "false", onkeydown: (k) => {
    if (k.key !== "Enter") return;
    k.preventDefault();
    const hit = view.find(input.value, k.shiftKey ? -1 : 1);
    found.textContent = !hit ? "" : hit.of ? hit.at + " of " + plural(hit.of, "line") : "Not in here";
  } });
  const lines = el("span", null, plural(e.lines, "line")), named = el("span"), name = el("button", { class: "button quiet small", onclick: () => start() }, el("span"), icon(ICON.name));
  const counts = () => { lines.textContent = plural(e.lines, "line"); named.hidden = !e.named; named.textContent = plural(e.named, "variable") + " named by a model"; };
  const say = (at) => { name.disabled = !!at; name.firstChild.textContent = at === "running" ? "Naming variables" : at ? "Waiting for a turn" : "Name variables"; name.classList.toggle("going", !!at); };
  const going = (at) => (at === "waiting" || at === "running" ? at : null);
  async function start() {
    say("waiting");
    try { await ask("name", { id }); await follow(); }
    catch (x) { if (x instanceof SignedOut) return signIn("You've been signed out."); say(null); toast(x.message, true); }
  }
  // it can take a minute, so this asks how it's going until it's there or the page is left
  async function follow() {
    let at, missed = 0, wait = 150;
    do {
      await new Promise((done) => setTimeout(done, wait));
      wait = 1000;
      if (!name.isConnected) return;
      try { at = await ask("naming", { id }); missed = 0; }
      catch (x) { if (x instanceof SignedOut || ++missed > 5) throw x; continue; }
      if (going(at)) say(at);
    } while (missed || going(at));
    if (at) throw new Error(at.failed);
    const before = text, top = view.box.scrollTop, next = await ask("source", { id });
    if (!name.isConnected) return;
    text = next.text; does = next.does; e.named = next.named; e.lines = text.split("\n").length - text.endsWith("\n");
    const box = view.box;
    view = Luau.viewer(text); box.replaceWith(view.box); const now = uses(); used.replaceWith(now); used = now; view.box.scrollTop = top; view.flash(before);
    found.textContent = ""; counts(); name.remove();
    toast(plural(e.named, "variable") + " named");
  }
  let used = uses();
  counts(); say(going(naming));
  if (can) title.insertBefore(name, back.nextSibling);
  if (going(naming)) follow().catch((x) => { if (x instanceof SignedOut) return signIn("You've been signed out."); say(null); toast(x.message, true); });
  return [title, el("div", { class: "code" }, el("div", { class: "bar" },
    el("span", { class: "state", title: OUTCOMES[e.outcome].about }, el("i", { style: "background:" + OUTCOMES[e.outcome].color }), OUTCOMES[e.outcome].name),
    lines, el("span", null, size(e.bytesIn) + " of bytecode"), el("span", null, "took " + took(e.ms)), el("span", null, when(e.time)), several() ? person(e.account, whose(e)) : null, named,
    el("div", { class: "find" }, found, input)), used, view.box)];
}

// ---- server ----

const gigabytes = (n) => (n / 2 ** 30).toFixed(1) + " GB";
function gauges({ machine: m, readings, totals: t, waiting, turned_away }) {
  const gauge = (title, value, about, at, most, words) => el("section", { class: "card gauge" }, el("header", null, el("h2", null, title)), el("div", { class: "figure" }, value), el("div", { class: "caption" }, about), el("div", { class: "chart" }, Charts.line(readings.map((r) => [r[0], r[at]]), most, words)));
  const hot = Math.max(80, ...readings.map((r) => r[3] || 0));
  const list = [
    m.cpu === null ? null : gauge("Processor", Math.round(m.cpu) + "%", plural(m.cores, "core") + ", the last 30 minutes", 1, 100, (v) => Math.round(v) + "%"),
    m.memory === null ? null : gauge("Memory", gigabytes(m.memory), "of " + gigabytes(m.memory_total) + (m.own_memory ? ", " + size(m.own_memory) + " of it sunberry" : ""), 2, m.memory_total, gigabytes),
    m.heat === null ? null : gauge("Temperature", Math.round(m.heat) + " °C", m.heat >= 80 ? "Hot: it may slow itself down" : "The processor's", 3, hot, (v) => Math.round(v) + " °C")].filter(Boolean);
  const facts = [["Running now", waiting ? t.active + ", " + waiting + " waiting" : t.active], ["In the last minute", plural(t.minute, "script")], ["In 24 hours", plural(t.day, "script")], ["Refused in 24 hours", amount(t.refused)], ["Turned away by limits", amount(turned_away)]];
  return [list.length ? el("div", { class: "gauges" }, list) : null, el("dl", { class: "facts stats" }, facts.map(([k, v]) => el("div", null, el("dt", null, k), el("dd", null, v))))].filter(Boolean);
}

async function server() {
  const facts = [["Version", info.version], ["Running for", lasting(Math.max(0, Date.now() / 1000 + skew - info.started))]];
  if (info.model || info.asked_model) facts.push(["Names from", info.model || info.asked_model + ", when asked"]);
  const connect = el("section", { class: "card w12" }, el("header", null, el("h2", null, "Connect an executor"), el("button", { class: "button quiet small", onclick: () => copyClient("sb1_...") }, "Copy script", icon(ICON.copy))),
    el("p", null, "The script replaces ", el("code", null, "decompile"), " in the executor with this server, encrypted both ways. ", info.mode === "keys" ? "Put your key in at the top." : ["It needs an API key: ", el("a", { href: "/dashboard/account" }, "make one"), " and you get the script with the key already in it."]));
  const head = [el("div", { class: "head" }, el("h1", null, "Server"), info.me.master ? el("a", { class: "button quiet", href: "/standby" }, "Standby screen", icon(ICON.screen)) : null), el("dl", { class: "facts" }, facts.map(([k, v]) => el("div", null, el("dt", null, k), el("dd", null, v))))];
  if (!info.me.master) return [...head, el("div", { class: "grid" }, connect)];

  const [doing, screens] = await Promise.all([ask("machine"), ask("screens")]);
  const live = el("div", { class: "grid", style: "margin-bottom:24px" }, gauges(doing));
  (async function follow() {
    for (;;) {
      await new Promise((done) => setTimeout(done, 5000));
      if (!live.isConnected) return;
      // (not while someone is pointing at a chart)
      if (document.hidden || !$("tip").hidden) continue;
      try { live.replaceChildren(...gauges(await ask("machine"))); } catch (e) { if (e instanceof SignedOut) return signIn("You've been signed out."); }
    }
  })();
  const label = el("input", { type: "text", id: "screen", maxlength: 60, autocomplete: "off", placeholder: "The old tablet" });
  const standby = el("section", { class: "card w12" }, el("header", null, el("h2", null, "Standby screens")), el("p", { class: "more" }, "A link that shows these numbers full screen, for a spare tablet or laptop. It can't see scripts, names or anything else."),
    el("form", { class: "row", onsubmit: (e) => { e.preventDefault(); act(async () => { const secret = await ask("newscreen", { label: label.value }); fresh = { title: "Your standby link", about: "Open it on that device. It's only shown now.", secret: location.origin + "/standby#" + secret }; }); } },
      el("div", { class: "field" }, el("label", { for: "screen" }, "Which device is it for?"), label), el("button", { class: "button", type: "submit" }, "Make a link", icon(ICON.add))),
    screens.length ? el("div", { style: "margin-top:24px" }, plainTable(["For", "Made", ""], screens.map((s) => [s.label || "(no note)", day(s.created), sure("Remove", () => ask("dropscreen", { id: s.id }))]))) : null);
  const options = [["sunberry users invite", "Let someone in from the terminal. list, remove, reset, promote and demote are there too"], ["--data <dir>", "Keep the accounts and the history in another folder"], ["--rename <model>", "Name leftover variables with Fae, on the server itself"], ["--ai <provider>", "Name them with a provider's model and your API key"], ["--port <port>", "Listen somewhere other than 3000"]];
  const terminal = el("section", { class: "card w12" }, el("header", null, el("h2", null, "In the terminal")), plainTable(["", ""], options.map(([o, about]) => [el("span", { class: "mono" }, o), el("span", { style: "white-space:normal" }, about)])));
  return [...head, live, el("div", { class: "grid" }, secretCard(), connect, standby, terminal)];
}

async function copyClient(secret) {
  try {
    const text = await (await fetch("/dashboard/client.luau")).text();
    await copy(text.replace("http://localhost:3000", () => location.origin).replace('"sb1_..."', () => '"' + secret + '"'));
  } catch (e) { toast(e.message, true); }
}

// ---- people and keys ----

const day = (time) => dayShort.format(new Date(time * 1000));
// a secret that was just made: shown until the page is left, since the server won't say it again
let fresh = null;
function secretCard() {
  if (!fresh) return null;
  const { title, about, secret, client } = fresh;
  return el("section", { class: "card w12" }, el("header", null, el("h2", null, title)), el("p", { class: "more" }, about),
    el("div", { class: "secret" }, el("code", null, secret), el("button", { class: "button quiet", onclick: () => copy(secret) }, "Copy", icon(ICON.copy))),
    client ? el("div", null, el("button", { class: "button", onclick: () => copyClient(secret) }, "Copy the executor script with this key", icon(ICON.copy))) : null);
}
async function act(work) {
  try { await work(); await refresh(); render(true); }
  catch (e) { if (e instanceof SignedOut) return signIn("You've been signed out."); toast(e.message, true); }
}
// asks once more in place, instead of a dialog
function sure(text, work) {
  const button = el("button", { class: "link danger", onclick: () => {
    if (button.dataset.asked) return act(work);
    button.dataset.asked = 1; button.textContent = "Really " + text.toLowerCase() + "?";
    setTimeout(() => { delete button.dataset.asked; button.textContent = text; }, 4000);
  } }, text);
  return button;
}
const plainTable = (heads, rows, none) => rows.length
  ? el("div", { class: "scroll cards" }, el("table", null, heads.some(Boolean) ? el("thead", null, el("tr", null, heads.map((h) => el("th", { class: "plain" }, h)))) : null, el("tbody", null, rows.map((r) => el("tr", null, r.map((c, i) => el("td", { class: i ? (heads[i] ? "" : "wide-cell") : "name", "data-of": i && heads[i] && heads[i] !== "Role" ? heads[i] : null }, c)))))))
  : el("p", { class: "empty" }, none);

// what one person can send, where that's not what everyone can
const LIMITS = {
  daily: ["Scripts a day", [[0, "No limit"], [50, "50"], [250, "250"], [1000, "1,000"], [5000, "5,000"], [20000, "20,000"]]],
  per_minute: ["Scripts a minute", [[0, "No limit"], [10, "10"], [30, "30"], [60, "60"], [120, "120"], [300, "300"], [600, "600"]]],
  at_once: ["At the same time", [[1, "1"], [2, "2"], [4, "4"], [8, "8"], [0, "No limit"]]],
  games_daily: ["Games a day", [[0, "No limit"], [1, "1"], [3, "3"], [10, "10"], [30, "30"]]],
  games_kept: ["Games kept", [[0, "No limit"], [1, "1"], [3, "3"], [10, "10"], [30, "30"], [100, "100"]]],
  games_mb: ["Space for games", [[0, "No limit"], [25, "25 MB"], [100, "100 MB"], [250, "250 MB"], [1000, "1 GB"], [5000, "5 GB"]]],
};
const own = (limits) => Object.values(limits).some((v) => v !== null);
const worded = (list, value) => (list.find(([v]) => v === value) || [0, whole.format(value)])[1];
function limitsOf(p, all_) {
  const next = { ...p.limits };
  const window_ = el("dialog", { class: "crop wide-crop", "aria-label": "Limits for " + p.name }, el("h2", null, "Limits for " + p.name),
    Object.entries(LIMITS).map(([id, [title, list]]) => {
      const value = next[id], known = value === null || list.some(([v]) => v === value) ? list : [...list, [value, whole.format(value)]];
      return row(title, null, choose(title, value === null ? "" : String(value), [["", "Like everyone (" + worded(list, all_[id]).toLowerCase() + ")"], ...known], (v) => { next[id] = v === "" ? null : Number(v); }));
    }),
    el("div", { class: "both", style: "margin-top:24px" }, el("button", { class: "button quiet", onclick: () => window_.close() }, "Cancel"), el("button", { class: "button", onclick: () => { window_.close(); act(() => ask("setlimits", { id: p.id, limits: next })); } }, "Save")));
  window_.addEventListener("close", () => window_.remove());
  document.body.append(window_); window_.showModal();
}

async function people() {
  if (!info.me.master) return [el("div", { class: "head" }, el("h1", null, "People")), el("p", null, "Only masters see this.")];
  const { people, invites, settings: all_ } = await ask("people"), keys = info.mode === "keys";
  const input = el("input", { type: "text", id: "for", maxlength: 60, autocomplete: "off", required: keys });
  const role = choose("Role", "", [["", "User"], ["master", "Master"]], () => {}), masters = people.filter((p) => p.master).length;
  const counts = {};
  for (const e of all) counts[e.account] = (counts[e.account] || 0) + 1;
  return [el("div", { class: "head" }, el("h1", null, "People")), el("div", { class: "grid" }, secretCard(),
    el("section", { class: "card w12" }, el("header", null, el("h2", null, "Let someone in")),
      el("p", { class: "more" }, keys ? "Makes them a key, to sign in here and to decompile with. A user only sees their own scripts, a master sees and changes everything." : "Makes an activation key they can sign up with, once. A user only sees their own scripts, a master sees and changes everything."),
      el("form", { class: "row", onsubmit: (e) => { e.preventDefault(); act(async () => {
        const secret = await ask("invite", { label: input.value, master: role.firstChild.value === "master" });
        const who = input.value.trim();
        fresh = keys ? { title: "The key for " + who, about: "Send it to them somewhere private. It's only shown now.", secret, client: true } : { title: who ? "An activation key for " + who : "An activation key", about: "Send them this link somewhere private. It works once, and it's only shown now.", secret: location.origin + "/join#" + secret };
      }); } }, el("div", { class: "field" }, el("label", { for: "for" }, keys ? "Who is it for?" : "Who is it for? (only a note for you)"), input), el("div", { class: "field", style: "flex:0 1 180px" }, el("span", { class: "label" }, "Role"), role), el("button", { class: "button", type: "submit" }, keys ? "Make a key" : "Make an activation key", icon(ICON.add)))),
    el("section", { class: "card w12" }, el("header", null, el("h2", null, "Everyone")), plainTable(["Name", "Role", keys ? null : "API keys", "Scripts", "Since", ""].filter((h) => h !== null),
      people.map((p) => [person(p.id, p.name), p.master ? el("span", { class: "tag" }, "Master") : "User", keys ? null : whole.format(p.keys), whole.format(counts[p.id] || 0), day(p.created), el("div", { class: "acts" }, p.master ? null : el("button", { class: "link", onclick: () => limitsOf(p, all_) }, own(p.limits) ? "Limits (own)" : "Limits"),
        p.master && masters < 2 ? null : [sure(p.master ? "Make a user" : "Make a master", () => ask("setmaster", { id: p.id, master: !p.master })), sure("Remove", () => ask("remove", { id: p.id }))])].filter((c) => c !== null)))),
    keys ? null : el("section", { class: "card w12" }, el("header", null, el("h2", null, "Waiting to sign up")), plainTable(["For", "Made", ""], invites.map((i) => [[i.label || "(no note)", i.master ? [" ", el("span", { class: "tag" }, "Master")] : null].flat().filter(Boolean), day(i.created), sure("Cancel", () => ask("uninvite", { id: i.id }))]), "No activation keys waiting.")))];
}

async function account() {
  const head = el("div", { class: "head" }, pictureOf(), el("h1", null, info.me.name), info.me.master ? el("span", { class: "tag" }, "Master") : null, info.pictures[info.me.id] ? el("button", { class: "link", onclick: () => act(() => ask("setpicture", { png: null })) }, "Remove picture") : null, el("button", { class: "button quiet", onclick: async () => { try { await ask("signout"); } catch {} signIn(""); } }, "Sign out"));
  if (info.mode === "keys") return [head, el("div", { class: "grid" }, el("section", { class: "card w12" }, el("header", null, el("h2", null, "Your key")), el("p", { class: "more" }, "The key you signed in with is also the one for your executor: ", el("a", { href: "/dashboard/server" }, "connect it"), ". If it got out, ", info.me.master ? ["make a new one in the terminal with ", el("code", null, "sunberry users reset " + info.me.name)] : "ask whoever gave it to you for a new one", "."))) ];
  const list = await ask("keys"), label = el("input", { type: "text", id: "label", maxlength: 60, autocomplete: "off", placeholder: "Volt on my PC" });
  const old = el("input", { type: "password", id: "old", autocomplete: "current-password", required: true }), next = el("input", { type: "password", id: "new", autocomplete: "new-password", required: true });
  return [head, el("div", { class: "grid" }, secretCard(),
    el("section", { class: "card w8" }, el("header", null, el("h2", null, "API keys")),
      el("form", { class: "row", onsubmit: (e) => { e.preventDefault(); act(async () => { fresh = { title: "Your new API key", about: "It's only shown now.", secret: await ask("newkey", { label: label.value }), client: true }; }); } }, el("div", { class: "field" }, el("label", { for: "label" }, "What is it for?"), label), el("button", { class: "button", type: "submit" }, "Make a key", icon(ICON.add))),
      el("div", { style: "margin-top:24px" }, plainTable(["For", "Made", ""], list.map((k) => [k.label || "(no note)", day(k.created), sure("Remove", () => ask("dropkey", { id: k.id }))]), "No keys yet."))),
    el("section", { class: "card w4" }, el("header", null, el("h2", null, "Change your password")),
      el("form", { class: "form", onsubmit: (e) => { e.preventDefault(); act(async () => { await ask("password", { old: old.value, new: next.value }); toast("Changed. Everywhere else is signed out"); }); } },
        el("div", { class: "field" }, el("label", { for: "old" }, "The one you have"), old), el("div", { class: "field" }, el("label", { for: "new" }, "The new one"), next, el("p", { class: "hint" }, "At least 10 characters")), el("button", { class: "button", type: "submit" }, "Change"))))];
}

// ---- options ----

function toggle(on, label, change) {
  const input = el("input", { type: "checkbox", role: "switch", "aria-label": label, checked: on, onchange: () => change(input.checked) });
  return el("label", { class: "switch" }, input, el("i"));
}
const row = (title, about, control) => el("div", { class: "setting" }, el("div", null, el("b", null, title), about ? el("p", null, about) : null), control);
const code = (text) => el("code", null, text);

let saving = Promise.resolve();
// one at a time and in order, so quick clicks can't overtake each other
function change(work, after) {
  saving = saving.then(work).then(after).catch((e) => { if (e instanceof SignedOut) return signIn("You've been signed out."); toast(e.message, true); render(true); });
}

const PROVIDERS = { anthropic: "Anthropic", openai: "OpenAI", openrouter: "OpenRouter", gemini: "Gemini" };

async function options() {
  let now = await ask("options");
  const sample = el("div", { class: "sample" });
  let before = null;
  const show_ = () => { const v = Luau.viewer(now.sample); const at = sample.querySelector(".view")?.scrollTop || 0; sample.replaceChildren(v.box); v.box.scrollTop = at; if (before !== null) v.flash(before); before = now.sample; };
  const set = (name, value) => change(() => ask("setoptions", { options: { ...now.options, [name]: value } }), (next) => { now = next; show_(); });
  const flip = (name, title, about) => row(title, about, toggle(now.options[name], title, (on) => set(name, on)));
  const pick = (name, title, about, list) => row(title, about, choose(title, JSON.stringify(now.options[name]), list.map(([v, t]) => [JSON.stringify(v), t]), (v) => set(name, JSON.parse(v))));
  const group = (title, ...rows) => el("section", { class: "card" }, el("header", null, el("h2", null, title)), rows);
  show_();
  return [
    el("div", { class: "head" }, el("h1", null, "Options"),
      el("button", { class: "button quiet", onclick: () => save("sunberry-options.json", JSON.stringify(now.options, null, 2) + "\n", "application/json") }, "Save as a file", icon(ICON.save)),
      el("button", { class: "button quiet", onclick: () => change(() => ask("setoptions", { options: now.defaults }), () => render(true)) }, "Reset")),
    el("div", { class: "beside" }, el("div", { class: "stack" },
      group("Names",
        flip("guess_names", "Guess names", ["From how a variable is used, instead of ", code("v1")]),
        pick("casing", "Guessed names are", null, [["found", "As found"], ["camel", "camelCase"], ["pascal", "PascalCase"], ["snake", "snake_case"]]),
        flip("underscore_unused", "Unused variables", ["Called ", code("_")])),
      modelCard(now),
      group("Code",
        flip("compound", "Compound assignments", [code("x += 1"), " instead of ", code("x = x + 1")]),
        flip("interpolation", "Interpolated strings", [code("`Hi {name}`"), " instead of ", code('("Hi %*"):format(name)')]),
        flip("methods", "Method definitions", [code("function t:m()"), " instead of ", code("function t.m(self)")]),
        flip("types", "Parameter types", ["When the bytecode has them: ", code("amount: number")]),
        flip("proven_types", "Types from how it's used", ["For parameters without one: ", code("amount: number"), " when it's compared with 5"]),
        flip("loose_types", "Table and function types", ["What's inside is lost: ", code("callback: (...any) -> ...any")]),
        flip("hex", "Big numbers as hex", [code("0xFFFFFFFF"), " instead of ", code("4294967295"), ". Round ones stay"]),
        flip("unicode", "Readable Unicode", [code('"é"'), " instead of ", code('"\\u{E9}"')])),
      group("Layout",
        pick("indent", "Indentation", null, [[0, "Tabs"], [2, "2 spaces"], [4, "4 spaces"]]),
        pick("single_quotes", "Quotes", null, [[false, "Double"], [true, "Single"]]),
        pick("width", "Longest line", "Where it can be broken", [[0, "The usual"], [80, "80"], [100, "100"], [120, "120"], [160, "160"]]),
        flip("short_tables", "Short tables on one line", "However many fields, while it fits"),
        flip("blank_lines", "Blank lines around functions")),
      group("Comments",
        flip("function_comments", "Function details", ["Its line, and its upvalues, numbered for ", code("debug.getupvalue")]),
        flip("line_comments", "Original line numbers", ["After each statement, when the bytecode has them: ", code("-- 12")]),
        flip("header", "Header", "The script's name, the result and the time it took")),
      group("Decompiler",
        pick("core", "Core", "The options above only change the new one's output", [[null, "Server's choice"], ["next", "New"], ["old", "Old"]]),
        flip("fallback", "Fall back to the old core", "When the new one refuses a script. Off, you get the reason instead"))),
      sample)];
}

// who names the variables that are left: the server's model, someone's own, or nobody
function modelCard(now) {
  const choices = [now.model ? ["server", "The server's (" + now.model + ")"] : null, now.ai && now.own_ai ? ["own", "Mine (" + (now.ai.model || PROVIDERS[now.ai.provider]) + ")"] : null, ["nobody", "Nobody"]].filter(Boolean);
  const current = choices.some(([v]) => v === now.names) ? now.names : "nobody";
  const card = el("section", { class: "card" }, el("header", null, el("h2", null, "AI names")),
    row("Name what's left with", ["Variables still called ", code("v1"), " or ", code("p2")], choose("Name what's left with", current, choices, (from) => change(() => ask("setnames", { from }), () => render(true)))));
  if (!now.own_ai) return card;
  const ai = now.ai, provider = el("select", { id: "provider" }, Object.entries(PROVIDERS).map(([v, t]) => el("option", { value: v }, t)));
  provider.value = ai ? ai.provider : "anthropic";
  const model = el("input", { type: "text", id: "model", autocomplete: "off", spellcheck: "false", value: ai ? ai.model : "" }), secret = el("input", { type: "password", id: "aikey", autocomplete: "off", placeholder: ai ? "Set" + (ai.end ? ", ends in " + ai.end : "") : "" });
  const url = info.me.master ? el("input", { type: "text", id: "url", autocomplete: "off", spellcheck: "false", value: (ai && ai.url) || "", placeholder: "http://localhost:11434/v1" }) : null;
  const hint = () => { model.placeholder = provider.value === "anthropic" ? "claude-opus-5-6" : provider.value === "openrouter" ? "provider/model" : ""; };
  provider.addEventListener("change", hint); hint();
  const field = (id, label, input) => el("div", { class: "field" }, el("label", { for: id }, label), input);
  const tryIt = el("button", { class: "button quiet", type: "button", onclick: async () => {
    tryIt.disabled = true;
    try { const { name } = await ask("tryai"); toast(name ? "It works: it called a humanoid “" + name + "”" : "It answered, without a name"); }
    catch (e) { if (e instanceof SignedOut) return signIn("You've been signed out."); toast(e.message, true); }
    tryIt.disabled = false;
  } }, "Try it");
  card.append(el("form", { class: "form own", onsubmit: (e) => { e.preventDefault(); change(() => ask("setai", { provider: provider.value, model: model.value, key: secret.value || null, url: url ? url.value : null }), () => { toast("Saved"); render(true); }); } },
    el("div", { class: "pair" }, field("provider", "Your provider", el("div", { class: "select" }, provider)), field("model", "Model", model)),
    field("aikey", "API key", secret), url ? field("url", "Another address, for Ollama and the like (with OpenAI)", url) : null,
    el("p", { class: "hint" }, "Your scripts are sent to the provider. The key is stored on this server, where whoever runs it could read it."),
    el("div", { class: "row" }, el("button", { class: "button", type: "submit" }, ai ? "Save" : "Add"), ai ? tryIt : null, ai ? sure("Remove", () => ask("dropai")) : null)));
  return card;
}

// ---- appearance, on this device ----

function appearance() {
  const now = Theme.look, change_ = (more) => { Theme.change(more); render(true); };
  const tile = (id, on, pick) => {
    const s = Theme.sample(id);
    return el("button", { class: "theme", "aria-pressed": String(on), "aria-label": Theme.THEMES[id].name, onclick: pick }, el("div", { class: "look", style: "background:" + s.page }, el("i", { style: "background:" + s.layer }), el("i", { style: "background:" + s.layer }, [45, 80, 60, 100, 35].map((h) => el("b", { style: "height:" + h + "%;background:" + s.accent })))), el("span", null, Theme.THEMES[id].name));
  };
  const tiles = (which) => el("div", { class: "themes" }, Object.keys(Theme.THEMES).map((id) => tile(id, now[which] === id, () => change_({ [which]: id }))));
  const card = (title, ...inside) => el("section", { class: "card w12" }, title ? el("header", null, el("h2", null, title)) : null, inside);
  const time = (id, label) => el("input", { type: "time", "aria-label": label, value: now[id], onchange: (e) => { if (e.target.value) change_({ [id]: e.target.value }); } });
  const hue = (id, label) => el("div", { class: "hue" }, el("input", { type: "color", id: "hue-" + id, value: now[id], oninput: (e) => Theme.change({ [id]: e.target.value }), onchange: () => render(true) }), el("label", { for: "hue-" + id }, label));
  const used = now.by === "one" ? now.one === "custom" : now.light === "custom" || now.dark === "custom";
  return [el("div", { class: "head" }, el("h1", null, "Appearance"), el("p", { class: "note" }, "For this device.")), el("div", { class: "grid" },
    card(null, row("Which one", null, choose("Theme", now.by, [["one", "Always the same"], ["clock", "Changes with the time"], ["system", "Follows this device"]], (by) => change_({ by }))),
      now.by === "clock" ? row("Daytime", null, el("div", { class: "times" }, time("from", "Daytime starts"), "to", time("to", "Daytime ends"))) : null),
    now.by === "one" ? card(null, tiles("one")) : [card(now.by === "clock" ? "By day" : "When it's light", tiles("light")), card(now.by === "clock" ? "By night" : "When it's dark", tiles("dark"))],
    used ? card("Your own", el("div", { class: "row" }, hue("page", "Background"), hue("accent", "Color"))) : null)];
}

// ---- settings, for everyone ----

// asks in the middle of the page, for what can't be undone
const really = (title, text, yes) => new Promise((done) => {
  const window_ = el("dialog", { class: "crop wide-crop", "aria-label": title }, el("h2", null, title), el("p", { class: "more" }, text),
    el("div", { class: "both", style: "margin-top:24px" }, el("button", { class: "button quiet", onclick: () => window_.close() }, "Cancel"), el("button", { class: "button", onclick: () => { done(true); window_.close(); } }, yes)));
  window_.addEventListener("close", () => { window_.remove(); done(false); });
  document.body.append(window_); window_.showModal();
});

async function settings() {
  if (!info.me.master) return [el("div", { class: "head" }, el("h1", null, "Settings")), el("p", null, "Only masters see this.")];
  let now = await ask("settings");
  const set = (name, value) => change(() => ask("setsettings", { settings: { ...now.settings, [name]: value } }), (next) => { now = next; tick(); if (/games/.test(name) && route().page === "settings") render(true); });
  const flip = (name, title, about) => row(title, about, toggle(now.settings[name], title, (on) => set(name, on)));
  const pick = (name, title, about, list) => {
    const value = now.settings[name];
    if (!list.some(([v]) => v === value)) list = [...list, [value, String(value)]];
    return row(title, about, choose(title, String(value), list, (v) => set(name, Number(v))));
  };
  const group = (title, ...rows) => el("section", { class: "card" }, el("header", null, el("h2", null, title)), rows);
  return [el("div", { class: "head" }, el("h1", null, "Settings"), el("p", { class: "note" }, "These apply to everyone.")), el("div", { class: "grid" },
    el("div", { class: "stack w6" }, group("Logging",
      flip("log_names", "Log script names", "Off, new scripts are logged without one"),
      flip("keep_source", "Keep source", "The newest 32 MB, in memory. Off, scripts can't be read here and the games go too"),
      flip("history", "Keep the log across restarts", "Turning this off deletes the file"),
      pick("keep_days", "Remove from the log", null, [[0, "Never"], [1, "After a day"], [7, "After 7 days"], [30, "After 30 days"], [90, "After 90 days"]]),
      row("Clear the log", "Everyone's, with the source and the games", sure("Clear", async () => { await ask("clear"); toast("Cleared"); }))),
    group("Games",
      row("Keep games on the disk", now.settings.games_on_disk ? "They stay after a restart. Turning this off deletes the files" : "Off, they're in memory and gone after a restart", toggle(now.settings.games_on_disk, "Keep games on the disk", async (on) => {
        if (!on && now.games.games && !(await really("Delete the saved games?", "Games stop being kept on the disk, and " + plural(now.games.games, "saved game") + (now.games.games === 1 ? " is" : " are") + " deleted.", "Delete"))) return render(true);
        set("games_on_disk", on);
      })),
      pick("games_daily", "Games a day, for each person", null, LIMITS.games_daily[1]),
      pick("games_kept", "Games kept, for each person", "The oldest go first", LIMITS.games_kept[1]),
      pick("games_mb", "Space for each person's games", null, LIMITS.games_mb[1]),
      now.settings.games_on_disk ? pick("all_games_mb", "Space for everyone's games", plural(now.games.games, "game") + " now, " + size(now.games.bytes) + ". When it's full, whoever has the most loses their oldest", [[0, "No limit"], [500, "500 MB"], [2000, "2 GB"], [10000, "10 GB"], [50000, "50 GB"]]) : null)),
    el("div", { class: "stack w6" }, group("Limits",
      flip("paused", "Pause for everyone else", "Only masters can decompile"),
      pick("daily", "Scripts a day, for each person", ["Masters have no limits. ", el("a", { href: "/dashboard/people" }, "Set someone their own")], LIMITS.daily[1]),
      pick("per_minute", "Scripts a minute, for each person", null, LIMITS.per_minute[1]),
      pick("at_once", "At the same time, for each person", "The rest wait for their turn", LIMITS.at_once[1]),
      pick("max_mb", "Biggest script", null, [[1, "1 MB"], [5, "5 MB"], [16, "16 MB"], [64, "64 MB"]])),
    group("Public",
      flip("public_stats", "Public stats", ["Anyone can read the totals at ", el("a", { href: "/api/stats", target: "_blank" }, "/api/stats"), ", never names"])),
    group("AI names",
      flip("own_ai", "People can use their own AI key"),
      now.model ? flip("share_model", "People can use the server's model", now.model) : null)))];
}

// ---- profile pictures ----

const SIDE = 160, COLORS = ["#6929c4", "#1192e8", "#005d5d", "#9f1853", "#fa4d56", "#198038", "#002d9c", "#ee538b", "#b28600", "#8a3800"];
const pictures = new Map(); // by version: asked for once
function picture(id) {
  const version = info.pictures[id];
  if (!version) return null;
  if (!pictures.has(version)) pictures.set(version, ask("picture", { id }).then((png) => "data:image/png;base64," + png, () => { pictures.delete(version); return null; }));
  return pictures.get(version);
}
// their picture, or the first letter of their name until it's there (or if there's none)
function avatar(id, name, kind) {
  let n = 0;
  for (const c of String(id)) n = (n * 31 + c.charCodeAt(0)) >>> 0;
  const box = el("span", { class: "avatar" + (kind ? " " + kind : ""), style: "background:" + (info.people[id] ? COLORS[n % COLORS.length] : "#525252"), "aria-hidden": "true" }, info.people[id] ? ([...name][0] || "?").toUpperCase() : "?");
  picture(id)?.then((src) => { if (src) box.replaceChildren(el("img", { src, alt: "" })); });
  return box;
}
const person = (id, name) => el("span", { class: "person" }, avatar(id, name), name);
const nobody = [...$("me").childNodes];
let shown = "";
function showMe() {
  const now = info ? info.me.id + (info.pictures[info.me.id] || "") : "";
  if (now === shown) return;
  shown = now;
  $("me").replaceChildren(...(info && info.pictures[info.me.id] ? [avatar(info.me.id, info.me.name)] : nobody));
}
// Asks which part of the image to use, and gives that back small. (Drawing it again also drops what a
// photo says about where it was taken)
async function crop(file) {
  let image;
  try { image = await createImageBitmap(file); } catch { throw new Error("Your browser can't open that picture."); }
  const VIEW = 288, MOST = 8, sharp = Math.min(3, devicePixelRatio || 1);
  const view = el("canvas", { width: VIEW * sharp, height: VIEW * sharp, tabindex: 0, role: "img", "aria-label": "Your picture. Arrow keys move it, plus and minus zoom" });
  const zoom = el("input", { type: "range", min: 0, max: 1, step: "any", value: 0, "aria-label": "Zoom" });
  // where the middle of the view is on the image, and how many times bigger than just filling the view
  const least = VIEW / Math.min(image.width, image.height);
  let x = image.width / 2, y = image.height / 2, times = 1, waiting = false;
  const paint = (canvas, side) => {
    const draw = canvas.getContext("2d"), scale = least * times * side / VIEW;
    draw.imageSmoothingQuality = "high";
    draw.clearRect(0, 0, side, side);
    draw.drawImage(image, side / 2 - x * scale, side / 2 - y * scale, image.width * scale, image.height * scale);
  };
  const show = () => {
    // (never past the image's edge)
    const half = VIEW / (least * times) / 2;
    x = Math.min(Math.max(x, half), image.width - half); y = Math.min(Math.max(y, half), image.height - half);
    zoom.value = Math.log(times) / Math.log(MOST);
    if (!waiting) { waiting = true; requestAnimationFrame(() => { waiting = false; paint(view, VIEW * sharp); }); }
  };
  const pan = (dx, dy) => { x -= dx / (least * times); y -= dy / (least * times); show(); };
  // what's at this spot of the view stays there
  const scaleTo = (next, atX = 0, atY = 0) => {
    const was = least * times;
    times = Math.min(Math.max(next, 1), MOST);
    x += atX / was - atX / (least * times); y += atY / was - atY / (least * times);
    show();
  };
  const spot = (e) => { const r = view.getBoundingClientRect(); return [(e.clientX - r.left - r.width / 2) * VIEW / r.width, (e.clientY - r.top - r.height / 2) * VIEW / r.height]; };
  const fingers = new Map();
  const middle = () => { const p = [...fingers.values()].slice(0, 2); return { at: [(p[0][0] + p[1][0]) / 2, (p[0][1] + p[1][1]) / 2], apart: Math.hypot(p[0][0] - p[1][0], p[0][1] - p[1][1]) || 1 }; };
  view.addEventListener("pointerdown", (e) => { if (e.button) return; view.setPointerCapture(e.pointerId); fingers.set(e.pointerId, spot(e)); });
  view.addEventListener("pointermove", (e) => {
    const from = fingers.get(e.pointerId);
    if (!from) return;
    const to = spot(e), pinch = fingers.size > 1 ? middle() : null;
    fingers.set(e.pointerId, to);
    if (!pinch) return pan(to[0] - from[0], to[1] - from[1]);
    const now = middle();
    pan(now.at[0] - pinch.at[0], now.at[1] - pinch.at[1]);
    scaleTo(times * now.apart / pinch.apart, ...now.at);
  });
  for (const end of ["pointerup", "pointercancel"]) view.addEventListener(end, (e) => fingers.delete(e.pointerId));
  view.addEventListener("wheel", (e) => { e.preventDefault(); scaleTo(times * Math.exp(-e.deltaY * (e.deltaMode ? 0.05 : 0.0015)), ...spot(e)); }, { passive: false });
  view.addEventListener("keydown", (e) => {
    const by = { ArrowLeft: [8, 0], ArrowRight: [-8, 0], ArrowUp: [0, 8], ArrowDown: [0, -8] }[e.key];
    if (by) pan(...by); else if (e.key === "+" || e.key === "=") scaleTo(times * 1.1); else if (e.key === "-") scaleTo(times / 1.1); else return;
    e.preventDefault();
  });
  zoom.addEventListener("input", () => scaleTo(MOST ** zoom.value));
  return new Promise((done) => {
    const window_ = el("dialog", { class: "crop", "aria-label": "Your picture" }, el("h2", null, "Your picture"),
      el("div", { class: "frame" }, view), zoom,
      el("div", { class: "both" }, el("button", { class: "button quiet", onclick: () => window_.close() }, "Cancel"), el("button", { class: "button", onclick: () => {
        const small = el("canvas", { width: SIDE, height: SIDE });
        paint(small, SIDE);
        done(small.toDataURL("image/png").split(",")[1]); window_.close();
      } }, "Use it")));
    window_.addEventListener("close", () => { done(null); image.close(); window_.remove(); });
    document.body.append(window_); window_.showModal(); show(); view.focus({ focusVisible: false });
  });
}
function pictureOf() {
  const file = el("input", { type: "file", accept: "image/*", id: "picture", onchange: async () => {
    const f = file.files[0];
    file.value = "";
    if (!f) return;
    try { const png = await crop(f); if (png) act(() => ask("setpicture", { png })); } catch (e) { toast(e.message, true); }
  } });
  return el("div", { class: "portrait" }, el("label", { for: "picture", title: "Change your picture" }, avatar(info.me.id, info.me.name, "big"), el("span", { class: "over" }, "Change")), file);
}

// ---- signing in ----

// Cloudflare's captcha, which the server only asks for when it's reached through their tunnel
let turnstile = null;
const UNANSWERED = "Finish the captcha first.";
function captchaScript() {
  turnstile ??= new Promise((done, failed) => {
    const script = el("script", { src: "https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit", async: true });
    script.onload = () => window.turnstile ? done(window.turnstile) : failed();
    script.onerror = () => { turnstile = null; script.remove(); failed(); };
    document.head.append(script);
  });
  return turnstile;
}
// (their codes: https://developers.cloudflare.com/turnstile/troubleshooting/client-side-errors/error-codes/)
const captchaError = (code) => (/^[36]/.test(code) ? "Cloudflare doesn't trust this browser or connection. A VPN or an ad blocker can cause that." : code === "110200" ? "This address isn't on the captcha's list at Cloudflare." : "The captcha failed.") + " (Cloudflare error " + code + ")";
// a box for the form, and what was answered in it
function captchaBox(site, answered) {
  const inner = el("div"), failed = el("p", { class: "hint", role: "status" }), box = el("div", { class: "captcha" }, inner, failed), state = { box, answer: "", again() {}, failed: () => !!failed.textContent };
  captchaScript().then((t) => {
    if (!box.isConnected) return;
    const id = t.render(inner, { sitekey: site, theme: Theme.dark ? "dark" : "light", size: "flexible", action: "sign-in", callback: (a) => { state.answer = a; failed.textContent = ""; answered(); }, "expired-callback": () => { state.answer = ""; }, "error-callback": (code) => { state.answer = ""; failed.textContent = captchaError(String(code)); return true; } });
    // (an answer works once)
    state.again = () => { state.answer = ""; t.reset(id); };
  }, () => { inner.textContent = "The captcha couldn't load. Something may be blocking challenges.cloudflare.com."; });
  return state;
}

let wanted = "/dashboard"; // where someone was going before they had to sign in
async function signIn(why, joining) {
  clearTimeout(timer); drawing++;
  if (joining === undefined) joining = location.pathname === "/join";
  // (opening an invite doesn't sign anyone out, only making the account does)
  const kept = joining && store.get();
  if (!kept) store.clear();
  pictures.clear(); document.querySelector("dialog.crop")?.close();
  key = null; info = null; showMe(); all = []; boot = null; fresh = null; Games.forget(); newestSeen = Infinity; show.who = ""; work.busy = false; $("search").value = ""; $("count").textContent = "";
  document.body.classList.add("out"); Tip.hide(); document.title = "Sign in · sunberry";
  if (location.pathname.startsWith("/dashboard")) wanted = location.pathname;
  const invited = joining && location.hash.startsWith("#sba_") ? location.hash.slice(1) : "";
  let mode, site;
  try { ({ mode, captcha: site } = await hello()); if (mode === "keys") joining = false; }
  catch (e) { main.replaceChildren(el("p", { class: "empty" }, "Can't reach the server. ", el("button", { class: "link", onclick: () => signIn("") }, "Try again"))); return; }
  const field = (id, label, type, more) => el("div", { class: "field" }, el("label", { for: id }, label), el("input", { id, type, required: true, spellcheck: "false", autocapitalize: "none", ...more }));
  history.replaceState(null, "", joining ? "/join" + (invited && "#" + invited) : "/login");
  const keys = mode === "keys", stay = el("input", { type: "checkbox" }), wrong = el("p", { class: "wrong", role: "alert" }, why || "");
  const fields = keys ? [field("secret", "Key", "password", { placeholder: "sb1_...", autocomplete: "current-password" })]
    : joining ? [field("invite", "Activation key", "text", { placeholder: "sba_...", autocomplete: "off", value: invited || null }), field("name", "Username", "text", { autocomplete: "username", maxlength: 32 }), field("password", "Password, at least 10 characters", "password", { autocomplete: "new-password" }), field("again", "Password again", "password", { autocomplete: "new-password" })]
    : [field("name", "Username", "text", { autocomplete: "username" }), field("password", "Password", "password", { autocomplete: "current-password" })];
  const captcha = site ? captchaBox(site, () => { if (wrong.textContent === UNANSWERED) wrong.textContent = ""; }) : null;
  const go = el("button", { class: "button", type: "submit" }, joining ? "Create account" : "Log in", el("svg", { viewBox: "0 0 16 16", "aria-hidden": "true" }, el("path", { d: "M2 8h11M9 3.5L13.5 8 9 12.5" })));
  const submit = async (e) => {
    e.preventDefault();
    const value = (id) => $(id).value;
    let what, apiKey = null;
    if (keys) {
      apiKey = Sealed.parse(value("secret"));
      if (!apiKey) { wrong.textContent = "That isn't a sunberry key. They look like sb1_ and 43 more characters."; return; }
      what = { with: "key", stay: stay.checked };
    } else if (joining) {
      if (value("password") !== value("again")) { wrong.textContent = "Those passwords aren't the same."; return; }
      what = { with: "invite", invite: value("invite"), name: value("name").trim(), password: value("password"), stay: stay.checked };
    } else what = { with: "password", name: value("name"), password: value("password"), stay: stay.checked };
    if (captcha) {
      if (!captcha.answer) { if (!captcha.failed()) wrong.textContent = UNANSWERED; return; }
      what.captcha = captcha.answer;
    }
    go.disabled = true; wrong.textContent = "";
    try { await enter(what, apiKey); await refresh(); }
    catch (x) {
      key = null; go.disabled = false; captcha?.again(); wrong.textContent = x.message || "That didn't work.";
      move(wrong.parentElement, [0, -6, 6, -4, 4, 0].map((x) => ({ transform: "translateX(" + x + "px)" })), 300);
      return;
    }
    const gate = main.querySelector(".gate");
    await Promise.all([move(gate.firstChild, [{ opacity: 1 }, { opacity: 0, transform: "translateX(-32px)" }], 200), move(gate.lastChild, [{ opacity: 1 }, { opacity: 0, transform: "translateX(32px)" }], 200)]);
    begin();
  };
  main.replaceChildren(el("div", { class: "gate" }, el("section", { class: "panel" },
    el("h1", null, joining ? "Create an account" : "Log in"), el("p", { class: "sub" }, joining ? "With the activation key you were given." : keys ? "With the key you were given. The key itself is never sent." : "To your sunberry server."),
    el("form", { class: "form", onsubmit: submit }, fields, el("label", { class: "check" }, stay, "Stay signed in on this device"), captcha && captcha.box, wrong, go),
    keys ? null : el("div", { class: "other" }, joining ? "Have an account? " : "Have an activation key? ", el("button", { class: "link", onclick: () => kept ? location.assign("/dashboard") : signIn("", !joining) }, joining ? "Log in" : "Create an account"))),
    el("section", { class: "art", "aria-hidden": "true" }, sunArt(), el("p", null, "Bytecode in, source out."))));
  (invited ? $("name") : main.querySelector("input")).focus();
}

// ---- pages ----

const PAGES = { overview: "Overview", scripts: "Scripts", games: "Games", decompile: "Decompile", server: "Server", people: "People", account: "Account", options: "Options", settings: "Settings", appearance: "Appearance" };
function route() {
  const [page, id, ...rest] = location.pathname.split("/").slice(2);
  return { rest: [id, ...rest], page: page === "script" || page === "game" || Object.hasOwn(PAGES, page || "") ? page : "overview", id: Number(id) };
}
function go(path) { if (path !== location.pathname) history.pushState(null, "", path); arrived(); }
function arrived() { fresh = null; $("side").classList.remove("show"); $("menu").setAttribute("aria-expanded", "false"); render(); }
let drawing = 0;
// counts up to a number that was just opened
function countUp(node) {
  const to = Number(node.dataset.count), began = performance.now();
  if (calm.matches || document.hidden || to < 2) return;
  const step = (now) => {
    const t = Math.min(1, Math.max(0, now - began) / 700);
    node.textContent = amount(Math.round(to * (1 - (1 - t) ** 3)));
    if (t < 1 && node.isConnected) requestAnimationFrame(step);
  };
  step(began);
}

async function render(stay) {
  if (!info) return;
  const turn = ++drawing, { page, id, rest } = route();
  Tip.hide();
  if (page !== "scripts" && page !== "script") $("search").value = "";
  document.querySelectorAll(".side a, #me").forEach((a) => a.toggleAttribute("aria-current", a.pathname === (page === "overview" ? "/dashboard" : "/dashboard/" + (page === "script" ? "scripts" : page === "game" ? "games" : page))));
  let made;
  try { made = page === "script" ? await scriptPage(id) : page === "game" ? await Games.page(rest) : await { overview, scripts, games: Games.list, decompile: decompilePage, server, people, account, options, settings, appearance }[page](); }
  catch (e) { if (turn !== drawing) return; if (e instanceof SignedOut) return signIn("You've been signed out."); made = [el("p", { class: "empty" }, e.message)]; }
  if (turn !== drawing) return;
  // (another script of the game that's open already)
  if (page === "game") document.title = Games.title() + " · sunberry";
  if (made === null) return;
  // (a redraw under someone's hands: leave the menu they have open, or put them back where they were)
  const active = document.activeElement, label = stay && main.contains(active) ? active.getAttribute("aria-label") : null;
  // (only a page that was just opened moves in, not one that's redrawn with new numbers)
  main.classList.toggle("enter", !stay);
  main.replaceChildren(...made);
  if (label) main.querySelector('[aria-label="' + CSS.escape(label) + '"]')?.focus({ preventScroll: true });
  if (page !== "game") document.title = (page === "script" ? main.querySelector("h1").textContent : PAGES[page]) + " · sunberry";
  if (fit(!stay)) return;
  if (!stay) main.querySelectorAll("[data-count]").forEach(countUp);
  if (page === "game") Games.arrived();
  if (!stay) { scrollTo(0, 0); main.focus({ preventScroll: true }); }
}
// the big chart is drawn as wide as it is, so its text keeps its size
function fit(entering) {
  const area = $("area");
  if (!area) return false;
  const wide = Math.max(280, Math.round(area.clientWidth));
  if (Math.abs(wide - (show.wide || 720)) > 4) { show.wide = wide; render(!entering); return true; }
  return false;
}
let resizing = 0;
addEventListener("resize", () => { clearTimeout(resizing); resizing = setTimeout(() => fit(false), 80); });
addEventListener("popstate", () => { if (info) { if (location.pathname.startsWith("/dashboard")) arrived(); else history.replaceState(null, "", "/dashboard"), arrived(); } else signIn(""); });
// links inside the dashboard don't load the page again
document.addEventListener("click", (e) => {
  const a = e.target.closest?.("a[href]");
  if (!a || !info || e.defaultPrevented || e.button || e.ctrlKey || e.metaKey || e.shiftKey || e.altKey || a.target || a.download || a.origin !== location.origin || !/^\/dashboard(\/|$)/.test(a.pathname)) return;
  e.preventDefault(); go(a.pathname);
});
$("menu").addEventListener("click", () => $("menu").setAttribute("aria-expanded", $("side").classList.toggle("show")));
$("search").addEventListener("input", () => { table.page = 0; if (route().page !== "scripts") go("/dashboard/scripts"); else render(true); });
addEventListener("keydown", (e) => {
  if (e.key === "Escape") { $("side").classList.remove("show"); Tip.hide(); }
  const typing = /^(INPUT|TEXTAREA|SELECT)$/.test(e.target.tagName);
  if (e.key === "/" && !typing && info) { e.preventDefault(); $("search").focus(); }
  if (e.key.toLowerCase() === "f" && (e.ctrlKey || e.metaKey) && $("find")) { e.preventDefault(); $("find").select(); }
});

function begin() {
  document.body.classList.remove("out");
  if (!location.pathname.startsWith("/dashboard")) { history.replaceState(null, "", wanted); wanted = "/dashboard"; }
  document.body.classList.add("arrive"); setTimeout(() => document.body.classList.remove("arrive"), 400);
  render(); tick(); }
(async () => {
  // (from when every page was at /dashboard#something)
  const old = /^#(\w+(\/\d+)?)$/.exec(location.hash);
  if (old && location.pathname === "/dashboard") history.replaceState(null, "", "/dashboard/" + old[1]);
  const kept = store.get();
  if (!kept || location.pathname === "/join") return signIn("");
  try { key = Sealed.unbase64(kept); } catch (e) { return signIn(e.message); }
  // (only the server can say that someone is signed out: a page that's left early or a bad connection can't)
  for (;;) {
    try { await refresh(); return begin(); }
    catch (e) {
      if (e instanceof SignedOut) return signIn("You've been signed out.");
      if (!key) return;
      main.replaceChildren(el("div", { class: "card", style: "min-height:260px" }, el("p", { class: "empty" }, "Can't reach the server. Trying again. ", el("button", { class: "link", onclick: () => signIn("") }, "Log in again"))));
      await new Promise((done) => setTimeout(done, 2000));
      if (!key) return;
    }
  }
})();
