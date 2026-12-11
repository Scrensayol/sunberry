pub mod ast;
pub mod bytecode;
pub mod disasm;
pub mod inline;
mod lift;
mod liveness;
mod names;
mod normalize;
pub mod print;

use rayon::prelude::*;

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    Read(bytecode::ReadError),
    // bytecode the core can't turn into source yet (or ever); never a wrong guess
    Unsupported { proto: usize, pc: usize, what: String },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Read(e) => write!(f, "can't read bytecode: {e}"),
            Error::Unsupported { proto, pc, what } => write!(f, "unsupported in function {proto} at pc {pc}: {what}"),
        }
    }
}

impl From<bytecode::ReadError> for Error {
    fn from(e: bytecode::ReadError) -> Error {
        Error::Read(e)
    }
}

pub fn disassemble(data: &[u8], key: u8) -> Result<String, Error> {
    let mut chunk = bytecode::read(data, key)?;
    // for diagnostics: what the lifter sees once normalized (1: registers' gap closed, 2: sorted,
    // 3: jumps to jumps kept, 4: a short circuit's meeting point laid out first)
    if let Some(level) = std::env::var("SUNBERRY_NORMALIZE").ok().and_then(|l| l.parse::<u8>().ok()) {
        for p in &mut chunk.protos {
            normalize::normalize(p, level >= 2, level >= 3, level >= 4);
        }
    }
    Ok(disasm::disassemble(&chunk))
}

pub fn decompile(data: &[u8], key: u8) -> Result<String, Error> {
    decompile_named(data, key, None)
}

// `script`: the script's name, which the table a module returns is named after
pub fn decompile_named(data: &[u8], key: u8, script: Option<&str>) -> Result<String, Error> {
    let chunk = bytecode::read(data, key)?;
    // bytecode rewritten away from the compiler's shapes lifts once they're back (see normalize)
    let roblox = key != 1;
    decompile_chunk(&chunk, script, roblox).or_else(|e| {
        // (registers only closed up; then sorted and blocks laid out again, jumps to jumps
        // skipped; then kept; then both again, a short circuit's meeting point laid out first)
        let attempts = [(false, false, false), (true, false, false), (true, true, false), (true, false, true), (true, true, true)];
        for (i, &(sort_registers, keep_chains, merges_first)) in attempts.iter().enumerate() {
            // (code the compiler never writes can break the lifter's own expectations: a panic
            // in here is this fallback not working, not a crash)
            let attempt = std::panic::catch_unwind(|| {
                let mut normal = chunk.clone();
                let mut changed = false;
                for p in &mut normal.protos {
                    changed |= normalize::normalize(p, sort_registers, keep_chains, merges_first);
                }
                (changed, decompile_chunk(&normal, script, roblox))
            });
            let (changed, attempt) = attempt.unwrap_or_else(|_| (true, Err(Error::Unsupported { proto: 0, pc: 0, what: "normalized code panicked".into() })));
            match attempt {
                Ok(out) if changed => return Ok(out),
                // (for diagnostics: why the normalized code didn't lift either)
                Err(e2) if changed => {
                    if std::env::var_os("SUNBERRY_TRACE_NORMALIZE").is_some() {
                        eprintln!("normalized ({sort_registers}): {e2}");
                    }
                    if i == 2 && std::env::var_os("SUNBERRY_REPORT_NORMALIZED").is_some() {
                        return Err(e2);
                    }
                }
                _ => {}
            }
        }
        // (last, each function as the first of these that lifts it on its own: the tries can
        // each stumble on a different function, and normalizing one changes no other)
        let mixed = std::panic::catch_unwind(|| {
            let mut variants = vec![chunk.clone()];
            for &(sort_registers, keep_chains, merges_first) in &attempts {
                let mut normal = chunk.clone();
                for p in &mut normal.protos {
                    normalize::normalize(p, sort_registers, keep_chains, merges_first);
                }
                variants.push(normal);
            }
            let mut mixed = chunk.clone();
            for id in 0..chunk.protos.len() {
                if let Some(v) = variants.iter().find(|v| lift::lift(v, id, None).is_ok()) {
                    mixed.protos[id] = v.protos[id].clone();
                }
            }
            decompile_chunk(&mixed, script, roblox)
        });
        if let Ok(Ok(out)) = mixed {
            return Ok(out);
        }
        Err(e)
    })
}

fn decompile_chunk(chunk: &bytecode::Chunk, script: Option<&str>, roblox: bool) -> Result<String, Error> {
    // functions lift independently; names are only chosen while printing, top-down
    // the first failing function by id, so errors don't depend on thread timing
    // a function that fails on its own can still lift once its inlined copies are calls again
    let lifted = (0..chunk.protos.len()).into_par_iter().map(|id| lift::lift(chunk, id, None)).collect::<Vec<_>>();
    let mut functions = deinline(chunk, lifted)?;
    for function in &mut functions {
        name_called_closures(&mut function.body, &mut function.names);
        tidy(&mut function.body);
    }
    // inlined closures nested a few deep would print as hundreds of megabytes of source
    if names::printed_statements(&functions, chunk.main) > 1_000_000 {
        return Err(Error::Unsupported { proto: chunk.main, pc: 0, what: "inlined closures that would print as more than a million statements".into() });
    }
    let protos = chunk.protos.iter().map(|p| p.debug_name.clone()).collect::<Vec<_>>();
    names::infer(&mut functions, &protos, chunk.main, script);
    // with debug info, a function without a name was anonymous in the source, and the forms
    // that would give it one (`local function f`, `function t.f`, `{f = function}`) change what
    // debug.info(f, "n") says
    let anonymous = chunk.protos.iter().map(|p| p.lines.is_some() && p.debug_name.is_none()).collect::<Vec<_>>();
    Ok(print::print_chunk(&functions, chunk.main, roblox, &anonymous))
}

// a second lift of every function with inlined copies in it, which turns those back into
// calls where they match the function exactly; any function that fails keeps its first lift.
// A function that only lifts the second time (its inlined copies were what stopped it) tells
// what it creates and where only then, so the second lifts run again with that known.
fn deinline(chunk: &bytecode::Chunk, lifted: Vec<Result<lift::Lifted, Error>>) -> Result<Vec<ast::Function>, Error> {
    if std::env::var_os("SUNBERRY_NO_DEINLINE").is_some() {
        return lifted.into_iter().map(|l| l.map(|l| l.function)).collect();
    }
    let n = chunk.protos.len();
    let created = created(chunk);
    let mut errors = Vec::new();
    let (mut functions, mut raw): (Vec<_>, Vec<_>) = lifted
        .into_iter()
        .enumerate()
        .map(|(id, l)| match l {
            Ok(l) => {
                let raw = inline::Raw { ok: true, params: l.function.params.clone(), is_vararg: l.function.is_vararg, flags: flags(&l.function), body: l.raw };
                (l.function, raw)
            }
            Err(e) => {
                // a function nothing creates is never printed, so it can't refuse the script
                if created[id] {
                    errors.push((id, e));
                }
                let proto = &chunk.protos[id];
                let empty = ast::Function { params: Vec::new(), is_vararg: proto.is_vararg, body: Vec::new(), names: Vec::new(), param_types: Vec::new() };
                (empty, inline::Raw { ok: false, params: Vec::new(), is_vararg: proto.is_vararg, body: Vec::new(), flags: Vec::new() })
            }
        })
        .unzip();
    let first = functions.clone();
    let first_failed = errors.iter().map(|(id, _)| *id).collect::<Vec<_>>();
    // the first failure by id that the second lift doesn't make up for
    let first_error = |ok: &dyn Fn(usize) -> bool| errors.iter().find(|(id, _)| !ok(*id)).map(|(_, e)| e.clone());
    let mut second: Vec<Option<lift::Lifted>>;
    let mut ctx;
    let mut round = 0;
    loop {
        ctx = inline::context(chunk, raw.clone(), &functions);
        if let Some(e) = first_error(&|id| !ctx.runs[id].is_empty()) {
            return Err(e);
        }
        second = (0..n)
            .into_par_iter()
            .map(|id| if ctx.runs[id].is_empty() { None } else { lift::lift(chunk, id, Some(&ctx)).ok() })
            .collect();
        round += 1;
        let fixed = first_failed.iter().copied().filter(|&id| !raw[id].ok && second[id].is_some()).collect::<Vec<_>>();
        if fixed.is_empty() || round == 4 {
            break;
        }
        for id in fixed {
            let l = second[id].as_ref().unwrap();
            functions[id] = l.function.clone();
            raw[id] = inline::Raw { ok: true, params: l.function.params.clone(), is_vararg: l.function.is_vararg, flags: flags(&l.function), body: l.raw.clone() };
        }
    }
    if let Some(e) = first_error(&|id| second[id].is_some()) {
        return Err(e);
    }
    let extra = second.iter().map(|l| l.as_ref().map(|l| l.extra.clone()).unwrap_or_default()).collect::<Vec<_>>();
    let mut out = second
        .into_iter()
        .zip(&first)
        .map(|(l, first)| l.map_or_else(|| first.clone(), |l| l.function))
        .collect::<Vec<_>>();
    let ok = inline::add_captures(chunk, &ctx, &mut out, &extra);
    if let Some(e) = first_error(&|id| ok[id]) {
        return Err(e);
    }
    for (id, ok) in ok.into_iter().enumerate() {
        if !ok {
            out[id] = first[id].clone();
        }
    }
    Ok(out)
}

// The functions main can reach through closure instructions. Luau keeps a function it inlined
// everywhere (an immediately called `(function() ... end)()` at -O2) in the chunk with nothing
// left that creates it.
pub(crate) fn created(chunk: &bytecode::Chunk) -> Vec<bool> {
    use bytecode::{Constant, Op};
    let mut created = vec![false; chunk.protos.len()];
    let mut work = vec![chunk.main];
    while let Some(id) = work.pop() {
        let Some(proto) = chunk.protos.get(id).filter(|_| !std::mem::replace(&mut created[id], true)) else { continue };
        for insn in proto.insns() {
            let child = match insn.op {
                Op::NEWCLOSURE => proto.children.get(insn.d() as usize).copied(),
                Op::DUPCLOSURE => match proto.constants.get(insn.d() as usize) {
                    Some(Constant::Closure(child)) => Some(*child as usize),
                    _ => None,
                },
                _ => None,
            };
            work.extend(child);
        }
    }
    created
}

// A closure called right away is a local function the compiler didn't inline: it inlines
// `(function() ... end)()` at -O2 more readily, and inlined code reads a local operand after a
// call that changes it, where the call itself read it before. So it's declared as a local
// just before the statement that calls it (making a closure has no effects of its own).
// (not out of a loop's condition, which runs again)
fn name_called_closures(body: &mut Vec<ast::Stmt>, names: &mut Vec<Option<Vec<u8>>>) {
    use ast::{Expr, Field, Stmt};
    fn take(e: &mut Expr, names: &mut Vec<Option<Vec<u8>>>, found: &mut Vec<(u32, Expr)>) {
        match e {
            Expr::Call { func, args, .. } => {
                if matches!(**func, Expr::Closure(_)) {
                    let local = names.len() as u32;
                    names.push(None);
                    found.push((local, std::mem::replace(&mut **func, Expr::Local(local))));
                } else {
                    take(func, names, found);
                }
                args.iter_mut().for_each(|a| take(a, names, found));
            }
            Expr::MethodCall { object, args, .. } => {
                take(object, names, found);
                args.iter_mut().for_each(|a| take(a, names, found));
            }
            Expr::Index(a, b) | Expr::Binary(_, a, b) => {
                take(a, names, found);
                take(b, names, found);
            }
            Expr::Unary(_, a) => take(a, names, found),
            Expr::IfElse(a, b, c) => {
                take(a, names, found);
                take(b, names, found);
                take(c, names, found);
            }
            Expr::Table(fields) => fields.iter_mut().for_each(|f| match f {
                Field::Positional(v) => take(v, names, found),
                Field::Keyed(k, v) => {
                    take(k, names, found);
                    take(v, names, found);
                }
            }),
            _ => {}
        }
    }
    let mut i = 0;
    while i < body.len() {
        for nested in body[i].bodies_mut() {
            name_called_closures(nested, names);
        }
        let mut found = Vec::new();
        match &mut body[i] {
            Stmt::Call(e) | Stmt::If { cond: e, .. } => take(e, names, &mut found),
            Stmt::Local { values, .. } | Stmt::Return(values) | Stmt::GenericFor { values, .. } => values.iter_mut().for_each(|v| take(v, names, &mut found)),
            Stmt::Assign { targets, values } => targets.iter_mut().chain(values.iter_mut()).for_each(|v| take(v, names, &mut found)),
            Stmt::NumericFor { from, to, step, .. } => {
                take(from, names, &mut found);
                take(to, names, &mut found);
                step.iter_mut().for_each(|s| take(s, names, &mut found));
            }
            _ => {}
        }
        let n = found.len();
        for (k, (local, closure)) in found.into_iter().enumerate() {
            body.insert(i + k, Stmt::Local { locals: vec![local], values: vec![closure] });
        }
        i += n + 1;
    }
}

fn flags(function: &ast::Function) -> Vec<bool> {
    function.params.iter().enumerate().map(|(i, _)| function.param_types.get(i).is_some_and(|t| t.as_deref() == Some("boolean"))).collect()
}

// Junk some scripts carry to slow decompilers down (`if v or v or v ... then end`, hundreds of
// times over): in a condition only truthiness counts, so `x or false` is x and an operand
// read twice in a row is read once; an `if` that reads nothing that can run code and does
// nothing either way is no code at all.
fn tidy(body: &mut Vec<ast::Stmt>) {
    use ast::Stmt;
    for stmt in body.iter_mut() {
        for nested in stmt.bodies_mut() {
            tidy(nested);
        }
        match stmt {
            Stmt::If { cond, .. } | Stmt::While { cond, .. } | Stmt::Repeat { cond, .. } => *cond = tidy_condition(cond.clone()),
            _ => {}
        }
    }
    body.retain(|stmt| !matches!(stmt, Stmt::If { cond, then_body, else_body } if then_body.is_empty() && else_body.is_empty() && inert(cond)));
}

fn tidy_condition(e: ast::Expr) -> ast::Expr {
    use ast::{BinOp, Expr};
    match e {
        Expr::Binary(op @ (BinOp::And | BinOp::Or), a, b) => {
            let (a, b) = (tidy_condition(*a), tidy_condition(*b));
            match (op, a, b) {
                (BinOp::Or, x, Expr::Bool(false)) | (BinOp::Or, Expr::Bool(false), x) | (BinOp::And, x, Expr::Bool(true)) => x,
                // `x and x` / `x or x`, also at the end of a longer chain
                (op, a, b) if inert(&b) && (a == b || matches!(&a, Expr::Binary(o, _, last) if *o == op && **last == b)) => a,
                (op, a, b) => Expr::Binary(op, Box::new(a), Box::new(b)),
            }
        }
        Expr::Unary(ast::UnOp::Not, inner) => Expr::Unary(ast::UnOp::Not, Box::new(tidy_condition(*inner))),
        e => e,
    }
}

// reading it can't run code: no metamethod, no environment lookup
fn inert(e: &ast::Expr) -> bool {
    use ast::Expr;
    match e {
        Expr::Local(_) | Expr::Upvalue(_) | Expr::Nil | Expr::Bool(_) | Expr::Number(_) | Expr::String(_) => true,
        Expr::Unary(ast::UnOp::Not, a) => inert(a),
        Expr::Binary(ast::BinOp::And | ast::BinOp::Or, a, b) => inert(a) && inert(b),
        _ => false,
    }
}

// for diagnostics: whether each function lifts on its own
pub fn lift_each(data: &[u8], key: u8) -> Result<Vec<Result<(), Error>>, Error> {
    let chunk = bytecode::read(data, key)?;
    Ok((0..chunk.protos.len()).into_par_iter().map(|id| lift::lift(&chunk, id, None).map(|_| ())).collect())
}
