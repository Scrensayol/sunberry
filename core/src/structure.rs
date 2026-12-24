// Lays a function's blocks out as nested ifs and loops whatever order and jumps it came with, as
// the compiler would lay the source for that out, so the lifter reads it like any other function.
// What contains what comes from the dominator tree: a block belongs to the one every way to it
// goes through, loops are what leads back to their first block, and the blocks where ways meet
// come one after another behind the block that owns them. A jump that nesting can't say (Luau has
// no goto) copies what it goes to where that's short, or sets a flag that the code in between is
// skipped on. Only a loop with two ways in has no such layout.

use std::collections::HashSet;

use crate::{
    bytecode::{Insn, Op},
    liveness::{self, Regs},
    normalize::{N, dominators, invert, live_from, set_d},
    simplify::{go, live_after, next_of, jump_of, reached},
};

type Label = usize;

enum Item {
    Code(N, Option<Label>),
    Here(Label),
}

struct Block {
    // its instructions, but for how it ends
    body: Vec<usize>,
    // a test, a loop's instruction or a return
    end: Option<usize>,
    on: Option<usize>,
    to: Option<usize>,
}

struct Frame {
    // where the loop goes round, and where a `break` goes
    around: usize,
    out: Option<usize>,
    around_label: Label,
    out_label: Label,
    // flags set on the way out of it, for what's past more than its own end
    pending: Vec<usize>,
}

struct Layout<'a> {
    ns: &'a [N],
    blocks: Vec<Block>,
    order: Vec<usize>,
    // the ways into each block, but for those back to a loop's start
    into: Vec<Vec<usize>>,
    // each loop's first block and what's in it
    loops: Vec<(usize, Vec<bool>)>,
    // the blocks where ways meet, by the block they come behind: in its loop, or past it
    inside: Vec<Vec<usize>>,
    past: Vec<Vec<usize>>,
    live: Vec<Regs>,
    out: Vec<Item>,
    labels: usize,
    frames: Vec<Frame>,
    // blocks only a condition's own tests lead to
    owned: HashSet<usize>,
    // the blocks waiting further on, and how many loops they're in
    scopes: Vec<(usize, usize)>,
    flags: Vec<(usize, u8)>,
    raised: Vec<usize>,
    // where each loop put out so far went on, last first
    outs: Vec<Option<usize>>,
    top: u8,
    failed: bool,
    effort: usize,
    // how deep blocks are inside each other
    nested: usize,
}

fn is_test(op: Op) -> bool {
    use Op::*;
    matches!(op, JUMPIF | JUMPIFNOT | JUMPIFEQ | JUMPIFLE | JUMPIFLT | JUMPIFNOTEQ | JUMPIFNOTLE | JUMPIFNOTLT | JUMPXEQKNIL | JUMPXEQKB | JUMPXEQKN | JUMPXEQKS)
}

fn is_prep(op: Op) -> bool {
    matches!(op, Op::FORGPREP | Op::FORGPREP_INEXT | Op::FORGPREP_NEXT)
}

// only works something out
fn is_value(n: &N) -> bool {
    use Op::*;
    matches!(
        n.op,
        LOADNIL | LOADN | LOADK | LOADKX | MOVE | GETGLOBAL | GETUPVAL | GETIMPORT | GETTABLE | GETTABLEKS | GETTABLEN | ADD | SUB | MUL | DIV | MOD | POW | IDIV | ADDK | SUBK | MULK | DIVK | MODK | POWK
            | IDIVK | SUBRK | DIVRK | AND | OR | ANDK | ORK | CONCAT | NOT | MINUS | LENGTH | NAMECALL | FASTCALL | FASTCALL1 | FASTCALL2 | FASTCALL2K | FASTCALL3 | GETVARARGS
    ) || n.op == LOADB && n.c == 0
        || n.op == CALL && n.c != 1
}

// `max_stack`: flags go in registers past it, and it's moved past those
pub fn structure(ns: &[N], max_stack: &mut u8) -> Option<Vec<N>> {
    let mut l = Layout::new(ns, *max_stack)?;
    l.region(0, None, None);
    if l.failed {
        return None;
    }
    let out = l.finish()?;
    *max_stack = l.top;
    Some(out)
}

impl<'a> Layout<'a> {
    fn new(ns: &'a [N], top: u8) -> Option<Layout<'a>> {
        let seen = reached(ns);
        let entry = live_from(ns, 0);
        if entry >= ns.len() {
            return None;
        }
        let jumps = |n: &N| matches!(n.op, Op::JUMP | Op::JUMPX | Op::JUMPBACK) || n.op == Op::LOADB && n.c != 0;
        // blocks, a loop's own instruction always one of its own
        let mut leader = vec![false; ns.len() + 1];
        leader[entry] = true;
        for k in (0..ns.len()).filter(|&k| seen[k]) {
            let n = &ns[k];
            if let Some(t) = jump_of(ns, k) {
                leader[t] = true;
                leader[live_from(ns, k + 1)] = true;
            }
            if n.op == Op::RETURN {
                leader[live_from(ns, k + 1)] = true;
            }
            if matches!(n.op, Op::FORNLOOP | Op::FORGLOOP) {
                leader[k] = true;
            }
        }
        // (numbered from the entry; blocks that are only a jump aren't blocks)
        let start = go(ns, entry);
        let mut at = vec![usize::MAX; ns.len()];
        let mut starts = vec![start];
        at[start] = 0;
        let mut blocks = Vec::new();
        let mut i = 0;
        while i < starts.len() {
            let mut k = starts[i];
            let mut b = Block { body: Vec::new(), end: None, on: None, to: None };
            let mut find = |s: usize| {
                let s = go(ns, s);
                if at[s] == usize::MAX {
                    at[s] = starts.len();
                    starts.push(s);
                }
                at[s]
            };
            loop {
                let n = &ns[k];
                if n.op == Op::RETURN {
                    b.end = Some(k);
                    break;
                }
                if let Some(t) = jump_of(ns, k) {
                    if jumps(n) {
                        if n.op == Op::LOADB {
                            b.body.push(k);
                        } else if t == k {
                            // (a loop of nothing)
                            return None;
                        }
                        b.on = Some(find(t));
                    } else {
                        b.end = Some(k);
                        b.on = next_of(ns, k).map(&mut find);
                        b.to = Some(find(t));
                    }
                    break;
                }
                b.body.push(k);
                let next = next_of(ns, k)?;
                if leader[next] {
                    b.on = Some(find(next));
                    break;
                }
                k = next;
            }
            blocks.push(b);
            i += 1;
        }
        let nb = blocks.len();
        let edges = |b: usize| blocks[b].on.into_iter().chain(blocks[b].to).collect::<Vec<_>>();
        // depth first, what a test falls into before what it jumps to
        let mut order = Vec::with_capacity(nb);
        let mut state = vec![0u8; nb];
        let mut stack = vec![(0usize, 0usize)];
        state[0] = 1;
        while let Some(&mut (b, ref mut i)) = stack.last_mut() {
            let mut next = edges(b);
            next.reverse();
            if let Some(&s) = next.get(*i) {
                *i += 1;
                if state[s] == 0 {
                    state[s] = 1;
                    stack.push((s, 0));
                }
            } else {
                state[b] = 2;
                order.push(b);
                stack.pop();
            }
        }
        order.reverse();
        let mut place = vec![0; nb];
        order.iter().enumerate().for_each(|(i, &b)| place[b] = i);
        let idom = dominators(nb, &edges);
        let dominates = |a: usize, mut b: usize| {
            loop {
                if a == b {
                    return true;
                }
                match idom[b] {
                    Some(d) if d != b => b = d,
                    _ => return false,
                }
            }
        };
        let mut into = vec![Vec::new(); nb];
        let mut all = vec![Vec::new(); nb];
        let mut heads: Vec<(usize, Vec<bool>)> = Vec::new();
        for b in 0..nb {
            for s in edges(b) {
                all[s].push(b);
            }
        }
        for b in 0..nb {
            for s in edges(b) {
                if place[s] > place[b] {
                    into[s].push(b);
                    continue;
                }
                if !dominates(s, b) {
                    // (a loop with two ways in)
                    if std::env::var_os("SUNBERRY_TRACE_LAYOUT").is_some() {
                        eprintln!("structure: a loop with two ways in");
                    }
                    return None;
                }
                let i = heads.iter().position(|h| h.0 == s).unwrap_or_else(|| {
                    let mut l = vec![false; nb];
                    l[s] = true;
                    heads.push((s, l));
                    heads.len() - 1
                });
                let mut work = vec![b];
                while let Some(x) = work.pop() {
                    if !std::mem::replace(&mut heads[i].1[x], true) {
                        work.extend(&all[x]);
                    }
                }
            }
        }
        // (a for-in loop whose body always leaves is still one)
        for b in 0..nb {
            if blocks[b].end.is_some_and(|k| ns[k].op == Op::FORGLOOP) && !heads.iter().any(|h| h.0 == b) {
                let mut l = vec![false; nb];
                l[b] = true;
                heads.push((b, l));
            }
        }
        // (inner loops first)
        heads.sort_by_key(|h| (h.1.iter().filter(|x| **x).count(), place[h.0]));
        // where ways meet, behind the block all of them go through; out of the loops it's in that
        // the meeting point isn't
        let (mut inside, mut past) = (vec![Vec::new(); nb], vec![Vec::new(); nb]);
        for &y in &order {
            if into[y].len() < 2 {
                continue;
            }
            let mut z = idom[y]?;
            let mut out = false;
            for (h, l) in &heads {
                if l[z] && !l[y] && (*h != z || !out) {
                    z = *h;
                    out = true;
                }
            }
            if out { past[z].push(y) } else { inside[z].push(y) }
        }
        Some(Layout {
            ns,
            blocks,
            order: place,
            into,
            loops: heads,
            inside,
            past,
            live: live_after(ns),
            out: Vec::new(),
            labels: 0,
            frames: Vec::new(),
            owned: HashSet::new(),
            scopes: Vec::new(),
            flags: Vec::new(),
            raised: Vec::new(),
            outs: Vec::new(),
            top,
            failed: false,
            effort: 0,
            nested: 0,
        })
    }

    // (for diagnostics: where it gave up)
    fn fail(&mut self, line: u32) {
        if !self.failed && std::env::var_os("SUNBERRY_TRACE_LAYOUT").is_some() {
            eprintln!("structure gave up at {line}");
        }
        self.failed = true;
    }

    fn label(&mut self) -> Label {
        self.labels += 1;
        self.labels - 1
    }

    fn blank(&self, op: Op, a: u8) -> N {
        N { op, a, b: 0, c: 0, d: 0, aux: 0, target: None, gone: false, paired: None, line: 0, old_pc: 0 }
    }

    fn jump(&mut self, to: Label) {
        let n = self.blank(Op::JUMP, 0);
        self.out.push(Item::Code(n, Some(to)));
    }

    // control doesn't get past the last thing put out
    fn left(&self) -> bool {
        matches!(self.out.last(), Some(Item::Code(n, _)) if matches!(n.op, Op::JUMP | Op::JUMPBACK | Op::RETURN))
    }

    fn op(&self, b: usize) -> Option<Op> {
        self.blocks[b].end.map(|k| self.ns[k].op)
    }

    // The tests that make up one condition, from block x on: each reached only from the ones
    // before it, right after the last, and going where one of those does. `a and b`, `a or b`
    fn condition(&self, x: usize) -> Vec<usize> {
        let mut nodes = vec![x];
        if !self.op(x).is_some_and(is_test) {
            return nodes;
        }
        let (mut p, mut q) = (self.blocks[x].on, self.blocks[x].to);
        'more: loop {
            for (one, other) in [(p, q), (q, p)] {
                let (Some(one), Some(other)) = (one, other) else { return nodes };
                let b = &self.blocks[one];
                let last = &self.blocks[*nodes.last().unwrap()];
                if one == other
                    || nodes.contains(&one)
                    || !self.op(one).is_some_and(is_test)
                    || self.loops.iter().any(|l| l.0 == one)
                    || !self.into[one].iter().all(|p| nodes.contains(p))
                    || last.on != Some(one) && last.to != Some(one)
                    || last.on == last.to
                    || b.on != Some(other) && b.to != Some(other)
                    || b.on == b.to
                {
                    continue;
                }
                // (in the same loops, and nothing it works out is wanted later)
                if self.loops.iter().any(|l| l.1[x] != l.1[one]) {
                    continue;
                }
                let after = self.live[b.end.unwrap()];
                if !b.body.iter().all(|&k| is_value(&self.ns[k])) || b.body.iter().any(|&k| self.writes(k).intersect(after) != Regs::default()) {
                    continue;
                }
                nodes.push(one);
                (p, q) = (if b.on == Some(other) { b.to } else { b.on }, Some(other));
                continue 'more;
            }
            return nodes;
        }
    }

    fn writes(&self, k: usize) -> Regs {
        let n = &self.ns[k];
        liveness::writes(&Insn::from_parts(n.op, n.a, n.b, n.c, n.aux, 0))
    }

    // nothing else leads there
    fn alone(&self, t: usize) -> bool {
        self.into[t].len() == 1 || self.owned.contains(&t)
    }

    // short enough to write again: a few instructions, then a return or somewhere a jump reaches
    fn short(&self, t: usize, fall: Option<usize>) -> bool {
        let b = &self.blocks[t];
        if self.loops.iter().any(|l| l.0 == t) {
            return false;
        }
        match self.op(t) {
            Some(Op::RETURN) => b.body.len() <= 8 && !b.body.iter().any(|&k| matches!(self.ns[k].op, Op::NEWCLOSURE | Op::DUPCLOSURE)),
            None => b.body.len() <= 3 && b.body.iter().all(|&k| self.ns[k].op != Op::CALL && self.ns[k].op != Op::CAPTURE) && b.on.is_some_and(|s| self.direct(s, fall).is_some()),
            _ => false,
        }
    }

    // where a plain jump gets there: off the end (None), round the loop, or out of it
    fn direct(&self, t: usize, fall: Option<usize>) -> Option<Option<Label>> {
        if fall == Some(t) {
            return Some(None);
        }
        let f = self.frames.last()?;
        if t == f.around {
            Some(Some(f.around_label))
        } else if f.out == Some(t) {
            Some(Some(f.out_label))
        } else {
            None
        }
    }

    fn go(&mut self, t: usize, fall: Option<usize>) {
        self.effort += 1;
        // (deeper than anyone nests code, and than the stack holds)
        if self.failed || self.effort > 200_000 || self.nested > 200 {
            if std::env::var_os("SUNBERRY_TRACE_LAYOUT").is_some() && !self.failed {
                eprintln!("structure: too deep at block {t}, order {}, loops {:?}, frames {:?}", self.order[t], self.loops.iter().map(|l| l.0).collect::<Vec<_>>(), self.frames.iter().map(|f| (f.around, f.out)).collect::<Vec<_>>());
            }
            self.fail(line!());
            return;
        }
        self.nested += 1;
        match self.direct(t, fall) {
            Some(None) => {}
            Some(Some(l)) => self.jump(l),
            // (round or out of a loop further out)
            None if self.frames.iter().any(|f| f.around == t || f.out == Some(t)) => self.raise(t),
            None if self.alone(t) => self.region(t, fall, None),
            None if self.short(t, fall) => self.node(t, fall),
            None => self.raise(t),
        }
        self.nested -= 1;
    }

    fn flag(&mut self, t: usize) -> u8 {
        if let Some(f) = self.flags.iter().find(|f| f.0 == t) {
            return f.1;
        }
        if self.top >= 250 {
            self.fail(line!());
            return 0;
        }
        self.top += 1;
        self.flags.push((t, self.top - 1));
        self.top - 1
    }

    // how many loops deep the code a jump to t goes on from is
    fn depth(&self, t: usize) -> Option<usize> {
        // (round or out of a loop further out: from inside that loop)
        let frame = self.frames.iter().rposition(|f| f.around == t || f.out == Some(t)).map(|i| i + 1);
        frame.or_else(|| self.scopes.iter().rev().find(|s| s.0 == t).map(|s| s.1))
    }

    // a jump past other code: a flag for that code to be skipped on, and out of the loop
    fn raise(&mut self, t: usize) {
        let Some(depth) = self.depth(t) else {
            self.fail(line!());
            return;
        };
        let f = self.flag(t);
        let mut n = self.blank(Op::LOADB, f);
        n.b = 1;
        self.out.push(Item::Code(n, None));
        if !self.raised.contains(&t) {
            self.raised.push(t);
        }
        if self.frames.len() > depth {
            let frame = self.frames.last_mut().unwrap();
            if !frame.pending.contains(&t) {
                frame.pending.push(t);
            }
            let out = frame.out_label;
            self.jump(out);
        }
    }

    fn lower(&mut self, at: usize, ts: &[usize]) {
        for t in ts {
            if let Some(&(_, r)) = self.flags.iter().find(|f| f.0 == *t) {
                let n = self.blank(Op::LOADB, r);
                self.out.insert(at, Item::Code(n, None));
            }
        }
    }

    // tests whether any flag set on the way here says to skip what comes next; where it goes then
    fn guard(&mut self, but: Option<usize>) -> Option<Label> {
        let here = self.frames.len();
        let set = self.raised.iter().copied().filter(|&t| Some(t) != but && self.depth(t) == Some(here)).collect::<Vec<_>>();
        if set.is_empty() {
            return None;
        }
        let skip = self.label();
        for t in set {
            let f = self.flag(t);
            let n = self.blank(Op::JUMPIF, f);
            self.out.push(Item::Code(n, Some(skip)));
        }
        Some(skip)
    }

    // Everything block x comes before on every way: x itself, or the loop it starts, then the
    // blocks where ways from it meet, in order
    fn region(&mut self, x: usize, fall: Option<usize>, prep: Option<usize>) {
        if self.failed {
            return;
        }
        let looping = self.loops.iter().position(|l| l.0 == x);
        let nodes = self.condition(x);
        let mine = |l: &Self, t: usize| l.into[t].iter().all(|p| nodes.contains(p));
        for &z in &nodes {
            for t in self.blocks[z].on.into_iter().chain(self.blocks[z].to) {
                if mine(self, t) {
                    self.owned.insert(t);
                }
            }
        }
        let mut inside = nodes.iter().flat_map(|&z| self.inside[z].clone()).filter(|t| !self.owned.contains(t) && !self.frames.iter().any(|f| f.around == *t)).collect::<Vec<_>>();
        inside.sort_by_key(|&t| self.order[t]);
        let past = if looping.is_some() { self.past[x].clone() } else { Vec::new() };
        match looping {
            None => self.chain(&inside, fall, |l, fall| l.node(x, fall)),
            Some(i) => {
                let start = self.out.len();
                self.chain(&past, fall, |l, fall| l.looped(x, i, &inside, fall, prep));
                // (one for the way out of this loop, from one inside it)
                if let Some(out) = self.outs.pop().flatten().filter(|out| !past.contains(out) && self.scopes.iter().all(|s| s.0 != *out)) {
                    self.lower(start, &[out]);
                }
            }
        }
    }

    fn chain(&mut self, ys: &[usize], fall: Option<usize>, first: impl FnOnce(&mut Self, Option<usize>)) {
        let start = self.out.len();
        let depth = self.frames.len();
        for &y in ys.iter().rev() {
            self.scopes.push((y, depth));
        }
        first(self, ys.first().copied().or(fall));
        for (i, &y) in ys.iter().enumerate() {
            self.scopes.pop();
            self.raised.retain(|&t| t != y);
            // (what's raised for y itself has got there)
            let skip = self.guard(None);
            self.region(y, ys.get(i + 1).copied().or(fall), None);
            if let Some(skip) = skip {
                self.out.push(Item::Here(skip));
            }
        }
        self.lower(start, ys);
    }

    fn node(&mut self, x: usize, fall: Option<usize>) {
        self.body(x);
        let (on, to) = (self.blocks[x].on, self.blocks[x].to);
        let Some(end) = self.blocks[x].end else {
            match on {
                Some(t) => self.go(t, fall),
                None => self.failed = true,
            }
            return;
        };
        let n = self.ns[end];
        match n.op {
            Op::RETURN => self.out.push(Item::Code(n, None)),
            Op::FORNPREP => match on {
                // (its body: a loop, or one that always leaves)
                Some(body) if self.loops.iter().any(|l| l.0 == body) => self.region(body, fall, Some(x)),
                Some(body) => self.counted(x, body, None, &[], fall),
                None => self.failed = true,
            },
            op if is_prep(op) => match to {
                Some(l) if self.op(l) == Some(Op::FORGLOOP) => self.region(l, fall, Some(x)),
                _ => self.failed = true,
            },
            op if is_test(op) => self.test(x, fall),
            _ => self.failed = true,
        }
    }

    fn body(&mut self, x: usize) {
        let body = self.blocks[x].body.clone();
        for (i, &k) in body.iter().enumerate() {
            let mut n = self.ns[k];
            if n.op == Op::LOADB {
                n.c = 0;
                n.target = None;
            }
            // (a fast call's own call is in the same block: how far on)
            if let Some(t) = n.target {
                let t = live_from(self.ns, t);
                match body[i..].iter().position(|&j| j == t) {
                    Some(on) => n.target = Some(on),
                    None => self.failed = true,
                }
            }
            n.paired = None;
            self.out.push(Item::Code(n, None));
        }
    }

    fn test(&mut self, x: usize, fall: Option<usize>) {
        let nodes = self.condition(x);
        let last = *nodes.last().unwrap();
        let (Some(mut then), Some(mut other)) = (self.blocks[last].on, self.blocks[last].to) else {
            self.fail(line!());
            return;
        };
        let end = self.label();
        let place = |l: &Self, t: usize| l.direct(t, fall).map(|d| d.unwrap_or(end));
        // the way that needs code goes first, and one that ends the function before one that
        // doesn't (`if not x then return end`)
        let leaves = |l: &Self, t: usize| l.op(t) == Some(Op::RETURN) && place(l, t).is_none();
        let turn = then != other
            && match (place(self, then), place(self, other)) {
                (Some(_), None) => true,
                (None, None) => leaves(self, other) && !leaves(self, then),
                _ => false,
            };
        if turn {
            std::mem::swap(&mut then, &mut other);
        }
        let then_label = self.label();
        let other_label = place(self, other).unwrap_or_else(|| self.label());
        let starts = nodes.iter().map(|_| self.label()).collect::<Vec<_>>();
        for (i, &z) in nodes.iter().enumerate() {
            if i > 0 {
                self.out.push(Item::Here(starts[i]));
                self.body(z);
            }
            let (on, to) = (self.blocks[z].on.unwrap(), self.blocks[z].to.unwrap());
            let next = nodes.get(i + 1).copied().unwrap_or(then);
            let mut n = self.ns[self.blocks[z].end.unwrap()];
            let mut goes = to;
            if on != next {
                if !invert(&mut n) {
                    self.fail(line!());
                    return;
                }
                goes = on;
            }
            let label = match nodes.iter().position(|&m| m == goes) {
                Some(j) => starts[j],
                None if goes == other => other_label,
                None => then_label,
            };
            n.target = None;
            self.out.push(Item::Code(n, Some(label)));
        }
        self.out.push(Item::Here(then_label));
        self.go(then, fall);
        if then != other && place(self, other).is_none() {
            if !self.left() {
                self.jump(end);
            }
            self.out.push(Item::Here(other_label));
            self.go(other, fall);
        }
        self.out.push(Item::Here(end));
    }

    // where a loop's `break` goes: where its own test does, first or last
    fn way_out(&self, x: usize, i: usize) -> Option<usize> {
        let l = &self.loops[i].1;
        let leaving = |b: usize| self.blocks[b].on.into_iter().chain(self.blocks[b].to).find(|&t| !l[t]);
        let nodes = self.condition(x);
        if let Some(t) = nodes.iter().find_map(|&z| leaving(z)) {
            return Some(t);
        }
        let back = (0..self.blocks.len()).filter(|&b| l[b] && self.blocks[b].on.into_iter().chain(self.blocks[b].to).any(|t| t == x));
        if let Some(t) = back.filter_map(leaving).min_by_key(|&t| self.order[t]) {
            return Some(t);
        }
        // (or where most ways out do, but for ones that only return)
        let mut ways = Vec::new();
        for b in (0..l.len()).filter(|&b| l[b]) {
            ways.extend(self.blocks[b].on.into_iter().chain(self.blocks[b].to).filter(|&t| !l[t]));
        }
        let count = |t: usize| ways.iter().filter(|&&w| w == t).count();
        ways.iter().copied().max_by_key(|&t| (self.op(t) != Some(Op::RETURN), count(t), std::cmp::Reverse(self.order[t])))
    }

    fn looped(&mut self, x: usize, i: usize, inside: &[usize], fall: Option<usize>, prep: Option<usize>) {
        match prep.map(|p| (p, self.op(p).unwrap())) {
            Some((p, Op::FORNPREP)) => self.counted(p, x, Some(i), inside, fall),
            Some((p, _)) => {
                // for ... in: the body, then the instruction that goes round
                let (Some(body), Some(out)) = (self.blocks[x].to, self.blocks[x].on) else {
                    self.fail(line!());
                    return;
                };
                if self.into[x] != [p] || !self.alone(body) || !self.blocks[x].body.is_empty() {
                    self.fail(line!());
                    return;
                }
                let (around_label, out_label, start) = (self.label(), self.label(), self.label());
                let mut n = self.ns[self.blocks[p].end.unwrap()];
                n.target = None;
                self.out.push(Item::Code(n, Some(around_label)));
                self.out.push(Item::Here(start));
                self.frames.push(Frame { around: x, out: Some(out), around_label, out_label, pending: Vec::new() });
                let at = self.out.len();
                self.chain(inside, Some(x), |l, fall| l.go(body, fall));
                self.lower(at, &[x]);
                self.out.push(Item::Here(around_label));
                let mut n = self.ns[self.blocks[x].end.unwrap()];
                n.target = None;
                self.out.push(Item::Code(n, Some(start)));
                self.done(fall);
            }
            None => {
                if self.op(x).is_some_and(|op| matches!(op, Op::FORNLOOP | Op::FORGLOOP)) {
                    self.fail(line!());
                    return;
                }
                let out = self.way_out(x, i);
                let (around_label, out_label, start) = (self.label(), self.label(), self.label());
                self.out.push(Item::Here(start));
                self.frames.push(Frame { around: x, out, around_label, out_label, pending: Vec::new() });
                let at = self.out.len();
                self.chain(inside, Some(x), |l, fall| l.node(x, fall));
                self.lower(at, &[x]);
                self.out.push(Item::Here(around_label));
                let n = self.blank(Op::JUMPBACK, 0);
                self.out.push(Item::Code(n, Some(start)));
                self.done(fall);
            }
        }
    }

    // for i = a, b, c: FORNPREP, the body, FORNLOOP
    fn counted(&mut self, p: usize, body: usize, i: Option<usize>, inside: &[usize], fall: Option<usize>) {
        let prep = self.ns[self.blocks[p].end.unwrap()];
        let Some(out) = self.blocks[p].to else {
            self.fail(line!());
            return;
        };
        let step = |b: usize| self.op(b) == Some(Op::FORNLOOP) && self.ns[self.blocks[b].end.unwrap()].a == prep.a;
        let round = i.and_then(|i| (0..self.blocks.len()).find(|&b| self.loops[i].1[b] && step(b) && self.blocks[b].to == Some(body)));
        // (every way round is the loop's own step, which goes on where the loop not running does)
        let back = |b: usize| self.blocks[b].on.into_iter().chain(self.blocks[b].to).any(|t| t == body);
        let odd = i.is_some_and(|i| {
            round.is_none_or(|r| self.blocks[r].on != Some(out) || !self.blocks[r].body.is_empty()) || (0..self.blocks.len()).any(|b| self.loops[i].1[b] && back(b) && Some(b) != round)
        });
        if odd || self.into[body] != [p] {
            self.fail(line!());
            return;
        }
        let (around_label, out_label, start) = (self.label(), self.label(), self.label());
        let mut n = prep;
        n.target = None;
        self.out.push(Item::Code(n, Some(out_label)));
        self.out.push(Item::Here(start));
        let around = round.unwrap_or(usize::MAX);
        self.frames.push(Frame { around, out: Some(out), around_label, out_label, pending: Vec::new() });
        let at = self.out.len();
        let inside = inside.iter().copied().filter(|&t| t != around).collect::<Vec<_>>();
        self.chain(&inside, round, |l, fall| if i.is_some() { l.node(body, fall) } else { l.go(body, fall) });
        self.lower(at, &[around]);
        self.out.push(Item::Here(around_label));
        let mut n = self.blank(Op::FORNLOOP, prep.a);
        if let Some(r) = round {
            n = self.ns[self.blocks[r].end.unwrap()];
            n.target = None;
        }
        self.out.push(Item::Code(n, Some(start)));
        self.done(fall);
    }

    // past a loop's end: what left it for somewhere further goes on there, the rest where the loop
    // goes on
    fn done(&mut self, fall: Option<usize>) {
        let frame = self.frames.pop().unwrap();
        self.outs.push(frame.out);
        self.raised.retain(|t| Some(*t) != frame.out && *t != frame.around);
        self.out.push(Item::Here(frame.out_label));
        for t in frame.pending {
            let Some(depth) = self.depth(t) else {
                self.fail(line!());
                return;
            };
            if self.frames.is_empty() || self.frames.len() < depth {
                continue;
            }
            let outer = self.frames.last().unwrap();
            let to = if t == outer.around {
                outer.around_label
            } else if outer.out == Some(t) || self.frames.len() > depth {
                outer.out_label
            } else {
                continue;
            };
            let past = outer.around == t || outer.out == Some(t);
            let f = self.flag(t);
            let skip = self.label();
            let n = self.blank(Op::JUMPIFNOT, f);
            self.out.push(Item::Code(n, Some(skip)));
            self.jump(to);
            self.out.push(Item::Here(skip));
            let outer = self.frames.last_mut().unwrap();
            if !past && !outer.pending.contains(&t) {
                outer.pending.push(t);
            }
        }
        if let Some(out) = frame.out
            && self.direct(out, fall) != Some(None)
        {
            let skip = self.guard(Some(out));
            self.go(out, fall);
            if let Some(skip) = skip {
                self.out.push(Item::Here(skip));
            }
        }
    }

    fn finish(&mut self) -> Option<Vec<N>> {
        let mut at = vec![usize::MAX; self.labels];
        let mut count = 0;
        for item in &self.out {
            match item {
                Item::Here(l) => at[*l] = count,
                Item::Code(..) => count += 1,
            }
        }
        let mut code = Vec::with_capacity(count + 1);
        for item in &self.out {
            if let Item::Code(n, to) = item {
                let mut n = *n;
                n.target = to.map(|l| at[l]).or(n.target.map(|on| code.len() + on));
                if matches!(n.op, Op::JUMP | Op::JUMPBACK) {
                    set_d(&mut n, 0);
                }
                code.push(n);
            }
        }
        if code.iter().any(|n| n.target.is_some_and(|t| t >= code.len())) || code.last().is_none_or(|n| !matches!(n.op, Op::RETURN | Op::JUMPBACK | Op::JUMP)) {
            let mut n = self.blank(Op::RETURN, 0);
            n.b = 1;
            code.push(n);
        }
        Some(code)
    }
}
