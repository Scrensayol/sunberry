// Loops Luau unrolled: from O2 up, a small `for i = 1, 3` is its body three times over, with i's
// values folded into each. Every copy is the same instructions on the same registers and on the same
// lines, which nothing else gives but a function inlined twice, whose lines are its own.

use std::collections::VecDeque;

use crate::map::{HashMap, HashSet};

use crate::{
    ast::{BinOp, Capture, Expr, Field, Function, Put, Stmt},
    bytecode::{Chunk, Constant, Insn, Op},
};

// What every copy of a loop's body has in it: the globals, fields and methods it names, and
// whether it calls anything or makes a function
#[derive(Clone, Default, PartialEq, Eq, Hash)]
pub struct Says {
    names: Vec<Vec<u8>>,
    calls: bool,
    makes: bool,
}

// How many times over the code of each unrolled loop is there, in the order they come in, and what
// every copy says. Without line info only longer runs count, and only
// in code that was optimized that far
pub struct Evidence {
    pub counts: Vec<(usize, Says)>,
    pub sure: bool,
}

pub struct Run {
    // pcs from and to, and what's in there how many times
    pub from: usize,
    pub to: usize,
    copies: usize,
    says: Says,
}

pub fn evidence(chunk: &Chunk, id: usize, ranges: &[Range], optimized: bool) -> Evidence {
    let sure = chunk.protos[id].lines.is_some();
    if !sure && !optimized {
        return Evidence { counts: Vec::new(), sure };
    }
    Evidence { counts: runs(chunk, id, ranges).into_iter().map(|r| (r.copies, r.says)).collect(), sure }
}

fn line_of(lines: Option<&[u32]>, i: &Insn) -> u32 {
    lines.and_then(|l| l.get(i.pc).copied()).unwrap_or(0)
}

fn foreign_line(
    foreign: &mut HashMap<(u32, bool), bool>,
    ranges: &[Range],
    id: usize,
    own: Range,
    line: u32,
    made_here: bool,
) -> bool {
    *foreign.entry((line, made_here)).or_insert_with(|| {
        ranges.iter().enumerate().any(|(other, r)| {
            other != id
                && r.is_some_and(|(from, to)| line >= from + u32::from(made_here) && line <= to && !own.is_some_and(|(f, t)| from <= f && t <= to))
        })
    })
}

fn body_inlined(
    body: &[&Insn],
    lines: Option<&[u32]>,
    foreign: &mut HashMap<(u32, bool), bool>,
    ranges: &[Range],
    id: usize,
    own: Range,
) -> bool {
    if lines.is_none() {
        return false;
    }
    let made = if body.iter().any(|i| matches!(i.op, Op::NEWCLOSURE | Op::DUPCLOSURE)) {
        body.iter().filter(|i| matches!(i.op, Op::NEWCLOSURE | Op::DUPCLOSURE)).map(|i| line_of(lines, i)).collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    body.iter().any(|i| {
        let line = line_of(lines, i);
        foreign_line(foreign, ranges, id, own, line, made.contains(&line))
    })
}

pub fn runs(chunk: &Chunk, id: usize, ranges: &[Range]) -> Vec<Run> {
    let p = &chunk.protos[id];
    let all = p.insns();
    // (a constant can be loaded for one round and part of the instruction in the next)
    let constant = |op: Op| matches!(op, Op::LOADN | Op::LOADK | Op::LOADKX | Op::LOADB | Op::LOADNIL);
    let insns = all.iter().filter(|i| !constant(i.op)).collect::<Vec<_>>();
    let lines = p.lines.as_deref();
    let line = |i: &Insn| line_of(lines, i);
    let own = ranges[id];
    let mut foreign = HashMap::default();
    let tokens = insns
        .iter()
        .map(|i| {
            let op = match i.op {
                Op::ADDK => Op::ADD,
                Op::SUBK | Op::SUBRK => Op::SUB,
                Op::MULK => Op::MUL,
                Op::DIVK | Op::DIVRK => Op::DIV,
                Op::MODK => Op::MOD,
                Op::POWK => Op::POW,
                Op::IDIVK => Op::IDIV,
                // (the last round's jumps to a `return` right after the loop are that `return`)
                Op::RETURN | Op::JUMPX => Op::JUMP,
                Op::SETTABLEN => Op::SETTABLE,
                Op::GETTABLEN => Op::GETTABLE,
                op => op,
            };
            // (a name is the same every time)
            let name = match op {
                Op::SETTABLEKS | Op::GETTABLEKS | Op::NAMECALL | Op::GETGLOBAL | Op::SETGLOBAL => i.aux,
                Op::GETIMPORT => i.d() as u32,
                _ => 0,
            };
            (op, if op == Op::JUMP { 0 } else { i.a }, name, line(i))
        })
        .collect::<Vec<_>>();
    let mut on_line = HashMap::<u32, Vec<usize>>::default();
    tokens.iter().enumerate().for_each(|(j, t)| on_line.entry(t.3).or_default().push(j));
    // Every distinct token on a line, so "is this whole body alone on its lines" is not
    // quadratic in the number of tokens on a long one (a minified file can have all code on
    // one line).
    let mut unique_on_line = HashMap::<u32, Vec<(Op, u8, u32, u32)>>::default();
    let mut seen_on_line = HashMap::<u32, HashSet<(Op, u8, u32, u32)>>::default();
    for t in &tokens {
        if seen_on_line.entry(t.3).or_default().insert(*t) {
            unique_on_line.entry(t.3).or_default().push(*t);
        }
    }
    let mut makers = Vec::with_capacity(tokens.len() + 1);
    makers.push(0usize);
    for t in &tokens {
        let made = usize::from(matches!(t.0, Op::NEWCLOSURE | Op::DUPCLOSURE));
        makers.push(makers.last().unwrap() + made);
    }
    let least = if lines.is_some() { 2 } else { 3 };
    let mut out = Vec::new();
    let mut k = 0;
    while k < tokens.len() {
        let most = MOST_INSNS.min((tokens.len() - k) / 2);
        let repeats = |n: usize| {
            // (quick to rule out)
            if tokens[k] != tokens[k + n] {
                return None;
            }
            // Most candidates on a line belonging to another function are rejected by the
            // `inlined` check at the end. Do not compare long runs or scan the whole line for
            // them first when the body cannot make a closure at all.
            if lines.is_some() && makers[k] == makers[k + n] {
                let line = tokens[k].3;
                if foreign_line(&mut foreign, ranges, id, own, line, false) {
                    return None;
                }
            }
            // (something has to happen in it, and with other code on the same lines, as in a minified
            // script, they tell nothing. Before the rest is compared: a line can be all there is)
            let does = |t: &(Op, u8, u32, u32)| matches!(t.0, Op::CALL | Op::CALLFB | Op::SETTABLE | Op::SETTABLEKS | Op::SETUPVAL | Op::SETGLOBAL | Op::SETLIST) || is_math(t.0);
            let body = &tokens[k..k + n];
            let alone = |t: &(Op, u8, u32, u32)| unique_on_line.get(&t.3).is_none_or(|all| all.len() <= n && all.iter().all(|u| body.contains(u)));
            if !body.iter().any(does) || lines.is_some() && !body.iter().all(alone) {
                return None;
            }
            let mut copies = 1;
            while k + (copies + 1) * n <= tokens.len() && tokens[k..k + n] == tokens[k + copies * n..k + (copies + 1) * n] {
                copies += 1;
            }
            if copies < least {
                return None;
            }
            (!body_inlined(&insns[k..k + n], lines, &mut foreign, ranges, id, own)).then_some((n, copies))
        };
        // (with lines, only what's on the same one can be the same)
        let found = if lines.is_some() {
            let same = &on_line[&tokens[k].3];
            same[same.partition_point(|&j| j <= k)..].iter().map(|j| j - k).take_while(|&n| n <= most).find_map(repeats)
        } else {
            (1..=most).find_map(repeats)
        };
        let Some((n, copies)) = found else {
            k += 1;
            continue;
        };
        let names = |c: usize| {
            let mut out = Vec::new();
            for i in &insns[k + c * n..k + (c + 1) * n] {
                match i.op {
                    Op::GETGLOBAL | Op::SETGLOBAL | Op::NAMECALL | Op::GETTABLEKS | Op::SETTABLEKS => out.extend(p.string(i.aux)),
                    Op::GETIMPORT => {
                        if let Some(Constant::Import(path)) = p.constants.get(i.d() as usize) {
                            out.extend(path.iter().filter_map(|&k| p.string(k)));
                        }
                    }
                    _ => {}
                }
            }
            out
        };
        let (first, last) = (names(0), names(copies - 1));
        let has = |ops: &[Op]| insns[k..k + n].iter().any(|i| ops.contains(&i.op));
        let says = Says {
            names: first.into_iter().filter(|s| last.contains(s)).map(|s| s.to_vec()).collect(),
            calls: has(&[Op::CALL, Op::CALLFB]),
            makes: has(&[Op::NEWCLOSURE, Op::DUPCLOSURE]),
        };
        // (with the constants loaded for the first round)
        let first = all.partition_point(|i| i.pc < insns[k].pc);
        let loads = all[..first].iter().rev().take_while(|i| constant(i.op) && insns[k..k + n].iter().any(|j| line(i) == line(j))).count();
        // (any two numbers count evenly: two copies are only a loop if it counts by one)
        if copies == 2 {
            let second = all.partition_point(|i| i.pc < insns[k + n].pc);
            let numbers = |body: &[Insn]| {
                let number = |i: &Insn| match i.op {
                    Op::LOADN => Some(i.d() as i32),
                    Op::SETTABLEN | Op::GETTABLEN => Some(i32::from(i.c) + 1),
                    _ => None,
                };
                body.iter().filter_map(number).collect::<Vec<_>>()
            };
            let end = all.partition_point(|i| i.pc <= insns[k + 2 * n - 1].pc);
            let own = all[first..second].iter().rev().take_while(|i| constant(i.op)).count();
            let (a, b) = (numbers(&all[first - loads..second - own]), numbers(&all[second - own..end]));
            let steps = a.iter().rev().zip(b.iter().rev()).map(|(a, b)| (b - a).abs()).filter(|&s| s != 0).collect::<Vec<_>>();
            if !steps.is_empty() && !steps.contains(&1) {
                k += 1;
                continue;
            }
        }
        out.push(Run { from: all[first - loads].pc, to: insns[k + n * copies - 1].pc + 1, copies, says });
        k += n * copies;
    }
    out
}

const MOST_INSNS: usize = 120;

fn is_math(op: Op) -> bool {
    use Op::*;
    matches!(op, ADD | SUB | MUL | DIV | MOD | POW | IDIV | ADDK | SUBK | MULK | DIVK | MODK | POWK | IDIVK | CONCAT | SUBRK | DIVRK)
}

// the first and last line of each function that says
pub type Range = Option<(u32, u32)>;

pub fn ranges(chunk: &Chunk) -> Vec<Range> {
    chunk
        .protos
        .iter()
        .enumerate()
        .map(|(id, p)| {
            let lines = p.lines.as_ref().filter(|_| id != chunk.main && p.line_defined > 0)?;
            // (its own code only: what's inlined into it may come from further down)
            let end = p.insns().iter().rev().find(|i| i.op == Op::RETURN).and_then(|i| lines.get(i.pc).copied())?;
            Some((p.line_defined, end.max(p.line_defined)))
        })
        .collect()
}

pub fn reroll(function: &mut Function, evidence: Evidence) {
    if evidence.counts.is_empty() {
        return;
    }
    let mut left = Left::new(evidence.counts);
    let mut names = function.names.len() as u32;
    // (a local used outside of what would be its loop)
    let mut uses = HashMap::default();
    count(&function.body, &mut uses);
    block(&mut function.body, &mut left, evidence.sure, &uses, &mut names);
    while function.names.len() < names as usize {
        function.names.push(None);
        if !function.regs.is_empty() {
            function.regs.push((u8::MAX, Put::Computed));
        }
        function.types.push(crate::types::ANY);
    }
}

fn count(body: &[Stmt], uses: &mut HashMap<u32, usize>) {
    let mut refs = Vec::new();
    body.iter().for_each(|s| crate::lift::stmt_refs(s, &mut refs));
    refs.into_iter().for_each(|l| *uses.entry(l).or_default() += 1);
}

const MOST_STMTS: usize = 12;

// The loops still to find, those with the most copies first, and of the same the one that comes
// first. What's there many times is only tried once, and one of them goes when it's found
struct Left(Vec<(usize, Says, VecDeque<usize>)>);

impl Left {
    fn new(counts: Vec<(usize, Says)>) -> Left {
        let mut at = std::collections::HashMap::<(usize, Says), VecDeque<usize>>::new();
        for (i, one) in counts.into_iter().enumerate() {
            at.entry(one).or_default().push_back(i);
        }
        let mut left = Left(at.into_iter().map(|((copies, says), at)| (copies, says, at)).collect());
        left.sort();
        left
    }

    fn sort(&mut self) {
        self.0.sort_unstable_by_key(|l| (std::cmp::Reverse(l.0), l.2[0]));
    }

    fn take(&mut self, at: usize) {
        self.0[at].2.pop_front();
        if self.0[at].2.is_empty() {
            self.0.remove(at);
        }
        self.sort();
    }
}

fn block(body: &mut Vec<Stmt>, left: &mut Left, sure: bool, uses: &HashMap<u32, usize>, names: &mut u32) {
    let mut i = 0;
    while i < body.len() && !left.0.is_empty() {
        let found = left.0.iter().enumerate().find_map(|(at, (copies, says, _))| {
            let copies = *copies;
            let max_n = MOST_STMTS.min((body.len() - i) / copies);
            let mut seen = SaysSeen::new(says);
            seen.add(&body[i]);
            let fits1 = seen.matches();
            if fits1 && max_n >= 1 && let Some(s) = copy(&body[i..i + copies], 1, copies, sure, uses, names) {
                return Some((copies, at, vec![s]));
            }
            for n in 2..=max_n {
                seen.add(&body[i + n - 1]);
                if !seen.matches() {
                    continue;
                }
                if let Some(s) = copy(&body[i..i + n * copies], n, copies, sure, uses, names) {
                    return Some((n * copies, at, vec![s]));
                }
            }
            if fits1 && let Some(s) = gathered(&body[i], copies, names) {
                return Some((1, at, s));
            }
            None
        });
        if let Some((n, at, stmts)) = found {
            left.take(at);
            let added = stmts.len();
            body.splice(i..i + n, stmts);
            i += added;
            continue;
        }
        for nested in body[i].bodies_mut() {
            block(nested, left, sure, uses, names);
        }
        i += 1;
    }
}

// Whether the statements read so far call and make what a copy does, and name everything it names
struct SaysSeen<'a> {
    says: &'a Says,
    calls: bool,
    makes: bool,
    listed: u128,
    extra: Vec<bool>,
}

impl<'a> SaysSeen<'a> {
    fn new(says: &'a Says) -> Self {
        let extra = if says.names.len() > 128 { vec![false; says.names.len() - 128] } else { Vec::new() };
        SaysSeen { says, calls: false, makes: false, listed: 0, extra }
    }

    fn matches(&self) -> bool {
        self.calls == self.says.calls
            && self.makes == self.says.makes
            && if self.says.names.len() <= 128 {
                let want = if self.says.names.len() == 128 { u128::MAX } else { (1u128 << self.says.names.len()) - 1 };
                self.listed & want == want
            } else {
                self.listed == u128::MAX && self.extra.iter().all(|&b| b)
            }
    }

    fn add(&mut self, s: &Stmt) {
        crate::lift::stmt_exprs(s, &mut |e| self.expr(e));
        for b in s.bodies() {
            for s in b {
                self.add(s);
            }
        }
    }

    fn name(&mut self, name: &[u8]) {
        for (i, s) in self.says.names.iter().enumerate() {
            if s.as_slice() == name {
                if i < 128 {
                    self.listed |= 1 << i;
                } else {
                    self.extra[i - 128] = true;
                }
            }
        }
    }

    fn expr(&mut self, e: &Expr) {
        match e {
            Expr::Global(name) | Expr::String(name) | Expr::RuntimeKey(name) => self.name(name),
            Expr::Index(a, b) | Expr::Binary(_, a, b) => {
                self.expr(a);
                self.expr(b);
            }
            Expr::Unary(_, a) => self.expr(a),
            Expr::IfElse(a, b, c) => {
                self.expr(a);
                self.expr(b);
                self.expr(c);
            }
            Expr::Call { func, args, .. } => {
                self.calls = true;
                self.expr(func);
                args.iter().for_each(|a| self.expr(a));
            }
            Expr::MethodCall { object, method, args, .. } => {
                self.calls = true;
                self.name(method);
                self.expr(object);
                args.iter().for_each(|a| self.expr(a));
            }
            Expr::Table(fields) => fields.iter().for_each(|f| match f {
                Field::Positional(v) => self.expr(v),
                Field::Keyed(k, v) => {
                    self.expr(k);
                    self.expr(v);
                }
            }),
            Expr::Closure(_) => self.makes = true,
            _ => {}
        }
    }
}

// What differs between copies: numbers, by where they come up, and texts
#[derive(Default)]
struct Holes {
    numbers: Vec<Vec<f64>>,
    texts: Vec<Vec<Vec<u8>>>,
    // each copy's own locals, by the first copy's
    locals: Vec<HashMap<u32, u32>>,
}

// `stmts` as `copies` copies of the first n: a loop over them
fn copy(stmts: &[Stmt], n: usize, copies: usize, sure: bool, uses: &HashMap<u32, usize>, names: &mut u32) -> Option<Stmt> {
    let first = &stmts[..n];
    // (a statement that leaves the block can only be its last)
    if stmts.iter().any(Stmt::terminates) {
        return None;
    }
    let mut holes = Holes { locals: vec![HashMap::default(); copies], ..Holes::default() };
    for c in 1..copies {
        let mut at = (0, 0);
        for (a, b) in first.iter().zip(&stmts[c * n..]) {
            same_stmt(a, b, c, &mut holes, &mut at)?;
        }
    }
    // each copy's locals are its own
    for part in stmts.chunks(n) {
        let mut inside = HashMap::default();
        count(part, &mut inside);
        let mut declared = Vec::new();
        part.iter().for_each(|s| if let Stmt::Local { locals, .. } = s { declared.extend(locals) } else if let Stmt::LocalFunction { local, .. } = s { declared.push(*local) });
        if declared.iter().any(|l| inside.get(l) != uses.get(l)) {
            return None;
        }
    }
    let moving = holes.numbers.iter().any(|h| h.windows(2).any(|w| w[0] != w[1]));
    if !sure && !moving {
        return None;
    }
    let plan = plan(&holes, copies)?;
    let var = *names;
    *names += 1;
    let mut body = first.to_vec();
    let mut at = (0, 0);
    body.iter_mut().for_each(|s| fill_stmt(s, var, &plan, &mut at));
    held(&mut body, var);
    Some(plan.around(var, body, copies))
}

// `local v; v = i` for a function to hold: it held i
fn held(body: &mut Vec<Stmt>, var: u32) {
    let mut k = 0;
    while k + 1 < body.len() {
        if let (Stmt::Local { locals, values: none }, Stmt::Assign { targets, values }) = (&body[k], &body[k + 1])
            && let ([v], [], [Expr::Local(t)], [Expr::Local(i)]) = (&locals[..], &none[..], &targets[..], &values[..])
            && v == t
            && *i == var
        {
            let v = *v;
            // (nothing else may set it)
            if !body[k + 2..].iter().any(|s| sets(s, v)) {
                body.drain(k..k + 2);
                crate::class::walk(body, &mut |e| {
                    if *e == Expr::Local(v) {
                        *e = Expr::Local(var);
                    }
                });
                crate::inline::visit_closures_mut(body, &mut |c| {
                    c.captures.iter_mut().filter(|c| **c == Capture::Local(v)).for_each(|c| *c = Capture::Local(var));
                });
                continue;
            }
        }
        k += 1;
    }
}

fn sets(s: &Stmt, v: u32) -> bool {
    matches!(s, Stmt::Assign { targets, .. } if targets.contains(&Expr::Local(v))) || s.bodies().into_iter().flatten().any(|s| sets(s, v))
}


// `x = ((x0 + a) + b) + c`, as three rounds of `x += ...` come out: x0 first, then the loop
fn gathered(stmt: &Stmt, copies: usize, names: &mut u32) -> Option<Vec<Stmt>> {
    let (target, value) = match stmt {
        Stmt::Local { locals, values } => (Expr::Local(*locals.first().filter(|_| locals.len() == 1)?), values.first().filter(|_| values.len() == 1)?),
        Stmt::Assign { targets, values } => (targets.first().filter(|t| targets.len() == 1 && matches!(t, Expr::Local(_)))?.clone(), values.first().filter(|_| values.len() == 1)?),
        _ => return None,
    };
    let Expr::Binary(op, ..) = value else { return None };
    if !matches!(op, BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Concat) {
        return None;
    }
    let mut parts = Vec::new();
    let mut rest = value;
    while parts.len() < copies {
        let Expr::Binary(o, left, right) = rest else { return None };
        if o != op {
            return None;
        }
        parts.push(&**right);
        rest = left;
    }
    parts.reverse();
    let mut holes = Holes { locals: vec![HashMap::default(); copies], ..Holes::default() };
    for (c, part) in parts.iter().enumerate().skip(1) {
        same(parts[0], part, c, &mut holes, &mut (0, 0))?;
    }
    // (only with something that counts up: `a .. "," .. ","` is what it says)
    if !holes.numbers.iter().any(|h| h.windows(2).any(|w| w[0] != w[1])) {
        return None;
    }
    let plan = plan(&holes, copies)?;
    let var = *names;
    *names += 1;
    let mut part = parts[0].clone();
    fill(&mut part, var, &plan, &mut (0, 0));
    let start = match stmt {
        Stmt::Local { locals, .. } => Stmt::Local { locals: locals.clone(), values: vec![rest.clone()].into() },
        _ if *rest == target => Stmt::Do(Vec::new()),
        _ => Stmt::Assign { targets: vec![target.clone()], values: vec![rest.clone()].into() },
    };
    let step = Stmt::Assign { targets: vec![target.clone()], values: vec![Expr::Binary(*op, Box::new(target), Box::new(part))].into() };
    let mut out = vec![start, plan.around(var, vec![step], copies)];
    out.retain(|s| !matches!(s, Stmt::Do(b) if b.is_empty()));
    Some(out)
}

// How the loop's variable goes, and what each hole is in terms of it
struct Plan {
    from: f64,
    step: f64,
    numbers: Vec<Fill>,
    texts: Vec<Option<(Vec<u8>, Vec<u8>)>>,
}

#[derive(Clone, Copy, PartialEq)]
enum Fill {
    // the same every time
    Fixed,
    Var,
    // i + x, i * x, x - i
    Plus(f64),
    Times(f64),
    From(f64),
}

fn whole(x: f64) -> bool {
    x.fract() == 0.0 && x.abs() < 1e9
}

fn plan(holes: &Holes, copies: usize) -> Option<Plan> {
    // (all of them have to count evenly)
    let steps = holes
        .numbers
        .iter()
        .map(|h| {
            // (to the bit: 0 and -0 are equal, and print differently)
            let step = h.get(1)? - h[0];
            let same = h.iter().all(|x| x.to_bits() == h[0].to_bits());
            let even = step != 0.0 && h.iter().enumerate().all(|(k, x)| x.to_bits() == (h[0] + k as f64 * step).to_bits());
            (h.len() == copies && (same || even)).then_some((h[0], if same { 0.0 } else { step }))
        })
        .collect::<Option<Vec<_>>>()?;
    let fits = |(from, step): (f64, f64)| {
        steps
            .iter()
            .map(|&(f, s)| {
                if s == 0.0 {
                    return Some(Fill::Fixed);
                }
                // (worked out with the same rounding as the loop will)
                let gives = |fill: Fill| (0..copies).all(|k| {
                    let i = from + k as f64 * step;
                    let x = match fill {
                        Fill::Fixed => f,
                        Fill::Var => i,
                        Fill::Plus(x) if x < 0.0 => i - -x,
                        Fill::Plus(x) => i + x,
                        Fill::Times(x) => i * x,
                        Fill::From(x) => x - i,
                    };
                    x.to_bits() == (f + k as f64 * s).to_bits()
                });
                let times = if from != 0.0 { f / from } else { s / step };
                [Fill::Var, Fill::Plus(f - from), Fill::From(f + from), Fill::Times(times)].into_iter().find(|&fill| gives(fill))
            })
            .collect::<Option<Vec<_>>>()
    };
    // the variable is the hole that makes the others simplest: most of them itself, then the
    // one counting up by one, and from one
    let score = |fills: &[Fill], (from, step): (f64, f64)| {
        let odd = fills.iter().filter(|f| !matches!(f, Fill::Var | Fill::Fixed)).count();
        (odd, step != 1.0, from != 1.0, from != 0.0)
    };
    let mut best: Option<(Vec<Fill>, (f64, f64))> = None;
    for &way in steps.iter().filter(|(_, s)| *s != 0.0) {
        if let Some(fills) = fits(way)
            && best.as_ref().is_none_or(|(b, w)| score(&fills, way) < score(b, *w))
        {
            best = Some((fills, way));
        }
    }
    // (`i * 0.05` is likelier than a loop that counts in fractions)
    if best.as_ref().is_some_and(|(_, (_, step))| !whole(*step))
        && let Some(fills) = fits((1.0, 1.0))
    {
        best = Some((fills, (1.0, 1.0)));
    }
    let varies = steps.iter().any(|(_, s)| *s != 0.0);
    let (numbers, (from, step)) = match best {
        Some(b) => b,
        None if varies => return None,
        // (nothing in it says what it counted)
        None => (vec![Fill::Fixed; steps.len()], (1.0, 1.0)),
    };
    // (a loop adds the step up each time, which rounds differently than Luau's from + k * step)
    if !(whole(from) && whole(step)) {
        let mut x = from;
        for k in 0..copies {
            if x != from + k as f64 * step {
                return None;
            }
            x += step;
        }
    }
    // `"name" .. i` is folded into each text
    let texts = holes
        .texts
        .iter()
        .map(|h| {
            if h.iter().all(|t| *t == h[0]) {
                return Some(None);
            }
            let number = |k: usize| crate::print::number(from + k as f64 * step).into_bytes();
            let first = number(0);
            (0..=h[0].len().checked_sub(first.len())?).find_map(|at| {
                let (before, after) = (h[0][..at].to_vec(), h[0].get(at + first.len()..)?.to_vec());
                let made = |k: usize| [&before[..], &number(k), &after].concat();
                (0..copies).all(|k| h.get(k) == Some(&made(k))).then_some(Some((before.clone(), after.clone())))
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some(Plan { from, step, numbers, texts })
}

impl Plan {
    fn around(&self, var: u32, body: Vec<Stmt>, copies: usize) -> Stmt {
        Stmt::NumericFor {
            var,
            from: Expr::Number(self.from),
            to: Expr::Number(self.from + (copies - 1) as f64 * self.step),
            step: (self.step != 1.0).then_some(Expr::Number(self.step)),
            body,
            at: crate::ast::At(0),
        }
    }
}

// Whether b is a with other numbers and texts, noting those; None if it isn't. `at`: how many of
// each came before, the same in every copy
fn same(a: &Expr, b: &Expr, c: usize, holes: &mut Holes, at: &mut (usize, usize)) -> Option<()> {
    let list = |a: &[Expr], b: &[Expr], holes: &mut Holes, at: &mut (usize, usize)| {
        if a.len() != b.len() {
            return None;
        }
        a.iter().zip(b).try_for_each(|(a, b)| same(a, b, c, holes, at))
    };
    match (a, b) {
        (Expr::Number(x), Expr::Number(y)) => {
            if c == 1 {
                holes.numbers.push(vec![*x]);
            }
            holes.numbers.get_mut(at.0)?.push(*y);
            at.0 += 1;
            Some(())
        }
        (Expr::String(x), Expr::String(y)) => {
            if c == 1 {
                holes.texts.push(vec![x.clone()]);
            }
            holes.texts.get_mut(at.1)?.push(y.clone());
            at.1 += 1;
            Some(())
        }
        (Expr::Local(x), Expr::Local(y)) => (holes.locals[c].get(x).unwrap_or(x) == y).then_some(()),
        (Expr::Index(a1, a2), Expr::Index(b1, b2)) => {
            same(a1, b1, c, holes, at)?;
            same(a2, b2, c, holes, at)
        }
        (Expr::Binary(o, a1, a2), Expr::Binary(p, b1, b2)) if o == p => {
            same(a1, b1, c, holes, at)?;
            same(a2, b2, c, holes, at)
        }
        (Expr::Unary(o, a), Expr::Unary(p, b)) if o == p => same(a, b, c, holes, at),
        (Expr::IfElse(a1, a2, a3), Expr::IfElse(b1, b2, b3)) => {
            same(a1, b1, c, holes, at)?;
            same(a2, b2, c, holes, at)?;
            same(a3, b3, c, holes, at)
        }
        (Expr::Call { func: f, args: x, multret: m, .. }, Expr::Call { func: g, args: y, multret: n, .. }) if m == n => {
            same(f, g, c, holes, at)?;
            list(x, y, holes, at)
        }
        (Expr::MethodCall { object: f, method: k, args: x, multret: m, .. }, Expr::MethodCall { object: g, method: l, args: y, multret: n, .. }) if m == n && k == l => {
            same(f, g, c, holes, at)?;
            list(x, y, holes, at)
        }
        (Expr::Table(x), Expr::Table(y)) if x.len() == y.len() => x.iter().zip(y).try_for_each(|(a, b)| match (a, b) {
            (Field::Positional(a), Field::Positional(b)) => same(a, b, c, holes, at),
            (Field::Keyed(k, a), Field::Keyed(l, b)) => {
                same(k, l, c, holes, at)?;
                same(a, b, c, holes, at)
            }
            _ => None,
        }),
        // (one function is in the source once, so this is a sure sign. A loop variable it holds is
        // a constant loaded for it, which isn't one of a round's own locals)
        (Expr::Closure(x), Expr::Closure(y)) if x.proto == y.proto && x.captures.len() == y.captures.len() => x.captures.iter().zip(&y.captures).try_for_each(|(p, q)| match (p, q) {
            (Capture::Local(p), Capture::Local(q)) => (holes.locals[c].get(p).unwrap_or(p) == q).then_some(()),
            (Capture::Upvalue(p), Capture::Upvalue(q)) => (p == q).then_some(()),
            _ => None,
        }),
        (Expr::Closure(_), _) => None,
        (Expr::Vector(x), Expr::Vector(y)) => x.iter().zip(y).all(|(x, y)| x.to_bits() == y.to_bits()).then_some(()),
        (a, b) => (a == b).then_some(()),
    }
}

fn same_stmt(a: &Stmt, b: &Stmt, c: usize, holes: &mut Holes, at: &mut (usize, usize)) -> Option<()> {
    let list = |a: &[Expr], b: &[Expr], holes: &mut Holes, at: &mut (usize, usize)| {
        if a.len() != b.len() {
            return None;
        }
        a.iter().zip(b).try_for_each(|(a, b)| same(a, b, c, holes, at))
    };
    let body = |a: &[Stmt], b: &[Stmt], holes: &mut Holes, at: &mut (usize, usize)| {
        if a.len() != b.len() {
            return None;
        }
        a.iter().zip(b).try_for_each(|(a, b)| same_stmt(a, b, c, holes, at))
    };
    match (a, b) {
        (Stmt::Local { locals: l, values: x }, Stmt::Local { locals: m, values: y }) if l.len() == m.len() => {
            list(x, y, holes, at)?;
            holes.locals[c].extend(l.iter().copied().zip(m.iter().copied()));
            Some(())
        }
        (Stmt::LocalFunction { local: l, closure: x }, Stmt::LocalFunction { local: m, closure: y }) => {
            holes.locals[c].insert(*l, *m);
            same(&Expr::Closure(Box::new(x.clone())), &Expr::Closure(Box::new(y.clone())), c, holes, at)
        }
        (Stmt::Assign { targets: t, values: x }, Stmt::Assign { targets: u, values: y }) => {
            list(t, u, holes, at)?;
            list(x, y, holes, at)
        }
        (Stmt::Call(a), Stmt::Call(b)) => same(a, b, c, holes, at),
        (Stmt::If { cond: x, then_body: t, else_body: e, .. }, Stmt::If { cond: y, then_body: u, else_body: f, .. }) => {
            same(x, y, c, holes, at)?;
            body(t, u, holes, at)?;
            body(e, f, holes, at)
        }
        (Stmt::NumericFor { var: v, from: f, to: t, step: s, body: x, .. }, Stmt::NumericFor { var: w, from: g, to: u, step: r, body: y, .. }) => {
            same(f, g, c, holes, at)?;
            same(t, u, c, holes, at)?;
            match (s, r) {
                (Some(s), Some(r)) => same(s, r, c, holes, at)?,
                (None, None) => {}
                _ => return None,
            }
            holes.locals[c].insert(*v, *w);
            body(x, y, holes, at)
        }
        (Stmt::GenericFor { vars: v, values: x, body: a }, Stmt::GenericFor { vars: w, values: y, body: b }) if v.len() == w.len() => {
            list(x, y, holes, at)?;
            holes.locals[c].extend(v.iter().copied().zip(w.iter().copied()));
            body(a, b, holes, at)
        }
        (Stmt::While { cond: x, body: a, .. }, Stmt::While { cond: y, body: b, .. }) => {
            same(x, y, c, holes, at)?;
            body(a, b, holes, at)
        }
        _ => None,
    }
}

// The first copy with the variable where what differs was, walked in the order `same` does
fn fill(e: &mut Expr, var: u32, plan: &Plan, at: &mut (usize, usize)) {
    match e {
        Expr::Number(_) => {
            let i = || Box::new(Expr::Local(var));
            let n = |x: f64| Box::new(Expr::Number(x));
            match plan.numbers.get(at.0).copied().unwrap_or(Fill::Fixed) {
                Fill::Fixed => {}
                Fill::Var => *e = Expr::Local(var),
                Fill::Plus(x) if x < 0.0 => *e = Expr::Binary(BinOp::Sub, i(), n(-x)),
                Fill::Plus(x) => *e = Expr::Binary(BinOp::Add, i(), n(x)),
                Fill::Times(x) => *e = Expr::Binary(BinOp::Mul, i(), n(x)),
                Fill::From(x) => *e = Expr::Binary(BinOp::Sub, n(x), i()),
            }
            at.0 += 1;
        }
        Expr::String(_) => {
            if let Some(Some((before, after))) = plan.texts.get(at.1) {
                let mut out = Expr::Local(var);
                if !before.is_empty() {
                    out = Expr::Binary(BinOp::Concat, Box::new(Expr::String(before.clone())), Box::new(out));
                }
                if !after.is_empty() {
                    out = Expr::Binary(BinOp::Concat, Box::new(out), Box::new(Expr::String(after.clone())));
                }
                *e = out;
            }
            at.1 += 1;
        }
        Expr::Index(a, b) | Expr::Binary(_, a, b) => {
            fill(a, var, plan, at);
            fill(b, var, plan, at);
        }
        Expr::Unary(_, a) => fill(a, var, plan, at),
        Expr::IfElse(a, b, c) => {
            fill(a, var, plan, at);
            fill(b, var, plan, at);
            fill(c, var, plan, at);
        }
        Expr::Call { func: a, args, .. } | Expr::MethodCall { object: a, args, .. } => {
            fill(a, var, plan, at);
            args.iter_mut().for_each(|a| fill(a, var, plan, at));
        }
        Expr::Table(fields) => fields.iter_mut().for_each(|f| match f {
            Field::Positional(v) => fill(v, var, plan, at),
            Field::Keyed(k, v) => {
                fill(k, var, plan, at);
                fill(v, var, plan, at);
            }
        }),
        _ => {}
    }
}

fn fill_stmt(s: &mut Stmt, var: u32, plan: &Plan, at: &mut (usize, usize)) {
    match s {
        Stmt::Local { values, .. } => values.iter_mut().for_each(|v| fill(v, var, plan, at)),
        Stmt::Assign { targets, values } => targets.iter_mut().chain(values).for_each(|v| fill(v, var, plan, at)),
        Stmt::Call(e) => fill(e, var, plan, at),
        Stmt::If { cond, then_body, else_body, .. } => {
            fill(cond, var, plan, at);
            then_body.iter_mut().chain(else_body).for_each(|s| fill_stmt(s, var, plan, at));
        }
        Stmt::NumericFor { from, to, step, body, .. } => {
            fill(from, var, plan, at);
            fill(to, var, plan, at);
            step.iter_mut().for_each(|s| fill(s, var, plan, at));
            body.iter_mut().for_each(|s| fill_stmt(s, var, plan, at));
        }
        Stmt::GenericFor { values, body, .. } => {
            values.iter_mut().for_each(|v| fill(v, var, plan, at));
            body.iter_mut().for_each(|s| fill_stmt(s, var, plan, at));
        }
        Stmt::While { cond, body, .. } => {
            fill(cond, var, plan, at);
            body.iter_mut().for_each(|s| fill_stmt(s, var, plan, at));
        }
        _ => {}
    }
}
