// The second half of core/tools/names.py: reads what it lists (a variable to a line: owner, name, what
// names.rs calls it, `p` or `v`, clues) and writes core/src/names.bin.
//
// How much each clue speaks for each name that comes with it, how good each way to make a name out of
// the code is, and how much each clue speaks for none of them: a softmax over those, by gradient
// descent from how often they came together. A name or clue counts at most three times for one owner,
// and only if three owners have it (a name on its own: four), so nothing in it is from one project.
use std::collections::{HashMap, HashSet};
use std::io::Read;

const ROUNDS: usize = 5;
const SCALE: f32 = 20.0;

fn canon(name: &str) -> String {
    name.chars().filter(|c| *c != '_').flat_map(char::to_lowercase).collect()
}

fn hash(text: &str) -> u32 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)) as u32
}

// (a single letter says nothing, but for the few everyone reads right)
fn fine(name: &str) -> bool {
    const KEYWORDS: &str = " and break do else elseif end false for function if in local nil not or repeat return then true until while ";
    match name.len() {
        1 => "ijkvxyzabt".contains(name),
        2..=32 => !name.ends_with(|c: char| c.is_ascii_digit()) && !KEYWORDS.contains(&format!(" {name} ")),
        _ => false,
    }
}

// a weight and the sum of its squared gradients so far (Adagrad)
#[derive(Clone, Copy)]
struct Weight(f32, f32);

impl Weight {
    fn learn(&mut self, gradient: f32, shrink: f32) {
        let g = gradient + shrink * self.0;
        self.1 += g * g;
        self.0 -= 0.12 * g / self.1.sqrt();
    }
}

struct Row {
    owner: u32,
    name: u32,
    clues: Vec<u32>,
    // a rule and the name it made: a name of its own above every known one where nobody uses it
    made: Vec<(u32, u32)>,
}

fn id<'a>(ids: &mut HashMap<&'a str, u32>, text: &'a str) -> u32 {
    let next = ids.len() as u32;
    *ids.entry(text).or_insert(next)
}

fn main() {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).unwrap();
    let (mut clues, mut owners, mut names) = (HashMap::new(), HashMap::new(), HashMap::<String, u32>::new());
    let mut spelled = Vec::<HashMap<&str, u32>>::new();
    let mut used = Vec::<HashSet<u32>>::new();
    let mut raw = Vec::new();
    for line in text.lines() {
        let f = line.split('\t').collect::<Vec<_>>();
        let owner = id(&mut owners, f[0]);
        let next = names.len() as u32;
        let name = *names.entry(canon(f[1])).or_insert(next);
        if name == next {
            spelled.push(HashMap::new());
            used.push(HashSet::new());
        }
        *spelled[name as usize].entry(f[1]).or_default() += 1;
        used[name as usize].insert(owner);
        raw.push((owner, name, f));
    }
    let rows = raw.into_iter().map(|(owner, name, f)| {
        let mut row = Row { owner, name, clues: Vec::new(), made: Vec::new() };
        let mut own = Vec::<String>::new();
        for c in &f[4..] {
            match c.rsplit_once('=').filter(|_| c.starts_with("r:")) {
                Some((rule, made)) => {
                    let made = canon(made);
                    let name = names.get(&made).copied().unwrap_or_else(|| {
                        let at = own.iter().position(|o| *o == made).unwrap_or(own.len());
                        if at == own.len() {
                            own.push(made);
                        }
                        u32::MAX - at as u32
                    });
                    row.made.push((id(&mut clues, rule), name));
                }
                None if !c.is_empty() => row.clues.push(id(&mut clues, c)),
                None => {}
            }
        }
        row
    });
    let rows = rows.collect::<Vec<_>>();
    let n = clues.len();
    let mut texts = vec![""; n];
    clues.iter().for_each(|(t, &i)| texts[i as usize] = t);
    let mut plain = vec![""; names.len()];
    names.iter().for_each(|(t, &i)| plain[i as usize] = t);

    let usable = plain.iter().zip(&used).map(|(n, used)| fine(n) && used.len() >= 4).collect::<Vec<_>>();
    let mut counts = vec![HashMap::<u32, (u32, HashSet<u32>)>::new(); n];
    let (mut total, mut rule_uses) = (vec![0u32; n], vec![0u32; n]);
    {
        let mut per = HashMap::<(u32, u32, u32), u32>::new();
        for row in &rows {
            row.made.iter().for_each(|m| rule_uses[m.0 as usize] += 1);
            for &c in &row.clues {
                let times = per.entry((row.owner, c, row.name)).or_default();
                *times += 1;
                if *times <= 3 {
                    total[c as usize] += 1;
                    let count = counts[c as usize].entry(row.name).or_default();
                    count.0 += 1;
                    count.1.insert(row.owner);
                }
            }
        }
    }
    let mut table = counts.iter().zip(&total).map(|(counts, &total)| {
        let share = |n: u32| n as f32 / (total as f32 + 3.0);
        let mut list = counts.iter().filter(|(n, c)| usable[**n as usize] && c.1.len() >= 3 && share(c.0) >= 0.01).map(|(&n, c)| (n, share(c.0))).collect::<Vec<_>>();
        list.sort_by(|a, b| b.1.total_cmp(&a.1).then(plain[a.0 as usize].cmp(plain[b.0 as usize])));
        list.truncate(14);
        list.into_iter().map(|(n, p)| (n, Weight((p * 20.0).ln_1p() * 0.6, 1.0))).collect::<Vec<_>>()
    }).collect::<Vec<_>>();
    drop(counts);
    let mut rules = vec![Weight(0.0, 1.0); n];
    let mut none = vec![Weight(0.0, 1.0); n];
    let mut always = Weight(2.5, 1.0);
    let known = |rule: u32| rule_uses[rule as usize] >= 20;

    let mut size = vec![0u32; owners.len()];
    rows.iter().for_each(|r| size[r.owner as usize] += 1);
    let mut order = (0..rows.len()).collect::<Vec<_>>();
    let mut seed = 7u64;
    for round in 0..ROUNDS {
        for i in (1..order.len()).rev() {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            order.swap(i, (seed >> 33) as usize % (i + 1));
        }
        let mut loss = 0.0;
        for &i in &order {
            let row = &rows[i];
            let mut scores = Vec::<(u32, f32)>::new();
            let mut add = |name, w| match scores.iter_mut().find(|s| s.0 == name) {
                Some(s) => s.1 += w,
                None => scores.push((name, w)),
            };
            row.clues.iter().flat_map(|&c| &table[c as usize]).for_each(|&(name, w)| add(name, w.0));
            row.made.iter().filter(|m| known(m.0)).for_each(|&(rule, name)| add(name, rules[rule as usize].0));
            let nothing = always.0 + row.clues.iter().map(|&c| none[c as usize].0).sum::<f32>();
            let top = scores.iter().map(|s| s.1).fold(nothing, f32::max);
            let sum = scores.iter().map(|s| (s.1 - top).exp()).sum::<f32>() + (nothing - top).exp();
            // (a big project counts for more than a small one, but not by its size)
            let much = (1500.0 / size[row.owner as usize] as f32).sqrt().min(1.0);
            let right = scores.iter().find(|s| s.0 == row.name).map(|s| s.1);
            loss -= f64::from(much * (right.unwrap_or(nothing) - top - sum.ln()));
            let off = scores.iter().map(|s| (s.0, much * ((s.1 - top).exp() / sum - f32::from(u8::from(s.0 == row.name))))).collect::<Vec<_>>();
            let off_none = much * ((nothing - top).exp() / sum - f32::from(u8::from(right.is_none())));
            let of = |name: u32| off.iter().find(|o| o.0 == name).unwrap().1;
            for &c in &row.clues {
                table[c as usize].iter_mut().for_each(|(name, w)| w.learn(of(*name), 2e-4));
                none[c as usize].learn(off_none, 2e-3);
            }
            always.learn(off_none, 0.0);
            row.made.iter().filter(|m| known(m.0)).for_each(|&(rule, name)| rules[rule as usize].learn(of(name), 1e-5));
        }
        eprintln!("round {}: {:.4}", round + 1, loss / order.len() as f64);
    }

    // (guess.rs reads these)
    const RULE: u16 = u16::MAX;
    const NONE: u16 = u16::MAX - 1;
    let small = |w: f32| (w * SCALE).round().clamp(-127.0, 127.0) as i8;
    let mut numbers = HashMap::new();
    let mut listed = Vec::new();
    let mut out = std::collections::BTreeMap::<u32, Vec<(u16, i8)>>::new();
    out.insert(hash("always"), vec![(NONE, small(always.0))]);
    for c in 0..n {
        let mut entries = Vec::new();
        for &(name, w) in table[c].iter().filter(|e| small(e.1.0) != 0) {
            let number = *numbers.entry(name).or_insert_with(|| {
                let spelling = spelled[name as usize].iter().max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0))).unwrap().0;
                listed.push(spelling.trim_start_matches('_'));
                listed.len() as u16 - 1
            });
            entries.push((number, small(w.0)));
        }
        if known(c as u32) {
            entries.push((RULE, small(rules[c].0)));
        }
        if total[c] >= 10 && small(none[c].0).unsigned_abs() > 1 {
            entries.push((NONE, small(none[c].0)));
        }
        if !entries.is_empty() {
            out.insert(hash(texts[c]), entries);
        }
    }
    let count = out.values().map(Vec::len).sum::<usize>();
    let mut data = Vec::new();
    data.extend((out.len() as u32).to_le_bytes());
    data.extend((count as u32).to_le_bytes());
    out.keys().for_each(|h| data.extend(h.to_le_bytes()));
    let mut start = 0u32;
    data.extend(start.to_le_bytes());
    for entries in out.values() {
        start += entries.len() as u32;
        data.extend(start.to_le_bytes());
    }
    for (name, w) in out.values().flatten() {
        data.extend(name.to_le_bytes());
        data.push(*w as u8);
    }
    data.extend(listed.join("\n").bytes());
    println!("{} variables, {} clues, {count} weights, {} names, {} bytes", rows.len(), out.len(), listed.len(), data.len());
    std::fs::write(std::env::args().nth(1).unwrap(), data).unwrap();
}
