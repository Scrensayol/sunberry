// What a script does with its variables, across the functions that share them. For the comments on
// a function (see `Style::function_comments`): where it was, and what's known about each variable
// it uses from outside, by the numbers `debug.getproto` and `debug.getupvalue` take. And for the
// types of Roblox's objects (see classes.rs)

use crate::{
    ast::{Capture, Closure, Expr, Field, Function, Stmt},
    map::{HashMap, HashSet},
};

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

// a member read, written or called: its name, and whether it's called with `:`
pub type Member = (Vec<u8>, bool);

// where an event is: in a variable, or in the service of this name
#[derive(Clone)]
pub enum Source {
    Var(Var),
    Service(Vec<u8>),
}

#[derive(Default)]
pub struct Facts {
    // everything ever put in a variable, in the order it's found: by which function, and what
    puts: HashMap<Var, Vec<(usize, Value)>>,
    // the variables declared without a value
    bare: HashSet<Var>,
    pub members: HashMap<Var, HashSet<Member>>,
    // what `variable:IsA("...")` asks about
    pub asked: HashMap<Var, HashSet<Vec<u8>>>,
    // the variables that only ever hold a service, and those with a function
    pub services: HashMap<Var, Vec<u8>>,
    pub functions: HashMap<Var, usize>,
    // `source.Event:Connect(handler)`, the handler a function or a variable with one
    pub handlers: Vec<(Source, Vec<u8>, Result<usize, Var>)>,
    // the calls of functions kept in variables: for each argument whether it can't be an object.
    // One more than there are says the same for those left out
    pub calls: Vec<(Var, Vec<bool>)>,
    // whether it reads a global only Roblox has
    pub roblox: bool,
    pub signs: crate::proven::Signs,
}

impl Facts {
    // The first value, and the functions that put another one there later. And whether it was nil
    // until then: `local connection` on a line of its own, given its value on another
    pub fn of(&self, var: Var) -> (&Value, Vec<usize>, bool) {
        let Some(puts) = self.puts.get(&var) else { return (&Value::Unknown, Vec::new(), true) };
        let (puts, late) = match &puts[..] {
            [(_, Value::Constant(Expr::Nil)), rest @ (by, _)] if *by == var.0 => (std::slice::from_ref(rest), true),
            all => (all, self.bare.contains(&var)),
        };
        let mut later = Vec::new();
        for &(by, _) in &puts[1..] {
            if !later.contains(&by) {
                later.push(by);
            }
        }
        // (with several, the first one found needn't be the first one it gets)
        let first = if late && puts.len() > 1 { &Value::Unknown } else { &puts[0].1 };
        (first, later, late)
    }
}

pub fn facts(functions: &[Function], main: usize) -> Facts {
    let mut walk = Walk { functions, facts: Facts::default(), seen: HashSet::default() };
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
            self.facts.puts.entry(var).or_default().push((by, value));
        }
    }

    // what a variable is given, where that's worth knowing
    fn given(&mut self, var: Var, value: &Expr) {
        match value {
            Expr::Closure(c) => {
                self.facts.functions.insert(var, c.proto);
            }
            _ => {
                if let Some(name) = service(value) {
                    self.facts.services.insert(var, name.to_vec());
                }
            }
        }
    }

    fn var(e: &Expr, proto: usize, upvalues: &[Option<Var>]) -> Option<Var> {
        match e {
            Expr::Local(l) => Some((proto, *l)),
            Expr::Upvalue(u) => upvalues.get(*u as usize).copied().flatten(),
            _ => None,
        }
    }

    fn body(&mut self, body: &[Stmt], proto: usize, upvalues: &[Option<Var>]) {
        for stmt in body {
            match stmt {
                Stmt::Local { locals, values } => {
                    for (i, &l) in locals.iter().enumerate() {
                        // (without a value, what's assigned first is its value)
                        if values.is_empty() {
                            self.facts.bare.insert((proto, l));
                        } else {
                            self.put(proto, Some((proto, l)), value(values, i, locals.len()));
                            if let Some(v) = values.get(i) {
                                self.given((proto, l), v);
                            }
                        }
                    }
                }
                Stmt::Assign { targets, values } => {
                    for (i, target) in targets.iter().enumerate() {
                        let var = Self::var(target, proto, upvalues);
                        self.put(proto, var, value(values, i, targets.len()));
                        if let (Some(var), Some(v)) = (var, values.get(i)) {
                            self.given(var, v);
                        }
                    }
                }
                Stmt::LocalFunction { local, closure } => {
                    self.put(proto, Some((proto, *local)), Value::Function);
                    self.facts.functions.insert((proto, *local), closure.proto);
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
            self.facts.signs.stmt(stmt, &|e| Self::var(e, proto, upvalues));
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
        let member = match e {
            Expr::Index(object, key) => match &**key {
                Expr::String(name) | Expr::RuntimeKey(name) => Some((object, name, false)),
                _ => None,
            },
            Expr::MethodCall { object, method, .. } => Some((object, method, true)),
            _ => None,
        };
        if let Some((object, name, called)) = member
            && let Some(var) = Self::var(object, proto, upvalues)
        {
            self.facts.members.entry(var).or_default().insert((name.clone(), called));
            if let Expr::MethodCall { method, args, .. } = e
                && matches!(&method[..], b"IsA" | b"isA")
                && let [Expr::String(class)] = &args[..]
            {
                self.facts.asked.entry(var).or_default().insert(class.clone());
            }
        }
        if let Expr::Call { func, args, .. } = e
            && let Some(var) = Self::var(func, proto, upvalues)
        {
            self.facts.calls.push((var, no_objects(args)));
        }
        if let Expr::MethodCall { object, method, args, .. } = e
            && matches!(&method[..], b"Connect" | b"Once" | b"ConnectParallel")
            && let Some((source, event)) = event(object)
            && let [handler] = &args[..]
        {
            let source = service(source).map(|s| Source::Service(s.to_vec())).or(Self::var(source, proto, upvalues).map(Source::Var));
            let handler = match handler {
                Expr::Closure(c) => Some(Ok(c.proto)),
                other => Self::var(other, proto, upvalues).map(Err),
            };
            if let (Some(source), Some(handler)) = (source, handler) {
                self.facts.handlers.push((source, event.clone(), handler));
            }
        }
        self.facts.signs.expr(e, &|e| Self::var(e, proto, upvalues));
        match e {
            Expr::Global(name) => self.facts.roblox |= matches!(&name[..], b"game" | b"workspace" | b"script" | b"Instance"),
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

// `source.Event`, or `source:GetInstanceAddedSignal(tag)`, by the method's name
fn event(e: &Expr) -> Option<(&Expr, &Vec<u8>)> {
    match e {
        Expr::Index(source, event) => match &**event {
            Expr::String(event) | Expr::RuntimeKey(event) => Some((source, event)),
            _ => None,
        },
        Expr::MethodCall { object, method, .. } => Some((object, method)),
        _ => None,
    }
}

// `game:GetService("Players")`, or `workspace`
fn service(e: &Expr) -> Option<&[u8]> {
    match e {
        Expr::MethodCall { object, method, args, .. } if method == b"GetService" && matches!(&**object, Expr::Global(g) if g == b"game") => match &args[..] {
            [Expr::String(name)] => Some(name),
            _ => None,
        },
        Expr::Global(g) if g == b"workspace" => Some(b"Workspace"),
        _ => None,
    }
}

// For each argument whether it can't be an object; what's left out can't either
fn no_objects(args: &[Expr]) -> Vec<bool> {
    let never = |e: &Expr| matches!(e, Expr::Nil | Expr::Bool(_) | Expr::Number(_) | Expr::String(_) | Expr::Vector(_) | Expr::Table(_) | Expr::Closure(_));
    let mut out = args.iter().map(never).collect::<Vec<_>>();
    if !args.last().is_some_and(Expr::expands) {
        out.push(true);
    }
    out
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
