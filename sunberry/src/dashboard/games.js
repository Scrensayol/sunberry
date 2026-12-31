// Whole games: every script where it sits in the game, who uses what, and what an update changed.
"use strict";
const Games = (() => {
  const SERVICES = ["Workspace", "Players", "ReplicatedFirst", "ReplicatedStorage", "StarterGui", "StarterPack", "StarterPlayer"];
  const KINDS = { LocalScript: ["Runs for the player", "script"], Script: ["Runs on its own", "script"], ModuleScript: ["Loaded by other scripts", "module"], RemoteEvent: ["To or from the server", "remote"], UnreliableRemoteEvent: ["To or from the server", "remote"], RemoteFunction: ["To or from the server", "remote"], BindableEvent: ["Between scripts", "bindable"], BindableFunction: ["Between scripts", "bindable"] };
  const SHAPES = { folder: "M1.5 3.5h4.5l1.5 2h7v7h-13z", script: "M3.5 1.5h6l3 3v10h-9zM5.5 7.5h5M5.5 10.5h5", module: "M8 1.5l5.5 3v7L8 14.5l-5.5-3v-7zM2.5 4.5L8 7.5l5.5-3M8 7.5v7", remote: "M9 1.5L3.5 9H8l-1 5.5L12.5 7H8z", bindable: "M2 8h12M10.5 4.5L14 8l-3.5 3.5M5.5 4.5L2 8l3.5 3.5" };
  const sign = (kind) => { const node = icon(SHAPES[kind]); node.setAttribute("class", "kind k-" + kind); return node; };
  const kindOf = (c) => (Object.hasOwn(KINDS, c) ? KINDS[c][1] : "folder");
  const last = (path) => path.slice(path.lastIndexOf("/") + 1);
  const collator = new Intl.Collator(undefined, { numeric: true });
  const order = (a, b) => collator.compare(a.name, b.name);
  // the first of many, and a button for the next ones: a phone can't show thousands at once
  const some = (items, first, make, more = 200) => {
    const next = (from, count) => {
      const made = items.slice(from, from + count).map(make), left = items.length - from - count;
      if (left > 0) { const button = el("button", { class: "button quiet small further", onclick: () => button.replaceWith(...next(from + count, more)) }, "Show " + whole.format(Math.min(left, more)) + (left > more ? " of " + whole.format(left) : "") + " more"); made.push(button); }
      return made;
    };
    return next(0, first);
  };
  const path = (id, ...more) => ["/dashboard/game", id, ...more].join("/");

  // ---- sending one ----

  const post = async (options, bytes) => unwrap(await send("/api/game", Sealed.request(key, Sealed.join(utf8.encode(new URLSearchParams(options) + "\n"), bytes)), key));
  const wait = (ms) => new Promise((done) => setTimeout(done, ms));
  let going = null; // how far the game that's being decompiled is
  let theirs = null; // the same for one an executor sends

  async function take(files) {
    if (work.busy) return toast("The last file isn't done yet", true);
    work.busy = true;
    let made = null;
    try {
      for (const f of files) {
        try {
          going = { name: f.name, done: 0, total: 0 };
          if (route().page !== "games") go("/dashboard/games"); else render(true);
          await post({}, new Uint8Array(await f.arrayBuffer()));
          for (;;) {
            const { games, working, failed } = await ask("games");
            if (failed) throw new Error(failed);
            if (!working) { made = games.find((g) => g.account === info.me.id); break; }
            going = { name: f.name, ...working };
            status("busy", "Decompiling " + (working.total || ""));
            progress();
            await wait(300);
          }
        } catch (e) {
          if (e instanceof SignedOut) throw e;
          toast(f.name + ": " + e.message, true);
        }
      }
    } catch { going = null; work.busy = false; return signIn("You've been signed out."); }
    going = null; work.busy = false;
    tick();
    if (route().page !== "games") return;
    if (files.length === 1 && made) go(path(made.id)); else render(true);
  }
  const doing = (at) => (at.total ? "Decompiling " + whole.format(at.done) + " of " + plural(at.total, "script") : at.name ? "Sending " + at.name : "Receiving a game" + (at.bytes ? ", " + size(at.bytes) + " so far" : ""));
  function progress() {
    const bar = $("going"), at = going || theirs;
    if (!bar || !at) return;
    bar.firstChild.textContent = doing(at);
    bar.lastChild.firstChild.style.width = (at.total ? (at.done / at.total) * 100 : 0) + "%";
  }
  const coming = ({ working, sending }) => working || (sending === null ? null : { bytes: sending });
  const drawn = (now) => now.games.map((g) => g.id).join() + !!coming(now);
  // games also come in from an executor: the page shows them on its own
  let following = 0;
  async function follow(seen) {
    const turn = ++following;
    for (;;) {
      await wait(theirs ? 400 : 2500);
      if (turn !== following || route().page !== "games" || !info) return;
      if (document.hidden || work.busy) continue;
      let now;
      try { now = await ask("games"); } catch (e) { if (e instanceof SignedOut) return signIn("You've been signed out."); continue; }
      if (turn !== following || route().page !== "games") return;
      if (now.failed) toast(now.failed, true);
      theirs = coming(now);
      if (drawn(now) !== seen) return render(true);
      progress();
    }
  }
  // (one for as long as the page is open, not a new one with every click)
  let ownKey = null;
  async function copyDump() {
    const text = await (await fetch("/dashboard/dump.luau")).text();
    if (info.mode !== "keys") ownKey ??= await ask("newkey", { label: "Saving games" });
    await copy(text.replace("http://localhost:3000", () => location.origin).replace('"sb1_..."', () => '"' + (ownKey || "sb1_...") + '"'));
  }
  // what someone with limits has left
  const left = ({ room, games }) => {
    if (!room) return null;
    const { daily, kept, mb } = room.limits, own = games.filter((g) => g.account === info.me.id);
    const parts = [kept ? own.length + " of " + plural(kept, "game") : null, mb ? size(own.reduce((sum, g) => sum + g.bytes, 0)) + " of " + size(mb * 1e6) : null, daily ? room.today + " of " + whole.format(daily) + " sent today" : null].filter(Boolean);
    return parts.length ? el("p", { class: "note" }, parts.join(", ") + (kept || mb ? ". The oldest go first" : "")) : null;
  };

  // ---- which there are ----

  async function list() {
    const now = await ask("games"), { games } = now, many = several();
    if (now.failed && !work.busy) toast(now.failed, true);
    theirs = work.busy ? null : coming(now);
    follow(drawn(now));
    const versions = (g) => games.filter((o) => o.place === g.place && o.account === g.account && (o.version < g.version || (o.version === g.version && o.id < g.id))).sort((a, b) => b.version - a.version || b.id - a.id);
    const rows = games.map((g) => {
      const before = versions(g)[0];
      return [el("a", { href: path(g.id) }, g.title), ...(many ? [person(g.account, whose({ account: g.account }))] : []), whole.format(g.version), g.saved ? when(g.saved) : "", whole.format(g.scripts), whole.format(g.lines), size(g.bytes),
        el("div", { class: "acts" }, before ? el("a", { href: path(g.id, "changes", before.id) }, "What changed since " + whole.format(before.version)) : null, sure("Remove", () => ask("dropgame", { id: g.id })))];
    });
    const drop = dropTile("Drop a game here", "A .sbgame file. Two versions of a game show what the update changed.", "w8");
    const at = going || theirs, bar = at ? el("section", { class: "card w12", id: "going" }, el("p", null, doing(at)), el("div", { class: "progress" }, el("i"))) : null;
    return [el("div", { class: "head" }, el("h1", null, "Games"), left(now)), el("div", { class: "grid" }, bar,
      games.length ? el("section", { class: "card w12" }, plainTable(["Game", ...(many ? ["Who"] : []), "Version", "Saved", "Scripts", "Lines", "Size", ""], rows)) : null, drop,
      el("section", { class: "card w4" }, el("header", null, el("h2", null, "Save a game")), el("p", { class: "more" }, "Run this script in your executor, in the game. It sends every script here.", info.mode === "keys" ? " Put your key in at the top." : " It has an API key of yours in it, so keep it to yourself."),
        el("div", { style: "margin-top:16px" }, el("button", { class: "button", onclick: async () => { try { await copyDump(); } catch (e) { if (e instanceof SignedOut) return signIn("You've been signed out."); toast(e.message, true); } } }, "Copy script", icon(ICON.copy)))))];
  }

  // ---- one of them ----

  let open = null; // the game that's on the page, so going to another script leaves the tree as it is
  let opening = 0;

  async function page(rest) {
    const id = Number(rest[0]);
    const now = ++opening;
    if (!open || open.id !== id || !open.shell.isConnected) {
      const made = await start(id);
      // (someone went on to another one meanwhile)
      if (now !== opening) return null;
      open = made;
    }
    const mine = open, turn = ++mine.turn;
    let made;
    if (rest[1] === "find") made = await found(mine, decodeURIComponent(rest[2] || ""));
    else if (rest[1] === "changes") made = await changes(mine, Number(rest[2]));
    else if (rest[1]) made = await script(mine, Number(rest[1]), rest[2] ? Number(rest[2]) - 1 : null);
    else made = overview(mine);
    if (turn !== mine.turn || mine !== open) return null;
    mine.panel.replaceChildren(...made.filter(Boolean));
    mine.panel.scrollTop = 0;
    mine.at = /^\d+$/.test(rest[1] || "") ? Number(rest[1]) : null;
    if (!mine.shell.isConnected) return [mine.head, mine.shell];
    arrived_();
    return null;
  }
  // once it's on the page and has a size
  function arrived_() {
    if (!open) return;
    mark(open, open.at);
    open.shown?.();
    open.shown = null;
  }

  async function start(id) {
    const { about, tree, others } = await ask("game", { id });
    const nodes = tree.map(([node, above, cls, name, script, outside, context]) => ({ node, above, cls, name, script, outside, kind: context ? cls + ", RunContext " + context : cls, inside: [] }));
    const tops = [];
    for (const n of nodes) (n.above === null ? tops : nodes[n.above].inside).push(n);
    const rank = (n) => (n.outside ? 99 : (SERVICES.indexOf(n.cls) + 1 || 98));
    tops.sort((a, b) => rank(a) - rank(b) || order(a, b));
    const game = { id, about, nodes, tops, others, turn: 0, by: new Map(nodes.map((n) => [n.node, n])), rows: new Map() };
    const input = el("input", { type: "search", placeholder: "Find in this game", "aria-label": "Find in this game", spellcheck: "false", autocomplete: "off", oninput: () => filter(game, input.value), onkeydown: (k) => { if (k.key === "Enter" && input.value.trim()) { k.preventDefault(); go(path(id, "find", encodeURIComponent(input.value.trim()))); } } });
    game.list = el("div", { class: "branches" });
    game.panel = el("div", { class: "panel" });
    game.shell = el("div", { class: "game" }, el("div", { class: "tree" }, el("div", { class: "look" }, input), game.list), game.panel);
    filter(game, "");
    const versions = others.map(([other, version, saved]) => [String(other), "version " + whole.format(version) + (saved ? ", " + when(saved) : "")]);
    const compare = versions.length ? choose("Compare with", "", [["", "Compare with..."], ...versions], (v) => { if (v) go(path(id, "changes", v)); }) : null;
    const save_ = el("button", { class: "button", onclick: () => folder(game, save_) }, "Save as a folder", icon(ICON.save));
    game.head = el("div", { class: "head" }, el("h1", null, el("a", { href: path(id), class: "plain" }, about.title)), el("span", { class: "note" }, "Version " + whole.format(about.version)), compare, save_);
    return game;
  }

  function branch(game, n, level) {
    const kind = kindOf(n.cls), many = n.inside.length > 0;
    const inner = el("div", { hidden: true });
    let filled = false, shown = 0;
    // (`until`: one that has to be there)
    function fill(count, until) {
      if (!shown) n.inside.sort(order);
      const at = until ? n.inside.indexOf(until) : -1;
      if (until && at < shown) return;
      const to = Math.max(shown + count, at + 1), next = n.inside.slice(shown, to), left = n.inside.length - to;
      inner.querySelector(":scope > .further")?.remove();
      inner.append(...next.map((c) => branch(game, c, level + 1)));
      shown = to;
      if (left > 0) inner.append(el("button", { class: "further", style: "margin-left:" + (level + 1) * 14 + "px", onclick: () => fill(500) }, "Show " + (left > 500 ? "500 of " : "") + whole.format(left) + " more"));
    }
    const turn = many ? el("button", { class: "turner", "aria-label": "Open or close " + n.name, "aria-expanded": "false", onclick: () => toggle_(!!inner.hidden) }, icon("M6 3.5L10.5 8 6 12.5")) : el("span", { class: "turner" });
    function toggle_(on) {
      if (!many) return;
      if (on && !filled) { filled = true; fill(100); }
      inner.hidden = !on; turn.setAttribute("aria-expanded", on);
    }
    const where = n.script ? path(game.id, n.node) : kind === "folder" ? null : path(game.id, "find", encodeURIComponent(full(game, n)));
    const label = where ? el("a", { href: where, title: n.kind }, sign(kind), n.name) : el("button", { title: n.cls, onclick: () => toggle_(!!inner.hidden) }, sign("folder"), n.name);
    const row = el("div", { class: "branch", style: "padding-left:" + level * 14 + "px" }, turn, label);
    game.rows.set(n.node, { row, open: toggle_, reach: (c) => fill(0, c) });
    if (level === 0 && game.tops.length < 2) toggle_(true);
    return el("div", null, row, inner);
  }
  const full = (game, n) => { const names = []; for (let at = n; at; at = at.above === null ? null : game.nodes[at.above]) names.unshift(at.name); return names.join("/"); };

  function filter(game, what) {
    what = what.trim().toLowerCase();
    if (!what) { game.rows.clear(); game.list.replaceChildren(...game.tops.map((n) => branch(game, n, 0))); if (game.at !== undefined) mark(game, game.at); return; }
    const hits = game.nodes.filter((n) => kindOf(n.cls) !== "folder" && n.name.toLowerCase().includes(what)), first = hits.slice(0, 200);
    game.list.replaceChildren(el("a", { class: "all", href: path(game.id, "find", encodeURIComponent(what)) }, "Search the code for “" + what + "”"),
      ...first.map((n) => el("div", { class: "branch flat" }, el("a", { href: n.script ? path(game.id, n.node) : path(game.id, "find", encodeURIComponent(full(game, n))), title: full(game, n) }, sign(kindOf(n.cls)), n.name, el("small", null, full(game, n).split("/").slice(-2, -1)[0] || "")))),
      hits.length > first.length ? el("p", { class: "more" }, "and " + plural(hits.length - first.length, "more", "more")) : "");
  }
  // shows where the open script is in the tree
  function mark(game, node) {
    game.at = node;
    game.list.querySelector("[aria-current]")?.removeAttribute("aria-current");
    const n = game.by.get(node);
    if (!n || !game.rows.size) return;
    const way = [];
    for (let at = n; at; at = at.above === null ? null : game.nodes[at.above]) way.unshift(at);
    way.slice(0, -1).forEach((at, i) => { const above = game.rows.get(at.node); above?.open(true); above?.reach(way[i + 1]); });
    const row = game.rows.get(node)?.row;
    if (!row) return;
    row.setAttribute("aria-current", "true");
    const box = game.list, top = row.getBoundingClientRect().top - box.getBoundingClientRect().top;
    if (top < 0 || top > box.clientHeight - 32) box.scrollTop += top - box.clientHeight / 3;
  }

  function overview(game) {
    const a = game.about, count = (kind) => game.nodes.filter((n) => kindOf(n.cls) === kind).length;
    const facts = [["Scripts", whole.format(a.scripts)], ["Lines", whole.format(a.lines)], ["Remotes", whole.format(count("remote"))], ["Requires followed", whole.format(a.found) + " of " + whole.format(a.requires)]];
    if (a.old) facts.push(["May not be exact", plural(a.old, "script")]);
    if (a.refused) facts.push(["Refused", plural(a.refused, "script")]);
    const remotes = game.nodes.filter((n) => kindOf(n.cls) === "remote").slice(0, 400);
    return [el("dl", { class: "facts" }, facts.map(([k, v]) => el("div", null, el("dt", null, k), el("dd", null, v)))),
      remotes.length ? el("section", { class: "card" }, el("header", null, el("h2", null, "Remotes")), el("ul", { class: "remotes" }, remotes.map((n) => el("li", null, el("a", { href: path(game.id, "find", encodeURIComponent(full(game, n))), title: full(game, n) }, sign("remote"), n.name))))) : null];
  }

  async function script(game, node, line) {
    const s = await ask("gamescript", { id: game.id, node });
    const file = last(s.path).replace(/[^\w.-]+/g, "_").slice(0, 80) + ".luau";
    const follow = (to) => (to.find ? path(game.id, "find", encodeURIComponent(to.find)) : path(game.id, to.node, ...(to.line === undefined || to.line === null ? [] : [to.line + 1])));
    const view = Luau.viewer(s.text, { links: s.links.map(([l, from, length, to]) => ({ line: l, from, length, href: follow(to) })) });
    const text = el("span", { role: "status" });
    const input = el("input", { type: "search", placeholder: "Find in this script", "aria-label": "Find in this script", id: "find", spellcheck: "false", onkeydown: (k) => {
      if (k.key !== "Enter") return;
      k.preventDefault();
      const hit = view.find(input.value, k.shiftKey ? -1 : 1);
      text.textContent = !hit ? "" : hit.of ? hit.at + " of " + plural(hit.of, "line") : "Not in here";
    } });
    if (line !== null) game.shown = () => view.go(line);
    const used = s.used.length ? el("details", { class: "used" }, el("summary", null, "Loaded by " + plural(s.used.length, "script")), el("ul", null, s.used.map(([n, l, p]) => el("li", null, el("a", { href: path(game.id, n, l + 1) }, p))))) : null;
    const copies = s.copies.length ? el("details", { class: "used" }, el("summary", null, "Also in " + plural(s.copies.length, "other place")), el("ul", null, s.copies.map((p) => el("li", null, p)))) : null;
    return [el("div", { class: "code" }, el("div", { class: "bar" }, el("span", { class: "where" }, s.path), el("span", { class: "state", title: OUTCOMES[s.outcome].about }, el("i", { style: "background:" + OUTCOMES[s.outcome].color }), OUTCOMES[s.outcome].name), el("span", null, plural(view.lines, "line")), el("span", null, s.context ? s.class + ", RunContext " + s.context : s.class),
      el("div", { class: "find" }, text, input, el("button", { class: "tool", "aria-label": "Copy", title: "Copy", onclick: () => copy(s.text) }, icon(ICON.copy)), el("button", { class: "tool", "aria-label": "Save", title: "Save", onclick: () => save(file, s.text) }, icon(ICON.save)))), doesBox(s.does, (l) => el("a", { href: path(game.id, node, l + 1) }, ":" + (l + 1)), (what, n, name) => (what === "loads" ? path(game.id, n) : path(game.id, "find", encodeURIComponent(name)))), used, copies, view.box)];
  }

  // a line of code, coloured
  const coloured = (text) => el("code", { class: "one" }, Luau.pieces(text, null).out.map(([kind, piece]) => (kind ? el("span", { class: "t-" + kind }, piece) : piece)));

  async function found(game, what) {
    const groups = await ask("gamefind", { id: game.id, what });
    const row = ([node, line, , where, text]) => el("a", { class: "hit", href: path(game.id, node, line + 1) }, el("span", null, last(where), el("small", null, ":" + (line + 1))), coloured(text));
    const cards = some(groups, 20, (g) => {
      const by = new Map();
      for (const h of g.hits) { const how = g.title ? h[2] : ""; if (!by.has(how)) by.set(how, []); by.get(how).push(h); }
      const title = g.title ? [g.class ? sign(kindOf(g.class)) : sign("module"), g.node !== null ? el("a", { href: path(game.id, g.node) }, g.title) : g.title] : ["Lines that say it"];
      return el("section", { class: "card" }, el("header", null, el("h2", { class: "titled" }, title)), g.hits.length || !g.count ? null : el("p", { class: "more" }, plural(g.count, "place")), g.hits.length ? [...by].map(([how, hits]) => [how ? el("h3", null, how[0].toUpperCase() + how.slice(1)) : null, some(hits, 20, row, 100)]).flat(2).filter(Boolean) : g.count ? null : el("p", { class: "more" }, "Nothing here uses it by its path."), g.hits.length && g.count > g.hits.length ? el("p", { class: "more" }, "and " + plural(g.count - g.hits.length, "more", "more")) : null);
    }, 40);
    return [el("h2", { class: "title" }, "“" + what + "”"), ...(cards.length ? cards : [el("div", { class: "card", style: "min-height:260px" }, el("p", { class: "empty" }, "Nothing in this game says that."))])];
  }

  // ---- what an update changed ----

  async function changes(game, old) {
    game.panel.replaceChildren(el("p", { class: "empty" }, "Comparing the two..."));
    const c = await ask("gamechanges", { old, new: game.id });
    const files = (title, id, items, kind) => items.length ? el("section", { class: "card" }, el("header", null, el("h2", null, title, " ", el("span", { class: "tag" }, whole.format(items.length)))), el("ul", { class: "paths" }, some(items, 100, ([node, where, cls]) => el("li", null, el("a", { href: kind === "remote" ? path(id, "find", encodeURIComponent(where)) : path(id, node) }, sign(kindOf(cls)), where))))) : null;
    const names = (title, list) => list.length ? el("p", { class: "names" }, el("b", null, title), list.slice(0, 30).map((n) => el("code", null, n)), list.length > 30 ? "and " + (list.length - 30) + " more" : null) : null;
    const one = (s) => {
      const box = el("details", { class: "change", ontoggle: async () => {
        if (!box.open || box.dataset.asked) return;
        box.dataset.asked = 1;
        if (box.childElementCount < 2) box.append(el("div", { class: "about" }, s.from ? el("p", { class: "more" }, "Was " + s.from) : null, names("New", s.new), names("Gone", s.gone), names("Changed", s.changed), el("a", { href: path(game.id, s.node) }, "Open the script")));
        try {
          const hunks = await ask("gamediff", { old, new: game.id, node: s.node });
          const rows = [];
          hunks.forEach((hunk, i) => { if (i) rows.push(null); rows.push(...hunk); });
          const view = Luau.viewer(rows.map((r) => (r ? r[2] : "")).join("\n") + "\n", { rows: rows.map((r) => (r ? { was: r[0], is: r[1] } : null)) });
          view.box.style.height = Math.min(rows.length * 20 + 24, 560) + "px";
          box.append(view.box);
        } catch (e) { if (e instanceof SignedOut) return signIn("You've been signed out."); delete box.dataset.asked; box.open = false; toast(e.message, true); }
      } }, el("summary", null, el("span", { class: "where" }, s.path), el("span", { class: "more-lines" }, "+" + whole.format(s.more)), el("span", { class: "less-lines" }, "−" + whole.format(s.less))));
      return box;
    };
    const moved = c.moved.length ? el("section", { class: "card" }, el("header", null, el("h2", null, "Moved scripts ", el("span", { class: "tag" }, whole.format(c.moved.length)))), el("ul", { class: "paths" }, some(c.moved, 100, ([node, to, from]) => el("li", null, el("a", { href: path(game.id, node) }, to), el("small", null, "was " + from))))) : null;
    const parts = [files("New remotes", game.id, c.new_remotes, "remote"), files("Gone remotes", old, c.gone_remotes, "remote"), files("New scripts", game.id, c.added), files("Gone scripts", old, c.gone), moved,
      c.changed.length ? el("section", { class: "card" }, el("header", null, el("h2", null, "Changed scripts ", el("span", { class: "tag" }, whole.format(c.changed.length)))), some(c.changed, 100, one)) : null].filter(Boolean);
    return [el("h2", { class: "title" }, "Version " + whole.format(c.old.version) + " to " + whole.format(c.new.version)), ...(parts.length ? parts : [el("div", { class: "card", style: "min-height:260px" }, el("p", { class: "empty" }, "Nothing changed that a player's side of the game can see."))]),
      c.same ? el("p", { class: "note" }, plural(c.same, "script was", "scripts were") + " compiled differently and still " + (c.same === 1 ? "does" : "do") + " the same.") : null];
  }

  // ---- as a folder ----

  const CRC = Uint32Array.from({ length: 256 }, (_, n) => { for (let i = 0; i < 8; i++) n = n & 1 ? 0xedb88320 ^ (n >>> 1) : n >>> 1; return n >>> 0; });
  // a .zip without squeezing anything
  function zip(files) {
    const parts = [], ends = [];
    let at = 0, listed = 0;
    for (const [name, text] of files) {
      const path_ = utf8.encode(name), data = utf8.encode(text);
      let crc = 0xffffffff;
      for (const b of data) crc = CRC[(crc ^ b) & 255] ^ (crc >>> 8);
      crc = (crc ^ 0xffffffff) >>> 0;
      const both = (view, from) => { view.setUint16(from, 20, true); view.setUint16(from + 2, 0x800, true); view.setUint16(from + 8, 0x21, true); view.setUint32(from + 10, crc, true); view.setUint32(from + 14, data.length, true); view.setUint32(from + 18, data.length, true); view.setUint16(from + 22, path_.length, true); };
      const head = new DataView(new ArrayBuffer(30)), end = new DataView(new ArrayBuffer(46));
      head.setUint32(0, 0x04034b50, true); both(head, 4);
      end.setUint32(0, 0x02014b50, true); end.setUint16(4, 20, true); both(end, 6); end.setUint32(42, at, true);
      parts.push(head.buffer, path_, data); ends.push(end.buffer, path_);
      at += 30 + path_.length + data.length; listed += 46 + path_.length;
    }
    const close = new DataView(new ArrayBuffer(22));
    close.setUint32(0, 0x06054b50, true); close.setUint16(8, files.length, true); close.setUint16(10, files.length, true); close.setUint32(12, listed, true); close.setUint32(16, at, true);
    return new Blob([...parts, ...ends, close.buffer], { type: "application/zip" });
  }
  async function folder(game, button) {
    button.disabled = true;
    try {
      const files = await ask("gamefiles", { id: game.id }), name = (game.about.title.replace(/[^\p{L}\p{N}]+/gu, " ").trim().slice(0, 60) || "game") + " " + game.about.version;
      if (files.length > 65000) throw new Error("That's more files than a .zip can have. `sunberry game` in the terminal can write it.");
      save(name + ".zip", zip(files.map(([p, t]) => [name + "/" + p, t])), "application/zip");
    } catch (e) { if (e instanceof SignedOut) return signIn("You've been signed out."); toast(e.message, true); }
    button.disabled = false;
  }

  return { list, page, take, arrived: arrived_, forget: () => { open = null; going = null; theirs = null; ownKey = null; following++; opening++; }, title: () => (open ? open.about.title : "Game") };
})();
