// How the pages look on this device. Loaded before anything is drawn, so nothing flashes.
// Night is what app.css says; every other theme is worked out from its background and one color.
"use strict";
const Theme = (() => {
  const THEMES = {
    night: { name: "Night" },
    midnight: { name: "Midnight", page: "#000000", accent: "#08bdba" },
    berry: { name: "Berry", page: "#1a1020", accent: "#e05a9c" },
    sunny: { name: "Sunny", page: "#fbf1dc", accent: "#e08a00" },
    day: { name: "Daylight", page: "#f4f4f4", accent: "#009d9a" },
    custom: { name: "Your own" },
  };
  const USUAL = { by: "one", one: "night", light: "sunny", dark: "night", from: "07:00", to: "19:00", page: "#10231f", accent: "#ffb000" };
  const PLACE = "sunberry-look";

  const parse = (hex) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));
  const mix = (a, b, share) => { const x = parse(a), y = parse(b); return "#" + x.map((v, i) => Math.round(v + (y[i] - v) * share).toString(16).padStart(2, "0")).join(""); };
  const light = (hex) => { const [r, g, b] = parse(hex).map((v) => { v /= 255; return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
  const contrast = (a, b) => { const x = light(a), y = light(b); return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05); };
  // moves a color towards another until it can be read on all of these
  const readable = (color, on, towards, least) => { let c = color; for (let i = 1; i <= 20 && on.some((o) => contrast(c, o) < least); i++) c = mix(color, towards, i / 20); return c; };
  const color = (text, other) => (/^#[0-9a-f]{6}$/i.test(text) ? text : other);

  function colors({ page, accent }) {
    const W = "#ffffff", K = "#000000", dark = contrast(page, W) >= contrast(page, K), ink = dark ? W : K;
    const layer = dark ? mix(page, W, 0.075) : light(page) > 0.93 ? mix(page, K, 0.045) : mix(page, W, 0.62);
    const layer2 = dark ? mix(page, W, 0.15) : mix(page, K, 0.09), hover = dark ? mix(page, W, 0.12) : mix(page, K, 0.05);
    const grounds = [page, layer, layer2], text = readable(mix(page, ink, 0.95), grounds, ink, 7);
    // from the one that stands out most to the one closest to the background
    const steps = dark ? [[W, 0.62], [W, 0.32], [W, 0], [K, 0.18], [K, 0.36], [K, 0.52], [K, 0.68]] : [[K, 0.62], [K, 0.48], [K, 0.34], [K, 0.18], [W, 0], [W, 0.4], [W, 0.74]];
    const c = steps.map(([to, share]) => mix(accent, to, share));
    const button = readable(accent, [W], K, 4.5);
    const out = {
      "--bg": page, "--layer": layer, "--layer-2": layer2, "--hover": hover, "--hover-2": mix(layer2, ink, 0.09), "--line": mix(page, ink, 0.16), "--line-strong": mix(page, ink, 0.5), "--dim": mix(page, ink, 0.28), "--off": mix(page, ink, 0.55),
      "--text": text, "--text-2": readable(mix(page, ink, 0.74), grounds, ink, 4.5), "--text-3": readable(mix(page, ink, 0.6), grounds, ink, 4.5), "--focus": ink,
      "--blue": button, "--blue-hover": mix(button, K, 0.16), "--link": readable(accent, grounds, ink, 4.5),
      "--code": dark ? mix(page, W, 0.03) : mix(layer, W, 0.5), "--at": dark ? mix(page, accent, 0.28) : mix(W, accent, 0.3), "--glow": dark ? mix(page, accent, 0.42) : mix(W, accent, 0.45), "--cell": mix(layer, ink, 0.05),
      "--art-1": dark ? c[3] : c[4], "--art-2": dark ? c[6] : c[2], "--ray": mix(accent, W, 0.7),
    };
    c.forEach((v, i) => { out["--c" + (i + 1)] = v; });
    if (!dark) Object.assign(out, { "--good": "#198038", "--bad": "#da1e28", "--danger": "#ba1b23", "--t-k": "#0043ce", "--t-s": "#0e6027", "--t-n": "#a2191f", "--t-c": "#6f6f6f", "--t-b": "#6929c4", "--t-f": "#005d5d" });
    return { dark, out };
  }

  let look = { ...USUAL }, set = [], showing = "";
  const media = matchMedia("(prefers-color-scheme: light)");
  function read() {
    try { const kept = JSON.parse(localStorage.getItem(PLACE) || "{}"); for (const k in USUAL) if (typeof kept[k] === "string") look[k] = kept[k]; } catch {}
    for (const k of ["one", "light", "dark"]) if (!THEMES[look[k]]) look[k] = USUAL[k];
    for (const k of ["page", "accent"]) look[k] = color(look[k], USUAL[k]);
  }
  const of = (id) => (id === "custom" ? { page: look.page, accent: look.accent } : THEMES[id]);
  function daytime(date) {
    const at = String(date.getHours()).padStart(2, "0") + ":" + String(date.getMinutes()).padStart(2, "0");
    return look.from <= look.to ? at >= look.from && at < look.to : at >= look.from || at < look.to;
  }
  const now = () => (look.by === "one" ? look.one : (look.by === "system" ? media.matches : daytime(new Date())) ? look.light : look.dark);
  function apply() {
    const id = now(), t = of(id), next = id + t.page + t.accent;
    if (next === showing) return;
    showing = next;
    const root = document.documentElement, { dark, out } = t.page ? colors(t) : { dark: true, out: {} };
    for (const k of set) root.style.removeProperty(k);
    set = Object.keys(out);
    for (const k of set) root.style.setProperty(k, out[k]);
    root.style.colorScheme = dark ? "dark" : "light";
    api.dark = dark;
  }
  const api = {
    THEMES, dark: true, get look() { return { ...look }; }, now,
    change(more) { look = { ...look, ...more }; try { localStorage.setItem(PLACE, JSON.stringify(look)); } catch {} apply(); },
    // what a theme looks like, for its sample
    sample(id) { const t = of(id); if (!t.page) return { page: "#161616", layer: "#262626", accent: "#08bdba", text: "#f4f4f4" }; const { out } = colors(t); return { page: out["--bg"], layer: out["--layer"], accent: t.accent, text: out["--text"] }; },
  };
  read(); apply();
  setInterval(apply, 20000);
  if (media.addEventListener) media.addEventListener("change", apply); else media.addListener(apply);
  document.addEventListener("visibilitychange", apply);
  // (changed in another tab)
  addEventListener("storage", (e) => { if (e.key === PLACE) { read(); apply(); } });
  return api;
})();
