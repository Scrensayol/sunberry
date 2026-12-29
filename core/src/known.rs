// Tests that can only go one way because what they look at is known: `if 7 * 0 == 1` as O0 leaves
// it, and the dispatcher of flattened code, where every block sets a number and goes back to a
// loop that picks the next block by it.

use crate::map::HashMap;

use crate::{
    bytecode::{Constant, Op, Proto},
    normalize::{N, drop_dead_loads, live_from},
    simplify::{go, jump_of, live_after, next_of, reached, writes},
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Val {
    Nil,
    Bool(bool),
    Num(f64),
    // a string constant, by index (the compiler writes each string once)
    Str(u32),
}

impl Val {
    fn truthy(self) -> bool {
        !matches!(self, Val::Nil | Val::Bool(false))
    }
}

const NOT_FOLLOWED: u16 = u16::MAX;

struct Known<'a> {
    p: &'a Proto,
    // what upvalues certainly hold
    up: &'a [Option<Val>],
    // the registers followed, and where each one's value is in the state
    regs: Vec<u8>,
    index: [u16; 256],
}

// what each followed register certainly holds
type State = Vec<Option<Val>>;

impl Known<'_> {
    fn constant(&self, k: u32) -> Option<Val> {
        match self.p.constants.get(k as usize)? {
            Constant::Nil => Some(Val::Nil),
            Constant::Boolean(b) => Some(Val::Bool(*b)),
            Constant::Number(x) if !x.is_nan() => Some(Val::Num(*x)),
            Constant::String(_) => Some(Val::Str(k)),
            _ => None,
        }
    }

    #[inline(always)]
    fn get(&self, s: &State, r: u8) -> Option<Val> {
        let k = self.index[r as usize];
        if k == NOT_FOLLOWED { None } else { s[k as usize] }
    }

    #[inline(always)]
    fn load(&self, n: &N) -> Option<Val> {
        match n.op {
            Op::LOADNIL => Some(Val::Nil),
            Op::LOADB if n.c == 0 => Some(Val::Bool(n.b != 0)),
            Op::LOADN => Some(Val::Num(n.d as f64)),
            Op::LOADK => self.constant(n.d as u16 as u32),
            Op::LOADKX => self.constant(n.aux),
            Op::GETUPVAL => self.up.get(n.b as usize).copied().flatten(),
            _ => None,
        }
    }

    fn step(&self, n: &N, s: &mut State) {
        let num = |r: u8, s: &State| if let Some(Val::Num(x)) = self.get(s, r) { Some(x) } else { None };
        let numk = |k: u8| if let Some(Val::Num(x)) = self.constant(k as u32) { Some(x) } else { None };
        let math = |op: Op, x: Option<f64>, y: Option<f64>| {
            let (x, y) = (x?, y?);
            let v = match op {
                Op::ADD | Op::ADDK => x + y,
                Op::SUB | Op::SUBK => x - y,
                Op::MUL | Op::MULK => x * y,
                _ => return None,
            };
            (!v.is_nan()).then_some(Val::Num(v))
        };
        let value = match n.op {
            Op::MOVE => self.get(s, n.b),
            Op::ADD | Op::SUB | Op::MUL => math(n.op, num(n.b, s), num(n.c, s)),
            Op::ADDK | Op::SUBK | Op::MULK => math(n.op, num(n.b, s), numk(n.c)),
            Op::NOT => self.get(s, n.b).map(|v| Val::Bool(!v.truthy())),
            Op::LENGTH => match self.get(s, n.b) {
                Some(Val::Str(k)) => self.p.string(k).map(|s| Val::Num(s.len() as f64)),
                _ => None,
            },
            _ => self.load(n),
        };
        let written = writes(n);
        for &r in &self.regs {
            if written.has(r) {
                s[self.index[r as usize] as usize] = None;
            }
        }
        let k = self.index[n.a as usize];
        if k != NOT_FOLLOWED && written.has(n.a) {
            s[k as usize] = value;
        }
    }

    // whether a test jumps
    fn test(&self, n: &N, s: &State) -> Option<bool> {
        let a = self.get(s, n.a);
        let not = n.aux >> 31 != 0;
        let two = || match (a?, self.get(s, n.aux as u8)?) {
            (Val::Num(x), Val::Num(y)) => Some((x, y)),
            _ => None,
        };
        Some(match n.op {
            Op::JUMPIF => a?.truthy(),
            Op::JUMPIFNOT => !a?.truthy(),
            Op::JUMPXEQKNIL => (a? == Val::Nil) != not,
            Op::JUMPXEQKB => (a? == Val::Bool(n.aux & 1 != 0)) != not,
            Op::JUMPXEQKN | Op::JUMPXEQKS => (a? == self.constant(n.aux & 0xff_ffff)?) != not,
            Op::JUMPIFEQ => a? == self.get(s, n.aux as u8)?,
            Op::JUMPIFNOTEQ => a? != self.get(s, n.aux as u8)?,
            Op::JUMPIFLE => two().map(|(x, y)| x <= y)?,
            Op::JUMPIFLT => two().map(|(x, y)| x < y)?,
            Op::JUMPIFNOTLE => two().map(|(x, y)| !(x <= y))?,
            Op::JUMPIFNOTLT => two().map(|(x, y)| !(x < y))?,
            _ => return None,
        })
    }
}

fn is_test(op: Op) -> bool {
    use Op::*;
    matches!(
        op,
        JUMPIF | JUMPIFNOT | JUMPIFEQ | JUMPIFLE | JUMPIFLT | JUMPIFNOTEQ | JUMPIFNOTLE | JUMPIFNOTLT | JUMPXEQKNIL | JUMPXEQKB | JUMPXEQKN | JUMPXEQKS
    )
}

fn tested(n: &N) -> ([u8; 2], usize) {
    use Op::*;
    match n.op {
        JUMPIFEQ | JUMPIFLE | JUMPIFLT | JUMPIFNOTEQ | JUMPIFNOTLE | JUMPIFNOTLT => ([n.a, n.aux as u8], 2),
        op if is_test(op) => ([n.a, 0], 1),
        _ => ([0, 0], 0),
    }
}

// the registers tests look at, and what those are worked out from; none a closure can change
fn follow<'a>(ns: &[N], p: &'a Proto, up: &'a [Option<Val>]) -> Option<Known<'a>> {
    let mut wanted = [false; 256];
    let mut loaded = [false; 256];
    for n in ns.iter().filter(|n| !n.gone) {
        let (tested, count) = tested(n);
        for &r in &tested[..count] {
            wanted[r as usize] = true;
        }
        if matches!(n.op, Op::LOADNIL | Op::LOADB | Op::LOADN | Op::LOADK | Op::LOADKX) || n.op == Op::GETUPVAL && up.get(n.b as usize).is_some_and(Option::is_some) {
            loaded[n.a as usize] = true;
        }
    }
    if !(0..256).any(|r| wanted[r] && loaded[r]) {
        return None;
    }
    for _ in 0..4 {
        for n in ns.iter().filter(|n| !n.gone) {
            if !wanted[n.a as usize] {
                continue;
            }
            match n.op {
                Op::MOVE | Op::NOT | Op::LENGTH | Op::ADDK | Op::SUBK | Op::MULK => wanted[n.b as usize] = true,
                Op::ADD | Op::SUB | Op::MUL => {
                    wanted[n.b as usize] = true;
                    wanted[n.c as usize] = true;
                }
                _ => {}
            }
        }
    }
    for n in ns.iter().filter(|n| !n.gone && n.op == Op::CAPTURE && n.a == 1) {
        wanted[n.b as usize] = false;
    }
    let mut index = [NOT_FOLLOWED; 256];
    let mut regs = Vec::new();
    for r in 0..=255u8 {
        if wanted[r as usize] {
            index[r as usize] = regs.len() as u16;
            regs.push(r);
        }
    }
    (!regs.is_empty()).then_some(Known { p, up, regs, index })
}

// what's known on the way into each instruction control can get to, going only where it can
fn flow(ns: &[N], known: &Known) -> Option<Vec<Option<State>>> {
    let n = known.regs.len();
    if ns.len() * n > 4_000_000 {
        return None;
    }
    let mut at: Vec<Option<State>> = vec![None; ns.len()];
    let entry = live_from(ns, 0);
    *at.get_mut(entry)? = Some(vec![None; n]);
    let mut work = vec![entry];
    while let Some(k) = work.pop() {
        let mut s = at[k].clone().unwrap();
        let decided = known.test(&ns[k], &s);
        known.step(&ns[k], &mut s);
        let next = next_of(ns, k).filter(|_| decided != Some(true));
        let jump = jump_of(ns, k).filter(|_| decided != Some(false));
        for t in next.into_iter().chain(jump) {
            match &mut at[t] {
                None => {
                    at[t] = Some(s.clone());
                    work.push(t);
                }
                Some(old) => {
                    let mut changed = false;
                    for (a, b) in old.iter_mut().zip(&s) {
                        if *a != *b && a.is_some() {
                            *a = None;
                            changed = true;
                        }
                    }
                    if changed {
                        work.push(t);
                    }
                }
            }
        }
    }
    Some(at)
}

// Tests that always go the same way become a jump, or nothing. `sure`: only tests of registers that
// are never anything but one constant. In optimized code a test that's decided only here is one the
// author wrote anyway, or belongs to a function that was inlined
fn fold(ns: &mut [N], p: &Proto, up: &[Option<Val>], sure: bool) -> bool {
    let Some(known) = follow(ns, p, up) else { return false };
    let Some(at) = flow(ns, &known) else { return false };
    let mut only = vec![None::<Option<Val>>; known.regs.len()];
    if sure {
        for n in ns.iter().filter(|n| !n.gone) {
            let (written, value) = (writes(n), known.load(n));
            for &r in known.regs.iter().filter(|&&r| written.has(r)) {
                let value = value.filter(|_| n.a == r);
                let slot = &mut only[known.index[r as usize] as usize];
                *slot = Some(match *slot {
                    Some(old) if old == value => value,
                    Some(_) => None,
                    None => value,
                });
            }
        }
    }
    let fine = |n: &N| {
        if !sure {
            return true;
        }
        let (tested, count) = tested(n);
        tested[..count].iter().all(|&r| {
            let k = known.index[r as usize];
            k != NOT_FOLLOWED && matches!(only[k as usize], Some(Some(_)))
        })
    };
    let mut folded = Vec::new();
    for k in 0..ns.len() {
        if !fine(&ns[k]) {
            continue;
        }
        let Some(jumps) = at[k].as_ref().filter(|_| !ns[k].gone).and_then(|s| known.test(&ns[k], s)) else { continue };
        let (tested, count) = tested(&ns[k]);
        folded.extend(tested[..count].iter().map(|&r| (k, r)));
        if jumps {
            ns[k].op = Op::JUMP;
            ns[k].a = 0;
        } else {
            ns[k].gone = true;
        }
    }
    // what was only worked out to be tested
    let live = live_after(ns);
    for &(k, r) in &folded {
        let Some(j) = (0..k).rev().find(|&j| !ns[j].gone && (writes(&ns[j]).has(r) || ns[j].target.is_some())) else { continue };
        let pure = match ns[j].op {
            Op::GETUPVAL | Op::MOVE | Op::NOT => true,
            Op::LENGTH => at[j].as_ref().is_some_and(|s| matches!(known.get(s, ns[j].b), Some(Val::Str(_)))),
            _ => false,
        };
        if pure && !live[j].has(r) {
            ns[j].gone = true;
        }
    }
    !folded.is_empty()
}

// The fewest blocks a dispatcher picks between: fewer could be anyone's loop with a flag
const FEWEST_STATES: usize = 3;

// Flattened control flow: whatever goes to the dispatcher with a number it's known to have goes
// where the dispatcher would send it. Only when that leaves nothing for the dispatcher to do: code
// that really picks its next step while it runs keeps its loop.
fn unflatten(ns: &mut Vec<N>, p: &Proto) -> bool {
    let Some(known) = follow(ns, p, &[]) else { return false };
    // registers that only ever hold constants, enough of them, and are only tested
    let seen = reached(ns);
    let mut states = known.regs.iter().map(|&r| (r, Vec::new())).collect::<HashMap<u8, Vec<Val>>>();
    for (k, n) in ns.iter().enumerate().filter(|(k, _)| seen[*k]) {
        let written = writes(n);
        states.retain(|&r, values| {
            if written.has(r) {
                match known.load(n).filter(|_| n.a == r) {
                    Some(v @ (Val::Num(_) | Val::Str(_))) => {
                        if !values.contains(&v) {
                            values.push(v);
                        }
                    }
                    _ => return false,
                }
            }
            is_test(n.op) || !crate::normalize::reads_at(ns, k).contains(&r)
        });
    }
    states.retain(|_, values| values.len() >= FEWEST_STATES);
    if states.is_empty() {
        return false;
    }
    let Some(at) = flow(ns, &known) else { return false };
    let live = live_after(ns);
    let mut out = ns.clone();
    let mut jumps = Vec::new();
    let mut moved = Vec::new();
    for k in (0..ns.len()).filter(|&k| !ns[k].gone && !matches!(ns[k].op, Op::JUMP | Op::JUMPX | Op::JUMPBACK)) {
        let Some(s) = &at[k] else { continue };
        let decided = known.test(&ns[k], s);
        let mut s = s.clone();
        known.step(&ns[k], &mut s);
        let ways = next_of(ns, k).filter(|_| decided != Some(true)).map(|t| (t, false)).into_iter().chain(jump_of(ns, k).filter(|_| decided != Some(false)).map(|t| (t, true)));
        for (t, jumped) in ways {
            let mut s = s.clone();
            let mut to = go(ns, t);
            let mut scratch = Vec::new();
            let mut best = None;
            for _ in 0..4096 {
                let n = &ns[to];
                let next = if let Some(jumps) = known.test(n, &s) {
                    if jumps { jump_of(ns, to) } else { next_of(ns, to) }
                } else if known.load(n).is_some() && known.index[n.a as usize] != NOT_FOLLOWED {
                    scratch.push(n.a);
                    known.step(n, &mut s);
                    next_of(ns, to)
                } else {
                    None
                };
                let was_test = is_test(ns[to].op);
                let Some(next) = next else { break };
                to = go(ns, next);
                // (what was loaded on the way mustn't be missed)
                if was_test && scratch.iter().all(|&r| !read_from(ns, &live, to, r)) {
                    best = Some(to);
                }
            }
            if let Some(to) = best {
                if jumped { moved.push((k, to)) } else { jumps.push((k, to)) }
            }
        }
    }
    if jumps.is_empty() && moved.is_empty() {
        return false;
    }
    for (k, t) in moved {
        out[k].target = Some(t);
    }
    crate::simplify::insert_jumps(&mut out, jumps);
    let seen = reached(&out);
    for (n, seen) in out.iter_mut().zip(&seen) {
        n.gone |= !seen;
    }
    // (every one of them has to be done with, or this is no flattened code)
    if out.iter().any(|n| {
        if n.gone {
            return false;
        }
        let (tested, count) = tested(n);
        tested[..count].iter().any(|r| states.contains_key(r))
    }) {
        return false;
    }
    *ns = out;
    true
}

// whether r is read from k on before it's written
fn read_from(ns: &[N], live: &[crate::liveness::Regs], k: usize, r: u8) -> bool {
    crate::normalize::reads_at(ns, k).contains(&r) || live[k].has(r) && !writes(&ns[k]).has(r)
}

pub fn settle(ns: &mut Vec<N>, p: &Proto, up: &[Option<Val>], sure: bool) -> bool {
    let mut changed = false;
    // (one can be inside another's blocks)
    for _ in 0..8 {
        let now = fold(ns, p, up, sure) | unflatten(ns, p);
        if !now {
            break;
        }
        let seen = reached(ns);
        for (n, seen) in ns.iter_mut().zip(&seen) {
            n.gone |= !seen;
        }
        drop_dead_loads(ns, p);
        changed = true;
    }
    changed
}

// What each function's upvalues certainly hold: a local that's a constant and is captured by value
// (Luau does that where nothing assigns it) is the same constant inside. From O1 up the compiler has
// put those in already.
pub fn upvalues(chunk: &crate::bytecode::Chunk) -> Vec<Vec<Option<Val>>> {
    let mut out = vec![None::<Vec<Option<Val>>>; chunk.protos.len()];
    let mut done = vec![false; chunk.protos.len()];
    let mut work = vec![chunk.main];
    while let Some(id) = work.pop() {
        if std::mem::replace(&mut done[id], true) {
            continue;
        }
        let p = &chunk.protos[id];
        let ns = crate::normalize::decode(p);
        let own = out[id].clone().unwrap_or_default();
        let index = ns.iter().filter(|n| n.op == Op::CAPTURE && n.a == 0).map(|n| n.b).collect::<std::collections::BTreeSet<_>>();
        let mut dense = [NOT_FOLLOWED; 256];
        let mut regs = Vec::with_capacity(index.len());
        for r in index {
            dense[r as usize] = regs.len() as u16;
            regs.push(r);
        }
        let known = Known { p, up: &own, regs, index: dense };
        let at = if known.regs.is_empty() { None } else { flow(&ns, &known) };
        for (k, n) in ns.iter().enumerate() {
            let child = match n.op {
                Op::NEWCLOSURE => p.children.get(n.d as usize).copied(),
                Op::DUPCLOSURE => match p.constants.get(n.d as u16 as usize) {
                    Some(Constant::Closure(f)) => Some(*f as usize),
                    _ => None,
                },
                _ => None,
            };
            let Some(child) = child.filter(|&c| c < chunk.protos.len()) else { continue };
            let captures = ns[k + 1..].iter().take_while(|c| c.op == Op::CAPTURE).enumerate().map(|(j, c)| match c.a {
                // (an index of a string is this function's own)
                0 => at.as_ref().and_then(|at| at[k + 1 + j].as_ref()).and_then(|s| known.get(s, c.b)).filter(|v| !matches!(v, Val::Str(_))),
                2 => own.get(c.b as usize).copied().flatten(),
                _ => None,
            });
            let captures = captures.collect::<Vec<_>>();
            // (made in more than one place, which hardly ever happens: nothing is certain)
            if out[child].as_ref().is_some_and(|old| *old != captures) {
                return vec![Vec::new(); chunk.protos.len()];
            }
            out[child] = Some(captures);
            work.push(child);
        }
    }
    out.into_iter().map(Option::unwrap_or_default).collect()
}
