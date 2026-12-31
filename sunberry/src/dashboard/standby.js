// A screen that only shows how the server is doing, for an old tablet or a spare monitor. Its key is
// in the link after the #, which browsers don't send, and opens these numbers and nothing else.
"use strict";
const utf8 = new TextEncoder(), screen_ = document.getElementById("screen"), controls = document.getElementById("controls");
const link = location.hash.slice(1), linked = link ? Sealed.parse(link) : null;

async function numbers() {
  let key = linked;
  if (!key && !link) {
    // (or whoever is signed in here already)
    let kept = null;
    try { kept = sessionStorage.getItem("sunberry") || localStorage.getItem("sunberry"); } catch (e) {}
    if (kept) key = Sealed.unbase64(kept);
  }
  if (!key) return { why: link ? "That link isn't whole. Copy it again from the Server page." : "This screen needs its link, from the Server page of the dashboard." };
  const sent = Sealed.request(key, utf8.encode(linked ? "{}" : JSON.stringify({ ask: "standby" })));
  const answer = await fetch(linked ? "/api/standby" : "/api/dashboard", { method: "POST", body: sent.body }), text = await answer.text();
  if (answer.status === 401) return { why: linked ? "This screen's link doesn't work anymore." : "You've been signed out." };
  if (!answer.ok) throw new Error("status " + answer.status);
  const opened = Sealed.open(key, sent.salt, text);
  if (!opened) throw new Error("not from the server");
  const said = new TextDecoder().decode(opened);
  let read;
  try { read = JSON.parse(said); } catch (e) { return { why: said.replace(/^-- sunberry: /, "") }; }
  return read.error !== undefined ? { why: read.error } : { ok: read.ok };
}

const node = (cls, ...inside) => el("div", { class: cls }, ...inside);
const clock = new Intl.DateTimeFormat(undefined, { hour: "2-digit", minute: "2-digit" }), date = new Intl.DateTimeFormat(undefined, { weekday: "long", month: "long", day: "numeric" });
const took = (ms) => (ms < 10 ? ms.toFixed(1) + " ms" : ms < 1000 ? Math.round(ms) + " ms" : (ms / 1000).toFixed(1) + " s");
const lasting = (s) => (s >= 86400 ? Math.floor(s / 86400) + " d" : s >= 3600 ? Math.floor(s / 3600) + " h" : s >= 60 ? Math.floor(s / 60) + " min" : "just now");

let time, day, state, count, under, hours, row, first, said = null;
function build() {
  time = node("time"); day = el("span"); state = el("span", { class: "state" }, el("i"), el("span")); count = node("big"); under = node("under"); hours = node("hours", new Array(24).fill(0).map(() => el("i"))); row = node("row"); first = el("span");
  screen_.replaceChildren(node("line", el("div", null, time, day), state), node("middle", el("div", null, count, under), el("div", null, hours, node("ends", first, el("span", null, "Now")))), row);
  said = null; tell();
}
function tell() {
  if (said !== null) return;
  const d = new Date();
  time.textContent = clock.format(d); day.textContent = date.format(d);
  first.textContent = clock.format(new Date(d - 23 * 3600000).setMinutes(0));
}
function say(why) { if (said !== why) { said = why; screen_.replaceChildren(el("p", { class: "said" }, why)); } }
function status(kind, text) { if (said === null) { state.className = "state " + kind; state.lastChild.textContent = text; } }

function show({ totals: t, machine: m, waiting, now, version }) {
  if (said !== null) build();
  status(t.active ? "busy" : "", t.active ? "Decompiling " + t.active + (waiting ? ", " + waiting + " waiting" : "") : "Listening");
  count.textContent = amount(t.day);
  under.textContent = (t.day === 1 ? "script" : "scripts") + " in 24 hours" + (t.last ? ". The last one " + (now - t.last < 60 ? "just now" : lasting(now - t.last) + " ago") : "");
  const most = Math.max(1, ...t.hours);
  t.hours.forEach((n, i) => { hours.children[i].style.height = (n ? Math.max(1.5, (n / most) * 100) : 0) + "%"; });
  const cells = [];
  const cell = (value, name, share) => cells.push(el("div", null, el("u", null, share === undefined ? null : el("i", { style: "width:" + Math.min(100, share).toFixed(1) + "%" })), el("b", null, value), el("span", null, name)));
  if (m.cpu !== null) cell(Math.round(m.cpu) + "%", "Processor", m.cpu);
  if (m.memory !== null) cell((m.memory / 2 ** 30).toFixed(1) + " GB", "Memory", (m.memory / m.memory_total) * 100);
  if (m.heat !== null) cell(Math.round(m.heat) + "°", "Temperature", m.heat);
  if (t.typical_ms !== null) cell(took(t.typical_ms), "A typical script");
  if (t.day) cell(percent(t.exact / t.day), "Exact", (t.exact / t.day) * 100);
  cell(t.up < 60 ? "0 min" : lasting(t.up), "Running, " + version);
  row.replaceChildren(...cells);
}

async function tick() {
  try { const { ok, why } = await numbers(); if (ok) show(ok); else say(why); }
  catch (e) { status("off", "Can't reach the server"); }
  setTimeout(tick, document.hidden ? 60000 : 5000);
}

// a picture that never moves burns into some screens, so this one wanders a little
let step = 0;
function wander() { step++; const a = step * 2.4, r = 4 + (step % 5) * 3; screen_.style.transform = "translate(" + (Math.cos(a) * r).toFixed(1) + "px," + (Math.sin(a) * r).toFixed(1) + "px)"; }

// keeps the screen on, where the browser lets a page do that (it needs https)
let awake = null;
async function stay() { try { if (navigator.wakeLock && !document.hidden) awake = await navigator.wakeLock.request("screen"); } catch (e) {} }
document.addEventListener("visibilitychange", stay);

const full = document.documentElement.requestFullscreen || document.documentElement.webkitRequestFullscreen;
const look = Theme.look, theme = el("select", { "aria-label": "Theme", onchange: () => Theme.change(theme.value === "clock" ? { by: "clock" } : { by: "one", one: theme.value }) }, Object.entries(Theme.THEMES).map(([id, t]) => el("option", { value: id }, t.name)), el("option", { value: "clock" }, "By the clock"));
theme.value = look.by === "one" ? look.one : "clock";
if (full) controls.append(el("button", { class: "button", onclick: () => { stay(); document.fullscreenElement ? document.exitFullscreen() : full.call(document.documentElement); } }, "Full screen"));
controls.append(el("div", { class: "select" }, theme));
if (!linked) controls.append(el("a", { class: "button quiet", href: "/dashboard" }, "Dashboard"));
controls.append(el("button", { class: "button quiet", onclick: () => hide() }, "Hide"));
let hiding = 0, hidden = 0, from = null;
function hide() {
  clearTimeout(hiding);
  // (a menu that keeps the focus would open again with the next key)
  document.activeElement?.blur();
  controls.classList.remove("show"); document.body.classList.add("idle");
  hidden = performance.now(); from = null;
}
function wake() {
  controls.classList.add("show"); document.body.classList.remove("idle");
  clearTimeout(hiding);
  // (longer while the menu may be open)
  hiding = setTimeout(hide, document.activeElement === theme ? 15000 : 4000);
}
addEventListener("pointermove", (e) => {
  if (controls.classList.contains("show")) return wake();
  // a mouse that's only let go of, or a shaky table, doesn't bring them back
  if (performance.now() - hidden < 600) return;
  from ??= [e.clientX, e.clientY];
  if (Math.hypot(e.clientX - from[0], e.clientY - from[1]) > 12) wake();
});
for (const kind of ["pointerdown", "keydown"]) addEventListener(kind, wake);
theme.addEventListener("focus", wake);
theme.addEventListener("change", () => { theme.blur(); wake(); });

build(); tick(); stay(); wake();
setInterval(tell, 1000); setInterval(wander, 60000);
