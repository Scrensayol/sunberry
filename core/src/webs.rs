// Variables that share a register without sharing a value. The compiler gives a register to the
// next variable once the last one is out of scope, and rewritten code does it at any time, so a
// local here can stand for several: a number, then a function, then a string. Two values belong to
// one variable when some read can see either of them. The groups that leaves each get a local.

use std::rc::Rc;

use crate::map::{HashMap, HashSet};

use crate::ast::{BinOp, Capture, Closure, Expr, Field, Function, Put, Stmt, UnOp};

#[derive(Clone, Default, Debug, PartialEq, Eq)]
struct Set(Vec<u32>);

impl Set {
    fn single(def: u32) -> Self {
        Set(vec![def])
    }
    fn len(&self) -> usize {
        self.0.len()
    }
    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    fn first(&self) -> Option<&u32> {
        self.0.first()
    }
    fn iter(&self) -> std::slice::Iter<'_, u32> {
        self.0.iter()
    }
    fn contains(&self, x: &u32) -> bool {
        self.0.binary_search(x).is_ok()
    }
    fn extend<'a>(&mut self, iter: impl IntoIterator<Item = &'a u32>) {
        for &x in iter {
            if let Err(i) = self.0.binary_search(&x) {
                self.0.insert(i, x);
            }
        }
    }
    fn is_subset(&self, other: &Set) -> bool {
        self.0.iter().all(|x| other.contains(x))
    }
}

impl<'a> IntoIterator for &'a Set {
    type Item = &'a u32;
    type IntoIter = std::slice::Iter<'a, u32>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
// (mostly the same from one statement to the next, so it's only copied where it changes)
type Held = Rc<Set>;
// what each candidate may hold here; None where control can't be
type State = Option<Vec<Held>>;

struct Def {
    local: u32,
    // `local v` without a value
    bare: bool,
    literal: Option<Expr>,
    kind: Option<Kind>,
    at: usize,
    // the innermost loop it's in
    place: Option<usize>,
}

struct Flow {
    // the locals looked at, by number
    index: HashMap<u32, usize>,
    defs: Vec<Def>,
    // by where the target or the read is in the tree, which nothing moves meanwhile
    def_at: HashMap<*const Expr, u32>,
    decl_at: HashMap<(*const Stmt, u32), u32>,
    reads: HashMap<*const Expr, Set>,
    // where each read is, and the innermost loop around it
    read_at: HashMap<*const Expr, (usize, Option<usize>)>,
    at: usize,
    // loops in the order they're written: the one around each, and what reaches it from outside
    loops: HashMap<*const Stmt, usize>,
    around: Vec<Option<usize>>,
    entry: Vec<State>,
    inside: Vec<usize>,
    breaks: Vec<Vec<State>>,
    continues: Vec<Vec<State>>,
    steps: usize,
}

const MOST_STEPS: usize = 3_000_000;

fn join(a: State, b: State) -> State {
    match (a, b) {
        (Some(mut a), Some(b)) => {
            for (x, y) in a.iter_mut().zip(b) {
                if !Rc::ptr_eq(x, &y) && !y.is_subset(x) {
                    Rc::make_mut(x).extend(y.iter());
                }
            }
            Some(a)
        }
        (a, b) => a.or(b),
    }
}

impl Flow {
    fn expr(&mut self, e: &Expr, s: &State) {
        match e {
            Expr::Local(l) => {
                if let Some(&k) = self.index.get(l) {
                    self.at += 1;
                    let place = self.inside.last().copied();
                    self.read_at.entry(e as *const Expr).or_insert((self.at, place));
                    let set = self.reads.entry(e as *const Expr).or_default();
                    if let Some(s) = s {
                        set.extend(s[k].iter());
                    }
                }
            }
            Expr::Index(a, b) | Expr::Binary(_, a, b) => {
                self.expr(a, s);
                self.expr(b, s);
            }
            Expr::Unary(_, a) => self.expr(a, s),
            Expr::IfElse(a, b, c) => {
                self.expr(a, s);
                self.expr(b, s);
                self.expr(c, s);
            }
            Expr::Call { func, args, .. } => {
                self.expr(func, s);
                args.iter().for_each(|a| self.expr(a, s));
            }
            Expr::MethodCall { object, args, .. } => {
                self.expr(object, s);
                args.iter().for_each(|a| self.expr(a, s));
            }
            Expr::Table(fields) => fields.iter().for_each(|f| match f {
                Field::Positional(v) => self.expr(v, s),
                Field::Keyed(k, v) => {
                    self.expr(k, s);
                    self.expr(v, s);
                }
            }),
            _ => {}
        }
    }

    fn def(&mut self, local: u32, bare: bool, value: Option<&Expr>) -> u32 {
        self.at += 1;
        let (literal, kind) = (value.filter(|v| is_literal(v)).cloned(), value.and_then(kind));
        self.defs.push(Def { local, bare, literal, kind, at: self.at, place: self.inside.last().copied() });
        self.defs.len() as u32 - 1
    }

    fn set(&self, s: &mut State, local: u32, def: u32) {
        if let Some(s) = s {
            s[self.index[&local]] = Rc::new(Set::single(def));
        }
    }

    fn block(&mut self, body: &[Stmt], mut s: State) -> State {
        for stmt in body {
            if self.steps > MOST_STEPS {
                return None;
            }
            s = self.stmt(stmt, s);
            if self.steps > MOST_STEPS {
                return None;
            }
        }
        s
    }

    // a loop's body until what can reach its start stops growing; `f` runs one round
    fn rounds(&mut self, stmt: &Stmt, entry: State, f: &mut dyn FnMut(&mut Flow, State) -> State) -> State {
        let id = match self.loops.get(&(stmt as *const Stmt)) {
            Some(&id) => id,
            None => {
                let id = self.around.len();
                self.loops.insert(stmt, id);
                self.around.push(self.inside.last().copied());
                self.entry.push(None);
                id
            }
        };
        self.entry[id] = entry.clone();
        self.inside.push(id);
        let mut head = entry;
        loop {
            self.breaks.push(Vec::new());
            self.continues.push(Vec::new());
            let back = f(self, head.clone());
            let next = join(head.clone(), back);
            let done = next == head || self.steps > MOST_STEPS;
            let breaks = self.breaks.pop().unwrap();
            self.continues.pop();
            if done {
                self.inside.pop();
                return breaks.into_iter().fold(None, join);
            }
            head = next;
        }
    }

    fn stmt(&mut self, stmt: &Stmt, mut s: State) -> State {
        self.steps += 1 + s.as_ref().map_or(0, |sets| sets.iter().map(|set| set.len()).sum());
        match stmt {
            Stmt::Local { locals, values } => {
                values.iter().for_each(|v| self.expr(v, &s));
                for (i, &l) in locals.iter().enumerate() {
                    if self.index.contains_key(&l) {
                        let key = (stmt as *const Stmt, l);
                        let def = match self.decl_at.get(&key) {
                            Some(&d) => d,
                            None => {
                                let bare = values.iter().all(|v| *v == Expr::Nil);
                                let value = values.get(i).filter(|_| values.len() == locals.len());
                                let d = self.def(l, bare, value);
                                self.decl_at.insert(key, d);
                                d
                            }
                        };
                        self.set(&mut s, l, def);
                    }
                }
                s
            }
            Stmt::Assign { targets, values } => {
                for t in targets {
                    if !matches!(t, Expr::Local(_)) {
                        self.expr(t, &s);
                    }
                }
                values.iter().for_each(|v| self.expr(v, &s));
                for t in targets {
                    if let Expr::Local(l) = t
                        && self.index.contains_key(l)
                    {
                        let key = t as *const Expr;
                        let def = match self.def_at.get(&key) {
                            Some(&d) => d,
                            None => {
                                let value = if let ([_], [v]) = (&targets[..], &values[..]) { Some(v) } else { None };
                                let d = self.def(*l, false, value);
                                self.def_at.insert(key, d);
                                d
                            }
                        };
                        self.set(&mut s, *l, def);
                    }
                }
                s
            }
            Stmt::Return(values) => {
                values.iter().for_each(|v| self.expr(v, &s));
                None
            }
            Stmt::Class { values, .. } => {
                values.iter().for_each(|v| self.expr(v, &s));
                s
            }
            Stmt::Call(e) => {
                self.expr(e, &s);
                s
            }
            Stmt::If { cond, then_body, else_body, .. } => {
                self.expr(cond, &s);
                let t = self.block(then_body, s.clone());
                let e = self.block(else_body, s);
                join(t, e)
            }
            Stmt::While { cond, body, .. } => {
                let mut exit = None;
                let breaks = self.rounds(stmt, s, &mut |f, head| {
                    f.expr(cond, &head);
                    exit = if *cond == Expr::Bool(true) { None } else { head.clone() };
                    let end = f.block(body, head);
                    let continues = std::mem::take(f.continues.last_mut().unwrap());
                    continues.into_iter().fold(end, join)
                });
                join(exit, breaks)
            }
            Stmt::Repeat { body, cond } => {
                let mut exit = None;
                let breaks = self.rounds(stmt, s, &mut |f, head| {
                    let end = f.block(body, head);
                    let continues = std::mem::take(f.continues.last_mut().unwrap());
                    let end = continues.into_iter().fold(end, join);
                    f.expr(cond, &end);
                    exit = end.clone();
                    end
                });
                join(exit, breaks)
            }
            Stmt::NumericFor { from, to, step, body, .. } => {
                self.expr(from, &s);
                self.expr(to, &s);
                step.iter().for_each(|e| self.expr(e, &s));
                self.for_loop(stmt, body, s)
            }
            Stmt::GenericFor { values, body, .. } => {
                values.iter().for_each(|v| self.expr(v, &s));
                self.for_loop(stmt, body, s)
            }
            Stmt::Break => {
                if let Some(b) = self.breaks.last_mut() {
                    b.push(s);
                }
                None
            }
            Stmt::Continue => {
                if let Some(c) = self.continues.last_mut() {
                    c.push(s);
                }
                None
            }
            Stmt::Do(body) => self.block(body, s),
            Stmt::LocalFunction { .. } => s,
        }
    }

    fn for_loop(&mut self, stmt: &Stmt, body: &[Stmt], s: State) -> State {
        let mut exit = None;
        let breaks = self.rounds(stmt, s, &mut |f, head| {
            exit = head.clone();
            let end = f.block(body, head);
            let continues = std::mem::take(f.continues.last_mut().unwrap());
            continues.into_iter().fold(end, join)
        });
        join(exit, breaks)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Bool,
    Number,
    String,
    Table,
    Function,
}

// what a value certainly is
fn kind(e: &Expr) -> Option<Kind> {
    match e {
        Expr::Number(_) | Expr::Unary(UnOp::Len, _) => Some(Kind::Number),
        Expr::String(_) => Some(Kind::String),
        Expr::Table(_) => Some(Kind::Table),
        Expr::Closure(_) => Some(Kind::Function),
        e if e.is_boolean() => Some(Kind::Bool),
        _ => None,
    }
}

fn is_literal(e: &Expr) -> bool {
    matches!(e, Expr::Nil | Expr::Bool(_) | Expr::Number(_) | Expr::String(_))
}

// `rewritten`: no compiler laid this code out
pub fn split(function: &mut Function, rewritten: bool) {
    if !function.by_value.is_empty() {
        renew(function);
    }
    // (more locals than Luau allows in one function wouldn't compile)
    let names = function.names.len();
    if let Some(body) = separate(function, rewritten)
        && crate::lift::most_locals(&function.body, function.params.len()) > 190
    {
        function.body = body;
        function.names.truncate(names);
        function.regs.truncate(names);
    }
}

// `x = f(x)` where a closure takes the value of x, before or after: the closure's x is never assigned
// to, so this is another variable in the same register. In the block that declares x, everything
// from there on is about the new one
fn renew(function: &mut Function) {
    let body = function.body.clone();
    let count = function.names.len();
    let steady = function.by_value.iter().copied().filter(|&l| function.names[l as usize].is_none() && !function.params.contains(&l)).collect::<HashSet<_>>();
    // (Luau refuses a `continue` that skips the declaration of something the `until` reads)
    let mut held = Vec::new();
    until(&function.body, &mut held);
    let steady = steady.into_iter().filter(|l| !held.contains(l)).collect();
    let mut out = std::mem::take(&mut function.body);
    renew_in(&mut out, &steady, function);
    function.body = out;
    if function.names.len() > count && crate::lift::most_locals(&function.body, function.params.len()) > 190 {
        function.body = body;
        function.names.truncate(count);
        function.regs.truncate(count);
        function.types.truncate(count);
        function.by_value.retain(|&l| (l as usize) < count);
    }
}

fn mentions(stmt: &Stmt, l: u32) -> bool {
    let mut refs = Vec::new();
    crate::lift::stmt_refs(stmt, &mut refs);
    refs.contains(&l)
}

// `local v`, then `v = 5` for a function to take the value of: `local v = 5`. (Only once the loops
// are rolled up again, which can tell from it that the source had the 5 right in the function)
pub fn join_declared(function: &mut Function) {
    fn walk(body: &mut Vec<Stmt>, by_value: &[u32]) {
        body.iter_mut().for_each(|s| s.bodies_mut().into_iter().for_each(|b| walk(b, by_value)));
        let mut k = 0;
        while k + 1 < body.len() {
            if let (Stmt::Local { locals, values: none }, Stmt::Assign { targets, values }) = (&body[k], &body[k + 1])
                && let ([l], [], [Expr::Local(t)], [value]) = (&locals[..], &none[..], &targets[..], &values[..])
                && l == t
                && by_value.contains(l)
            {
                let mut refs = Vec::new();
                crate::lift::expr_refs(value, &mut refs);
                if !refs.contains(l) && !crate::lift::may_fold(value) {
                    let Stmt::Assign { values, .. } = body.remove(k + 1) else { unreachable!() };
                    let Stmt::Local { values: own, .. } = &mut body[k] else { unreachable!() };
                    *own = values;
                }
            }
            k += 1;
        }
    }
    if !function.by_value.is_empty() {
        walk(&mut function.body, &function.by_value);
    }
}

// what the conditions of repeat loops with a `continue` read
fn until(body: &[Stmt], out: &mut Vec<u32>) -> bool {
    let mut continues = false;
    for stmt in body {
        let inside = stmt.bodies().iter().fold(false, |any, b| until(b, out) | any);
        if let Stmt::Repeat { cond, .. } = stmt
            && inside
        {
            crate::lift::expr_refs(cond, out);
        }
        continues |= *stmt == Stmt::Continue || inside && !is_loop(stmt);
    }
    continues
}

// (gives which locals the block's ended as)
fn renew_in(body: &mut [Stmt], steady: &HashSet<u32>, function: &mut Function) -> Vec<(u32, u32)> {
    let mut declared = Vec::new();
    for i in 0..body.len() {
        let mut ended = Vec::new();
        for nested in body[i].bodies_mut() {
            ended = renew_in(nested, steady, function);
        }
        // (the condition sees what's in the block)
        if let Stmt::Repeat { cond, .. } = &mut body[i] {
            ended.into_iter().filter(|(from, to)| from != to).for_each(|(from, to)| replace_in(cond, from, to));
        }
        match &body[i] {
            Stmt::Local { locals, .. } => declared.extend(locals.iter().copied().filter(|l| steady.contains(l)).map(|l| (l, l, i))),
            Stmt::Assign { targets, .. } => {
                let [Expr::Local(target)] = targets[..] else { continue };
                let Some(at) = declared.iter().position(|d| d.1 == target) else { continue };
                let (first, now, since) = declared[at];
                // (still the first value: see `join_declared`)
                if matches!(&body[since], Stmt::Local { values, .. } if values.is_empty()) && !body[since + 1..i].iter().any(|s| mentions(s, now)) {
                    declared[at].2 = i;
                    continue;
                }
                // (up to the next time it's given a value here)
                let next = body[i + 1..].iter().position(|s| matches!(s, Stmt::Assign { targets, .. } if targets[..] == [Expr::Local(now)])).map_or(body.len(), |n| i + 1 + n);
                let takes = |stmts: &[Stmt]| {
                    let (mut writes, mut captured, mut inside) = Default::default();
                    count(stmts, &mut writes, &mut captured, &mut inside);
                    captured.contains(&now)
                };
                if !takes(&body[since..i]) && !takes(&body[i..next]) {
                    continue;
                }
                let new = function.names.len() as u32;
                function.names.push(None);
                if !function.regs.is_empty() {
                    let reg = function.regs[first as usize].0;
                    function.regs.push((reg, Put::Computed));
                }
                if !function.types.is_empty() {
                    function.types.push(crate::types::ANY);
                }
                function.by_value.push(new);
                let Stmt::Assign { values, .. } = &mut body[i] else { unreachable!() };
                let values = std::mem::take(values);
                body[i] = Stmt::Local { locals: vec![new], values };
                body[i + 1..].iter_mut().for_each(|s| replace(s, now, new));
                declared[at] = (first, new, i);
            }
            _ => {}
        }
    }
    declared.into_iter().map(|d| (d.0, d.1)).collect()
}

// every mention of a local
fn replace(stmt: &mut Stmt, from: u32, to: u32) {
    match stmt {
        Stmt::Local { values, .. } | Stmt::Return(values) | Stmt::GenericFor { values, .. } | Stmt::Class { values, .. } => values.iter_mut().for_each(|v| replace_in(v, from, to)),
        Stmt::Assign { targets, values } => targets.iter_mut().chain(values).for_each(|v| replace_in(v, from, to)),
        Stmt::Call(e) | Stmt::If { cond: e, .. } | Stmt::While { cond: e, .. } | Stmt::Repeat { cond: e, .. } => replace_in(e, from, to),
        Stmt::NumericFor { from: a, to: b, step, .. } => [a, b].into_iter().chain(step).for_each(|e| replace_in(e, from, to)),
        Stmt::LocalFunction { closure: c, .. } => replace_captured(c, from, to),
        Stmt::Break | Stmt::Continue | Stmt::Do(_) => {}
    }
    for nested in stmt.bodies_mut() {
        nested.iter_mut().for_each(|s| replace(s, from, to));
    }
}

fn replace_captured(c: &mut Closure, from: u32, to: u32) {
    c.captures.iter_mut().filter(|c| **c == Capture::Local(from)).for_each(|c| *c = Capture::Local(to));
}

fn replace_in(e: &mut Expr, from: u32, to: u32) {
    match e {
        Expr::Local(l) if *l == from => *l = to,
        Expr::Closure(c) => replace_captured(c, from, to),
        Expr::Index(a, b) | Expr::Binary(_, a, b) => {
            replace_in(a, from, to);
            replace_in(b, from, to);
        }
        Expr::Unary(_, a) => replace_in(a, from, to),
        Expr::IfElse(a, b, c) => {
            replace_in(a, from, to);
            replace_in(b, from, to);
            replace_in(c, from, to);
        }
        Expr::Call { func: a, args, .. } | Expr::MethodCall { object: a, args, .. } => {
            replace_in(a, from, to);
            args.iter_mut().for_each(|a| replace_in(a, from, to));
        }
        Expr::Table(fields) => fields.iter_mut().for_each(|f| match f {
            Field::Positional(v) => replace_in(v, from, to),
            Field::Keyed(k, v) => {
                replace_in(k, from, to);
                replace_in(v, from, to);
            }
        }),
        _ => {}
    }
}

// (what the body was, if it changed)
fn separate(function: &mut Function, rewritten: bool) -> Option<Vec<Stmt>> {
    let mut writes = HashMap::<u32, usize>::default();
    let mut captured = HashSet::default();
    let mut inside = HashSet::default();
    count(&function.body, &mut writes, &mut captured, &mut inside);
    let mut wanted = writes
        .iter()
        .filter(|&(&l, &n)| n > 1 && !captured.contains(&l) && !inside.contains(&l) && function.names[l as usize].is_none() && !function.params.contains(&l))
        .map(|(&l, _)| l)
        .collect::<Vec<_>>();
    if wanted.is_empty() {
        return None;
    }
    wanted.sort_unstable();
    let mut flow = Flow {
        index: wanted.iter().enumerate().map(|(k, &l)| (l, k)).collect(),
        defs: Vec::new(),
        def_at: HashMap::default(),
        decl_at: HashMap::default(),
        reads: HashMap::default(),
        read_at: HashMap::default(),
        at: 0,
        loops: HashMap::default(),
        around: Vec::new(),
        entry: Vec::new(),
        inside: Vec::new(),
        breaks: Vec::new(),
        continues: Vec::new(),
        steps: 0,
    };
    flow.block(&function.body, Some(vec![Held::default(); wanted.len()]));
    if flow.steps > MOST_STEPS {
        return None;
    }
    // groups of values some read can't tell apart
    let mut same = (0..flow.defs.len() as u32).collect::<Vec<_>>();
    fn root(same: &mut [u32], mut d: u32) -> u32 {
        while same[d as usize] != d {
            same[d as usize] = same[same[d as usize] as usize];
            d = same[d as usize];
        }
        d
    }
    let mut unset = HashSet::default();
    for (e, set) in &flow.reads {
        // (a read nothing reaches is in code that never runs, or of a variable never set)
        if set.is_empty() {
            // SAFETY: the tree hasn't changed since the pointer was taken
            if let Expr::Local(l) = unsafe { &**e } {
                unset.insert(*l);
            }
        }
        let mut set = set.iter();
        if let Some(&first) = set.next() {
            for &d in set {
                let (a, b) = (root(&mut same, first), root(&mut same, d));
                same[a.max(b) as usize] = a.min(b);
            }
        }
    }
    let read = flow.reads.values().flatten().copied().map(|d| root(&mut same, d)).collect::<HashSet<_>>();
    let mut groups = HashMap::<u32, Vec<u32>>::default();
    for d in 0..flow.defs.len() as u32 {
        let r = root(&mut same, d);
        let group = groups.entry(flow.defs[d as usize].local).or_default();
        if !group.contains(&r) {
            group.push(r);
        }
    }
    // In code a compiler laid out, a register written again is mostly the same variable with a new
    // value. Only groups of values that can't be are pulled apart: a table and a number, say
    if !rewritten {
        let mut kinds = HashMap::<u32, Option<Kind>>::default();
        for d in 0..flow.defs.len() as u32 {
            let kind = flow.defs[d as usize].kind;
            kinds.entry(root(&mut same, d)).and_modify(|k| *k = if *k == kind { *k } else { None }).or_insert(kind);
        }
        groups.retain(|_, group| {
            let used = group.iter().filter(|g| read.contains(g)).map(|g| kinds[g]).collect::<Vec<_>>();
            used.len() == group.iter().filter(|&&g| read.contains(&g) || !flow.defs[g as usize].bare).count()
                && used.iter().all(Option::is_some)
                && used.iter().enumerate().all(|(i, k)| !used[..i].contains(k))
        });
    }
    // what each group is called from now on, and the literal it always is
    let mut name = HashMap::<u32, u32>::default();
    let mut literal = HashMap::<u32, Expr>::default();
    let mut fresh = Vec::new();
    let mut moved = HashSet::default();
    let mut members = HashMap::<u32, Vec<u32>>::default();
    for d in 0..flow.defs.len() as u32 {
        members.entry(root(&mut same, d)).or_default().push(d);
    }
    for &l in &wanted {
        let Some(group) = groups.get(&l).filter(|_| !unset.contains(&l)) else { continue };
        // (a declaration nothing reads isn't a value of its own)
        let real = group.iter().copied().filter(|&g| !flow.defs[g as usize].bare || read.contains(&g)).collect::<Vec<_>>();
        if real.len() < 2 {
            continue;
        }
        // (a bare declaration nothing reads the nil of: the first group is declared where it's set)
        let hoisted = !real.contains(&group[0]);
        if hoisted {
            moved.insert(l);
            fresh.push((real[0], l));
        }
        for (k, &g) in real.iter().enumerate() {
            let members = &members[&g];
            // (the same one everywhere it's set)
            if rewritten
                && let Some(value) = &flow.defs[members[0] as usize].literal
                && members.iter().all(|&d| flow.defs[d as usize].literal.as_ref() == Some(value))
            {
                literal.insert(g, value.clone());
            }
            if k == 0 {
                name.insert(g, l);
                continue;
            }
            let new = function.names.len() as u32;
            function.names.push(None);
            if !function.regs.is_empty() {
                let reg = function.regs[l as usize].0;
                function.regs.push((reg, Put::Computed));
            }
            name.insert(g, new);
            fresh.push((g, new));
        }
    }
    if name.is_empty() {
        return None;
    }
    // Groups that hold a value from one round of a loop to the next have to live outside it: a
    // read that comes before the write, in the innermost loop around both, and in the loops
    // around that one as long as the value also comes into the one inside
    let mut carried = HashMap::<u32, HashSet<usize>>::default();
    for (e, set) in &flow.reads {
        let (at, place) = flow.read_at[e];
        for &d in set {
            let def = &flow.defs[d as usize];
            if def.at < at {
                continue;
            }
            let chain = |mut at: Option<usize>| {
                let mut list = Vec::new();
                while let Some(l) = at {
                    list.push(l);
                    at = flow.around[l];
                }
                list
            };
            let outer = chain(def.place);
            let group = carried.entry(root(&mut same, d)).or_default();
            for l in chain(place).into_iter().filter(|l| outer.contains(l)) {
                group.insert(l);
                let k = flow.index[&def.local];
                if !flow.entry[l].as_ref().is_some_and(|s| s[k].contains(&d)) {
                    break;
                }
            }
        }
    }
    let before = function.body.clone();
    let mut rename = Rename { flow: &flow, same: (0..flow.defs.len() as u32).map(|d| root(&mut same, d)).collect(), name: &name, literal: &literal, moved: &moved, kept: HashSet::default() };
    rename.block(&mut function.body);
    let kept = rename.kept;
    let wanted = fresh.iter().filter(|(g, _)| !literal.contains_key(g) || kept.contains(g)).map(|&(_, l)| l).collect::<HashSet<_>>();
    let carried = fresh.iter().filter_map(|(g, l)| Some((*l, carried.get(g)?.clone()))).collect::<HashMap<_, _>>();
    declare(&mut function.body, &wanted, &carried, 0);
    if rewritten {
        fold_copies(function);
    }
    Some(before)
}

fn count(body: &[Stmt], writes: &mut HashMap<u32, usize>, captured: &mut HashSet<u32>, inside: &mut HashSet<u32>) {
    fn closure(c: &Closure, captured: &mut HashSet<u32>) {
        captured.extend(c.captures.iter().filter_map(|c| if let Capture::Local(l) = c { Some(*l) } else { None }));
    }
    fn expr(e: &Expr, captured: &mut HashSet<u32>) {
        match e {
            Expr::Closure(c) => closure(c, captured),
            Expr::Index(a, b) | Expr::Binary(_, a, b) => {
                expr(a, captured);
                expr(b, captured);
            }
            Expr::Unary(_, a) => expr(a, captured),
            Expr::IfElse(a, b, c) => {
                expr(a, captured);
                expr(b, captured);
                expr(c, captured);
            }
            Expr::Call { func: a, args, .. } | Expr::MethodCall { object: a, args, .. } => {
                expr(a, captured);
                args.iter().for_each(|a| expr(a, captured));
            }
            Expr::Table(fields) => fields.iter().for_each(|f| match f {
                Field::Positional(v) => expr(v, captured),
                Field::Keyed(k, v) => {
                    expr(k, captured);
                    expr(v, captured);
                }
            }),
            _ => {}
        }
    }
    for stmt in body {
        match stmt {
            Stmt::Local { locals, values } => {
                if values.iter().any(|v| *v != Expr::Nil) {
                    locals.iter().for_each(|&l| *writes.entry(l).or_default() += 1);
                }
                values.iter().for_each(|v| expr(v, captured));
            }
            Stmt::Assign { targets, values } => {
                for t in targets {
                    if let Expr::Local(l) = t {
                        *writes.entry(*l).or_default() += 1;
                    }
                }
                targets.iter().chain(values).for_each(|v| expr(v, captured));
            }
            Stmt::LocalFunction { local, closure: c } => {
                inside.insert(*local);
                closure(c, captured);
            }
            Stmt::Class { local, values, .. } => {
                inside.insert(*local);
                values.iter().for_each(|v| expr(v, captured));
            }
            Stmt::Return(values) => values.iter().for_each(|v| expr(v, captured)),
            Stmt::Call(e) | Stmt::If { cond: e, .. } | Stmt::While { cond: e, .. } | Stmt::Repeat { cond: e, .. } => expr(e, captured),
            Stmt::NumericFor { var, from, to, step, .. } => {
                inside.insert(*var);
                [from, to].into_iter().chain(step).for_each(|e| expr(e, captured));
            }
            Stmt::GenericFor { vars, values, .. } => {
                inside.extend(vars);
                values.iter().for_each(|v| expr(v, captured));
            }
            Stmt::Break | Stmt::Continue | Stmt::Do(_) => {}
        }
        for nested in stmt.bodies() {
            count(nested, writes, captured, inside);
        }
    }
}

struct Rename<'a> {
    flow: &'a Flow,
    same: Vec<u32>,
    name: &'a HashMap<u32, u32>,
    literal: &'a HashMap<u32, Expr>,
    // locals declared again where they're first set
    moved: &'a HashSet<u32>,
    // groups that stay a variable although they're a literal: some place can't take one
    kept: HashSet<u32>,
}

impl Rename<'_> {
    fn group(&self, e: &Expr) -> Option<u32> {
        let set = self.flow.reads.get(&(e as *const Expr))?;
        set.first().map(|&d| self.same[d as usize])
    }

    // which literals have to stay variables: `("a").b`, `5 ^ x` (Luau folds that another way)
    fn keep(&mut self, e: &Expr) {
        if let Some(g) = self.group(e) {
            self.kept.insert(g);
        }
    }

    fn find_kept(&mut self, e: &Expr) {
        match e {
            Expr::Index(a, b) => {
                self.keep(a);
                self.find_kept(a);
                self.find_kept(b);
            }
            Expr::Binary(op, a, b) => {
                if *op == BinOp::Pow {
                    self.keep(a);
                    self.keep(b);
                }
                self.find_kept(a);
                self.find_kept(b);
            }
            Expr::Unary(_, a) => {
                self.keep(a);
                self.find_kept(a)
            }
            Expr::IfElse(a, b, c) => {
                self.find_kept(a);
                self.find_kept(b);
                self.find_kept(c);
            }
            Expr::Call { func: a, args, .. } | Expr::MethodCall { object: a, args, .. } => {
                self.keep(a);
                self.find_kept(a);
                args.iter().for_each(|a| self.find_kept(a));
            }
            Expr::Table(fields) => fields.iter().for_each(|f| match f {
                Field::Positional(v) => self.find_kept(v),
                Field::Keyed(k, v) => {
                    self.find_kept(k);
                    self.find_kept(v);
                }
            }),
            _ => {}
        }
    }

    fn expr(&self, e: &mut Expr) {
        if let Some(g) = self.group(e) {
            if let Some(value) = self.literal.get(&g).filter(|_| !self.kept.contains(&g)) {
                *e = value.clone();
            } else if let Some(&l) = self.name.get(&g) {
                *e = Expr::Local(l);
            }
            return;
        }
        match e {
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
            Expr::Call { func: a, args, .. } | Expr::MethodCall { object: a, args, .. } => {
                self.expr(a);
                args.iter_mut().for_each(|a| self.expr(a));
            }
            Expr::Table(fields) => fields.iter_mut().for_each(|f| match f {
                Field::Positional(v) => self.expr(v),
                Field::Keyed(k, v) => {
                    self.expr(k);
                    self.expr(v);
                }
            }),
            _ => {}
        }
    }

    fn block(&mut self, body: &mut Vec<Stmt>) {
        self.look(body);
        self.apply(body);
        body.retain(|s| !matches!(s, Stmt::Do(b) if b.is_empty()));
    }

    fn look(&mut self, body: &[Stmt]) {
        for stmt in body {
            crate::lift::stmt_exprs(stmt, &mut |e| self.find_kept(e));
            for nested in stmt.bodies() {
                self.look(nested);
            }
        }
    }

    fn apply(&self, body: &mut Vec<Stmt>) {
        let gone = |g: u32| self.literal.contains_key(&g) && !self.kept.contains(&g);
        for stmt in body.iter_mut() {
            let here = stmt as *const Stmt;
            let mut drop = false;
            match stmt {
                Stmt::Local { locals, values } => {
                    values.iter_mut().for_each(|v| self.expr(v));
                    if let [l] = locals[..]
                        && let Some(&d) = self.flow.decl_at.get(&(here, l))
                    {
                        drop = gone(self.same[d as usize]) || self.moved.contains(&l);
                    }
                }
                Stmt::Assign { targets, values } => {
                    for t in targets.iter_mut() {
                        match self.flow.def_at.get(&(t as *const Expr)) {
                            Some(&d) => {
                                let g = self.same[d as usize];
                                drop = gone(g);
                                if let Some(&l) = self.name.get(&g) {
                                    *t = Expr::Local(l);
                                }
                            }
                            None => self.expr(t),
                        }
                    }
                    values.iter_mut().for_each(|v| self.expr(v));
                }
                Stmt::Return(values) | Stmt::Class { values, .. } | Stmt::GenericFor { values, .. } => values.iter_mut().for_each(|v| self.expr(v)),
                Stmt::Call(e) | Stmt::If { cond: e, .. } | Stmt::While { cond: e, .. } | Stmt::Repeat { cond: e, .. } => self.expr(e),
                Stmt::NumericFor { from, to, step, .. } => {
                    self.expr(from);
                    self.expr(to);
                    step.iter_mut().for_each(|s| self.expr(s));
                }
                Stmt::LocalFunction { .. } | Stmt::Break | Stmt::Continue | Stmt::Do(_) => {}
            }
            for nested in stmt.bodies_mut() {
                self.apply(nested);
                nested.retain(|s| !matches!(s, Stmt::Do(b) if b.is_empty()));
            }
            if drop {
                *stmt = Stmt::Do(Vec::new());
            }
        }
    }
}

// `local l` for each wanted local, in the innermost block all its mentions are in, where it's first
// set if that comes first there. (`loops`: how many there are in the code before this block)
fn declare(body: &mut Vec<Stmt>, wanted: &HashSet<u32>, carried: &HashMap<u32, HashSet<usize>>, mut loops: usize) {
    // the first statement mentioning each, and whether it's the only one
    let mut first = HashMap::<u32, (usize, bool)>::default();
    for (i, stmt) in body.iter().enumerate() {
        let mut refs = Vec::new();
        crate::lift::stmt_refs(stmt, &mut refs);
        for l in refs.into_iter().filter(|l| wanted.contains(l)) {
            first.entry(l).and_modify(|(at, only)| *only &= *at == i).or_insert((i, true));
        }
    }
    let mut by_stmt = vec![Vec::new(); body.len()];
    for (l, (i, only)) in first {
        by_stmt[i].push((l, only));
    }
    let mut before = Vec::new();
    for (i, mut here) in by_stmt.into_iter().enumerate() {
        here.sort_unstable();
        let stmt = &mut body[i];
        let id = loops;
        loops += count_loops(stmt);
        if here.is_empty() {
            continue;
        }
        let mut own = Vec::new();
        crate::lift::stmt_exprs(stmt, &mut |e| crate::lift::expr_refs(e, &mut own));
        let own = own.into_iter().collect::<HashSet<_>>();
        let is_loop = is_loop(stmt);
        // the ones that go into a block of this statement's
        let inner = here
            .iter()
            .filter(|(l, only)| *only && !own.contains(l) && !(is_loop && carried.get(l).is_some_and(|c| c.contains(&id))))
            .map(|(l, _)| *l)
            .collect::<HashSet<_>>();
        let mut placed = HashSet::default();
        if !inner.is_empty() {
            let mentioned = stmt
                .bodies()
                .iter()
                .map(|b| {
                    let mut refs = Vec::new();
                    b.iter().for_each(|s| crate::lift::stmt_refs(s, &mut refs));
                    refs.into_iter().filter(|l| inner.contains(l)).collect::<HashSet<_>>()
                })
                .collect::<Vec<_>>();
            let mut at = id + usize::from(is_loop);
            for (k, nested) in stmt.bodies_mut().into_iter().enumerate() {
                let n = nested.iter().map(count_loops).sum::<usize>();
                let mine = mentioned[k].iter().copied().filter(|l| mentioned.iter().enumerate().all(|(j, m)| j == k || !m.contains(l))).collect::<HashSet<_>>();
                if !mine.is_empty() {
                    declare(nested, &mine, carried, at);
                    placed.extend(mine);
                }
                at += n;
            }
        }
        for (l, _) in here.into_iter().filter(|(l, _)| !placed.contains(l)) {
            let mut fits = false;
            if let Stmt::Assign { targets, values } = &body[i]
                && targets[..] == [Expr::Local(l)]
            {
                let mut refs = Vec::new();
                values.iter().for_each(|v| crate::lift::expr_refs(v, &mut refs));
                fits = !refs.contains(&l) && values.iter().all(|v| !crate::lift::may_fold(v));
            }
            if fits {
                let Stmt::Assign { values, .. } = &mut body[i] else { unreachable!() };
                let values = std::mem::take(values);
                body[i] = Stmt::Local { locals: vec![l], values };
            } else {
                before.push((i, l));
            }
        }
    }
    for (i, l) in before.into_iter().rev() {
        body.insert(i, Stmt::Local { locals: vec![l], values: Vec::new().into() });
    }
}

fn is_loop(stmt: &Stmt) -> bool {
    matches!(stmt, Stmt::While { .. } | Stmt::Repeat { .. } | Stmt::NumericFor { .. } | Stmt::GenericFor { .. })
}

fn count_loops(stmt: &Stmt) -> usize {
    usize::from(is_loop(stmt)) + stmt.bodies().into_iter().flatten().map(count_loops).sum::<usize>()
}

// `local a = x; local f = print; f(a)` is `print(x)`: a copy read once, right after it's made.
// Nothing can change a local in between, and a global is only read later than before by as much as
// it takes to read more of those.
fn fold_copies(function: &mut Function) {
    let mut reads = HashMap::<u32, usize>::default();
    let mut writes = HashMap::default();
    let (mut captured, mut inside) = (HashSet::default(), HashSet::default());
    count(&function.body, &mut writes, &mut captured, &mut inside);
    let mut refs = Vec::new();
    function.body.iter().for_each(|s| crate::lift::stmt_refs(s, &mut refs));
    refs.into_iter().for_each(|l| *reads.entry(l).or_default() += 1);
    let names = &function.names;
    let once = |l: u32| names[l as usize].is_none() && !captured.contains(&l) && writes.get(&l) == Some(&1) && reads.get(&l) == Some(&1);
    fold_in(&mut function.body, &once, &captured);
}

fn fold_in(body: &mut Vec<Stmt>, once: &dyn Fn(u32) -> bool, captured: &HashSet<u32>) {
    let mut i = 0;
    while i < body.len() {
        for nested in body[i].bodies_mut() {
            fold_in(nested, once, captured);
        }
        // the copies right before this statement
        let from = (0..i).rev().take_while(|&k| copy(&body[k], once, captured).is_some()).last().unwrap_or(i);
        let mut gone = Vec::new();
        for k in (from..i).rev() {
            let (l, value) = copy(&body[k], once, captured).unwrap();
            // (a loop's condition runs again)
            if matches!(body[i], Stmt::While { .. } | Stmt::Repeat { .. }) {
                continue;
            }
            let global = matches!(value, Expr::Global(_));
            let mut calls = 0;
            let mut found = None;
            crate::lift::stmt_exprs(&body[i], &mut |e| place(e, l, false, &mut calls, &mut found));
            // a global only as what the statement's one call calls
            let fits = match found {
                Some(called) => !global || called && calls == 1,
                None => false,
            };
            if fits {
                put(&mut body[i], l, &value);
                gone.push(k);
            }
        }
        for k in &gone {
            body.remove(*k);
        }
        i = i + 1 - gone.len();
    }
}

fn copy(stmt: &Stmt, once: &dyn Fn(u32) -> bool, captured: &HashSet<u32>) -> Option<(u32, Expr)> {
    let Stmt::Local { locals, values } = stmt else { return None };
    let ([l], [value]) = (&locals[..], &values[..]) else { return None };
    let plain = match value {
        Expr::Local(x) => !captured.contains(x),
        Expr::Global(_) => true,
        _ => false,
    };
    (plain && once(*l)).then(|| (*l, value.clone()))
}

// whether l is read in the expression, and as what's called
fn place(e: &Expr, l: u32, called: bool, calls: &mut usize, found: &mut Option<bool>) {
    match e {
        Expr::Local(x) if *x == l => *found = Some(called),
        Expr::Index(a, b) | Expr::Binary(_, a, b) => {
            place(a, l, false, calls, found);
            place(b, l, false, calls, found);
        }
        Expr::Unary(_, a) => place(a, l, false, calls, found),
        Expr::IfElse(a, b, c) => {
            place(a, l, false, calls, found);
            place(b, l, false, calls, found);
            place(c, l, false, calls, found);
        }
        Expr::Call { func: a, args, .. } | Expr::MethodCall { object: a, args, .. } => {
            *calls += 1;
            place(a, l, matches!(e, Expr::Call { .. }), calls, found);
            args.iter().for_each(|a| place(a, l, false, calls, found));
        }
        Expr::Table(fields) => fields.iter().for_each(|f| match f {
            Field::Positional(v) => place(v, l, false, calls, found),
            Field::Keyed(k, v) => {
                place(k, l, false, calls, found);
                place(v, l, false, calls, found);
            }
        }),
        _ => {}
    }
}

fn put(stmt: &mut Stmt, l: u32, value: &Expr) {
    fn expr(e: &mut Expr, l: u32, value: &Expr) {
        match e {
            Expr::Local(x) if *x == l => *e = value.clone(),
            Expr::Index(a, b) | Expr::Binary(_, a, b) => {
                expr(a, l, value);
                expr(b, l, value);
            }
            Expr::Unary(_, a) => expr(a, l, value),
            Expr::IfElse(a, b, c) => {
                expr(a, l, value);
                expr(b, l, value);
                expr(c, l, value);
            }
            Expr::Call { func: a, args, .. } | Expr::MethodCall { object: a, args, .. } => {
                expr(a, l, value);
                args.iter_mut().for_each(|a| expr(a, l, value));
            }
            Expr::Table(fields) => fields.iter_mut().for_each(|f| match f {
                Field::Positional(v) => expr(v, l, value),
                Field::Keyed(k, v) => {
                    expr(k, l, value);
                    expr(v, l, value);
                }
            }),
            _ => {}
        }
    }
    match stmt {
        Stmt::Local { values, .. } | Stmt::Return(values) | Stmt::GenericFor { values, .. } | Stmt::Class { values, .. } => values.iter_mut().for_each(|v| expr(v, l, value)),
        Stmt::Assign { targets, values } => targets.iter_mut().chain(values).for_each(|v| expr(v, l, value)),
        Stmt::Call(e) | Stmt::If { cond: e, .. } | Stmt::While { cond: e, .. } | Stmt::Repeat { cond: e, .. } => expr(e, l, value),
        Stmt::NumericFor { from, to, step, .. } => {
            expr(from, l, value);
            expr(to, l, value);
            step.iter_mut().for_each(|s| expr(s, l, value));
        }
        Stmt::LocalFunction { .. } | Stmt::Break | Stmt::Continue | Stmt::Do(_) => {}
    }
}
