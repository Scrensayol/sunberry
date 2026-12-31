// Shows a script: coloured, searchable, and only the lines in sight, so a huge one stays quick.
"use strict";
const Luau = (() => {
  const KEYWORDS = new Set("and break continue do else elseif end false for function if in local nil not or repeat return then true until while export type".split(" "));
  const BUILTIN = new Set("game workspace script math string table task coroutine debug os utf8 buffer bit32 vector Enum Instance Vector2 Vector3 CFrame Color3 UDim UDim2 TweenInfo Ray Rect Region3 BrickColor NumberRange NumberSequence ColorSequence require print warn error assert pcall xpcall select type typeof tostring tonumber pairs ipairs next unpack setmetatable getmetatable rawget rawset rawequal rawlen self _G shared tick time wait spawn delay".split(" "));
  const TOKEN = /--\[(=*)\[|--.*|\[(=*)\[|"(?:\\.|[^"\\])*"?|'(?:\\.|[^'\\])*'?|`(?:\\.|[^`\\])*`?|0[xXbB][\da-fA-F_]+|\d[\d_]*\.?[\d_]*(?:[eE][+-]?\d+)?|[A-Za-z_]\w*(?=\s*[({"'])|[A-Za-z_]\w*|\s+|./g;

  // a line in pieces, and the "]]" that has yet to come when a string or comment goes on
  function pieces(line, open) {
    const out = [];
    let at = 0;
    if (open) {
      const end = line.indexOf(open.close);
      if (end < 0) return { out: [[open.kind, line]], open };
      at = end + open.close.length;
      out.push([open.kind, line.slice(0, at)]);
      open = null;
    }
    TOKEN.lastIndex = at;
    for (let m; (m = TOKEN.exec(line)); ) {
      const text = m[0];
      const level = m[1] !== undefined ? m[1] : m[2];
      if (level !== undefined) {
        const kind = m[1] !== undefined ? "c" : "s", close = "]" + level + "]", end = line.indexOf(close, m.index + text.length);
        if (end < 0) { out.push([kind, line.slice(m.index)]); return { out, open: { kind, close } }; }
        TOKEN.lastIndex = end + close.length;
        out.push([kind, line.slice(m.index, TOKEN.lastIndex)]);
        continue;
      }
      const c = text[0];
      let kind = "";
      if (text.startsWith("--")) kind = "c";
      else if (c === '"' || c === "'" || c === "`") kind = "s";
      else if (c >= "0" && c <= "9") kind = "n";
      else if (/[A-Za-z_]/.test(c)) {
        const field = line[m.index - 1] === "." || line[m.index - 1] === ":";
        if (KEYWORDS.has(text) && !field) kind = "k";
        else if (BUILTIN.has(text) && !field) kind = "b";
        else if (/^\s*[({"']/.test(line.slice(TOKEN.lastIndex, TOKEN.lastIndex + 8))) kind = "f";
      }
      out.push([kind, text]);
    }
    return { out, open };
  }

  const HEIGHT = 20;

  // "more.links": what in a line goes somewhere, as { line, from, length, href }. "more.rows": for the
  // lines of a comparison, where each was and is, or null for what's left out between two
  function viewer(text, more) {
    const links = new Map(), rows = more?.rows;
    for (const l of more?.links || []) { if (!links.has(l.line)) links.set(l.line, new Map()); links.get(l.line).set(l.from, l); }
    const lines = text.replace(/\r\n?/g, "\n").split("\n");
    if (lines.length > 1 && lines[lines.length - 1] === "") lines.pop();
    const numbers = rows ? rows.reduce((n, r) => Math.max(n, r ? (r.was ?? 0) + 1 : 0, r ? (r.is ?? 0) + 1 : 0), 0) : lines.length;
    // what each line starts inside of; only lines that could open something need a look
    const starts = new Array(lines.length);
    let open = null;
    for (let i = 0; i < lines.length; i++) {
      starts[i] = open;
      if (open || lines[i].includes("[")) open = pieces(lines[i], open).open;
    }
    const box = document.createElement("div"), sheet = document.createElement("div");
    box.className = "view"; box.tabIndex = 0; box.setAttribute("role", "region"); box.setAttribute("aria-label", "Source");
    sheet.className = "sheet"; sheet.style.height = lines.length * HEIGHT + 16 + "px";
    box.append(sheet);
    const one = String(numbers).length + 2, gutter = rows ? one * 2 : one;
    let longest = 0;
    for (const l of lines) if (l.length < 400) longest = Math.max(longest, l.length + 3 * (l.match(/^\t*/)[0].length));
    sheet.style.width = "max(100%, " + (longest + gutter + 6) + "ch)";
    // (the line someone went to last, and whether it's still lit up)
    let shown = new Map(), marked = -1, lit = false, fading = 0;

    function draw() {
      const from = Math.max(0, Math.floor(box.scrollTop / HEIGHT) - 12), to = Math.min(lines.length, Math.ceil((box.scrollTop + (box.clientHeight || 800)) / HEIGHT) + 12);
      for (const [i, row] of shown) if (i < from || i >= to) { row.remove(); shown.delete(i); }
      for (let i = from; i < to; i++) {
        if (shown.has(i)) continue;
        const row = document.createElement("div"), number = document.createElement("span");
        row.className = lit && i === marked ? "line at" : "line";
        row.style.top = i * HEIGHT + 8 + "px";
        number.style.width = gutter + 2 + "ch";
        if (rows) {
          const r = rows[i], put = (n) => (n === null ? "" : String(n + 1)).padStart(one);
          number.style.whiteSpace = "pre";
          number.textContent = r ? put(r.was) + put(r.is) : "";
          row.classList.add(!r ? "gap" : r.was === null ? "plus" : r.is === null ? "minus" : "same");
        } else number.textContent = i + 1;
        row.append(number);
        // (a box of its own, so tabs are counted from where the code starts)
        const code = document.createElement("span");
        code.className = "text";
        // (minified scripts can be one line of a megabyte: past this it's plain text)
        if (lines[i].length > 5000) code.append(lines[i].slice(0, 20000));
        else {
          const here = links.get(i);
          let at = 0;
          for (const [kind, piece] of pieces(lines[i], starts[i]).out) {
            const link = here?.get(at);
            at += piece.length;
            if (!kind && !link) { code.append(piece); continue; }
            const span = document.createElement(link ? "a" : "span");
            if (kind) span.className = "t-" + kind;
            if (link) span.href = link.href;
            span.textContent = piece;
            code.append(span);
          }
        }
        row.append(code);
        shown.set(i, row); sheet.append(row);
      }
    }
    function go(line) {
      marked = line; lit = true;
      clearTimeout(fading);
      fading = setTimeout(() => { lit = false; shown.get(marked)?.classList.replace("at", "was-at"); }, 2500);
      shown.forEach((row) => row.remove()); shown = new Map();
      box.scrollTop = Math.max(0, line * HEIGHT - box.clientHeight / 3);
      draw();
    }
    // the next line with "what" in it, "way" is 1 or -1; how many there are
    function find(what, way) {
      what = what.toLowerCase();
      if (!what) { go(-1); return null; }
      const hits = [];
      for (let i = 0; i < lines.length; i++) if (lines[i].toLowerCase().includes(what)) hits.push(i);
      if (!hits.length) { marked = -1; return { at: 0, of: 0 }; }
      let at = way > 0 ? hits.findIndex((h) => h > marked) : hits.findLastIndex((h) => h < marked);
      if (at < 0) at = way > 0 ? 0 : hits.length - 1;
      go(hits[at]);
      return { at: at + 1, of: hits.length };
    }
    // lights up the lines that weren't in "before"
    function flash(before) {
      const had = new Set(before.split("\n"));
      draw();
      for (const [i, row] of shown) if (lines[i].trim() && !had.has(lines[i])) row.classList.add("new");
    }
    box.addEventListener("scroll", draw, { passive: true });
    new ResizeObserver(draw).observe(box);
    return { box, find, flash, go, lines: lines.length };
  }
  return { viewer, pieces };
})();
if (typeof module !== "undefined") module.exports = Luau;
