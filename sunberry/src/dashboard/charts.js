// The overview's charts, in plain SVG. Each takes what it draws and gives back an element.
"use strict";
const NS = "http://www.w3.org/2000/svg";

// el("div", { class: "a", onclick }, "text", child): names come from outside, so text is only ever text
function el(tag, props, ...children) {
  const svg = ["svg", "path", "rect", "line", "text", "g", "circle", "ellipse", "defs", "linearGradient", "stop"].includes(tag);
  const node = svg ? document.createElementNS(NS, tag) : document.createElement(tag);
  for (const [k, v] of Object.entries(props || {})) {
    if (v === undefined || v === null || v === false) continue;
    if (k.startsWith("on")) node.addEventListener(k.slice(2), v);
    else node.setAttribute(k, v === true ? "" : v);
  }
  node.append(...children.flat().filter((c) => c !== null && c !== undefined && c !== false));
  return node;
}

// Carbon's easing. Nothing moves for someone who asked their system for less of it
const calm = matchMedia("(prefers-reduced-motion: reduce)");
const move = (node, frames, ms) => (calm.matches || document.hidden ? Promise.resolve() : node.animate(frames, { duration: ms, easing: "cubic-bezier(.2,0,.38,.9)" }).finished.catch(() => {}));

const Tip = {
  show(event, value, label) {
    const tip = document.getElementById("tip");
    tip.replaceChildren(el("b", null, value), label);
    if (tip.hidden) { tip.hidden = false; move(tip, [{ opacity: 0 }, { opacity: 1 }], 70); }
    let x = event.clientX, y = event.clientY;
    if (x === undefined) { const box = event.target.getBoundingClientRect(); x = box.right; y = box.top; }
    const box = tip.getBoundingClientRect();
    tip.style.left = Math.max(8, x + 16 + box.width > innerWidth ? x - box.width - 12 : x + 16) + "px";
    tip.style.top = Math.max(8, Math.min(innerHeight - box.height - 8, y - box.height / 2)) + "px";
  },
  hide() { document.getElementById("tip").hidden = true; },
};
const tipped = (value, label) => ({
  tabindex: 0, role: "img", "aria-label": label + ": " + value,
  onpointermove: (e) => Tip.show(e, value, label), onpointerleave: Tip.hide, onfocus: (e) => Tip.show(e, value, label), onblur: Tip.hide,
});

const whole = new Intl.NumberFormat("en-US");
const short = new Intl.NumberFormat("en-US", { notation: "compact", maximumFractionDigits: 1 });
const amount = (n) => (n < 100000 ? whole.format(n) : short.format(n));

// 0 and two or so round numbers that reach the highest value
function ticks(highest) {
  if (highest <= 2) return [0, 1, 2].slice(0, Math.max(2, highest + 1));
  const rough = highest / 3, power = 10 ** Math.floor(Math.log10(rough));
  const step = Math.max(1, [1, 2, 2.5, 5, 10].map((m) => m * power).find((s) => s >= rough && Number.isInteger(s)) || Math.ceil(rough));
  const out = [];
  for (let t = 0; t < highest + step; t += step) out.push(t);
  return out;
}

const Charts = {
  // points: [{ label, full, value }]; the last one is still going on when "partial"
  area(points, { partial, unit, width = 720 }) {
    const height = 190, left = 44, bottom = 26, top = 8, right = 12;
    const marks = ticks(Math.max(1, ...points.map((p) => p.value))), max = marks[marks.length - 1];
    const x = (i) => (points.length < 2 ? (left + width - right) / 2 : left + (i / (points.length - 1)) * (width - left - right));
    const y = (v) => top + (1 - v / max) * (height - top - bottom);
    const path = (list, from = 0) => list.map((p, i) => (i ? "L" : "M") + x(from + i).toFixed(1) + " " + y(p.value).toFixed(1)).join("");
    const done = partial && points.length > 2 ? points.slice(0, -1) : points;
    const svg = el("svg", { viewBox: "0 0 " + width + " " + height, role: "img", "aria-label": points.map((p) => p.full + ": " + amount(p.value)).join(", ") });
    svg.append(el("defs", null, el("linearGradient", { id: "wash", x1: 0, y1: 0, x2: 0, y2: 1 }, el("stop", { offset: 0, "stop-color": "var(--c3)", "stop-opacity": 0.28 }), el("stop", { offset: 1, "stop-color": "var(--c3)", "stop-opacity": 0.82 }))));
    for (const t of marks) svg.append(el("line", { class: "rule", x1: left, x2: width - right, y1: y(t), y2: y(t) }), el("text", { x: left - 10, y: y(t) + 4, "text-anchor": "end" }, amount(t)));
    const every = Math.ceil(points.length / Math.max(2, Math.floor((width - left) / 62)));
    points.forEach((p, i) => {
      // (counted from the newest, which always gets its name)
      if ((points.length - 1 - i) % every) return;
      const edge = i === points.length - 1 && points.length > 1;
      svg.append(el("line", { class: "rule", x1: x(i), x2: x(i), y1: top, y2: height - bottom }), el("text", { x: edge ? width - right + 8 : x(i), y: height - 6, "text-anchor": edge ? "end" : "middle" }, p.label));
    });
    if (done.length > 1) {
      svg.append(el("g", { class: "draw" }, el("path", { d: path(done) + "L" + x(done.length - 1) + " " + y(0) + "L" + x(0) + " " + y(0) + "Z", fill: "url(#wash)" }), el("path", { d: path(done), fill: "none", stroke: "var(--c2)", "stroke-width": 1.5, "stroke-linejoin": "round" })));
    }
    if (done !== points) svg.append(el("path", { class: "late", d: path(points.slice(-2), points.length - 2), fill: "none", stroke: "var(--text-3)", "stroke-width": 1.5, "stroke-dasharray": "3 4" }));
    const cross = el("line", { class: "cross", y1: top, y2: height - bottom, visibility: "hidden" }), dot = el("circle", { r: 4, fill: "var(--c1)", stroke: "var(--layer)", "stroke-width": 2, visibility: "hidden" });
    const at = (i, event) => {
      const p = points[i];
      for (const [k, v] of [["x1", x(i)], ["x2", x(i)]]) cross.setAttribute(k, v);
      dot.setAttribute("cx", x(i)); dot.setAttribute("cy", y(p.value));
      cross.setAttribute("visibility", "visible"); dot.setAttribute("visibility", "visible");
      Tip.show(event, amount(p.value) + " " + (p.value === 1 ? unit[0] : unit[1]), p.full + (partial && i === points.length - 1 ? ", so far" : ""));
    };
    const off = () => { cross.setAttribute("visibility", "hidden"); dot.setAttribute("visibility", "hidden"); Tip.hide(); };
    let focus = points.length - 1;
    const hit = el("rect", {
      class: "hit", x: left - 10, y: 0, width: width - left, height: height - bottom + 10, tabindex: 0, role: "img", "aria-label": "Move through the chart with the arrow keys",
      onpointermove: (e) => {
        const box = svg.getBoundingClientRect(), px = ((e.clientX - box.left) / box.width) * width;
        at(Math.max(0, Math.min(points.length - 1, Math.round(((px - left) / (width - left - right)) * (points.length - 1)))), e);
      },
      onpointerleave: off, onblur: off,
      onkeydown: (e) => {
        const way = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
        if (!way) return;
        e.preventDefault();
        focus = Math.max(0, Math.min(points.length - 1, focus + way));
        const box = svg.getBoundingClientRect();
        at(focus, { clientX: box.left + (x(focus) / width) * box.width, clientY: box.top + 40 });
      },
    });
    svg.append(cross, dot, hit);
    return svg;
  },

  // parts: [{ name, value, color }]
  ring(parts, middle) {
    const size = 180, r = 80, thick = 14, total = parts.reduce((n, p) => n + p.value, 0);
    const svg = el("svg", { viewBox: "0 0 " + size + " " + size, style: "width:190px;margin:4px 0" });
    const some = parts.filter((p) => p.value > 0);
    if (!total) svg.append(el("circle", { cx: 90, cy: 90, r: r - thick / 2, fill: "none", stroke: "var(--line)", "stroke-width": thick }));
    let from = -0.5 * Math.PI;
    for (const p of some) {
      const all = some.length === 1, gap = all ? 0 : 0.014, share = p.value / total;
      // (a sliver too thin to see still gets drawn)
      const sweep = all ? 2 * Math.PI - 0.0001 : Math.max(0.03, share * 2 * Math.PI);
      const a = from + gap, b = Math.max(a + 0.01, from + sweep - gap), mid = r - thick / 2;
      const point = (angle) => (90 + mid * Math.cos(angle)).toFixed(3) + " " + (90 + mid * Math.sin(angle)).toFixed(3);
      svg.append(el("path", { class: "mark arc", pathLength: 1, style: "--from:" + (from / (2 * Math.PI) + 0.25).toFixed(3) + ";--share:" + share.toFixed(3), d: "M" + point(a) + "A" + mid + " " + mid + " 0 " + (b - a > Math.PI ? 1 : 0) + " 1 " + point(b), fill: "none", stroke: p.color, "stroke-width": thick, ...tipped(amount(p.value) + " (" + percent(share) + ")", p.name) }));
      from += share * 2 * Math.PI;
    }
    if (middle) svg.append(el("text", { x: 90, y: 92, "text-anchor": "middle", style: "font-size:30px;font-weight:300;fill:var(--text)" }, middle[0]), el("text", { x: 90, y: 112, "text-anchor": "middle" }, middle[1]));
    return svg;
  },

  bars(parts, unit) {
    const width = 300, height = 150, left = 40, top = 6, bottom = 4, marks = ticks(Math.max(1, ...parts.map((p) => p.value))), max = marks[marks.length - 1];
    const y = (v) => top + (1 - v / max) * (height - top - bottom), slot = (width - left) / parts.length, thick = 16;
    const svg = el("svg", { viewBox: "0 0 " + width + " " + height });
    for (const t of marks) svg.append(el("line", { class: "rule", x1: left, x2: width, y1: y(t), y2: y(t) }), el("text", { x: left - 10, y: y(t) + 4, "text-anchor": "end" }, amount(t)));
    parts.forEach((p, i) => {
      const x = left + slot * i + (slot - thick) / 2, tall = p.value ? Math.max(2, y(0) - y(p.value)) : 0;
      const about = tipped(amount(p.value) + " " + (p.value === 1 ? unit[0] : unit[1]), p.name);
      if (tall) svg.append(el("rect", { class: "grow", style: "--i:" + i, x, y: y(0) - tall, width: thick, height: tall, fill: p.color }));
      svg.append(el("rect", { class: "hit mark", x: left + slot * i, y: 0, width: slot, height, ...about }));
    });
    return svg;
  },

  // readings: [seconds, value or null], evenly spaced. "most" is the top of the chart
  line(readings, most, words) {
    const width = 300, height = 72, known = readings.filter((r) => r[1] !== null);
    const svg = el("svg", { viewBox: "0 0 " + width + " " + height, preserveAspectRatio: "none", role: "img", "aria-label": known.length ? "Between " + words(Math.min(...known.map((r) => r[1]))) + " and " + words(Math.max(...known.map((r) => r[1]))) : "Nothing yet" });
    svg.append(el("line", { class: "rule", x1: 0, x2: width, y1: height - 0.5, y2: height - 0.5 }));
    if (known.length < 2) return svg;
    // (half an hour is always as wide, so a server that just started doesn't stretch)
    const last = known[known.length - 1][0], x = (t) => width - ((last - t) / 1800) * width, y = (v) => (1 - Math.min(1, v / most)) * (height - 4) + 2;
    const path = known.map((r, i) => (i ? "L" : "M") + x(r[0]).toFixed(1) + " " + y(r[1]).toFixed(1)).join("");
    svg.append(el("path", { d: path + "L" + width + " " + height + "L" + x(known[0][0]).toFixed(1) + " " + height + "Z", fill: "var(--c3)", "fill-opacity": 0.3 }), el("path", { d: path, fill: "none", stroke: "var(--c2)", "stroke-width": 1.5, "vector-effect": "non-scaling-stroke", "stroke-linejoin": "round" }));
    svg.append(el("rect", { class: "hit", x: 0, y: 0, width, height, onpointerleave: Tip.hide, onpointermove: (e) => {
      const box = svg.getBoundingClientRect(), t = last - (1 - (e.clientX - box.left) / box.width) * 1800;
      const near = known.reduce((a, b) => (Math.abs(b[0] - t) < Math.abs(a[0] - t) ? b : a)), ago = Math.round((last - near[0]) / 60);
      Tip.show(e, words(near[1]), ago ? ago + " min ago" : "Now");
    } }));
    return svg;
  },

  // rows of 24 hours, Monday first
  week(rows, days) {
    const width = 720, left = 40, cell = (width - left) / 24, tall = 37, top = 18, most = Math.max(1, ...rows.flat());
    const svg = el("svg", { viewBox: "0 0 " + width + " " + (top + tall * 7) });
    const steps = ["var(--c7)", "var(--c6)", "var(--c5)", "var(--c4)", "var(--c3)", "var(--c2)", "var(--c1)"];
    for (let h = 0; h < 24; h += 3) svg.append(el("text", { x: left + h * cell + 1, y: 10 }, String(h).padStart(2, "0") + ":00"));
    rows.forEach((row, d) => {
      svg.append(el("text", { x: 0, y: top + d * tall + tall / 2 + 4 }, days[d].slice(0, 3)));
      row.forEach((n, h) => {
        // (by the square root, so one busy night doesn't turn the rest of the week dark)
        const color = n ? steps[Math.min(6, Math.floor(Math.sqrt(n / most) * 6.99))] : "var(--cell)";
        svg.append(el("rect", { class: "mark cell", style: "--i:" + h, x: left + h * cell + 1, y: top + d * tall + 1, width: cell - 2, height: tall - 2, fill: color, ...tipped(amount(n) + (n === 1 ? " script" : " scripts"), days[d] + ", " + String(h).padStart(2, "0") + ":00 to " + String(h + 1).padStart(2, "0") + ":00"), ...(n ? {} : { tabindex: -1 }) }));
      });
    });
    return svg;
  },
};

function percent(share) {
  const p = share * 100;
  return p > 0 && p < 1 ? "<1%" : p > 99 && p < 100 ? ">99%" : Math.round(p) + "%";
}
