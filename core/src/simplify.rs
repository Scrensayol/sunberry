// Undoes rewrites of a function's control flow that don't change what it does, on the
// instructions as normalize has them: a test repeated on a value that can't have changed, a value
// worked out early on only one way to where it's used, a test whose two ways do the same thing
// (a loop with two ways in, a copy of a block), blocks copied to where something jumped to them,
// and returns sharing one exit. Nothing here knows who wrote the code: each step only does what
// holds for any function.

use crate::map::HashMap;

use crate::{
    bytecode::{Insn, Op},
    liveness::{self, Regs},
    normalize::{N, falls, live_from, reads_at, set_d},
};

fn is_fast(op: Op) -> bool {
    matches!(op, Op::FASTCALL | Op::FASTCALL1 | Op::FASTCALL2 | Op::FASTCALL2K | Op::FASTCALL3 | Op::FASTPCALL)
}

fn is_jump(op: Op) -> bool {
    matches!(op, Op::JUMP | Op::JUMPX | Op::JUMPBACK)
}

// where control goes from k: on, and on its jump
pub(crate) fn next_of(ns: &[N], k: usize) -> Option<usize> {
    falls(&ns[k]).then(|| live_from(ns, k + 1)).filter(|&t| t < ns.len())
}

pub(crate) fn jump_of(ns: &[N], k: usize) -> Option<usize> {
    ns[k].target.filter(|_| !is_fast(ns[k].op)).map(|t| live_from(ns, t)).filter(|&t| t < ns.len())
}

// past any jumps at k
pub(crate) fn go(ns: &[N], mut k: usize) -> usize {
    for _ in 0..64 {
        if !is_jump(ns[k].op) {
            break;
        }
        match jump_of(ns, k) {
            Some(t) if t != k => k = t,
            _ => break,
        }
    }
    k
}

// the highest register an open list starts at: one that runs to the top starts no higher than the
// last thing that opens one
pub(crate) fn highest_list(ns: &[N]) -> u8 {
    ns.iter().filter(|n| !n.gone && (n.op == Op::CALL && n.c == 0 || n.op == Op::GETVARARGS && n.b == 0)).map(|n| n.a).max().unwrap_or(0)
}

// what k reads, captures included
pub(crate) fn reads(ns: &[N], k: usize, highest: u8) -> Regs {
    let n = &ns[k];
    let open = matches!(n.op, Op::CALL | Op::RETURN) && n.b == 0 || n.op == Op::SETLIST && n.c == 0;
    let mut out = Regs::default();
    reads_at(ns, k).into_iter().filter(|&r| !open || r <= highest).for_each(|r| out.add(r as usize));
    if n.op == Op::CAPTURE && n.a <= 1 {
        out.add(n.b as usize);
    }
    out
}

// what's read later along some way from just after each instruction
pub(crate) fn live_after(ns: &[N]) -> Vec<Regs> {
    let highest = highest_list(ns);
    let seen = reached(ns);
    let mut before = vec![Vec::new(); ns.len()];
    for k in (0..ns.len()).filter(|&k| seen[k]) {
        next_of(ns, k).into_iter().chain(jump_of(ns, k)).for_each(|s| before[s].push(k));
    }
    let mut out = vec![Regs::default(); ns.len()];
    let mut work = (0..ns.len()).filter(|&k| seen[k]).collect::<Vec<_>>();
    let mut queued = seen;
    while let Some(k) = work.pop() {
        queued[k] = false;
        let inn = reads(ns, k, highest).union(out[k].without(writes(&ns[k])));
        for &p in &before[k] {
            let joined = out[p].union(inn);
            if joined != out[p] {
                out[p] = joined;
                if !std::mem::replace(&mut queued[p], true) {
                    work.push(p);
                }
            }
        }
    }
    out
}

pub(crate) fn writes(n: &N) -> Regs {
    liveness::writes(&Insn::from_parts(n.op, n.a, n.b, n.c, n.aux, 0))
}

pub(crate) fn reached(ns: &[N]) -> Vec<bool> {
    let mut seen = vec![false; ns.len()];
    let mut work = vec![live_from(ns, 0)];
    while let Some(k) = work.pop() {
        if k < ns.len() && !std::mem::replace(&mut seen[k], true) {
            work.extend(next_of(ns, k));
            work.extend(jump_of(ns, k));
        }
    }
    seen
}

// how many ways lead to each instruction, jumps on the way not counted
fn ways(ns: &[N], seen: &[bool]) -> Vec<Vec<usize>> {
    let mut out = vec![Vec::new(); ns.len()];
    for k in (0..ns.len()).filter(|&k| seen[k] && !is_jump(ns[k].op)) {
        for s in next_of(ns, k).into_iter().chain(jump_of(ns, k)) {
            out[go(ns, s)].push(k);
        }
    }
    out
}

pub(crate) fn ways_into(ns: &[N]) -> Vec<usize> {
    if ns.iter().all(|n| n.gone) {
        return vec![0; ns.len()];
    }
    ways(ns, &reached(ns)).iter().map(Vec::len).collect()
}

// Puts jumps in after these instructions, to where each says
pub(crate) fn insert_jumps(ns: &mut Vec<N>, mut jumps: Vec<(usize, usize)>) {
    if jumps.is_empty() {
        return;
    }
    jumps.sort_unstable();
    let mut out = Vec::with_capacity(ns.len() + jumps.len());
    let mut index = vec![0; ns.len() + 1];
    let mut at = jumps.into_iter().peekable();
    for (k, n) in ns.iter().enumerate() {
        index[k] = out.len();
        out.push(*n);
        while let Some((_, t)) = at.next_if(|j| j.0 == k) {
            let mut j = N { op: Op::JUMP, a: 0, b: 0, c: 0, d: 0, aux: 0, target: Some(t), gone: false, paired: None, ..*n };
            set_d(&mut j, 0);
            out.push(j);
        }
    }
    index[ns.len()] = out.len();
    for n in &mut out {
        n.target = n.target.map(|t| index[t]);
        n.paired = n.paired.map(|t| index[t]);
    }
    *ns = out;
}

// Registers that only ever hold copies of others, and are only ever tested. (A variable that's only
// tested has something else put in it: following its tests would take the source's own apart)
fn snapshots(ns: &[N], seen: &[bool]) -> Regs {
    let test = |n: &N| matches!(n.op, Op::JUMPIF | Op::JUMPIFNOT);
    let (mut only, mut other) = (Regs::default(), Regs::default());
    let highest = highest_list(ns);
    for k in (0..ns.len()).filter(|&k| seen[k]) {
        if test(&ns[k]) {
            only.add(ns[k].a as usize);
        } else {
            other = other.union(reads(ns, k, highest));
            // (an open list may run over it, which only ends what it held)
            let n = &ns[k];
            if n.op == Op::CALL && n.c == 0 || n.op == Op::GETVARARGS && n.b == 0 {
                other.add(n.a as usize);
            } else if n.op != Op::MOVE {
                other = other.union(writes(n));
            }
        }
    }
    only.without(other)
}

// A snapshot tested again where it can only go one way: whatever leads to that test goes on to
// where it would
fn thread(ns: &mut Vec<N>) -> bool {
    let seen = reached(ns);
    let test = |n: &N| matches!(n.op, Op::JUMPIF | Op::JUMPIFNOT);
    let only = snapshots(ns, &seen);
    if only == Regs::default() {
        return false;
    }
    // what each can be on the way into an instruction: something true, something false
    type Can = (Regs, Regs);
    let after = |k: usize, (mut yes, mut no): Can| -> Can {
        let n = &ns[k];
        let written = writes(n).intersect(only);
        if written != Regs::default() {
            (yes, no) = (yes.union(written), no.union(written));
        }
        (yes, no)
    };
    let along = |k: usize, jumps: bool, (mut yes, mut no): Can| -> Can {
        if test(&ns[k]) && only.has(ns[k].a) {
            let mut one = Regs::default();
            one.add(ns[k].a as usize);
            if jumps == (ns[k].op == Op::JUMPIF) { no = no.without(one) } else { yes = yes.without(one) }
        }
        (yes, no)
    };
    let mut can = vec![(Regs::default(), Regs::default()); ns.len()];
    let entry = live_from(ns, 0);
    can[entry] = (only, only);
    let mut work = vec![entry];
    let mut queued = vec![false; ns.len()];
    let mut visited = vec![false; ns.len()];
    while let Some(k) = work.pop() {
        queued[k] = false;
        visited[k] = true;
        let out = after(k, can[k]);
        for (s, jumps) in next_of(ns, k).map(|s| (s, false)).into_iter().chain(jump_of(ns, k).map(|s| (s, true))) {
            let e = along(k, jumps, out);
            let joined = (can[s].0.union(e.0), can[s].1.union(e.1));
            if joined != can[s] || !visited[s] {
                can[s] = joined;
                if !std::mem::replace(&mut queued[s], true) {
                    work.push(s);
                }
            }
        }
    }
    let mut changed = false;
    let mut jumps = Vec::new();
    let mut targets = Vec::new();
    for k in (0..ns.len()).filter(|&k| seen[k] && !is_jump(ns[k].op)) {
        for (s, jumped) in next_of(ns, k).map(|s| (s, false)).into_iter().chain(jump_of(ns, k).map(|s| (s, true))) {
            let state = along(k, jumped, after(k, can[k]));
            let mut at = go(ns, s);
            let mut moved = false;
            for _ in 0..64 {
                let n = &ns[at];
                if !test(n) || !only.has(n.a) || at == k {
                    break;
                }
                let (yes, no) = (state.0.has(n.a), state.1.has(n.a));
                if yes == no {
                    break;
                }
                let Some(to) = (if yes == (n.op == Op::JUMPIF) { jump_of(ns, at) } else { next_of(ns, at) }) else { break };
                at = go(ns, to);
                moved = true;
            }
            if moved {
                changed = true;
                if jumped { targets.push((k, at)) } else { jumps.push((k, at)) }
            }
        }
    }
    for (k, t) in targets {
        ns[k].target = Some(t);
    }
    insert_jumps(ns, jumps);
    changed
}

// what only works out a value for its A register
fn pure_dest(n: &N) -> bool {
    use Op::*;
    matches!(
        n.op,
        LOADNIL | LOADN | LOADK | LOADKX | MOVE | GETGLOBAL | GETUPVAL | GETIMPORT | GETTABLE | GETTABLEKS | GETTABLEN | ADD | SUB | MUL | DIV | MOD | POW | IDIV | ADDK | SUBK | MULK | DIVK | MODK | POWK
            | IDIVK | SUBRK | DIVRK | AND | OR | ANDK | ORK | CONCAT | NOT | MINUS | LENGTH | NEWTABLE | DUPTABLE
    ) || n.op == LOADB && n.c == 0
}

// A value worked out into a register just to be moved to another goes straight there
fn coalesce(ns: &mut [N]) -> bool {
    let seen = reached(ns);
    let into = ways(ns, &seen);
    let live = live_after(ns);
    let mut captured = Regs::default();
    ns.iter().filter(|n| !n.gone && n.op == Op::CAPTURE && n.a <= 1).for_each(|n| captured.add(n.b as usize));
    let mut touched = vec![false; ns.len()];
    let mut changed = false;
    for k in 0..ns.len() {
        let n = ns[k];
        if !seen[k] || n.op != Op::MOVE || n.a == n.b || live[k].has(n.b) || captured.has(n.b) || into[k].is_empty() || touched[k] {
            continue;
        }
        // (one that just went the same way is seen to next time round)
        if into[k].iter().all(|&p| !ns[p].gone && pure_dest(&ns[p]) && ns[p].a == n.b && !touched[p] && next_of(ns, p).map(|s| go(ns, s)) == Some(k)) {
            for &p in &into[k] {
                ns[p].a = n.a;
                touched[p] = true;
            }
            ns[k].gone = true;
            changed = true;
        }
    }
    changed
}

// Loads and copies into registers nothing reads anywhere, and snapshots nothing tests any more
fn drop_unread(ns: &mut [N]) -> bool {
    let only = snapshots(ns, &reached(ns));
    let live = live_after(ns);
    let mut changed = false;
    for (n, live) in ns.iter_mut().zip(live).filter(|(n, _)| !n.gone && n.op == Op::MOVE) {
        if only.has(n.a) && !live.has(n.a) {
            n.gone = true;
            changed = true;
        }
    }
    loop {
        let seen = reached(ns);
        let mut read = Regs::default();
        let highest = highest_list(ns);
        for k in (0..ns.len()).filter(|&k| seen[k]) {
            read = read.union(reads(ns, k, highest));
        }
        let mut any = false;
        for k in (0..ns.len()).filter(|&k| seen[k]) {
            let n = &mut ns[k];
            if (matches!(n.op, Op::MOVE | Op::LOADNIL | Op::LOADN | Op::LOADK) || n.op == Op::LOADB && n.c == 0) && !read.has(n.a) {
                n.gone = true;
                any = true;
            }
        }
        if !any {
            return changed;
        }
        changed = true;
    }
}

// What an instruction does, but for where it goes: two that differ only in which way round they
// test the same thing are the same
type Label = (Op, u8, u8, u8, u32);

fn label(n: &N) -> Label {
    match n.op {
        Op::JUMPIF | Op::JUMPIFNOT => (Op::JUMPIF, n.a, 0, 0, 0),
        Op::JUMPXEQKNIL | Op::JUMPXEQKB | Op::JUMPXEQKN | Op::JUMPXEQKS => (n.op, n.a, 0, 0, n.aux & 0x7fff_ffff),
        Op::LOADB => (n.op, n.a, n.b, 0, 0),
        op if is_fast(op) => (op, n.a, n.b, 0, n.aux),
        op if n.target.is_some() => (op, n.a, 0, 0, n.aux),
        op => (op, n.a, n.b, n.c, n.aux),
    }
}

// where it goes, in the order its label has it: on and on its jump, or when true and when false;
// and the call a fast call belongs to
fn outs(ns: &[N], k: usize) -> [Option<usize>; 3] {
    let n = &ns[k];
    let (a, b) = (next_of(ns, k).map(|s| go(ns, s)), jump_of(ns, k).map(|s| go(ns, s)));
    let swapped = n.op == Op::JUMPIF || matches!(n.op, Op::JUMPXEQKNIL | Op::JUMPXEQKB | Op::JUMPXEQKN | Op::JUMPXEQKS) && n.aux >> 31 == 0;
    let call = n.target.filter(|_| is_fast(n.op)).map(|t| live_from(ns, t)).filter(|&t| t < ns.len());
    if swapped {
        [b, a, call]
    } else if a.is_none() {
        // (one way on, whether it falls there or skips there)
        [b, None, call]
    } else {
        [a, b, call]
    }
}

// Whether two places do the same from there on. Pairs met again are taken as the same: they are
// unless something else tells them apart
fn same(ns: &[N], x: usize, y: usize) -> bool {
    let mut group: HashMap<usize, usize> = HashMap::default();
    fn find(group: &HashMap<usize, usize>, mut x: usize) -> usize {
        while let Some(&up) = group.get(&x) {
            x = up;
        }
        x
    }
    let mut work = vec![(x, y)];
    let mut effort = 0;
    while let Some((x, y)) = work.pop() {
        let (gx, gy) = (find(&group, x), find(&group, y));
        if gx == gy {
            continue;
        }
        effort += 1;
        if effort > 400 || label(&ns[x]) != label(&ns[y]) {
            return false;
        }
        group.insert(gx, gy);
        for (a, b) in outs(ns, x).into_iter().zip(outs(ns, y)) {
            match (a, b) {
                (Some(a), Some(b)) => work.push((a, b)),
                (None, None) => {}
                _ => return false,
            }
        }
    }
    true
}

// Tests of a value (nothing a metamethod can see) whose two ways do the same thing: no test
fn pointless(ns: &mut [N]) -> bool {
    let mut changed = false;
    let seen = reached(ns);
    let mut into = ways(ns, &seen).iter().map(Vec::len).collect::<Vec<_>>();
    for k in 0..ns.len() {
        if !seen[k] || !matches!(ns[k].op, Op::JUMPIF | Op::JUMPIFNOT | Op::JUMPXEQKNIL | Op::JUMPXEQKB | Op::JUMPXEQKN | Op::JUMPXEQKS) {
            continue;
        }
        let (Some(on), Some(to)) = (next_of(ns, k), jump_of(ns, k)) else { continue };
        let (x, y) = (go(ns, on), go(ns, to));
        // (it has to get somewhere: a loop of nothing but tests is one that never ends)
        if x == k || y == k || !same(ns, x, y) {
            continue;
        }
        // (the way that others go too is the original, the other the copy)
        let keep = if into[y] > into[x] { y } else { x };
        into[if keep == x { y } else { x }] -= 1;
        let n = &mut ns[k];
        n.op = Op::JUMP;
        (n.a, n.aux) = (0, 0);
        set_d(n, 0);
        n.target = Some(keep);
        changed = true;
    }
    changed
}

// Every instruction that does the same as another from there on becomes that one: what jumps to a
// copy of a block goes to the block again
fn merge(ns: &mut Vec<N>) -> bool {
    let seen = reached(ns);
    let nodes = (0..ns.len()).filter(|&k| seen[k] && !is_jump(ns[k].op)).collect::<Vec<_>>();
    let out = nodes.iter().map(|&k| outs(ns, k)).collect::<Vec<_>>();
    let mut class = vec![0usize; ns.len()];
    let mut count = 0;
    {
        let mut ids = HashMap::default();
        for &k in &nodes {
            let next = ids.len();
            class[k] = *ids.entry(label(&ns[k])).or_insert(next);
            count = ids.len();
        }
    }
    // (a jump that goes nowhere is its own kind)
    for k in (0..ns.len()).filter(|&k| seen[k] && is_jump(ns[k].op)) {
        class[k] = usize::MAX - k;
    }
    let mut settled = false;
    let mut ids = HashMap::default();
    ids.reserve(nodes.len());
    let mut new = vec![0usize; nodes.len()];
    // Long chains of repeated labels take one refinement round each; sixteen rounds are
    // already plenty for the compiler's own layouts in the corpus, while 400 rounds on
    // rewritten junk is slow when none of the early shapes lift.
    for _ in 0..16 {
        ids.clear();
        for (i, (&k, o)) in nodes.iter().zip(&out).enumerate() {
            let next = ids.len();
            new[i] = *ids.entry((class[k], o.map(|s| s.map(|s| class[s])))).or_insert(next);
        }
        let now = ids.len();
        for (i, &k) in nodes.iter().enumerate() {
            class[k] = new[i];
        }
        if now == count {
            settled = true;
            break;
        }
        count = now;
    }
    if !settled {
        return false;
    }
    // (the one the most ways lead to stays; returns are left where they are)
    let into = ways(ns, &seen);
    let mut keep: HashMap<usize, usize> = HashMap::default();
    for &k in &nodes {
        let e = keep.entry(class[k]).or_insert(k);
        if into[k].len() > into[*e].len() {
            *e = k;
        }
    }
    let kept = |s: usize| if is_jump(ns[s].op) || ns[s].op == Op::RETURN { s } else { keep[&class[s]] };
    // (what has to stay in one piece isn't cut: a fast call down to its call, a closure's
    // captures, a method call, and an open list with what takes it)
    let mut inside = vec![false; ns.len() + 1];
    for k in 0..ns.len() {
        if ns[k].gone {
            continue;
        }
        if is_fast(ns[k].op) {
            let end = ns[k].target.map_or(k, |t| live_from(ns, t)).min(ns.len() - 1);
            inside[k + 1..=end.max(k)].fill(true);
        }
        if ns[k].op == Op::CAPTURE {
            inside[k] = true;
        }
        if ns[k].op == Op::NAMECALL || ns[k].op == Op::CALL && ns[k].c == 0 || ns[k].op == Op::GETVARARGS && ns[k].b == 0 {
            inside[live_from(ns, k + 1)] = true;
        }
    }
    let (mut jumps, mut targets) = (Vec::new(), Vec::new());
    for &k in &nodes {
        if let Some(s) = next_of(ns, k).filter(|&s| !inside[s]).map(|s| go(ns, s)).filter(|&s| kept(s) != s) {
            jumps.push((k, kept(s)));
        }
        if let Some(s) = jump_of(ns, k).map(|s| go(ns, s)).filter(|&s| kept(s) != s) {
            targets.push((k, kept(s)));
        }
    }
    if jumps.is_empty() && targets.is_empty() {
        return false;
    }
    for (k, t) in targets {
        ns[k].target = Some(t);
    }
    insert_jumps(ns, jumps);
    true
}

// A jump to a return is that return, as the compiler has it from -O1 on
fn split_returns(ns: &mut [N]) -> bool {
    let mut changed = false;
    for k in 0..ns.len() {
        if ns[k].gone || !is_jump(ns[k].op) {
            continue;
        }
        let to = go(ns, k);
        if to != k && ns[to].op == Op::RETURN {
            let line = ns[k].line;
            ns[k] = N { line, old_pc: ns[k].old_pc, ..ns[to] };
            changed = true;
        }
    }
    changed
}

// A loop's jump back to a jump to its body goes to the body. (Where that's also where the loop
// goes when it's done, the body is the jump: a `break`)
fn straighten(ns: &mut [N]) -> bool {
    let mut changed = false;
    for k in 0..ns.len() {
        if ns[k].gone || !matches!(ns[k].op, Op::FORNLOOP | Op::FORGLOOP) {
            continue;
        }
        let Some(t) = jump_of(ns, k).filter(|&t| is_jump(ns[t].op)) else { continue };
        let body = go(ns, t);
        if next_of(ns, k).is_some_and(|s| go(ns, s) != body) {
            ns[k].target = Some(body);
            changed = true;
        }
    }
    // (and a counted loop that doesn't run at all goes where one that's done does, where those
    // are copies of the same thing)
    for p in 0..ns.len() {
        if ns[p].gone || ns[p].op != Op::FORNPREP {
            continue;
        }
        let (Some(body), Some(none)) = (next_of(ns, p), jump_of(ns, p)) else { continue };
        let body = go(ns, body);
        let step = (0..ns.len()).find(|&k| !ns[k].gone && ns[k].op == Op::FORNLOOP && ns[k].a == ns[p].a && jump_of(ns, k).map(|t| go(ns, t)) == Some(body));
        let Some(done) = step.and_then(|k| next_of(ns, k)).filter(|&d| d != none) else { continue };
        if same(ns, go(ns, none), go(ns, done)) {
            ns[p].target = Some(done);
            changed |= go(ns, none) != go(ns, done);
        }
    }
    changed
}

fn drop_unreached(ns: &mut [N], keep: &[bool]) {
    let seen = reached(ns);
    for k in 0..ns.len() {
        // (what normalize kept though nothing reaches it, a loop's end, stays)
        if !seen[k] && !keep.get(k).copied().unwrap_or(false) {
            ns[k].gone = true;
        }
    }
}

// How much to undo
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub enum Level {
    // tests that make no difference
    Tests,
    // and returns that share an exit
    Returns,
    // and copies of blocks
    Copies,
}

pub fn simplify(ns: &mut Vec<N>) -> bool {
    let unreached = |ns: &[N]| {
        let seen = reached(ns);
        (0..ns.len()).map(|k| !ns[k].gone && !seen[k]).collect::<Vec<_>>()
    };
    let mut changed = straighten(ns);
    // (each round undoes at least one test; a few are enough for tests inside tests)
    for _ in 0..32 {
        let keep = unreached(ns);
        let threaded = thread(ns);
        let grown = ns.len() != keep.len();
        if !grown {
            drop_unreached(ns, &keep);
        }
        let mut now = threaded;
        now |= coalesce(ns);
        now |= pointless(ns);
        if now {
            let keep = ns.iter().map(|n| n.paired.is_some() && !n.gone).collect::<Vec<_>>();
            drop_unreached(ns, &keep);
            drop_unread(ns);
        }
        changed |= now;
        if !now {
            break;
        }
    }
    changed
}

// what's done once nothing else is left to undo
pub fn finish(ns: &mut Vec<N>, level: Level) -> bool {
    let mut changed = false;
    if level >= Level::Copies && merge(ns) {
        changed = true;
        let keep = ns.iter().map(|n| n.paired.is_some() && !n.gone).collect::<Vec<_>>();
        drop_unreached(ns, &keep);
        straighten(ns);
    }
    if level >= Level::Returns {
        changed |= split_returns(ns);
    }
    changed |= straighten(ns);
    changed
}
