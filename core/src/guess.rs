// Names for the variables names.rs has nothing for, from what people call variables that are used the
// same way. names.bin has that, counted in public Roblox projects (see core/tools/names.py): for each
// clue about a variable (see clues.rs) the names that came with it and how often, and for each way
// to make a name out of the code, how often that was what the source said.

use std::sync::OnceLock;

use crate::{
    ast::Function,
    clues::{self, Found},
    names::Name,
};

// how sure to be of a name, and of one instead of a name that says little
const SURE: f32 = 0.2;
const SURER: f32 = 0.5;
// names a rule in names.rs gives when it knows no better
const WEAK: &[&[u8]] = &[b"v", b"k", b"callback", b"result"];
// in place of a name: what follows is how good a rule is
const RULE: u16 = u16::MAX;

struct Table {
    // sorted; for each, where its entries start (and one more for where the last end)
    clues: &'static [[u8; 4]],
    starts: &'static [[u8; 4]],
    // a name and how often it's right, of 255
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
    fn about(&self, clue: u64) -> impl Iterator<Item = (u16, f32)> + '_ {
        let start = |i: usize| u32::from_le_bytes(self.starts[i]) as usize;
        let found = self.clues.binary_search_by_key(&(clue as u32), |c| u32::from_le_bytes(*c));
        let entries = found.map_or(&[][..], |i| &self.entries[start(i)..start(i + 1)]);
        entries.iter().map(|&[a, b, p]| (u16::from_le_bytes([a, b]), f32::from(p) / 255.0))
    }

    // the names for a variable, best first, with how sure each is
    fn names(&self, found: &Found) -> Vec<(Vec<u8>, f32)> {
        // (the same name in another casing is the same name)
        let same = |a: &[u8], b: &[u8]| {
            let letters = |n: &[u8]| n.iter().filter(|&&b| b != b'_').map(u8::to_ascii_lowercase).collect::<Vec<_>>();
            a.eq_ignore_ascii_case(b) || (a.contains(&b'_') || b.contains(&b'_')) && letters(a) == letters(b)
        };
        // (how likely each is wrong)
        let mut out = Vec::<(&[u8], f32)>::new();
        for (rule, name) in &found.names {
            for (_, p) in self.about(*rule).filter(|e| e.0 == RULE) {
                match out.iter_mut().find(|o| same(o.0, name)) {
                    Some(o) => o.1 *= 1.0 - p,
                    None => out.push((name, 1.0 - p)),
                }
            }
        }
        let own = out.len();
        let mut listed = Vec::<(u16, f32)>::new();
        // (`direction: boolean` is wrong whatever else speaks for it)
        for &clue in found.clues.iter().filter(|_| !found.boolean) {
            for (name, p) in self.about(clue).filter(|e| e.0 != RULE) {
                match listed.iter_mut().find(|l| l.0 == name) {
                    Some(l) => l.1 *= 1.0 - p,
                    None => listed.push((name, 1.0 - p)),
                }
            }
        }
        for (name, wrong) in listed {
            let name = self.names[name as usize];
            match out[..own].iter_mut().find(|o| same(o.0, name)) {
                Some(o) => o.1 *= wrong,
                None => out.push((name, wrong)),
            }
        }
        out.retain(|o| 1.0 - o.1 >= SURE);
        out.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(b.0)));
        out.into_iter().map(|(name, wrong)| (name.to_vec(), 1.0 - wrong)).collect()
    }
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
    let found = clues::collect(functions, protos, main, false);
    for ((id, function), found) in functions.iter_mut().enumerate().zip(found) {
        for (local, found) in found.into_iter().enumerate() {
            if !open[id][local] {
                continue;
            }
            // two parameters called the same tell nobody anything
            let param = function.params.contains(&(local as u32));
            let free = |n: &[u8]| !param || !function.params.iter().any(|&p| p as usize != local && function.names[p as usize].as_deref().is_some_and(|o| o.eq_ignore_ascii_case(n)));
            let best = table.names(&found).into_iter().find(|n| free(&n.0));
            let name = &mut function.names[local];
            match best {
                Some((best, sure)) if name.is_none() || sure >= SURER => {
                    *name = Some(best);
                    open[id][local] = false;
                }
                _ if name.is_none() && last => *name = found.plain,
                _ => {}
            }
        }
    }
}
