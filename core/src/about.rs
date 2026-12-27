// What the comments on a function say (see `Style::function_comments`): where it was, and what's
// known about each variable it uses from outside. The numbers are the ones `debug.getproto` and
// `debug.getupvalue` take.

use std::collections::{HashMap, HashSet};

use crate::ast::{Capture, Closure, Expr, Field, Function, Stmt};

pub struct Proto {
    // 0 when that isn't known
    pub line: u32,
    pub name: Option<String>,
    pub upvalues: usize,
    pub children: Vec<usize>,
}

// a local, by the function that declares it
pub type Var = (usize, u32);

pub enum Value {
    Constant(Expr),
    Table,
    Function,
    Unknown,
}

// everything ever put in a variable, in the order it's found: by which function, and what
#[derive(Default)]
pub struct Facts(HashMap<Var, Vec<(usize, Value)>>);

impl Facts {
    // the first value, and the functions that put another one there later
    pub fn of(&self, var: Var) -> (&Value, Vec<usize>) {
        let Some(puts) = self.0.get(&var) else { return (&Value::Unknown, Vec::new()) };
        // (`local connection` on a line of its own, given its value on another)
        let puts = match &puts[..] {
            [(_, Value::Constant(Expr::Nil)), rest @ (by, _)] if *by == var.0 => std::slice::from_ref(rest),
            all => all,
        };
        let mut later = Vec::new();
        for &(by, _) in &puts[1..] {
            if !later.contains(&by) {
                later.push(by);
            }
        }
        (&puts[0].1, later)
    }
}

pub fn facts(functions: &[Function], main: usize) -> Facts {
    let mut walk = Walk { functions, facts: Facts::default(), seen: HashSet::new() };
    walk.function(main, Vec::new());
    walk.facts
}

struct Walk<'a> {
    functions: &'a [Function],
    facts: Facts,
    // (an inlined copy of a function makes the closures in it once more, with other variables)
    seen: HashSet<(usize, Vec<Option<Var>>)>,
}

impl Walk<'_> {
    fn function(&mut self, proto: usize, upvalues: Vec<Option<Var>>) {
        if !self.seen.insert((proto, upvalues.clone())) {
            return;
        }
        let function = &self.functions[proto];
        for &p in &function.params {
            self.put(proto, Some((proto, p)), Value::Unknown);
        }
        self.body(&function.body, proto, &upvalues);
    }

    fn put(&mut self, by: usize, var: Option<Var>, value: Value) {
        if let Some(var) = var {
            self.facts.0.entry(var).or_default().push((by, value));
        }
    }

    fn body(&mut self, body: &[Stmt], proto: usize, upvalues: &[Option<Var>]) {
        for stmt in body {
            match stmt {
                Stmt::Local { locals, values } => {
                    for (i, &l) in locals.iter().enumerate() {
                        // (without a value, what's assigned first is its value)
                        if !values.is_empty() {
                            self.put(proto, Some((proto, l)), value(values, i, locals.len()));
                        }
                    }
                }
                Stmt::Assign { targets, values } => {
                    for (i, target) in targets.iter().enumerate() {
                        let var = match target {
                            Expr::Local(l) => Some((proto, *l)),
                            Expr::Upvalue(u) => upvalues.get(*u as usize).copied().flatten(),
                            _ => None,
                        };
                        self.put(proto, var, value(values, i, targets.len()));
                    }
                }
                Stmt::LocalFunction { local, closure } => {
                    self.put(proto, Some((proto, *local)), Value::Function);
                    self.closure(closure, proto, upvalues);
                }
                Stmt::Class { local, .. } => self.put(proto, Some((proto, *local)), Value::Unknown),
                Stmt::NumericFor { var, .. } => self.put(proto, Some((proto, *var)), Value::Unknown),
                Stmt::GenericFor { vars, .. } => vars.iter().for_each(|&v| self.put(proto, Some((proto, v)), Value::Unknown)),
                _ => {}
            }
            if !matches!(stmt, Stmt::LocalFunction { .. }) {
                crate::lift::stmt_exprs(stmt, &mut |e| self.expr(e, proto, upvalues));
            }
            for nested in stmt.bodies() {
                self.body(nested, proto, upvalues);
            }
        }
    }

    fn closure(&mut self, closure: &Closure, proto: usize, upvalues: &[Option<Var>]) {
        let captured = closure.captures.iter().map(|c| match c {
            Capture::Local(l) => Some((proto, *l)),
            Capture::Upvalue(u) => upvalues.get(*u as usize).copied().flatten(),
        });
        self.function(closure.proto, captured.collect());
    }

    fn expr(&mut self, e: &Expr, proto: usize, upvalues: &[Option<Var>]) {
        match e {
            Expr::Closure(c) => self.closure(c, proto, upvalues),
            Expr::Index(a, b) | Expr::Binary(_, a, b) => [a, b].into_iter().for_each(|e| self.expr(e, proto, upvalues)),
            Expr::Unary(_, a) => self.expr(a, proto, upvalues),
            Expr::IfElse(a, b, c) => [a, b, c].into_iter().for_each(|e| self.expr(e, proto, upvalues)),
            Expr::Call { func: first, args, .. } | Expr::MethodCall { object: first, args, .. } => {
                self.expr(first, proto, upvalues);
                args.iter().for_each(|a| self.expr(a, proto, upvalues));
            }
            Expr::Table(fields) => fields.iter().for_each(|f| match f {
                Field::Positional(v) => self.expr(v, proto, upvalues),
                Field::Keyed(k, v) => [k, v].into_iter().for_each(|e| self.expr(e, proto, upvalues)),
            }),
            _ => {}
        }
    }
}

// the i-th of `count` variables that `values` go in
fn value(values: &[Expr], i: usize, count: usize) -> Value {
    match values.get(i) {
        Some(e @ (Expr::Nil | Expr::Bool(_) | Expr::Number(_) | Expr::String(_))) => Value::Constant(e.clone()),
        Some(Expr::Table(_)) => Value::Table,
        Some(Expr::Closure(_)) => Value::Function,
        // (the last value may be several)
        None if values.len() < count && !values.last().is_some_and(Expr::expands) => Value::Constant(Expr::Nil),
        _ => Value::Unknown,
    }
}
