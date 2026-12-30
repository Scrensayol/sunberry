// How the finished statements are laid out: nothing here changes what the code does, only how
// close it is to what someone would have written. It runs after the functions Luau inlined are
// calls again, so none of it gets in the way of recognizing them.

use crate::map::{HashMap, HashSet};

use crate::ast::{After, BinOp, Capture, Closure, Expr, Field, Function, Put, Stmt, UnOp};

// in `x = ITSELF + 1`: x, looked at only once
pub const ITSELF: Expr = Expr::Tested(u64::MAX);

const MOST_ELSEIFS: usize = 150;
// (long enough for anything written by hand; more of them inside each other wouldn't be read)
const MOST_MOVED: usize = 400;

// `rewritten`: no compiler laid this code out
pub fn shape(function: &mut Function, compound: bool, rewritten: bool) {
    if rewritten {
        let before = function.body.clone();
        once(&mut function.body);
        if crate::lift::most_locals(&function.body, function.params.len()) > 190 {
            function.body = before;
        }
        whiles(&mut function.body);
    }
    going_on(&mut function.body, false);
    shared_returns(&mut function.body);
    chains(&mut function.body, true, rewritten);
    reassign(function);
    drop_unused(function);
    if compound {
        let uses = Uses::of(function);
        let once = |l: u32| function.names[l as usize].is_none() && !uses.captured[l as usize] && uses.reads[l as usize] == 2;
        compounds(&mut function.body, &once);
    }
    if rewritten {
        positive(&mut function.body);
    }
}

// `local a = x local b = y` as `local a, b = x, y` where the source had it so
pub fn pair(function: &mut Function) {
    fn mentions(e: &Expr, l: u32) -> bool {
        let mut refs = Vec::new();
        crate::lift::expr_refs(e, &mut refs);
        refs.contains(&l)
    }
    fn walk(body: &mut Vec<Stmt>, beside: &[u32]) {
        let mut out = Vec::<Stmt>::with_capacity(body.len());
        for mut stmt in std::mem::take(body) {
            stmt.bodies_mut().into_iter().for_each(|b| walk(b, beside));
            if let Stmt::Local { locals, values } = &mut stmt
                && let ([b], [value]) = (&locals[..], &mut values[..])
                && beside.contains(b)
                && !matches!(value, Expr::Closure(_))
                && let Some(Stmt::Local { locals: first, values: given }) = out.last_mut()
                && first.len() == given.len()
                && first.last().is_some_and(|a| a + 1 == *b)
                && !given.iter().any(|v| matches!(v, Expr::Closure(_)))
                && !first.iter().any(|&a| mentions(value, a))
            {
                first.push(*b);
                given.push(std::mem::replace(value, Expr::Nil).single());
                continue;
            }
            out.push(stmt);
        }
        *body = out;
    }
    if !function.beside.is_empty() {
        walk(&mut function.body, &function.beside);
    }
}

// `if not c then a else b end` reads better the other way round, where nobody wrote it like that
fn positive(body: &mut [Stmt]) {
    for stmt in body {
        if let Stmt::If { cond, then_body, else_body, .. } = stmt
            && matches!(cond, Expr::Unary(UnOp::Not, _))
            && !else_body.is_empty()
            && !matches!(else_body[..], [Stmt::If { .. }])
        {
            *cond = crate::lift::negate(std::mem::replace(cond, Expr::Nil));
            std::mem::swap(then_body, else_body);
        }
        stmt.bodies_mut().into_iter().for_each(|b| positive(b));
    }
}

// `5 < x` for `x > 5`
fn flipped(e: &Expr) -> Option<Expr> {
    let Expr::Binary(op, a, b) = e else { return None };
    let op = match op {
        BinOp::Lt => BinOp::Gt,
        BinOp::Le => BinOp::Ge,
        BinOp::Gt => BinOp::Lt,
        BinOp::Ge => BinOp::Le,
        _ => return None,
    };
    Some(Expr::Binary(op, b.clone(), a.clone()))
}

// What a test of nothing but numbers says: the compiler works those out itself
fn decided(e: &Expr) -> Option<bool> {
    fn number(e: &Expr) -> Option<f64> {
        match e {
            Expr::Number(x) => Some(*x),
            Expr::Unary(UnOp::Neg, a) => Some(-number(a)?),
            Expr::Binary(BinOp::Add, a, b) => Some(number(a)? + number(b)?),
            Expr::Binary(BinOp::Sub, a, b) => Some(number(a)? - number(b)?),
            Expr::Binary(BinOp::Mul, a, b) => Some(number(a)? * number(b)?),
            _ => None,
        }
    }
    match e {
        Expr::Bool(b) => Some(*b),
        Expr::Nil => Some(false),
        Expr::Number(_) | Expr::String(_) => Some(true),
        Expr::Unary(UnOp::Not, a) => decided(a).map(|b| !b),
        Expr::Binary(op, a, b) if op.compares() => {
            let (a, b) = (number(a)?, number(b)?);
            Some(match op {
                BinOp::Eq => a == b,
                BinOp::Ne => a != b,
                BinOp::Lt => a < b,
                BinOp::Le => a <= b,
                BinOp::Gt => a > b,
                _ => a >= b,
            })
        }
        _ => None,
    }
}

// Tests that are always decided, and loops that only go round once, which rewriting leaves behind
fn once(body: &mut Vec<Stmt>) {
    // whether something in there leaves or restarts the loop around it
    fn leaves(body: &[Stmt]) -> bool {
        body.iter().any(|s| match s {
            Stmt::Break | Stmt::Continue => true,
            Stmt::While { .. } | Stmt::Repeat { .. } | Stmt::NumericFor { .. } | Stmt::GenericFor { .. } => false,
            s => s.bodies().into_iter().any(|b| leaves(b)),
        })
    }
    let mut i = 0;
    while i < body.len() {
        for nested in body[i].bodies_mut() {
            once(nested);
        }
        let inside = match &mut body[i] {
            Stmt::If { cond, then_body, else_body, .. } => decided(cond).map(|yes| std::mem::take(if yes { then_body } else { else_body })),
            Stmt::While { cond, .. } if decided(cond) == Some(false) => Some(Vec::new()),
            Stmt::While { cond, body, .. } if decided(cond) == Some(true) => match body.split_last() {
                Some((Stmt::Break, rest)) if !leaves(rest) => {
                    body.pop();
                    Some(std::mem::take(body))
                }
                Some((Stmt::Return(_), rest)) if !leaves(rest) => Some(std::mem::take(body)),
                _ => None,
            },
            _ => None,
        };
        // (what both branches end in was copied into them)
        let inside = inside.or_else(|| {
            let Stmt::If { cond, then_body, else_body, .. } = &mut body[i] else { return None };
            let mut same = then_body.iter().rev().zip(else_body.iter().rev()).take_while(|(a, b)| a == b).count();
            let inner = |body: &[Stmt], same: usize| {
                let mut locals = Vec::new();
                body[..body.len() - same].iter().for_each(|s| match s {
                    Stmt::Local { locals: l, .. } => locals.extend(l),
                    Stmt::LocalFunction { local, .. } => locals.push(*local),
                    _ => {}
                });
                locals
            };
            // (not what uses a local of the branch)
            while same > 0 {
                let own = [inner(then_body, same), inner(else_body, same)].concat();
                let mut used = Vec::new();
                then_body[then_body.len() - same..].iter().for_each(|s| crate::lift::stmt_refs(s, &mut used));
                if !used.iter().any(|l| own.contains(l)) {
                    break;
                }
                same -= 1;
            }
            if same == 0 {
                return None;
            }
            let tail = then_body.split_off(then_body.len() - same);
            else_body.truncate(else_body.len() - same);
            let quiet = |e: &Expr| matches!(e, Expr::Local(_) | Expr::Upvalue(_) | Expr::Bool(_) | Expr::Nil);
            let mut out = Vec::new();
            if !then_body.is_empty() || !else_body.is_empty() || !(quiet(cond) || matches!(&*cond, Expr::Unary(UnOp::Not, e) if quiet(e))) {
                let (mut cond, mut then_body, mut else_body) = (cond.clone(), std::mem::take(then_body), std::mem::take(else_body));
                if then_body.is_empty() && !else_body.is_empty() {
                    cond = crate::lift::negate(cond);
                    std::mem::swap(&mut then_body, &mut else_body);
                }
                out.push(Stmt::If { cond, then_body, else_body, after: Default::default(), at: crate::ast::At(0) });
            }
            out.extend(tail);
            Some(out)
        });
        let Some(inside) = inside else {
            i += 1;
            continue;
        };
        let ends = inside.last().is_some_and(Stmt::terminates);
        // (what it holds has been looked at)
        let added = inside.len();
        body.splice(i..=i, inside);
        i += added;
        if ends {
            body.truncate(i);
        }
    }
}

// `if c then repeat ... until not c end` is `while c do ... end`
fn whiles(body: &mut [Stmt]) {
    for stmt in body {
        for nested in stmt.bodies_mut() {
            whiles(nested);
        }
        let Stmt::If { cond, then_body, else_body, .. } = stmt else { continue };
        let ([Stmt::Repeat { body, cond: until }], true) = (&mut then_body[..], else_body.is_empty()) else { continue };
        if matches!(until, Expr::Unary(UnOp::Not, c) if **c == *cond || flipped(c).as_ref() == Some(cond)) {
            *stmt = Stmt::While { cond: cond.clone(), body: std::mem::take(body), at: crate::ast::At(0) };
        }
    }
}

// `local t = up; t.n = t.n + 1` is `up.n += 1`, which looks at `up` only once too. The value to
// change stands in for itself there (see `ITSELF`)
fn compounds(body: &mut Vec<Stmt>, once: &dyn Fn(u32) -> bool) {
    let mut i = 0;
    while i + 1 < body.len() {
        let found = match (&body[i], &body[i + 1]) {
            (Stmt::Local { locals, values }, Stmt::Assign { targets, values: new }) => match (&locals[..], &values[..], &targets[..], &new[..]) {
                (
                    [t],
                    [Expr::Upvalue(_) | Expr::Global(_) | Expr::Index(..) | Expr::Call { .. } | Expr::MethodCall { .. }],
                    [target @ Expr::Index(table, key)],
                    [Expr::Binary(op, left, right)],
                ) => {
                    once(*t)
                        && **table == Expr::Local(*t)
                        && matches!(&**key, Expr::Local(_) | Expr::String(_) | Expr::Number(_))
                        && **left == *target
                        && crate::print::compound_symbol(*op, right).is_some()
                }
                _ => false,
            },
            _ => false,
        };
        if found {
            let Stmt::Local { mut values, .. } = body.remove(i) else { unreachable!() };
            let Stmt::Assign { targets, values: new } = &mut body[i] else { unreachable!() };
            let (Expr::Index(table, _), Expr::Binary(_, left, _)) = (&mut targets[0], &mut new[0]) else { unreachable!() };
            **table = values.pop().unwrap();
            **left = ITSELF;
        }
        i += 1;
    }
    for stmt in body {
        for nested in stmt.bodies_mut() {
            compounds(nested, once);
        }
    }
}

fn too_deep(mut body: &[Stmt]) -> bool {
    for _ in 0..MOST_ELSEIFS {
        let Some(Stmt::If { else_body, .. }) = body.last() else { return false };
        body = else_body;
    }
    true
}

// `if not c then break end; A; continue` at the end of a loop's body: nobody writes that `continue`.
// It's the jump over what an `else` does: `if c then A else break end`
fn going_on(body: &mut Vec<Stmt>, looped: bool) {
    if looped && matches!(body.last(), Some(Stmt::Continue)) {
        let leaves = |s: &Stmt| matches!(s, Stmt::If { then_body, else_body, .. } if else_body.is_empty() && matches!(then_body.last(), Some(Stmt::Break | Stmt::Return(_))));
        let rest = body.iter().rev().skip(1).take_while(|s| !leaves(s)).count();
        let at = (body.len() - 1).checked_sub(rest + 1);
        if let Some(at) = at.filter(|_| rest > 0 && rest <= MOST_MOVED && !too_deep(&body[body.len() - 1 - rest..])) {
            body.pop();
            let moved = body.drain(at + 1..).collect::<Vec<_>>();
            let Stmt::If { cond, then_body, else_body, .. } = &mut body[at] else { unreachable!() };
            *cond = crate::lift::negate(std::mem::replace(cond, Expr::Nil));
            *else_body = std::mem::replace(then_body, moved);
        }
    }
    for stmt in body.iter_mut() {
        // (what a `repeat` declares, its condition can read)
        let looped = matches!(stmt, Stmt::While { .. } | Stmt::NumericFor { .. } | Stmt::GenericFor { .. });
        stmt.bodies_mut().into_iter().for_each(|b| going_on(b, looped));
    }
}

// `if c then A; return x end; B; return x` where the source had an `else`: the compiler jumps from
// A's end straight to a copy of the `return`. From the innermost, whose blocks end in it too
fn shared_returns(body: &mut Vec<Stmt>) {
    for stmt in body.iter_mut() {
        for nested in stmt.bodies_mut() {
            shared_returns(nested);
        }
    }
    let Some(end) = body.last().filter(|s| matches!(s, Stmt::Return(v) if !v.is_empty())).cloned() else { return };
    // (one branch of a chain can miss its sign: it's in there if the `if` before it is)
    let mut chained = vec![false; body.len()];
    for i in 0..body.len() {
        chained[i] = match &body[i] {
            Stmt::If { then_body, after, .. } if then_body.last() == Some(&end) => matches!(after, After::Else | After::SharedElseif) || i > 0 && chained[i - 1],
            _ => false,
        };
    }
    for i in (0..body.len()).rev() {
        let rest = body.len() - i - 1;
        let Stmt::If { then_body, else_body, .. } = &mut body[i] else { continue };
        if !chained[i] {
            continue;
        }
        if rest < 2 || rest > MOST_MOVED || !else_body.is_empty() || then_body.len() < 2 || then_body.last() != Some(&end) || too_deep(&body[i + 1..i + rest]) {
            continue;
        }
        let Stmt::If { then_body, .. } = &mut body[i] else { unreachable!() };
        then_body.pop();
        let moved = body.drain(i + 1..i + rest).collect::<Vec<_>>();
        let Stmt::If { else_body, .. } = &mut body[i] else { unreachable!() };
        *else_body = moved;
    }
}

// `if a then ... return end; if b then ... end` back into `if a then ... elseif b then ... end`
// where the source had that. `tail`: the block's end is the function's
fn chains(body: &mut Vec<Stmt>, tail: bool, rewritten: bool) {
    // from the last one, so that what moves into an `else` is already put together
    for i in (0..body.len()).rev() {
        let rest = body.len() - i - 1;
        // (the `return` the block ends in, where that isn't the function's own end)
        let returns = !rewritten && !tail && rest > 1 && matches!(body.last(), Some(Stmt::Return(v)) if v.is_empty());
        let next = match body.get(i + 1) {
            Some(Stmt::If { cond, .. }) => Some(subject(cond).cloned()),
            _ => None,
        };
        let Stmt::If { cond, then_body, else_body, after, .. } = &mut body[i] else { continue };
        if !else_body.is_empty() || rest == 0 || !then_body.last().is_some_and(Stmt::terminates) {
            continue;
        }
        let mut ended = false;
        let moved = match after {
            After::Else if (tail || returns) && then_body.len() > 1 && matches!(then_body.last(), Some(Stmt::Return(v)) if v.is_empty()) => {
                then_body.pop();
                ended = true;
                rest - returns as usize
            }
            After::Elseif | After::SharedElseif if next.is_some() => 1,
            // tests of the same thing one after another are mostly an `elseif` chain (89% in
            // scripts with line info, against 22% of the others)
            After::Else | After::Guess if subject(cond).is_some() && next.as_ref().is_some_and(|n| n.as_ref() == subject(cond)) => 1,
            _ => continue,
        };
        // (Luau stops reading `elseif`s nested too deep)
        if too_deep(&body[i + 1..i + 1 + moved]) {
            if ended {
                let Stmt::If { then_body, .. } = &mut body[i] else { unreachable!() };
                then_body.push(Stmt::Return(Vec::new().into()));
            }
            continue;
        }
        let moved = body.drain(i + 1..i + 1 + moved).collect::<Vec<_>>();
        let Stmt::If { else_body, .. } = &mut body[i] else { unreachable!() };
        *else_body = moved;
    }
    let n = body.len();
    for (i, stmt) in body.iter_mut().enumerate() {
        // (a bare `return` at the very end isn't written out)
        let last = tail && i + 1 == n;
        let branches = matches!(stmt, Stmt::If { .. } | Stmt::Do(_));
        for nested in stmt.bodies_mut() {
            chains(nested, last && branches, rewritten);
        }
    }
    if tail && matches!(body.last(), Some(Stmt::Return(v)) if v.is_empty()) {
        body.pop();
    }
}

// what a condition compares with constants: x in `x == 1` and in `x == 1 or x == 2`
fn subject(cond: &Expr) -> Option<&Expr> {
    match cond {
        Expr::Binary(BinOp::Eq, x, c) if matches!(**c, Expr::Nil | Expr::Bool(_) | Expr::Number(_) | Expr::String(_)) => Some(x),
        // (`kind == Kind.Number`)
        Expr::Binary(BinOp::Eq, x, c) if matches!(**x, Expr::Local(_)) && matches!(**c, Expr::Index(..)) => Some(x),
        Expr::Binary(BinOp::Or, a, b) => subject(a).filter(|x| Some(*x) == subject(b)),
        _ => None,
    }
}

// every mention of a local, in the order it's written down
#[derive(Default)]
struct Uses {
    at: usize,
    // the last mention of each local, and the loop it was declared in
    last: Vec<usize>,
    declared: Vec<Option<usize>>,
    captured: Vec<bool>,
    mentioned: Vec<bool>,
    reads: Vec<usize>,
    loops: Vec<usize>,
    next_loop: usize,
    // `local b = ...` with the mentions inside its value and the loop it's in
    fresh: Vec<(u32, std::ops::Range<usize>, Vec<u32>, usize)>,
    seen: Vec<u32>,
}

impl Uses {
    fn of(function: &Function) -> Uses {
        let n = function.names.len();
        let mut uses = Uses { last: vec![0; n], declared: vec![None; n], captured: vec![false; n], mentioned: vec![false; n], reads: vec![0; n], ..Uses::default() };
        for &p in &function.params {
            uses.declared[p as usize] = Some(0);
        }
        uses.block(&function.body);
        uses
    }

    fn mention(&mut self, l: u32) {
        self.at += 1;
        self.last[l as usize] = self.at;
        self.mentioned[l as usize] = true;
        self.reads[l as usize] += 1;
        self.seen.push(l);
    }

    fn here(&self) -> usize {
        self.loops.last().copied().unwrap_or(0)
    }

    fn closure(&mut self, c: &Closure) {
        for capture in &c.captures {
            if let Capture::Local(l) = capture {
                self.mention(*l);
                self.captured[*l as usize] = true;
            }
        }
    }

    fn expr(&mut self, e: &Expr) {
        match e {
            Expr::Local(l) => self.mention(*l),
            Expr::Closure(c) => self.closure(c),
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
                self.expr(func);
                args.iter().for_each(|a| self.expr(a));
            }
            Expr::MethodCall { object, args, .. } => {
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
            _ => {}
        }
    }

    fn block(&mut self, body: &[Stmt]) {
        for stmt in body {
            self.stmt(stmt);
        }
    }

    fn looped(&mut self, body: &[Stmt], until: Option<&Expr>) {
        self.next_loop += 1;
        self.loops.push(self.next_loop);
        self.block(body);
        if let Some(cond) = until {
            self.expr(cond);
        }
        self.loops.pop();
    }

    fn stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Local { locals, values } => {
                let from = self.at;
                self.seen.clear();
                values.iter().for_each(|v| self.expr(v));
                if let ([l], [_]) = (&locals[..], &values[..]) {
                    self.fresh.push((*l, from + 1..self.at + 1, self.seen.clone(), self.here()));
                }
                for &l in locals {
                    self.declared[l as usize] = Some(self.here());
                }
            }
            Stmt::LocalFunction { local, closure } => {
                self.declared[*local as usize] = Some(self.here());
                self.closure(closure);
            }
            Stmt::Assign { targets, values } => {
                for target in targets {
                    self.expr(target);
                    if let Expr::Local(l) = target {
                        self.reads[*l as usize] -= 1;
                    }
                }
                values.iter().for_each(|v| self.expr(v));
            }
            Stmt::Call(e) => self.expr(e),
            Stmt::Return(values) => values.iter().for_each(|v| self.expr(v)),
            Stmt::Class { local, values, .. } => {
                values.iter().for_each(|v| self.expr(v));
                self.declared[*local as usize] = Some(self.here());
            }
            Stmt::If { cond, then_body, else_body, .. } => {
                self.expr(cond);
                self.block(then_body);
                self.block(else_body);
            }
            // (the condition runs again every round, like the body)
            Stmt::While { cond, body, .. } => {
                self.next_loop += 1;
                self.loops.push(self.next_loop);
                self.expr(cond);
                self.block(body);
                self.loops.pop();
            }
            Stmt::Repeat { body, cond } => self.looped(body, Some(cond)),
            Stmt::NumericFor { from, to, step, body, .. } => {
                self.expr(from);
                self.expr(to);
                step.iter().for_each(|s| self.expr(s));
                self.looped(body, None);
            }
            Stmt::GenericFor { values, body, .. } => {
                values.iter().for_each(|v| self.expr(v));
                self.looped(body, None);
            }
            Stmt::Break | Stmt::Continue => {}
            Stmt::Do(body) => self.block(body),
        }
    }
}

// `local b = a * 2` in the register a is still in, where nothing reads a afterwards, was
// `a = a * 2`: Luau never gives a second variable the register of one its value reads. (Lifting
// starts a new local at every write it can, which is never wrong but reads worse.)
// What isn't a variable of the source is a temporary that didn't fit in one expression, and its
// register does go to the value made from it. A call for `a = f(a)` runs above a and is copied
// down, so one that lands right on a used a temporary; otherwise a is one if nothing else reads it.
fn reassign(function: &mut Function) {
    if function.regs.len() != function.names.len() {
        return;
    }
    let uses = Uses::of(function);
    let plain = |l: u32| function.names[l as usize].is_none() && !uses.captured[l as usize];
    let mut same = (0..function.names.len() as u32).collect::<Vec<_>>();
    let mut any = false;
    for (b, value, read, place) in &uses.fresh {
        if !plain(*b) {
            continue;
        }
        let a = read.iter().copied().find(|&a| {
            a != *b
                && function.regs[a as usize].0 != u8::MAX
                && function.regs[a as usize].0 == function.regs[*b as usize].0
                && match function.regs[*b as usize].1 {
                    Put::Called => false,
                    Put::Copied => true,
                    Put::Computed => function.params.contains(&a) || uses.reads[a as usize] > read.iter().filter(|&&r| r == a).count(),
                }
                && plain(a)
                && value.contains(&uses.last[a as usize])
                // (a value from the round before would be gone)
                && uses.declared[a as usize] == Some(*place)
        });
        if let Some(a) = a {
            same[*b as usize] = same[a as usize];
            any = true;
        }
    }
    if any {
        rename(&mut function.body, &same);
    }
}

fn rename(body: &mut [Stmt], same: &[u32]) {
    fn expr(e: &mut Expr, same: &[u32]) {
        match e {
            Expr::Local(l) => *l = same[*l as usize],
            Expr::Index(a, b) | Expr::Binary(_, a, b) => {
                expr(a, same);
                expr(b, same);
            }
            Expr::Unary(_, a) => expr(a, same),
            Expr::IfElse(a, b, c) => {
                expr(a, same);
                expr(b, same);
                expr(c, same);
            }
            Expr::Call { func, args, .. } => {
                expr(func, same);
                args.iter_mut().for_each(|a| expr(a, same));
            }
            Expr::MethodCall { object, args, .. } => {
                expr(object, same);
                args.iter_mut().for_each(|a| expr(a, same));
            }
            Expr::Table(fields) => fields.iter_mut().for_each(|f| match f {
                Field::Positional(v) => expr(v, same),
                Field::Keyed(k, v) => {
                    expr(k, same);
                    expr(v, same);
                }
            }),
            // (captured locals are never renamed)
            _ => {}
        }
    }
    for stmt in body {
        if let Stmt::Local { locals, values } = stmt
            && let [l] = locals[..]
            && same[l as usize] != l
        {
            *stmt = Stmt::Assign { targets: vec![Expr::Local(l)], values: std::mem::take(values) };
        }
        match stmt {
            Stmt::Local { values, .. } | Stmt::Return(values) | Stmt::Class { values, .. } => values.iter_mut().for_each(|v| expr(v, same)),
            Stmt::Assign { targets, values } => targets.iter_mut().chain(values).for_each(|e| expr(e, same)),
            Stmt::Call(e) | Stmt::If { cond: e, .. } | Stmt::While { cond: e, .. } | Stmt::Repeat { cond: e, .. } => expr(e, same),
            Stmt::NumericFor { from, to, step, .. } => {
                expr(from, same);
                expr(to, same);
                step.iter_mut().for_each(|s| expr(s, same));
            }
            Stmt::GenericFor { values, .. } => values.iter_mut().for_each(|v| expr(v, same)),
            Stmt::LocalFunction { .. } | Stmt::Break | Stmt::Continue | Stmt::Do(_) => {}
        }
        for nested in stmt.bodies_mut() {
            rename(nested, same);
        }
    }
}

// `local r` with nothing left that mentions it: what the branches gave it is returned directly
fn drop_unused(function: &mut Function) {
    fn drop(body: &mut Vec<Stmt>, unused: &dyn Fn(u32) -> bool) {
        body.retain(|s| !matches!(s, Stmt::Local { locals, values } if values.iter().all(|v| *v == Expr::Nil) && locals.iter().all(|&l| unused(l))));
        for stmt in body {
            for nested in stmt.bodies_mut() {
                drop(nested, unused);
            }
        }
    }
    let mentioned = Uses::of(function).mentioned;
    let names = &function.names;
    drop(&mut function.body, &|l| names[l as usize].is_none() && !mentioned[l as usize]);
}

// builtins that always give one value (Builtins.cpp, getBuiltinInfo)
fn one_value(path: &str) -> bool {
    let Some((library, name)) = path.split_once('.') else {
        return matches!(path, "type" | "typeof" | "rawget" | "rawset" | "rawequal" | "rawlen" | "getmetatable" | "setmetatable" | "tonumber" | "tostring");
    };
    match library {
        "math" => matches!(
            name,
            "abs" | "acos" | "asin" | "atan2" | "atan" | "ceil" | "cosh" | "cos" | "deg" | "exp" | "floor" | "fmod" | "ldexp" | "log10" | "log" | "max" | "min"
                | "pow" | "rad" | "sinh" | "sin" | "sqrt" | "tanh" | "tan" | "clamp" | "sign" | "round" | "lerp" | "isnan" | "isinf" | "isfinite"
        ),
        "bit32" => matches!(
            name,
            "arshift" | "band" | "bnot" | "bor" | "bxor" | "btest" | "extract" | "lrotate" | "lshift" | "replace" | "rrotate" | "rshift" | "countlz" | "countrz" | "byteswap"
        ),
        "string" => matches!(name, "char" | "len" | "sub"),
        "vector" => matches!(name, "create" | "magnitude" | "normalize" | "cross" | "dot" | "floor" | "ceil" | "abs" | "sign" | "clamp" | "min" | "max" | "lerp"),
        "Vector3" => name == "new",
        _ => false,
    }
}

fn builtin(func: &Expr) -> Option<String> {
    let text = |k: &[u8]| String::from_utf8(k.to_vec()).ok();
    let path = match func {
        Expr::Global(name) => text(name)?,
        Expr::Index(object, key) => match (&**object, &**key) {
            (Expr::Global(library), Expr::String(name) | Expr::RuntimeKey(name)) => format!("{}.{}", text(library)?, text(name)?),
            _ => return None,
        },
        _ => return None,
    };
    one_value(&path).then_some(path)
}

// every expression in the statements, outermost first, and each list whose last value may spread
fn visit(body: &mut [Stmt], f: &mut dyn FnMut(Seen)) {
    fn list(values: &mut [Expr], f: &mut dyn FnMut(Seen)) {
        if let Some(last) = values.last_mut() {
            f(Seen::Last(last));
        }
        values.iter_mut().for_each(|v| expr(v, f));
    }
    fn expr(e: &mut Expr, f: &mut dyn FnMut(Seen)) {
        match e {
            Expr::Closure(c) => f(Seen::Closure(c)),
            Expr::Index(a, b) | Expr::Binary(_, a, b) => {
                expr(a, f);
                expr(b, f);
            }
            Expr::Unary(_, a) => expr(a, f),
            Expr::IfElse(a, b, c) => {
                expr(a, f);
                expr(b, f);
                expr(c, f);
            }
            Expr::Call { func, args, .. } => {
                expr(func, f);
                list(args, f);
            }
            // (`("{x}"):format(f())` reads as a template string, which takes one value each anyway)
            Expr::MethodCall { object, method, args, .. } if matches!(**object, Expr::String(_)) && method == b"format" => {
                args.iter_mut().for_each(|a| expr(a, f));
            }
            Expr::MethodCall { object, args, .. } => {
                expr(object, f);
                list(args, f);
            }
            Expr::Table(fields) => {
                if let Some(Field::Positional(v)) = fields.last_mut() {
                    f(Seen::Last(v));
                }
                for field in fields {
                    match field {
                        Field::Positional(v) => expr(v, f),
                        Field::Keyed(k, v) => {
                            expr(k, f);
                            expr(v, f);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    for stmt in body {
        match stmt {
            Stmt::Local { locals, values } => {
                if let ([l], [Expr::Closure(c)]) = (&locals[..], &values[..]) {
                    f(Seen::Made(*l, c.proto));
                }
                values.iter_mut().for_each(|v| expr(v, f));
            }
            Stmt::LocalFunction { local, closure } => {
                f(Seen::Made(*local, closure.proto));
                f(Seen::Closure(closure));
            }
            Stmt::Assign { targets, values } => {
                targets.iter().for_each(|t| f(Seen::Assigned(t)));
                targets.iter_mut().chain(values).for_each(|e| expr(e, f));
            }
            Stmt::Return(values) => {
                f(Seen::Returned(values));
                list(values, f);
            }
            Stmt::Class { values, .. } => values.iter_mut().for_each(|v| expr(v, f)),
            Stmt::Call(e) | Stmt::If { cond: e, .. } | Stmt::While { cond: e, .. } | Stmt::Repeat { cond: e, .. } => expr(e, f),
            Stmt::NumericFor { from, to, step, .. } => {
                expr(from, f);
                expr(to, f);
                step.iter_mut().for_each(|s| expr(s, f));
            }
            Stmt::GenericFor { values, .. } => values.iter_mut().for_each(|v| expr(v, f)),
            Stmt::Break | Stmt::Continue | Stmt::Do(_) => {}
        }
        for nested in stmt.bodies_mut() {
            visit(nested, f);
        }
    }
}

enum Seen<'a> {
    Closure(&'a Closure),
    // a local made with a function in it
    Made(u32, usize),
    Assigned(&'a Expr),
    Returned(&'a [Expr]),
    Last(&'a mut Expr),
}

// Whether the code can be from O2 or up: below that, a call that ends a list is asked for all its
// values, also of a builtin that only has one
pub fn never_spreads(functions: &mut [Function]) -> bool {
    let (mut spreads, mut single) = (false, false);
    for function in functions {
        visit(&mut function.body, &mut |seen| {
            if let Seen::Last(Expr::Call { func, multret, .. }) = seen
                && builtin(func).is_some()
            {
                spreads |= *multret;
                single |= !*multret;
            }
        });
    }
    single && !spreads
}

// Brackets that cut a call down to one value where it only ever gives one: `print((tostring(x)))`.
// From O2 up, Luau asks such a call for one value whether the source had brackets or not; below
// that the source had something there (`f() :: number`), so they stay. (The functions of a chunk
// are numbered in the order they're compiled: in `return f(x)` inside f, Luau doesn't know yet.)
pub fn unwrap(functions: &mut [Function]) {
    if std::env::var_os("SUNBERRY_KEEP_BRACKETS").is_some() {
        return;
    }
    // what each upvalue is in the function that makes the closure (None: not always the same)
    let mut origin: HashMap<(usize, usize), Option<(usize, Capture)>> = HashMap::default();
    let mut made: HashMap<(usize, u32), usize> = HashMap::default();
    let mut assigned: Vec<(usize, Capture)> = Vec::new();
    let mut globals: HashSet<Vec<u8>> = HashSet::default();
    let mut returns_one = functions.iter().map(|f| ends(&f.body)).collect::<Vec<_>>();
    let mut spreads = false;
    for (id, function) in functions.iter_mut().enumerate() {
        let one = &mut returns_one[id];
        visit(&mut function.body, &mut |seen| match seen {
            Seen::Closure(c) => {
                for (slot, capture) in c.captures.iter().enumerate() {
                    let here = Some((id, *capture));
                    origin.entry((c.proto, slot)).and_modify(|o| *o = if *o == here { here } else { None }).or_insert(here);
                }
            }
            Seen::Made(local, proto) => {
                made.insert((id, local), proto);
            }
            Seen::Assigned(Expr::Local(l)) => assigned.push((id, Capture::Local(*l))),
            Seen::Assigned(Expr::Upvalue(u)) => assigned.push((id, Capture::Upvalue(*u))),
            Seen::Assigned(Expr::Global(name)) => {
                globals.insert(name.clone());
            }
            Seen::Assigned(_) => {}
            Seen::Returned(values) => *one &= values.len() == 1 && !values[0].expands(),
            Seen::Last(e) => spreads |= matches!(e, Expr::Call { func, multret: true, .. } if builtin(func).is_some()),
        });
    }
    // (a builtin asked for all its values: this wasn't compiled at O2)
    if spreads {
        return;
    }
    let resolve = |mut at: (usize, Capture)| loop {
        match at.1 {
            Capture::Local(l) => return Some((at.0, l)),
            Capture::Upvalue(u) => at = (*origin.get(&(at.0, u as usize))?)?,
        }
    };
    let changed = assigned.iter().map(|&a| resolve(a)).collect::<HashSet<_>>();
    // (an assignment to an upvalue that can't be traced could be to anything)
    let functions_known = !changed.contains(&None);
    let single = |id: usize, func: &Expr| {
        if let Some(path) = builtin(func) {
            return !globals.contains(path.split('.').next().unwrap().as_bytes());
        }
        let place = match func {
            Expr::Local(l) => (id, Capture::Local(*l)),
            Expr::Upvalue(u) => (id, Capture::Upvalue(*u)),
            _ => return false,
        };
        functions_known && resolve(place).is_some_and(|p| !changed.contains(&Some(p)) && made.get(&p).is_some_and(|&f| f < id && returns_one[f]))
    };
    for (id, function) in functions.iter_mut().enumerate() {
        visit(&mut function.body, &mut |seen| {
            if let Seen::Last(Expr::Call { func, multret, .. }) = seen
                && !*multret
                && single(id, func)
            {
                *multret = true;
            }
        });
    }
}

// whether control never runs off the end of the block
fn ends(body: &[Stmt]) -> bool {
    match body.last() {
        Some(Stmt::Return(_)) => true,
        Some(Stmt::If { then_body, else_body, .. }) => ends(then_body) && ends(else_body),
        Some(Stmt::Do(body)) => ends(body),
        _ => false,
    }
}
