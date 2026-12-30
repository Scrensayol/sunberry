// What an update of a game changed. Names are only what sunberry (or Roblox's compiler) made of
// them and can come out differently for the same code, so the new version's variables are matched
// with the old one's first, and get their names.

use std::{
    collections::{BTreeSet, HashMap, HashSet},
    fmt::Write,
    hash::{BuildHasher, RandomState},
};

use super::{Game, Id, Script, each, source::Source};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    /// line numbers from 0, in the old and the new text
    Same(usize, usize),
    Gone(usize),
    New(usize),
}

pub struct Changed {
    pub old: Id,
    pub new: Id,
    /// the new text, with the old names where the variable is the same
    pub text: String,
    pub lines: Vec<Line>,
    pub functions: Functions,
}

#[derive(Debug, Default, PartialEq)]
pub struct Functions {
    pub new: BTreeSet<String>,
    pub gone: BTreeSet<String>,
    pub changed: BTreeSet<String>,
}

#[derive(Default)]
pub struct Changes {
    pub new: Vec<Id>,
    pub gone: Vec<Id>,
    /// (from, to), with the same code
    pub moved: Vec<(Id, Id)>,
    pub changed: Vec<Changed>,
    /// compiled again, but they do the same as before
    pub same: usize,
    pub new_remotes: Vec<Id>,
    pub gone_remotes: Vec<Id>,
}

/// Which lines are the same in both, by their keys
pub fn diff(a: &[u64], b: &[u64]) -> Vec<Line> {
    let mut out = Vec::with_capacity(a.len().max(b.len()));
    between(a, b, 0, 0, &mut out);
    out
}

// (`x` and `y`: which lines a and b start at)
fn between(mut a: &[u64], mut b: &[u64], mut x: usize, mut y: usize, out: &mut Vec<Line>) {
    let start = a.iter().zip(b).take_while(|(a, b)| a == b).count();
    out.extend((0..start).map(|i| Line::Same(x + i, y + i)));
    (a, b, x, y) = (&a[start..], &b[start..], x + start, y + start);
    let end = a.iter().rev().zip(b.iter().rev()).take_while(|(a, b)| a == b).count();
    let tail = (x + a.len() - end, y + b.len() - end);
    (a, b) = (&a[..a.len() - end], &b[..b.len() - end]);
    let anchors = if a.is_empty() || b.is_empty() { Vec::new() } else { anchors(a, b) };
    if !anchors.is_empty() {
        let (mut i, mut j) = (0, 0);
        for (p, q) in anchors {
            between(&a[i..p], &b[j..q], x + i, y + j, out);
            out.push(Line::Same(x + p, y + q));
            (i, j) = (p + 1, q + 1);
        }
        between(&a[i..], &b[j..], x + i, y + j, out);
    } else if a.len().min(b.len()) > 1 && a.len().saturating_mul(b.len()) > 4_000_000 {
        // too much to compare every line with every other: in two halves, cut where the most is the
        // same (when that's too much as well, in the middle)
        let half = a.len() / 2;
        let cut = if a.len().saturating_mul(b.len()) > 100_000_000 {
            (b.len() as u64 * half as u64 / a.len() as u64) as usize
        } else {
            let (up, down) = (shared(&a[..half], b, false), shared(&a[half..], b, true));
            (0..=b.len()).max_by_key(|&j| (up[j] + down[b.len() - j], std::cmp::Reverse(j))).unwrap()
        };
        between(&a[..half], &b[..cut], x, y, out);
        between(&a[half..], &b[cut..], x + half, y + cut, out);
    } else if a.is_empty() || b.is_empty() || a.len().saturating_mul(b.len()) > 4_000_000 {
        out.extend((0..a.len()).map(|i| Line::Gone(x + i)));
        out.extend((0..b.len()).map(|j| Line::New(y + j)));
    } else {
        // the longest list of lines they share
        let wide = b.len() + 1;
        let mut long = vec![0u32; (a.len() + 1) * wide];
        for i in (0..a.len()).rev() {
            for j in (0..b.len()).rev() {
                long[i * wide + j] = if a[i] == b[j] { long[(i + 1) * wide + j + 1] + 1 } else { long[(i + 1) * wide + j].max(long[i * wide + j + 1]) };
            }
        }
        let (mut i, mut j) = (0, 0);
        while i < a.len() || j < b.len() {
            if i < a.len() && j < b.len() && a[i] == b[j] {
                out.push(Line::Same(x + i, y + j));
                (i, j) = (i + 1, j + 1);
            } else if i < a.len() && (j == b.len() || long[(i + 1) * wide + j] >= long[i * wide + j + 1]) {
                out.push(Line::Gone(x + i));
                i += 1;
            } else {
                out.push(Line::New(y + j));
                j += 1;
            }
        }
    }
    out.extend((0..end).map(|i| Line::Same(tail.0 + i, tail.1 + i)));
}

// how many lines a shares with the first j of b, for every j (`back`: with the last j, from the end)
fn shared(a: &[u64], b: &[u64], back: bool) -> Vec<u32> {
    let of = |s: &[u64], i: usize| if back { s[s.len() - 1 - i] } else { s[i] };
    let mut row = vec![0u32; b.len() + 1];
    for i in 0..a.len() {
        let line = of(a, i);
        let mut corner = 0;
        for j in 0..b.len() {
            let above = row[j + 1];
            row[j + 1] = if line == of(b, j) { corner + 1 } else { above.max(row[j]) };
            corner = above;
        }
    }
    row
}

// Lines there's only one of on both sides, as many as go in the same order
fn anchors(a: &[u64], b: &[u64]) -> Vec<(usize, usize)> {
    let mut seen = HashMap::<u64, (usize, usize, usize, usize)>::new();
    for (i, k) in a.iter().enumerate() {
        let s = seen.entry(*k).or_default();
        (s.0, s.1) = (s.0 + 1, i);
    }
    for (j, k) in b.iter().enumerate() {
        if let Some(s) = seen.get_mut(k) {
            (s.2, s.3) = (s.2 + 1, j);
        }
    }
    let mut pairs = seen.values().filter(|s| s.0 == 1 && s.2 == 1).map(|s| (s.1, s.3)).collect::<Vec<_>>();
    pairs.sort_unstable();
    // the longest run of them that goes up in b too
    let mut ends = Vec::<usize>::new();
    let mut before = vec![usize::MAX; pairs.len()];
    for (n, p) in pairs.iter().enumerate() {
        let at = ends.partition_point(|&e| pairs[e].1 < p.1);
        if at > 0 {
            before[n] = ends[at - 1];
        }
        if at == ends.len() { ends.push(n) } else { ends[at] = n }
    }
    let mut out = Vec::new();
    let mut at = ends.last().copied().unwrap_or(usize::MAX);
    while at != usize::MAX {
        out.push(pairs[at]);
        at = before[at];
    }
    out.reverse();
    out
}

struct Read<'a> {
    text: &'a str,
    lines: Vec<&'a str>,
    source: &'a Source,
    // the tokens that start on each line
    tokens: Vec<std::ops::Range<usize>>,
}

impl<'a> Read<'a> {
    fn new(text: &'a str, source: &'a Source) -> Read<'a> {
        let lines = text.lines().collect::<Vec<_>>();
        let mut tokens = Vec::with_capacity(lines.len());
        let mut at = 0;
        for line in 0..lines.len() {
            let from = at;
            at += source.tokens[at..].iter().take_while(|t| t.line == line).count();
            tokens.push(from..at);
        }
        Read { text, lines, source, tokens }
    }

    // what each line says, with the variables as `name` has them
    fn keys(&self, hash: &RandomState, name: impl Fn(usize) -> (u8, usize)) -> Vec<u64> {
        let key = |(line, tokens): (&&str, &std::ops::Range<usize>)| {
            if tokens.is_empty() {
                return hash.hash_one(line.trim());
            }
            let token = |i: usize| match self.source.names[i] {
                Some(var) => (name(var), ""),
                None => ((0, 0), &self.text[self.source.tokens[i].from..self.source.tokens[i].to]),
            };
            hash.hash_one(tokens.clone().map(token).collect::<Vec<_>>())
        };
        self.lines.iter().zip(&self.tokens).map(key).collect()
    }
}

// for each of b's variables, which of a's it is: by how often they're in the same places, and with
// what's in the place that declares it before everything else
fn same_variables(a: &Read, b: &Read, hash: &RandomState) -> [Vec<Option<usize>>; 2] {
    let any = |_| (1, 0);
    let mut votes = HashMap::<(usize, usize), usize>::new();
    let mut declared = HashSet::new();
    let first = |r: &Read| {
        let mut out = vec![usize::MAX; r.source.variables.len()];
        r.source.names.iter().enumerate().rev().for_each(|(i, var)| var.iter().for_each(|&v| out[v] = i));
        out
    };
    let (first_a, first_b) = (first(a), first(b));
    for line in diff(&a.keys(hash, any), &b.keys(hash, any)) {
        if let Line::Same(i, j) = line {
            for (s, t) in a.tokens[i].clone().zip(b.tokens[j].clone()) {
                if let (Some(old), Some(new)) = (a.source.names[s], b.source.names[t]) {
                    *votes.entry((old, new)).or_default() += 1;
                    if first_a[old] == s && first_b[new] == t {
                        declared.insert((old, new));
                    }
                }
            }
        }
    }
    let mut votes = votes.into_iter().collect::<Vec<_>>();
    [true, false].map(|by_place| {
        votes.sort_unstable_by_key(|&(pair, n)| (by_place && !declared.contains(&pair), std::cmp::Reverse(n), pair));
        let mut out = vec![None; b.source.variables.len()];
        let mut taken = HashSet::new();
        for &((old, new), _) in &votes {
            if out[new].is_none() && taken.insert(old) {
                out[new] = Some(old);
            }
        }
        out
    })
}

fn compare(old: &Script, new: &Script, hash: &RandomState) -> (Vec<Line>, Vec<Option<usize>>) {
    let (a, b) = (Read::new(&old.text, &old.source), Read::new(&new.text, &new.source));
    let keys = a.keys(hash, |v| (2, v));
    let with = |same: Vec<Option<usize>>| (diff(&keys, &b.keys(hash, |v| same[v].map_or((3, v), |v| (2, v)))), same);
    let [one, other] = same_variables(&a, &b, hash).map(with);
    let differ = |of: &(Vec<Line>, _)| of.0.iter().filter(|l| !matches!(l, Line::Same(..))).count();
    if differ(&other) < differ(&one) { other } else { one }
}

// the names b's variables should get: those a's have
fn names(old: &Script, new: &Script, same: &[Option<usize>]) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let mut unclear = HashSet::new();
    for (var, from) in new.source.variables.iter().zip(same) {
        let name = from.map_or(&var.name, |f| &old.source.variables[f].name);
        if out.insert(&var.name, name).is_some_and(|other| other != name) {
            unclear.insert(&var.name);
        }
    }
    out.into_iter().filter(|(from, to)| from != to && !unclear.contains(from) && *from != "_" && *to != "_").map(|(from, to)| (from.clone(), to.clone())).collect()
}

// a function's name, without what it's in when that only has a number: `v12.move` is `move`
fn called(name: &str) -> Option<String> {
    let numbered = |part: &str| part.strip_prefix('v').is_some_and(|n| n.starts_with(|c: char| c.is_ascii_digit()));
    let name = match name.split_once(['.', ':']) {
        Some((table, rest)) if numbered(table) => rest,
        _ => name,
    };
    (!name.is_empty() && !numbered(name)).then(|| name.into())
}

fn functions(old: &Script, new: &Script, lines: &[Line]) -> Functions {
    let all = |s: &Script| s.source.functions.iter().filter_map(|f| called(&f.name)).collect::<BTreeSet<_>>();
    let (before, after) = (all(old), all(new));
    let mut out = Functions { new: after.difference(&before).cloned().collect(), gone: before.difference(&after).cloned().collect(), ..Default::default() };
    for line in lines {
        let function = match *line {
            Line::Gone(i) => old.source.around(i),
            Line::New(j) => new.source.around(j),
            Line::Same(..) => None,
        };
        out.changed.extend(function.and_then(|f| called(&f.name)).filter(|n| before.contains(n) && after.contains(n)));
    }
    out
}

/// None when the two do the same. `again`: decompiles the new one with other names
fn changed(old: &Script, new: &Script, hash: &RandomState, again: impl FnOnce(HashMap<String, String>) -> Script) -> Option<(String, Vec<Line>, Functions)> {
    let differs = |lines: &[Line]| lines.iter().any(|l| !matches!(l, Line::Same(..)));
    if old.text == new.text {
        return None;
    }
    let (lines, same) = compare(old, new, hash);
    if !differs(&lines) {
        return None;
    }
    let names = names(old, new, &same);
    if !names.is_empty() {
        // (shorter or longer names also wrap lines elsewhere)
        let renamed = again(names);
        if renamed.outcome == new.outcome {
            let (lines, _) = compare(old, &renamed, hash);
            if !differs(&lines) {
                return None;
            }
            let functions = functions(old, &renamed, &lines);
            return Some((renamed.text, lines, functions));
        }
    }
    let functions = functions(old, new, &lines);
    Some((new.text.clone(), lines, functions))
}

/// `again`: decompiles one of the new game's scripts (which code it is) with other names
pub fn changes(old: &Game, before: &[Script], new: &Game, after: &[Script], again: impl Fn(usize, HashMap<String, String>) -> Script + Sync) -> Changes {
    let hash = RandomState::new();
    let mut out = Changes::default();
    let code = |game: &Game, id: Id| game.nodes[id].code.unwrap();
    let bytes = |game: &Game| game.codes.iter().map(|c| hash.hash_one(c)).collect::<Vec<_>>();
    let (old_bytes, new_bytes) = (bytes(old), bytes(new));

    // by where they are; of several in one place the ones with the same code first
    let places = |game: &Game| {
        let mut out = HashMap::<(String, String), Vec<Id>>::new();
        for id in game.scripts().0 {
            out.entry((game.path(id), game.nodes[id].class.clone())).or_default().push(id);
        }
        out
    };
    let (mut old_places, new_places) = (places(old), places(new));
    let mut pairs = Vec::new();
    for (place, ids) in new_places {
        let mut from = old_places.remove(&place).unwrap_or_default();
        let mut left = Vec::new();
        for id in ids {
            match from.iter().position(|&o| old_bytes[code(old, o)] == new_bytes[code(new, id)]) {
                Some(at) => {
                    from.remove(at);
                }
                None => left.push(id),
            }
        }
        let both = left.len().min(from.len());
        pairs.extend(from.drain(..both).zip(left.drain(..both)));
        out.new.extend(left);
        out.gone.extend(from);
    }
    out.gone.extend(old_places.into_values().flatten());
    out.gone.sort_unstable();
    out.new.sort_unstable();

    // of a script that's in the world many times only one was looked at, and that can be another
    // one now: those that were there already aren't new
    let copies = |game: &Game, bytes: &[u64]| game.scripts().1.keys().map(|&i| (game.path(i), game.nodes[i].class.clone(), bytes[code(game, i)])).collect::<HashSet<_>>();
    let (had, has) = (copies(old, &old_bytes), copies(new, &new_bytes));
    out.new.retain(|&id| !had.contains(&(new.path(id), new.nodes[id].class.clone(), new_bytes[code(new, id)])));
    out.gone.retain(|&id| !has.contains(&(old.path(id), old.nodes[id].class.clone(), old_bytes[code(old, id)])));
    // the same code somewhere else: moved, the ones that kept their name first
    for by_name in [true, false] {
        let key = |game: &Game, id: Id, bytes: u64| (bytes, game.nodes[id].class.clone(), by_name.then(|| game.nodes[id].name.clone()));
        let mut gone = HashMap::<_, Vec<Id>>::new();
        for &id in out.gone.iter().rev() {
            gone.entry(key(old, id, old_bytes[code(old, id)])).or_default().push(id);
        }
        let moved = &mut out.moved;
        out.new.retain(|&id| match gone.get_mut(&key(new, id, new_bytes[code(new, id)])).and_then(Vec::pop) {
            Some(from) => {
                moved.push((from, id));
                false
            }
            None => true,
        });
        let left = gone.into_values().flatten().collect::<HashSet<_>>();
        out.gone.retain(|id| left.contains(id));
    }
    out.moved.sort_unstable_by_key(|m| m.1);
    // the only one of its name on both sides, and mostly the same: moved and changed
    let only = |game: &Game, ids: &[Id]| {
        let mut names = HashMap::<String, Vec<Id>>::new();
        ids.iter().for_each(|&id| names.entry(game.nodes[id].name.clone()).or_default().push(id));
        names.into_iter().filter(|n| n.1.len() == 1).map(|(n, ids)| (n, ids[0])).collect::<HashMap<_, _>>()
    };
    let (lost, found) = (only(old, &out.gone), only(new, &out.new));
    for (name, &to) in &found {
        let Some(&from) = lost.get(name) else { continue };
        let (a, b) = (&before[code(old, from)], &after[code(new, to)]);
        let lines = compare(a, b, &hash).0;
        let same = lines.iter().filter(|l| matches!(l, Line::Same(..))).count();
        if old.nodes[from].class == new.nodes[to].class && same * 2 > lines.len() {
            pairs.push((from, to));
        }
    }
    let paired = pairs.iter().copied().unzip::<_, _, HashSet<_>, HashSet<_>>();
    out.gone.retain(|id| !paired.0.contains(id));
    out.new.retain(|id| !paired.1.contains(id));

    pairs.sort_unstable_by_key(|p| p.1);
    let compared = each(pairs.len(), |i| {
        let (from, to) = pairs[i];
        changed(&before[code(old, from)], &after[code(new, to)], &hash, |names| again(code(new, to), names))
    });
    for ((old, new), done) in pairs.into_iter().zip(compared) {
        match done {
            Some((text, lines, functions)) => out.changed.push(Changed { old, new, text, lines, functions }),
            None => out.same += 1,
        }
    }

    let remotes = |game: &Game| {
        let mut out = HashMap::<(String, String), Vec<Id>>::new();
        for i in (0..game.nodes.len()).filter(|&i| game.nodes[i].is_remote()) {
            out.entry((game.path(i), game.nodes[i].class.clone())).or_default().push(i);
        }
        out
    };
    let (a, b) = (remotes(old), remotes(new));
    // (of several in one place, the ones there are more of)
    let more = |of: &HashMap<_, Vec<Id>>, than: &HashMap<_, Vec<Id>>| of.iter().flat_map(|(k, ids)| ids.iter().skip(than.get(k).map_or(0, Vec::len)).copied()).collect::<Vec<_>>();
    out.new_remotes = more(&b, &a);
    out.gone_remotes = more(&a, &b);
    out.new_remotes.sort_unstable();
    out.gone_remotes.sort_unstable();
    out
}

/// The parts of a diff to show: changed lines with a few around them
pub fn hunks(lines: &[Line], around: usize) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::<std::ops::Range<usize>>::new();
    for (i, line) in lines.iter().enumerate() {
        if matches!(line, Line::Same(..)) {
            continue;
        }
        let (from, to) = (i.saturating_sub(around), (i + around + 1).min(lines.len()));
        match out.last_mut() {
            Some(last) if from <= last.end => last.end = to,
            _ => out.push(from..to),
        }
    }
    out
}

// (a name with spaces ends at a tab, one with quotes or backslashes in it goes in quotes)
fn file(name: &str) -> String {
    if name.contains(['"', '\\']) {
        format!("\"{}\"", name.replace('\\', "\\\\").replace('"', "\\\""))
    } else if name.contains(' ') {
        format!("{name}\t")
    } else {
        name.into()
    }
}

/// One file's part of a .diff. Lines that only have other names are as the old one has them
pub fn patch(from: &str, to: &str, old: &str, new: &str, lines: &[Line]) -> String {
    let (a, b) = (old.lines().collect::<Vec<_>>(), new.lines().collect::<Vec<_>>());
    let mut out = format!("--- {}\n+++ {}\n", file(from), file(to));
    // (only a file's last line can be without its end)
    let open = |text: &str, line: usize, count: usize| line + 1 == count && !text.ends_with('\n');
    // ends differently: gone and new
    let lines = &lines.iter().flat_map(|l| match *l {
        Line::Same(i, j) if open(old, i, a.len()) != open(new, j, b.len()) => vec![Line::Gone(i), Line::New(j)],
        l => vec![l],
    }).collect::<Vec<_>>()[..];
    for hunk in hunks(lines, 3) {
        let side = |of: fn(&Line) -> Option<usize>| {
            let count = lines[hunk.clone()].iter().filter_map(of).count();
            // (how many lines came before it)
            let before = lines[..hunk.start].iter().filter_map(of).count();
            (if count == 0 { before } else { before + 1 }, count)
        };
        let (i, n) = side(|l| if let Line::Same(i, _) | Line::Gone(i) = l { Some(*i) } else { None });
        let (j, m) = side(|l| if let Line::Same(_, j) | Line::New(j) = l { Some(*j) } else { None });
        let _ = writeln!(out, "@@ -{i},{n} +{j},{m} @@");
        for line in &lines[hunk] {
            let (sign, text, open) = match *line {
                Line::Same(i, _) => (' ', a[i], open(old, i, a.len())),
                Line::Gone(i) => ('-', a[i], open(old, i, a.len())),
                Line::New(j) => ('+', b[j], open(new, j, b.len())),
            };
            let _ = writeln!(out, "{sign}{text}{}", if open { "\n\\ No newline at end of file" } else { "" });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::Outcome;

    fn script(text: &str) -> Script {
        let s = Script::new(text.into(), Outcome::Exact);
        assert!(s.source.whole);
        s
    }

    fn check(old: &str, new: &str) -> Option<(String, Vec<Line>, Functions)> {
        // (what the decompiler does with names, for ones there's nothing else called)
        let again = |names: HashMap<String, String>| {
            let mut text = new.to_string();
            names.iter().for_each(|(from, to)| text = text.replace(from, to));
            script(&text)
        };
        changed(&script(old), &script(new), &RandomState::new(), again)
    }

    fn differ(old: &str, new: &str) -> Vec<String> {
        let (text, lines, _) = check(old, new).unwrap();
        patch("a b", "c\"", old, &text, &lines).lines().skip(3).filter(|l| !l.starts_with(' ')).map(Into::into).collect()
    }

    #[test]
    fn swapped_variables() {
        let old = "local function f(p1, p2)\n\tlocal v3 = p1.X\n\tlocal v4 = p2.X\n\tprint(v3 - v4)\nend\nlocal function g(p5, p6)\n\treturn p5 / p6\nend\n";
        assert_eq!(differ(old, &old.replace("v3 - v4", "v4 - v3")), ["-\tprint(v3 - v4)", "+\tprint(v4 - v3)"]);
        assert_eq!(differ(old, &old.replace("p5 / p6", "p6 / p5")), ["-\treturn p5 / p6", "+\treturn p6 / p5"]);
    }

    #[test]
    fn patches() {
        assert!(check("print(1)", "print(1)\n").is_none());
        assert_eq!(differ("print(1)\nprint(2)", "print(1)\nprint(3)\n"), ["-print(2)", "\\ No newline at end of file", "+print(3)"]);
        // (`_` isn't a name to give something that's used)
        assert_eq!(differ("for _, v1 in x do\n\tprint(v1)\nend\n", "for k, v1 in x do\n\tprint(k, v1)\nend\n"), ["-\tprint(v1)", "+\tprint(k, v1)"]);
        assert!(patch("a b", "c\\\"d", "", "", &[]).starts_with("--- a b\t\n+++ \"c\\\\\\\"d\"\n"));
    }

    #[test]
    fn long_and_all_alike() {
        // (its first line went to the end)
        let a = (0..4200).map(|i| i % 2).collect::<Vec<u64>>();
        let b = [&a[1..], &a[..1]].concat();
        assert_eq!(diff(&a, &b).iter().filter(|l| !matches!(l, Line::Same(..))).count(), 2);
        let (a, b) = ((0..12000).map(|i| i % 3).collect::<Vec<u64>>(), (0..15000).map(|i| i % 3 + i / 14000).collect::<Vec<u64>>());
        let lines = diff(&a, &b);
        assert_eq!(lines.iter().filter(|l| !matches!(l, Line::New(..))).count(), a.len());
        assert!(lines.iter().filter(|l| matches!(l, Line::Same(..))).count() > 6000);
    }

    #[test]
    fn copies_count() {
        use crate::game::tests::made;
        let game = |tree: &[(i64, &str, &str, usize)]| Game::read(&made(tree, &[b"a", b"b"])).unwrap();
        let of = |old: &Game, new: &Game| {
            let scripts = || (0..2).map(|_| script("print(1)\n")).collect::<Vec<_>>();
            changes(old, &scripts(), new, &scripts(), |_, _| unreachable!())
        };
        let top = (0, "ReplicatedStorage", "ReplicatedStorage", 0);
        let one = game(&[top, (1, "ModuleScript", "A", 1), (1, "RemoteEvent", "R", 0)]);
        let two = game(&[top, (1, "ModuleScript", "A", 1), (1, "RemoteEvent", "R", 0), (1, "ModuleScript", "B", 1), (1, "ModuleScript", "A", 1), (1, "RemoteEvent", "R", 0)]);
        let c = of(&one, &two);
        assert_eq!((c.new, c.moved.len(), c.new_remotes.len()), (vec![3, 4], 0, 1));
        let c = of(&two, &one);
        assert_eq!((c.gone.len(), c.moved.len(), c.gone_remotes.len()), (2, 0, 1));
        let moved = game(&[top, (1, "Folder", "F", 0), (2, "ModuleScript", "A", 1), (2, "ModuleScript", "B", 1)]);
        assert_eq!(of(&one, &moved).moved, [(1, 2)]);
        // (of the copies in the world the first is looked at, whichever that is)
        let world = |names: &[&'static str]| {
            let mut tree = vec![(0, "Workspace", "Workspace", 0)];
            for (i, name) in names.iter().enumerate() {
                tree.extend([(1, "Model", *name, 0), (i as i64 * 2 + 2, "Script", "Door", 2)]);
            }
            game(&tree)
        };
        let c = of(&world(&["X", "Y", "Z"]), &world(&["Y", "Z"]));
        assert_eq!((c.new.len(), c.gone.len(), c.moved.len()), (0, 1, 0));
    }

    const OLD: &str = "local v1 = workspace\nlocal function hit(p2)\n\tlocal v3 = p2.Humanoid\n\tv3:TakeDamage(10)\n\treturn v3\nend\nhit(v1)\n";

    #[test]
    fn other_names_are_no_change() {
        assert!(check(OLD, &OLD.replace("v3", "humanoid").replace("p2", "character").replace("v1", "v9")).is_none());
        // (the other variable in one place is)
        assert!(check(OLD, &OLD.replace("return v3", "return p2")).is_some());
    }

    #[test]
    fn a_change_keeps_the_old_names() {
        let new = OLD.replace("v3", "humanoid").replace("(10)", "(25)").replace("hit(v1)", "local function heal() end\nhit(v1)");
        let (text, lines, functions) = check(OLD, &new).unwrap();
        assert!(text.contains("\tv3:TakeDamage(25)\n"));
        assert_eq!(lines.iter().filter(|l| !matches!(l, Line::Same(..))).count(), 3);
        assert_eq!(functions, Functions { new: ["heal".into()].into(), gone: [].into(), changed: ["hit".into()].into() });
    }

    #[test]
    fn diffs_put_back_together() {
        // (every way to go from one short list to another)
        let lists = (0..3usize.pow(5)).map(|n| (0..5).map(|i| (n / 3usize.pow(i) % 3) as u64).collect::<Vec<_>>()).map(|mut l| { l.truncate(l[0] as usize + 3); l });
        let lists = lists.collect::<Vec<_>>();
        for a in &lists {
            for b in &lists {
                let (mut x, mut y) = (Vec::new(), Vec::new());
                for line in diff(a, b) {
                    match line {
                        Line::Same(i, j) => {
                            assert_eq!(a[i], b[j]);
                            x.push(i);
                            y.push(j);
                        }
                        Line::Gone(i) => x.push(i),
                        Line::New(j) => y.push(j),
                    }
                }
                assert!(x.into_iter().eq(0..a.len()) && y.into_iter().eq(0..b.len()));
            }
        }
    }
}
