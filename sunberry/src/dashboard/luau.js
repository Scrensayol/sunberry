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

  function viewer(text) {
    const lines = text.replace(/\r\n?/g, "\n").split("\n");
    if (lines.length > 1 && lines[lines.length - 1] === "") lines.pop();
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
    const gutter = String(lines.length).length + 2;
    let longest = 0;
    for (const l of lines) if (l.length < 400) longest = Math.max(longest, l.length + 3 * (l.match(/^\t*/)[0].length));
    sheet.style.width = "max(100%, " + (longest + gutter + 6) + "ch)";
    let shown = new Map(), marked = -1;

    function draw() {
      const from = Math.max(0, Math.floor(box.scrollTop / HEIGHT) - 12), to = Math.min(lines.length, Math.ceil((box.scrollTop + (box.clientHeight || 800)) / HEIGHT) + 12);
      for (const [i, row] of shown) if (i < from || i >= to) { row.remove(); shown.delete(i); }
      for (let i = from; i < to; i++) {
        if (shown.has(i)) continue;
        const row = document.createElement("div"), number = document.createElement("span");
        row.className = i === marked ? "line at" : "line";
        row.style.top = i * HEIGHT + 8 + "px";
        number.style.width = gutter + 2 + "ch";
        number.textContent = i + 1;
        row.append(number);
        // (a box of its own, so tabs are counted from where the code starts)
        const code = document.createElement("span");
        code.className = "text";
        // (minified scripts can be one line of a megabyte: past this it's plain text)
        if (lines[i].length > 5000) code.append(lines[i].slice(0, 20000));
        else for (const [kind, piece] of pieces(lines[i], starts[i]).out) {
          if (!kind) { code.append(piece); continue; }
          const span = document.createElement("span");
          span.className = "t-" + kind; span.textContent = piece;
          code.append(span);
        }
        row.append(code);
        shown.set(i, row); sheet.append(row);
      }
    }
    function go(line) {
      marked = line;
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
    return { box, find, flash, lines: lines.length };
  }
  return { viewer, pieces };
})();
if (typeof module !== "undefined") module.exports = Luau;
