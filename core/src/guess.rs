// Names for the variables names.rs has nothing for, from what people call variables that are used the
// same way. names.bin has that, learned from public Roblox projects (see core/tools/names.py): how much
// each clue about a variable (see clues.rs) speaks for each name, how good each way is to make a name
// out of the code, and how much speaks for none of those names.

use std::sync::OnceLock;

use rayon::prelude::*;

use crate::{
    ast::Function,
    clues::{self, Found},
    names::Name,
};

// how likely a name has to be (for a parameter, whose guesses are off more often), and one instead of a
// name that says little
const SURE: f32 = 0.1;
const SURE_PARAM: f32 = 0.14;
const SURER: f32 = 0.3;
// names a rule in names.rs gives when it knows no better
const WEAK: &[&[u8]] = &[b"v", b"k", b"callback", b"result"];
// in place of a name: how good a rule is, and what speaks for none of the names
const RULE: u16 = u16::MAX;
const NONE: u16 = u16::MAX - 1;
const SCALE: f32 = 20.0;

struct Table {
    // sorted; for each, where its entries start (and one more for where the last end)
    clues: &'static [[u8; 4]],
    starts: &'static [[u8; 4]],
    // a name and how much the clue speaks for it, times SCALE
    entries: &'static [[u8; 3]],
    names: Vec<&'static [u8]>,
}

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut rest: &'static [u8] = include_bytes!("names.bin");
        let mut take = |n: usize| {
            let (now, later) = rest.split_at(n);
            rest = later;
            now
        };
        let mut size = || u32::from_le_bytes(take(4).try_into().unwrap()) as usize;
        let (clues, entries) = (size(), size());
        let clue_list = take(clues * 4).as_chunks().0;
        let starts = take((clues + 1) * 4).as_chunks().0;
        let entries = take(entries * 3).as_chunks().0;
        Table { clues: clue_list, starts, entries, names: rest.split(|&b| b == b'\n').collect() }
    })
}

impl Table {
    fn about(&self, clue: u64) -> impl Iterator<Item = (u16, i32)> + '_ {
        let start = |i: usize| u32::from_le_bytes(self.starts[i]) as usize;
        let found = self.clues.binary_search_by_key(&(clue as u32), |c| u32::from_le_bytes(*c));
        let entries = found.map_or(&[][..], |i| &self.entries[start(i)..start(i + 1)]);
        entries.iter().map(|&[a, b, w]| (u16::from_le_bytes([a, b]), i32::from(w as i8)))
    }

    // the names for a variable that are likely enough, best first
    fn names(&self, found: &Found, param: bool, least: f32) -> Vec<(Vec<u8>, f32)> {
        let mut none = self.about(clues::hash(&[b"always"])).map(|e| e.1).sum::<i32>();
        let mut made = Vec::<(&[u8], i32)>::new();
        for (rule, name) in &found.names {
            for (_, w) in self.about(*rule).filter(|e| e.0 == RULE) {
                match made.iter_mut().find(|m| same(m.0, name)) {
                    Some(m) => m.1 += w,
                    None => made.push((name, w)),
                }
            }
        }
        let mut listed = Vec::<(u16, i32)>::new();
        for &clue in found.clues.iter().chain([&clues::hash(&[if param { b"P" } else { b"V" }])]) {
            for (name, w) in self.about(clue) {
                match listed.iter_mut().find(|l| l.0 == name) {
                    _ if name == NONE => none += w,
                    _ if name == RULE => {}
                    Some(l) => l.1 += w,
                    None => listed.push((name, w)),
                }
            }
        }
        // (`direction: boolean` is wrong whatever else speaks for it)
        if found.boolean {
            listed.clear();
        }
        let own = made.len();
        for (name, w) in listed {
            let name = self.names[name as usize];
            // (the same name in another casing is the same name)
            match made[..own].iter_mut().find(|m| same(m.0, name)) {
                Some(m) => m.1 += w,
                None => made.push((name, w)),
            }
        }
        let top = made.iter().map(|m| m.1).fold(none, i32::max);
        let share = |w: i32| exp((w - top) as f32 / SCALE);
        let sum = made.iter().map(|m| share(m.1)).sum::<f32>() + share(none);
        made.retain(|m| share(m.1) / sum >= least);
        made.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        made.into_iter().map(|(name, w)| (name.to_vec(), share(w) / sum)).collect()
    }
}

fn same(a: &[u8], b: &[u8]) -> bool {
    let letters = |n: &[u8]| n.iter().filter(|&&b| b != b'_').map(u8::to_ascii_lowercase).collect::<Vec<_>>();
    a.eq_ignore_ascii_case(b) || (a.contains(&b'_') || b.contains(&b'_')) && letters(a) == letters(b)
}

// e to a number that isn't positive. (Not the standard library's, which can differ from one system to
// another in the last digit)
fn exp(x: f32) -> f32 {
    let mut y = (1.0 + x / 1024.0).max(0.0);
    for _ in 0..10 {
        y *= y;
    }
    y
}

// Says which variables had no name before
pub fn guess(functions: &mut [Function], known: &[Vec<bool>], protos: &[Name], main: usize) -> Vec<Vec<bool>> {
    let nameless = functions.iter().map(|f| f.names.iter().map(Option::is_none).collect()).collect();
    let weak = |n: &Name| n.as_deref().is_none_or(|n| WEAK.contains(&n));
    if functions.iter().all(|f| !f.names.iter().any(weak)) {
        return nameless;
    }
    let table = table();
    // (what the first round finds can tell more: the items of `descendants`)
    let mut open = functions.iter().zip(known).map(|(f, known)| f.names.iter().enumerate().map(|(i, n)| known.get(i) == Some(&false) && weak(n)).collect::<Vec<_>>()).collect::<Vec<_>>();
    for last in [false, true] {
        round(table, functions, &mut open, protos, main, last);
    }
    nameless
}

fn round(table: &Table, functions: &mut [Function], open: &mut [Vec<bool>], protos: &[Name], main: usize, last: bool) {
    let found = clues::collect(functions, protos, main, Some(open));
    functions.par_iter_mut().zip(open).zip(found).for_each(|((function, open), found)| {
        for (local, found) in found.into_iter().enumerate() {
            if !open[local] {
                continue;
            }
            // two parameters called the same tell nobody anything
            let param = function.params.contains(&(local as u32));
            let free = |n: &[u8]| !param || !function.params.iter().any(|&p| p as usize != local && function.names[p as usize].as_deref().is_some_and(|o| o.eq_ignore_ascii_case(n)));
            let best = table.names(&found, param, if param { SURE_PARAM } else { SURE }).into_iter().find(|n| free(&n.0));
            let name = &mut function.names[local];
            match best {
                Some((best, sure)) if name.is_none() || sure >= SURER => {
                    *name = Some(best);
                    open[local] = false;
                }
                _ if name.is_none() && last => *name = found.plain,
                _ => {}
            }
        }
    });
}
