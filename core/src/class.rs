// Luau's classes (still experimental: bytecode version 100). A method reaches the private members
// of its class by number, through an upvalue holding the class, so what they're called is only
// known once every function is lifted and it's clear which class each upvalue is.

use std::collections::{HashMap, HashSet};

use crate::ast::{Capture, Expr, Function, Member, Place, Stmt};

// A private member until `resolve` names it: which upvalue holds its class, whether it's a method,
// and its number. (A string constant can't be mistaken for one: names in Luau source are text.)
pub fn private_key(class: u8, method: bool, index: u8) -> Vec<u8> {
    vec![0xff, b'#', class, method as u8, index]
}

fn private(name: &[u8]) -> Option<(usize, bool, usize)> {
    match name {
        [0xff, b'#', class, method, index] => Some((*class as usize, *method != 0, *index as usize)),
        _ => None,
    }
}

// a name, or fields of one
pub fn is_path(e: &Expr) -> bool {
    match e {
        Expr::Local(_) | Expr::Upvalue(_) | Expr::Global(_) => true,
        Expr::Index(t, k) => is_path(t) && matches!(&**k, Expr::String(name) if crate::print::is_identifier(name)),
        _ => false,
    }
}

// inside a class, `x._name` is always one of its private members
fn looks_private(name: &[u8]) -> bool {
    name.first() == Some(&b'_') && name.get(1) != Some(&b'_')
}

#[derive(Default)]
struct Found {
    // what each upvalue is in the function making the closure
    origin: HashMap<(usize, usize), (usize, Capture)>,
    // the members of each class, by the function and local it's in
    classes: HashMap<(usize, u32), (Vec<Member>, Vec<Member>)>,
    // functions that are methods: the class, and the method's name
    methods: HashMap<usize, ((usize, u32), Vec<u8>)>,
    // which function makes each one
    maker: HashMap<usize, usize>,
}

pub fn resolve(functions: &mut [Function]) {
    // members without a name get one of their own each: a class in another's method can reach both
    let mut so_far = [0; 2];
    for function in functions.iter_mut().rev() {
        number(&mut function.body, &mut so_far);
    }
    let mut found = Found::default();
    for (id, function) in functions.iter().enumerate() {
        classes(id, &function.body, &mut found);
    }
    if found.classes.is_empty() {
        return;
    }
    for (id, function) in functions.iter_mut().enumerate() {
        walk(&mut function.body, &mut |e| {
            if let Expr::Closure(c) = e {
                found.maker.insert(c.proto, id);
                for (slot, capture) in c.captures.iter().enumerate() {
                    found.origin.insert((c.proto, slot), (id, *capture));
                }
            }
        });
    }
    let class_of = |id: usize, slot: usize| {
        let mut at = (id, Capture::Upvalue(slot as u8));
        loop {
            match at.1 {
                Capture::Local(l) => return found.classes.get(&(at.0, l)),
                Capture::Upvalue(u) => at = *found.origin.get(&(at.0, u as usize))?,
            }
        }
    };
    let name_of = |id: usize, (class, method, index): (usize, bool, usize)| {
        let member = class_of(id, class).and_then(|(fields, methods)| {
            let members = if method { methods } else { fields };
            members.iter().filter(|m| m.private).nth(index).map(|m| m.name.clone())
        });
        member.unwrap_or_else(|| format!("_{}{}", if method { "method" } else { "field" }, index + 1).into_bytes())
    };
    let objects = found
        .methods
        .iter()
        .filter(|(id, (class, _))| {
            let (fields, methods) = &found.classes[class];
            let member = |k: &[u8]| private(k).is_some() || fields.iter().chain(methods).any(|m| m.name == k);
            functions[**id].params.first().is_some_and(|&first| used_as_object(functions, **id, Expr::Local(first), &member))
        })
        .map(|(id, _)| *id)
        .collect::<HashSet<_>>();
    for (id, function) in functions.iter_mut().enumerate() {
        let mut at = Some(id);
        while at.is_some_and(|f| !found.methods.contains_key(&f)) {
            at = found.maker.get(&at.unwrap()).copied();
        }
        // a method's first parameter is `self` when it's used as one of the class's objects
        if let Some((_, name)) = found.methods.get(&id)
            && let Some(&first) = function.params.first()
        {
            if name.starts_with(b"__") || objects.contains(&id) {
                function.names[first as usize].get_or_insert_with(|| b"self".to_vec());
            }
            if function.names[first as usize].as_deref() == Some(b"self")
                && let Some(kind) = function.types.get_mut(first as usize)
            {
                *kind = crate::types::ANY;
            }
        }
        let inside = at.is_some();
        walk(&mut function.body, &mut |e| match e {
            Expr::Index(_, k) => {
                if let Expr::String(name) = &**k {
                    if let Some(key) = private(name) {
                        **k = Expr::String(name_of(id, key));
                    } else if inside && looks_private(name) {
                        **k = Expr::RuntimeKey(name.clone());
                    }
                }
            }
            Expr::MethodCall { method, .. } => {
                if let Some(key) = private(method) {
                    *method = name_of(id, key);
                }
            }
            _ => {}
        });
        globals(&mut function.body);
    }
}

// whether a function, or one made in it, looks up one of a class's members on `var`
fn used_as_object(functions: &[Function], id: usize, var: Expr, member: &dyn Fn(&[u8]) -> bool) -> bool {
    let mut used = false;
    let mut inner = Vec::new();
    walk(&mut functions[id].body.clone(), &mut |e| match e {
        Expr::Index(t, k) => used |= **t == var && matches!(&**k, Expr::String(k) if member(k)),
        Expr::MethodCall { object, method, .. } => used |= **object == var && member(method),
        Expr::Closure(c) => {
            let own = |capture: &Capture| match capture {
                Capture::Local(l) => var == Expr::Local(*l),
                Capture::Upvalue(u) => var == Expr::Upvalue(*u),
            };
            inner.extend(c.captures.iter().position(own).map(|slot| (c.proto, slot)));
        }
        _ => {}
    });
    used || inner.into_iter().any(|(f, slot)| used_as_object(functions, f, Expr::Upvalue(slot as u8), member))
}

fn number(body: &mut [Stmt], so_far: &mut [usize; 2]) {
    for stmt in body {
        if let Stmt::Class { shape, .. } = stmt {
            for (members, base, k) in [(&mut shape.fields, "_field", 0), (&mut shape.methods, "_method", 1)] {
                for member in members.iter_mut().filter(|m| m.private && m.name.starts_with(base.as_bytes())) {
                    so_far[k] += 1;
                    member.name = format!("{base}{}", so_far[k]).into_bytes();
                }
            }
        }
        for nested in stmt.bodies_mut() {
            number(nested, so_far);
        }
    }
}

fn classes(id: usize, body: &[Stmt], found: &mut Found) {
    for stmt in body {
        if let Stmt::Class { local, shape, values } = stmt {
            found.classes.insert((id, *local), (shape.fields.clone(), shape.methods.clone()));
            for (member, value) in shape.methods.iter().zip(&values[shape.extends as usize..]) {
                if let Expr::Closure(c) = value {
                    found.methods.insert(c.proto, ((id, *local), member.name.clone()));
                }
            }
        }
        for nested in stmt.bodies() {
            classes(id, nested, found);
        }
    }
}

// `class Name` without `local` makes the class and then sets the global (or the local) of that name
fn globals(body: &mut Vec<Stmt>) {
    for i in 0..body.len() {
        for nested in body[i].bodies_mut() {
            globals(nested);
        }
        let Stmt::Class { local, shape, .. } = &body[i] else { continue };
        let own = matches!(
            body.get(i + 1),
            Some(Stmt::Assign { targets, values }) if targets[..] == [Expr::Global(shape.name.clone())] && values[..] == [Expr::Local(*local)]
        );
        // (nothing else may read it: there'd be no local to read)
        let local = *local;
        let mut read = false;
        if own && shape.place == Place::New {
            for stmt in &mut body[i + 2..] {
                walk(std::slice::from_mut(stmt), &mut |e| match e {
                    Expr::Local(l) => read |= *l == local,
                    Expr::Closure(c) => read |= c.captures.contains(&Capture::Local(local)),
                    _ => {}
                });
            }
            if !read {
                let Stmt::Class { shape, .. } = &mut body[i] else { unreachable!() };
                shape.place = Place::Global;
                body[i + 1] = Stmt::Do(Vec::new());
            }
        }
    }
    body.retain(|s| !matches!(s, Stmt::Do(b) if b.is_empty()));
}

// every expression in the statements, outermost first
pub(crate) fn walk(body: &mut [Stmt], f: &mut dyn FnMut(&mut Expr)) {
    fn expr(e: &mut Expr, f: &mut dyn FnMut(&mut Expr)) {
        use crate::ast::Field;
        f(e);
        match e {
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
                args.iter_mut().for_each(|a| expr(a, f));
            }
            Expr::MethodCall { object, args, .. } => {
                expr(object, f);
                args.iter_mut().for_each(|a| expr(a, f));
            }
            Expr::Table(fields) => fields.iter_mut().for_each(|field| match field {
                Field::Positional(v) => expr(v, f),
                Field::Keyed(k, v) => {
                    expr(k, f);
                    expr(v, f);
                }
            }),
            _ => {}
        }
    }
    for stmt in body {
        match stmt {
            Stmt::Local { values, .. } | Stmt::Return(values) | Stmt::GenericFor { values, .. } | Stmt::Class { values, .. } => {
                values.iter_mut().for_each(|v| expr(v, f))
            }
            Stmt::LocalFunction { closure, .. } => f(&mut Expr::Closure(Box::new(closure.clone()))),
            Stmt::Assign { targets, values } => targets.iter_mut().chain(values).for_each(|v| expr(v, f)),
            Stmt::Call(e) | Stmt::If { cond: e, .. } | Stmt::While { cond: e, .. } | Stmt::Repeat { cond: e, .. } => expr(e, f),
            Stmt::NumericFor { from, to, step, .. } => {
                expr(from, f);
                expr(to, f);
                step.iter_mut().for_each(|s| expr(s, f));
            }
            Stmt::Break | Stmt::Continue | Stmt::Do(_) => {}
        }
        for nested in stmt.bodies_mut() {
            walk(nested, f);
        }
    }
}
