mod about;
pub mod ast;
pub mod bytecode;
mod class;
mod clues;
mod classes;
pub mod disasm;
mod flat;
mod guess;
mod simplify;
mod structure;
mod types;
mod unroll;
mod hints;
pub mod inline;
mod known;
mod lift;
mod liveness;
mod map;
mod names;
mod normalize;
pub mod print;
mod proven;
mod shape;
mod validate;
mod webs;

pub use print::{Casing, Style};

use rayon::prelude::*;

use std::fmt;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    Read(bytecode::ReadError),
    // bytecode Luau couldn't run either
    Invalid { proto: usize, pc: usize, what: String },
    // bytecode the core can't turn into source yet (or ever); never a wrong guess
    Unsupported { proto: usize, pc: usize, what: String },
    // source of hundreds of megabytes: Luau pasted closures into closures, and each level doubles
    // what there is to write out. The old core runs out of memory on these
    TooLong,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Read(e) => write!(f, "can't read bytecode: {e}"),
            Error::Invalid { proto, pc, what } => write!(f, "broken bytecode in function {proto} at pc {pc}: {what}"),
            Error::Unsupported { proto, pc, what } => write!(f, "unsupported in function {proto} at pc {pc}: {what}"),
            Error::TooLong => write!(f, "too long: with every function Luau pasted into another written out, this script would be more than a million statements"),
        }
    }
}

impl Error {
    // there is no right source for it, from this core or any other (or none short enough to use)
    pub fn is_broken(&self) -> bool {
        !matches!(self, Error::Unsupported { .. })
    }
}

impl From<bytecode::ReadError> for Error {
    fn from(e: bytecode::ReadError) -> Error {
        Error::Read(e)
    }
}

pub fn disassemble(data: &[u8], key: u8) -> Result<String, Error> {
    let mut chunk = bytecode::read(data, key)?;
    if std::env::var_os("SUNBERRY_NORMALIZE").is_some() && chunk.protos.iter().any(bytecode::Proto::debug_info_lies) {
        chunk.protos.iter_mut().for_each(bytecode::Proto::strip_debug_info);
    }
    // for diagnostics: the code once its hints agree with what the VM does
    if std::env::var_os("SUNBERRY_SETTLE").is_some() {
        let doubt = chunk.protos.iter().any(hints::imports_disagree);
        let env = hints::touches_environment(&chunk.protos);
        for (id, p) in chunk.protos.iter_mut().enumerate() {
            if hints::settle_captures(p) | hints::settle(p, doubt, env).unwrap_or(false) {
                eprintln!("settled function {id}");
            }
        }
    }
    // for diagnostics: what the lifter sees once normalized (1: registers' gap closed, 2: sorted,
    // 3: jumps to jumps kept, 4: a short circuit's meeting point laid out first)
    if let Some(level) = std::env::var("SUNBERRY_NORMALIZE").ok().and_then(|l| l.parse::<u8>().ok()) {
        for p in &mut chunk.protos {
            normalize::normalize(p, SHAPES[usize::from(level.clamp(1, 24)) - 1]);
        }
    }
    Ok(disasm::disassemble(&chunk))
}

// the key its instructions are encoded with, from the bytecode itself
pub fn key_of(data: &[u8]) -> Option<u8> {
    bytecode::key_of(data)
}

// whether it's bytecode Luau could run
pub fn check(data: &[u8], key: u8) -> Result<(), Error> {
    validate::validate(&bytecode::read(data, key)?)
}

pub fn decompile(data: &[u8], key: u8) -> Result<String, Error> {
    decompile_named(data, key, None)
}

pub fn decompile_named(data: &[u8], key: u8, script: Option<&str>) -> Result<String, Error> {
    decompile_with(data, key, Naming { script, ..Default::default() })
}

// Where names come from besides the bytecode. The names a first decompile gave can be swapped for
// others in a second one: only local variables take them, and none can end up meaning another
#[derive(Clone, Copy, Default)]
pub struct Naming<'a> {
    // the script's name, which the table a module returns is named after
    pub script: Option<&'a str>,
    // a local's name as printed without this, and what to call it
    pub renames: Option<&'a std::collections::HashMap<String, String>>,
    pub style: Style,
}

pub fn decompile_with(data: &[u8], key: u8, script: Naming) -> Result<String, Error> {
    let mut chunk = bytecode::read(data, key)?;
    chunk.want_lines = script.style.line_comments;
    validate::validate(&chunk)?;
    if chunk.protos.iter().any(bytecode::Proto::debug_info_lies) {
        chunk.protos.iter_mut().for_each(bytecode::Proto::strip_debug_info);
    }
    let doubt = chunk.protos.iter().any(hints::imports_disagree);
    let env = hints::touches_environment(&chunk.protos);
    let rewritten = rewritten(&chunk);
    for (id, p) in chunk.protos.iter_mut().enumerate() {
        if !rewritten {
            hints::settle_captures(p);
        }
        hints::settle(p, doubt, env).map_err(|(pc, what)| Error::Unsupported { proto: id, pc, what: what.into() })?;
    }
    let roblox = key != 1;
    // (Vector3 has no fourth number to write)
    let fourth = |c: &bytecode::Constant| matches!(c, bytecode::Constant::Vector(v) if v[3] != 0.0);
    if let Some(id) = chunk.protos.iter().position(|p| roblox && p.constants.iter().any(fourth)) {
        return Err(Error::Unsupported { proto: id, pc: 0, what: "a vector with a fourth number".into() });
    }
    decompile_shapes(&chunk, script, roblox).or_else(|e| {
        let mut copied = chunk.clone();
        let mut changed = false;
        for p in &mut copied.protos {
            changed |= hints::copy_captures(p);
        }
        if !changed {
            return Err(e);
        }
        // (this isn't code the compiler writes either, so see below about panics)
        match std::panic::catch_unwind(|| decompile_shapes(&copied, script, roblox)) {
            Ok(Ok(out)) => Ok(out),
            _ => Err(e),
        }
    })
}

// The ways to put rewritten code back into the compiler's shape, in the order they're tried:
// registers only closed up; then sorted and blocks laid out again, jumps to jumps skipped; then
// kept; then both again, a short circuit's meeting point laid out first; then `true` and `false`
// that skip each other as statements rather than a comparison's value. And all of that again
// with more of the control flow undone, for functions none of those lift. Last, blocks nested by
// what contains what, whatever order they came in
const SHAPES: [normalize::Shape; 24] = {
    use simplify::Level;
    let mut out = [normalize::Shape { sort_registers: false, keep_chains: false, merges_first: false, fuse_skips: true, nested: false, undo: Level::Tests }; 24];
    let mut i = 0;
    while i < 18 {
        out[i].sort_registers = i % 6 > 0;
        out[i].keep_chains = i % 6 == 2 || i % 6 == 4;
        out[i].merges_first = i % 6 == 3 || i % 6 == 4;
        out[i].fuse_skips = i % 6 != 5;
        out[i].undo = [Level::Tests, Level::Returns, Level::Copies][i / 6];
        i += 1;
    }
    while i < 24 {
        out[i].sort_registers = true;
        out[i].nested = true;
        out[i].fuse_skips = i % 2 == 0;
        out[i].undo = [Level::Tests, Level::Returns, Level::Copies][(i - 18) / 2];
        i += 1;
    }
    out
};

// Whether something moved the code around after it was compiled. The compiler never writes a NOP, and
// only goes back with a JUMPBACK or the end of a for loop (nothing else does in 21,149 real scripts)
pub(crate) fn rewritten(chunk: &bytecode::Chunk) -> bool {
    use bytecode::Op::*;
    let sign = |i: &bytecode::Insn| {
        let back = || i.target().map(|t| t <= i.pc);
        match i.op {
            NOP => true,
            JUMPBACK => back() == Some(false),
            // (a jump too long for one instruction)
            JUMPX | FORNPREP | FORNLOOP | FORGLOOP | FORGPREP | FORGPREP_INEXT | FORGPREP_NEXT => false,
            _ => back() == Some(true),
        }
    };
    chunk.protos.iter().any(|p| p.insns().iter().any(sign))
}

// The chunk with the functions that test things already known untangled, each laid out the first way
// that lifts; None if there are none
fn settled(chunk: &bytecode::Chunk) -> Option<bytecode::Chunk> {
    std::panic::catch_unwind(|| {
        // (only O0 looks library functions up by name every time)
        let optimized = chunk.protos.iter().any(|p| p.insns().iter().any(|i| i.op == bytecode::Op::GETIMPORT));
        let up = if optimized { vec![Vec::new(); chunk.protos.len()] } else { known::upvalues(chunk) };
        let untangled = chunk.protos.par_iter().zip(&up).map(|(p, up)| normalize::untangle(p, up, optimized)).collect::<Vec<_>>();
        if untangled.iter().all(Option::is_none) {
            return None;
        }
        let mut out = chunk.clone();
        out.laid_out = true;
        for (id, ns) in untangled.into_iter().enumerate() {
            let Some(ns) = ns else { continue };
            let fits = SHAPES.iter().find_map(|&shape| {
                let mut tried = chunk.clone();
                (normalize::lay_out(&mut tried.protos[id], ns.clone(), shape) && lift::lift(&tried, id, None).is_ok()).then(|| tried.protos[id].clone())
            });
            if let Some(p) = fits {
                out.protos[id] = p;
            }
        }
        Some(out)
    })
    .ok()
    .flatten()
}

// bytecode rewritten away from the compiler's shapes lifts once they're back (see normalize)
fn decompile_shapes(chunk: &bytecode::Chunk, script: Naming, roblox: bool) -> Result<String, Error> {
    // (rewritten code goes back into shape before anything is tried)
    let rewritten = rewritten(chunk);
    if !rewritten
        && let Some(settled) = settled(chunk)
        && let Ok(Ok(out)) = std::panic::catch_unwind(|| decompile_chunk(&settled, script, roblox))
    {
        return Ok(out);
    }
    let plain = if rewritten { Err(Error::Unsupported { proto: 0, pc: 0, what: "rewritten code".into() }) } else { decompile_chunk(chunk, script, roblox) };
    plain.or_else(|mut e| {
        // (junk no compiler writes can trip this up: then it's just not something to undo)
        let Ok(cleaned) = std::panic::catch_unwind(|| chunk.protos.par_iter().map(normalize::clean).collect::<Vec<_>>()) else { return Err(e) };
        // with what's already known followed through, where that changes anything; what's left can
        // also be harder to lay out, so the rest is tried without
        let settled = std::panic::catch_unwind(|| chunk.protos.par_iter().zip(&cleaned).map(|(p, ns)| normalize::clean_further(p, ns)).collect::<Vec<_>>());
        let settled = settled.ok().filter(|s| s.iter().any(Option::is_some));
        let further = settled.as_ref().map(|s| s.iter().zip(&cleaned).map(|(s, c)| s.as_ref().unwrap_or(c).clone()).collect::<Vec<_>>());
        let ways = further.iter().chain([&cleaned]).flat_map(|c| SHAPES[..6].iter().map(move |s| (c, s)));
        for (i, (cleaned, &shape)) in ways.enumerate() {
            // (code the compiler never writes can break the lifter's own expectations: a panic
            // in here is this fallback not working, not a crash)
            let attempt = std::panic::catch_unwind(|| {
                let mut normal = chunk.clone();
                normal.retry = !rewritten || i > 0;
                normal.laid_out = true;
                let mut changed = false;
                for (p, ns) in normal.protos.iter_mut().zip(cleaned) {
                    changed |= normalize::lay_out(p, ns.clone(), shape);
                    if rewritten {
                        hints::settle_shared(p);
                        hints::settle_captures(p);
                    }
                }
                (changed, decompile_chunk(&normal, script, roblox))
            });
            let (changed, attempt) = attempt.unwrap_or_else(|_| (true, Err(Error::Unsupported { proto: 0, pc: 0, what: "normalized code panicked".into() })));
            match attempt {
                Ok(out) if changed => return Ok(out),
                // (for diagnostics: why the normalized code didn't lift either)
                Err(e2) if changed => {
                    if std::env::var_os("SUNBERRY_TRACE_NORMALIZE").is_some() {
                        eprintln!("normalized ({}): {e2}", i + 1);
                    }
                    if i == 2 && std::env::var_os("SUNBERRY_REPORT_NORMALIZED").is_some() {
                        return Err(e2);
                    }
                    if rewritten && i == 0 {
                        e = e2;
                    }
                }
                _ => {}
            }
        }
        // (last, each function as the first of these that lifts it on its own: the tries can
        // each stumble on a different function, and normalizing one changes no other)
        let mixed = std::panic::catch_unwind(|| {
            let mut chunk = chunk.clone();
            chunk.retry = true;
            chunk.laid_out = true;
            let mut variants = vec![chunk.clone()];
            let ways = further.iter().chain([&cleaned]).flat_map(|c| SHAPES.iter().map(move |s| (c, s))).collect::<Vec<_>>();
            let functions = (0..chunk.protos.len())
                .into_par_iter()
                .map(|id| {
                    let laid = ways
                        .par_iter()
                        .map(|&(cleaned, &shape)| {
                            let mut p = chunk.protos[id].clone();
                            normalize::lay_out(&mut p, cleaned[id].clone(), shape);
                            p
                        })
                        .collect::<Vec<_>>();
                    if !rewritten {
                        return laid;
                    }
                    // (many of them come out the same, and then so does what's left to do)
                    let mut settled = Vec::<bytecode::Proto>::with_capacity(laid.len());
                    for (i, p) in laid.iter().enumerate() {
                        let p = laid[..i].iter().position(|q| q == p).map(|j| settled[j].clone()).unwrap_or_else(|| {
                            let mut p = p.clone();
                            hints::settle_shared(&mut p);
                            hints::settle_captures(&mut p);
                            p
                        });
                        settled.push(p);
                    }
                    settled
                })
                .collect::<Vec<_>>();
            variants.resize(ways.len() + 1, chunk.clone());
            for (id, ways) in functions.into_iter().enumerate() {
                ways.into_iter().enumerate().for_each(|(i, p)| variants[i + 1].protos[id] = p);
            }
            let trace = std::env::var_os("SUNBERRY_TRACE_NORMALIZE").is_some();
            let found = (0..chunk.protos.len())
                .into_par_iter()
                .map(|id| {
                    (0..variants.len()).find(|&i| {
                        // (many of them come out the same)
                        let same = (0..i).any(|j| variants[j].protos[id].code == variants[i].protos[id].code);
                        let lifted = if same { None } else { Some(lift::lift(&variants[i], id, None)) };
                        if trace && let Some(Err(e)) = &lifted {
                            eprintln!("lost {id} shape {i}: {e}");
                        }
                        matches!(lifted, Some(Ok(_)))
                    })
                })
                .collect::<Vec<_>>();
            let lost = found.iter().map(Option::is_none).collect::<Vec<_>>();
            let mut mixed = chunk.clone();
            for (id, i) in found.into_iter().enumerate() {
                if let Some(i) = i {
                    mixed.protos[id] = variants[i].protos[id].clone();
                }
            }
            decompile_chunk(&mixed, script, roblox).or_else(|_| decompile_flat(&mixed, script, roblox, lost))
        });
        match mixed {
            Ok(Ok(out)) => return Ok(out),
            Ok(Err(e2)) if std::env::var_os("SUNBERRY_TRACE_NORMALIZE").is_some() => eprintln!("as numbered steps: {e2}"),
            _ => {}
        }
        Err(e)
    })
}

// The functions nothing could lift written as numbered steps (see flat), the rest as they lift
fn decompile_flat(chunk: &bytecode::Chunk, script: Naming, roblox: bool, lost: Vec<bool>) -> Result<String, Error> {
    let created = created(chunk);
    let mut cells = flat::cells(chunk, lost);
    let functions = loop {
        let functions = (0..chunk.protos.len())
            .into_par_iter()
            .map(|id| {
                if !created[id] {
                    return Ok(ast::Function { params: Vec::new(), is_vararg: false, body: Vec::new(), names: Vec::new(), regs: Vec::new(), types: Vec::new(), upvalue_types: Vec::new(), beside: Vec::new(), by_value: Vec::new() });
                }
                if cells.flat[id] {
                    return flat::lift(chunk, id, &cells);
                }
                lift::lift(chunk, id, None).map(|l| {
                    let mut f = lift::keep(chunk, id, None, &l).unwrap_or(l.function);
                    flat::use_cells(&mut f.body, &cells.upvalues[id]);
                    f
                })
            })
            .collect::<Vec<_>>();
        // (one that only lifted along with the others' inlined copies)
        let more = (0..functions.len()).filter(|&id| functions[id].is_err() && !cells.flat[id]).collect::<Vec<_>>();
        if more.is_empty() {
            break functions.into_iter().collect::<Result<Vec<_>, _>>()?;
        }
        let mut flat = cells.flat;
        for id in more {
            flat[id] = true;
        }
        cells = flat::cells(chunk, flat);
    };
    let count = cells.flat.iter().zip(&created).filter(|(f, c)| **f && **c).count();
    let note = format!(
        "-- {count} of the {} functions here have control flow that doesn't fit ifs and loops, and run as numbered steps\n",
        created.iter().filter(|c| **c).count()
    );
    Ok(note + &finish(chunk, functions, script, roblox)?)
}

fn decompile_chunk(chunk: &bytecode::Chunk, script: Naming, roblox: bool) -> Result<String, Error> {
    // functions lift independently; names are only chosen while printing, top-down
    // the first failing function by id, so errors don't depend on thread timing
    // a function that fails on its own can still lift once its inlined copies are calls again
    let lifted = (0..chunk.protos.len()).into_par_iter().map(|id| lift::lift(chunk, id, None)).collect::<Vec<_>>();
    let functions = deinline(chunk, lifted)?;
    finish(chunk, functions, script, roblox)
}

fn finish(chunk: &bytecode::Chunk, mut functions: Vec<ast::Function>, script: Naming, roblox: bool) -> Result<String, Error> {
    class::resolve(&mut functions);
    let rewritten = chunk.retry || rewritten(chunk);
    let ranges = chunk.ranges.get_or_init(|| unroll::ranges(chunk));
    let optimized = shape::never_spreads(&mut functions);
    for (id, function) in functions.iter_mut().enumerate() {
        webs::split(function, rewritten);
        shape::shape(function, script.style.compound, rewritten);
        let names = &mut function.names;
        name_called_closures(&mut function.body, &mut || {
            names.push(None);
            names.len() as u32 - 1
        });
        tidy(&mut function.body);
        unroll::reroll(function, unroll::evidence(chunk, id, ranges, optimized));
        webs::join_declared(function);
    }
    shape::unwrap(&mut functions);
    // inlined closures nested a few deep would print as hundreds of megabytes of source
    if names::printed_statements(&functions, chunk.main) > 1_000_000 {
        return Err(Error::TooLong);
    }
    let protos = chunk.protos.iter().map(|p| p.debug_name.clone()).collect::<Vec<_>>();
    let known = functions.iter().map(|f| f.names.iter().map(Option::is_some).collect::<Vec<_>>()).collect::<Vec<_>>();
    if std::env::var_os("SUNBERRY_LEARN").is_some() {
        clues::learn(&functions, &protos, chunk.main, script.script);
        return Ok(String::new());
    }
    names::infer(&mut functions, &protos, chunk.main, script.script);
    let guessed = if script.style.guess_names { guess::guess(&mut functions, &known, &protos, chunk.main) } else { vec![Vec::new(); functions.len()] };
    restyle_names(&mut functions, &known, &protos, script.style);
    // with debug info, a function without a name was anonymous in the source, and the forms
    // that would give it one (`local function f`, `function t.f`, `{f = function}`) change what
    // debug.info(f, "n") says
    let anonymous = chunk.protos.iter().map(|p| (p.lines.is_some() || p.stripped) && p.debug_name.is_none()).collect::<Vec<_>>();
    let about = chunk.protos.iter().map(|p| about::Proto {
        line: if p.stripped { 0 } else { p.line_defined },
        name: p.debug_name.as_ref().map(|n| String::from_utf8_lossy(n).into_owned()),
        upvalues: p.num_upvalues.into(),
        children: p.children.clone(),
    });
    let about = about.collect::<Vec<_>>();
    functions.iter_mut().for_each(types::settle);
    functions.iter_mut().for_each(shape::pair);
    // (whether it's Roblox's code: its bytecode, or a global only Roblox has)
    let objects = functions.iter().enumerate().flat_map(|(id, f)| types::objects(f).map(move |l| (id, l))).collect::<map::HashSet<_>>();
    let classes = Some(objects).filter(|o| script.style.types && !o.is_empty()).map(|objects| {
        let facts = about::facts(&functions, chunk.main);
        if roblox || facts.roblox { classes::types(&facts, &objects, &|id| functions[id].params.clone()) } else { Default::default() }
    });
    let classes = classes.unwrap_or_default();
    let named = |(id, f): (usize, &ast::Function)| {
        let name = |(l, &t): (usize, &u8)| {
            if let Some(class) = classes.get(&(id, l as u32)) {
                return Some(if t & 0x80 != 0 { format!("{class}?") } else { class.to_string() });
            }
            let loose = script.style.loose_types && f.params.contains(&(l as u32));
            if loose { types::loose_name(t, &chunk.userdata_types, roblox) } else { types::name(t, &chunk.userdata_types, roblox) }
        };
        f.types.iter().enumerate().map(name).collect::<Vec<_>>()
    };
    let mut types = functions.iter().enumerate().map(named).collect::<Vec<_>>();
    if script.style.types && script.style.proven_types {
        prove(&functions, chunk.main, roblox, script.style.loose_types, &mut types);
    }
    Ok(print::print_chunk(&functions, chunk.main, roblox, &anonymous, &about, &types, &known, &guessed, script.style, script.renames))
}

// Types for the parameters that have none, where what's done with them leaves one
fn prove(functions: &[ast::Function], main: usize, roblox: bool, loose: bool, types: &mut [Vec<Option<String>>]) {
    let facts = about::facts(functions, main);
    let itself = |f: &ast::Function, p: u32| f.names[p as usize].as_deref() == Some(b"self");
    let asked = functions.iter().enumerate().flat_map(|(id, f)| f.params.iter().filter(move |&&p| f.types.get(p as usize).is_none_or(|&t| t == types::ANY) && !itself(f, p)).map(move |&p| (id, p))).collect::<map::HashSet<_>>();
    let classes = if roblox || facts.roblox { classes::proven(&facts, &asked, &|id| functions[id].params.clone()) } else { Default::default() };
    for var in asked {
        let sign = facts.signs.of(var);
        let (name, nil) = match (sign, classes.get(&var)) {
            // (it's used as both)
            (Some(_), Some(_)) => continue,
            (Some((kind, nil)), None) => (match kind {
                proven::Kind::Number => "number",
                proven::Kind::String => "string",
                proven::Kind::Boolean => "boolean",
                proven::Kind::Table if loose => "{ [any]: any }",
                proven::Kind::Function if loose => if nil { "((...any) -> ...any)" } else { "(...any) -> ...any" },
                _ => continue,
            }, nil),
            (None, Some(class)) if !facts.signs.changes(var) && !facts.signs.kinds.contains_key(&var) => (*class, facts.signs.nil.contains(&var)),
            _ => continue,
        };
        // (a boolean is asked whether it's true)
        let nil = nil && (sign.is_none_or(|s| s.0 != proven::Kind::Boolean) || facts.signs.nil_itself.contains(&var));
        let list = &mut types[var.0];
        list.resize(list.len().max(var.1 as usize + 1), None);
        list[var.1 as usize] = Some(format!("{name}{}", if nil { "?" } else { "" }));
    }
    if std::env::var_os("SUNBERRY_PROVEN").is_some() {
        for (id, f) in functions.iter().enumerate() {
            for (i, &p) in f.params.iter().enumerate() {
                eprintln!("PROVEN {id} {i} {}", types[id].get(p as usize).cloned().flatten().unwrap_or("-".into()));
            }
        }
    }
}

// Guessed names in the casing that's wanted, or left out. A function's own name stays: the bytecode
// has it, and debug.info tells
fn restyle_names(functions: &mut [ast::Function], known: &[Vec<bool>], protos: &[Option<Vec<u8>>], style: Style) {
    if style.guess_names && style.casing == Casing::AsFound {
        return;
    }
    let own = protos.iter().flatten().map(|n| &n[..]).collect::<std::collections::HashSet<_>>();
    for (function, known) in functions.iter_mut().zip(known) {
        for (name, &known) in function.names.iter_mut().zip(known) {
            let Some(guess) = name.as_deref().filter(|n| !known && *n != b"self" && !own.contains(n)) else { continue };
            if !style.guess_names {
                *name = None;
                continue;
            }
            let new = std::str::from_utf8(guess).map(|n| style.casing.apply(n).into_bytes());
            if let Ok(new) = new && !own.contains(&new[..]) {
                *name = Some(new);
            }
        }
    }
}

// a second lift of every function with inlined copies in it, which turns those back into
// calls where they match the function exactly; any function that fails keeps its first lift.
// A function that only lifts the second time (its inlined copies were what stopped it) tells
// what it creates and where only then, so the second lifts run again with that known.
fn deinline(chunk: &bytecode::Chunk, lifted: Vec<Result<lift::Lifted, Error>>) -> Result<Vec<ast::Function>, Error> {
    if std::env::var_os("SUNBERRY_NO_DEINLINE").is_some() {
        return lifted.into_iter().enumerate().map(|(id, l)| l.map(|l| lift::keep(chunk, id, None, &l).unwrap_or(l.function))).collect();
    }
    let n = chunk.protos.len();
    let created = created(chunk);
    let mut errors = Vec::new();
    let mut unaided = Vec::with_capacity(n);
    let (mut functions, raw): (Vec<_>, Vec<_>) = lifted
        .into_iter()
        .enumerate()
        .map(|(id, l)| match l {
            Ok(mut l) => {
                let body = std::mem::take(&mut l.raw);
                let raw = inline::Raw { ok: true, params: l.function.params.clone(), is_vararg: l.function.is_vararg, flags: flags(&l.function), body };
                let function = std::mem::replace(&mut l.function, ast::Function { params: Vec::new(), is_vararg: false, body: Vec::new(), names: Vec::new(), regs: Vec::new(), types: Vec::new(), upvalue_types: Vec::new(), beside: Vec::new(), by_value: Vec::new() });
                unaided.push(Some(l));
                (function, raw)
            }
            Err(e) => {
                unaided.push(None);
                // a function nothing creates is never printed, so it can't refuse the script
                if created[id] {
                    errors.push((id, e));
                }
                let proto = &chunk.protos[id];
                let empty = ast::Function { params: Vec::new(), is_vararg: proto.is_vararg, body: Vec::new(), names: Vec::new(), regs: Vec::new(), types: Vec::new(), upvalue_types: Vec::new(), beside: Vec::new(), by_value: Vec::new() };
                (empty, inline::Raw { ok: false, params: Vec::new(), is_vararg: proto.is_vararg, body: Vec::new(), flags: Vec::new() })
            }
        })
        .unzip();
    let first_failed = errors.iter().map(|(id, _)| *id).collect::<Vec<_>>();
    // the first lift's function for a function whose first lift failed, or the one it still is
    let original_first = |functions: &Vec<ast::Function>, id: usize| {
        if first_failed.contains(&id) {
            let proto = &chunk.protos[id];
            ast::Function { params: Vec::new(), is_vararg: proto.is_vararg, body: Vec::new(), names: Vec::new(), regs: Vec::new(), types: Vec::new(), upvalue_types: Vec::new(), beside: Vec::new(), by_value: Vec::new() }
        } else {
            functions[id].clone()
        }
    };
    // the first failure by id that the second lift doesn't make up for
    let first_error = |ok: &dyn Fn(usize) -> bool| errors.iter().find(|(id, _)| !ok(*id)).map(|(_, e)| e.clone());
    let mut primary_extra = vec![Vec::new(); n];
    let mut second: Vec<Option<lift::Lifted>>;
    let mut ctx = inline::context(chunk, raw, &functions, vec![Vec::new(); n], vec![Vec::new(); n], vec![Vec::new(); n]);
    let mut round = 0;
    loop {
        if let Some(e) = first_error(&|id| !ctx.runs[id].is_empty()) {
            return Err(e);
        }
        // (the ones that failed first: when they still do, the others don't matter)
        second = (0..n).map(|_| None).collect();
        let again = first_failed.par_iter().map(|&id| if ctx.runs[id].is_empty() { None } else { lift::lift(chunk, id, Some(&ctx)).ok() }).collect::<Vec<_>>();
        for (&id, l) in first_failed.iter().zip(again) {
            second[id] = l;
        }
        round += 1;
        let fixed = first_failed.iter().copied().filter(|&id| !ctx.raw[id].ok && second[id].is_some()).collect::<Vec<_>>();
        if fixed.is_empty() || round == 4 {
            break;
        }
        for id in fixed {
            let l = second[id].as_ref().unwrap();
            functions[id] = l.function.clone();
            ctx.raw[id] = inline::Raw { ok: true, params: l.function.params.clone(), is_vararg: l.function.is_vararg, flags: flags(&l.function), body: l.raw.clone() };
            primary_extra[id] = l.extra.clone();
        }
        let raw = std::mem::take(&mut ctx.raw);
        ctx = inline::context(chunk, raw, &functions, vec![Vec::new(); n], vec![Vec::new(); n], vec![Vec::new(); n]);
    }
    if let Some(e) = first_error(&|id| second[id].is_some()) {
        return Err(e);
    }
    second.par_iter_mut().enumerate().for_each(|(id, l)| {
        if !ctx.runs[id].is_empty() && !first_failed.contains(&id) {
            *l = lift::lift(chunk, id, Some(&ctx)).ok();
        }
    });
    let extra = second.iter().map(|l| l.as_ref().map(|l| l.extra.clone()).unwrap_or_default()).collect::<Vec<_>>();
    let build_folded = |lifts: &[Option<lift::Lifted>]| -> Vec<ast::Function> {
        (0..n).map(|id| lifts[id].as_ref().map_or_else(|| original_first(&functions, id), |l| l.function.clone())).collect()
    };
    let (base_ok, folded_out) = if extra.iter().all(Vec::is_empty) {
        (vec![true; n], None)
    } else {
        let mut out = build_folded(&second);
        let ok = inline::add_captures(chunk, &ctx, &mut out, &extra);
        if let Some(e) = first_error(&|id| ok[id]) {
            return Err(e);
        }
        for (id, &ok) in ok.iter().enumerate() {
            if !ok {
                out[id] = original_first(&functions, id);
            }
        }
        (ok, Some(out))
    };
    // What's printed: every function again, now with the source's locals kept, from the lift that
    // was settled on (`lifts`, each with what it was lifted with; its first where that didn't work)
    let keep = |folded: &dyn Fn() -> Vec<ast::Function>, lifts: &[Option<&lift::Lifted>], with: &[&inline::Ctx], last: &inline::Ctx| -> Vec<ast::Function> {
        let kept = (0..n).into_par_iter().map(|id| match lifts[id] {
            Some(l) => lift::keep(chunk, id, Some(with[id]), l),
            None => lift::keep(chunk, id, None, unaided[id].as_ref()?),
        });
        let kept = kept.collect::<Vec<_>>();
        if kept.iter().all(Option::is_none) {
            return folded();
        }
        let as_is = |id: usize| lifts[id].map_or_else(|| original_first(&functions, id), |l| l.function.clone());
        let mut out = kept.into_iter().enumerate().map(|(id, f)| f.unwrap_or_else(|| as_is(id))).collect::<Vec<_>>();
        let extra = lifts.iter().map(|l| l.map(|l| l.extra.clone()).unwrap_or_default()).collect::<Vec<_>>();
        if extra.iter().any(|v| !v.is_empty()) && inline::add_captures(chunk, last, &mut out, &extra).contains(&false) {
            folded()
        } else {
            out
        }
    };
    let base = |second: &[Option<lift::Lifted>], ctx: &inline::Ctx| {
        let lifts = second.iter().zip(&base_ok).map(|(l, &ok)| l.as_ref().filter(|_| ok)).collect::<Vec<_>>();
        let folded = || folded_out.clone().unwrap_or_else(|| build_folded(second));
        keep(&folded, &lifts, &vec![ctx; n], ctx)
    };

    // Copies of a function whose own inlined calls were made back into calls (one level deeper)
    // are matched against those later bodies too, but only after the first body finds nothing:
    // every call found before stays found, unchanged.
    let lift_raw = |l: &lift::Lifted| inline::Raw { ok: true, params: l.function.params.clone(), is_vararg: l.function.is_vararg, flags: flags(&l.function), body: l.raw.clone() };
    let same_flags = |raw: &inline::Raw, l: &lift::Lifted| {
        raw.flags.len() == l.function.params.len()
            && l.function.params.iter().enumerate().all(|(i, &p)| raw.flags[i] == (l.function.types.get(p as usize) == Some(&1)))
    };
    let same_lifted_raw = |raw: &inline::Raw, l: &lift::Lifted| {
        raw.ok == true && raw.params == l.function.params && raw.is_vararg == l.function.is_vararg && same_flags(raw, l) && raw.body == l.raw
    };
    let same_lifted = |a: &lift::Lifted, b: &lift::Lifted| {
        a.function.params == b.function.params
            && a.function.is_vararg == b.function.is_vararg
            && a.function.params.iter().all(|&p| (a.function.types.get(p as usize) == Some(&1)) == (b.function.types.get(p as usize) == Some(&1)))
            && a.raw == b.raw
    };
    let mut alts: Vec<Vec<inline::Alt>> = vec![Vec::new(); n];
    for id in 0..n {
        if let Some(l) = &second[id] {
            if !same_lifted_raw(&ctx.raw[id], l) {
                alts[id].push(inline::Alt { raw: lift_raw(l), extra: l.extra.clone() });
            }
        }
    }
    if alts.iter().all(Vec::is_empty) && primary_extra.iter().all(Vec::is_empty) {
        return Ok(base(&second, &ctx));
    }
    // (a function is lifted again when one it may have a copy of has a new body, or when it has a
    // newly found copy that may be inside another one)
    let mut known = second.iter().map(|l| l.as_ref().map(|l| l.found.clone()).unwrap_or_default()).collect::<Vec<_>>();
    let mut grown = vec![false; n];
    let targeted = |ctx: &inline::Ctx, fresh: &[bool], grown: &[bool], later: &dyn Fn(usize) -> bool| -> Vec<usize> {
        (0..n)
            .filter(|&id| !ctx.runs[id].is_empty() && ctx.callees[id].values().any(|c| c.iter().any(|&q| fresh[q] || grown[id] && later(q))))
            .collect()
    };
    let mut fresh: Vec<bool> = (0..n).map(|id| !alts[id].is_empty() || !primary_extra[id].is_empty()).collect();
    if targeted(&ctx, &fresh, &grown, &|_| false).is_empty() {
        return Ok(base(&second, &ctx));
    }
    let base_ctx = Arc::new(ctx);
    // the best lift of each function so far, and what it was lifted with
    let mut best = second;
    let mut best_with = vec![base_ctx.clone(); n];
    let mut replaced = map::HashMap::default();
    let mut rounds = 0;
    // (each round finds copies one level further out. It's only a chain of functions in functions
    // that takes many, and those are short)
    let size = |id: usize| chunk.protos[id].code.len();
    let mut work = 0;
    let mut ctx_final = base_ctx.clone();
    let mut improved = false;
    loop {
        if rounds >= 4 && work > 4_000_000 {
            break;
        }
        let c = Arc::new(inline::context(chunk, base_ctx.raw.clone(), &functions, primary_extra.clone(), alts.clone(), known.clone()));
        let todo = targeted(&c, &fresh, &grown, &|q| !alts[q].is_empty() || !primary_extra[q].is_empty());
        work += (0..n).map(size).sum::<usize>() + 50 * todo.iter().map(|&id| size(id)).sum::<usize>();
        if todo.is_empty() {
            ctx_final = c;
            break;
        }
        let lifts = todo.par_iter().map(|&id| lift::lift(chunk, id, Some(&c)).ok()).collect::<Vec<_>>();
        let mut next_fresh = vec![false; n];
        grown = vec![false; n];
        let mut changed = false;
        for (&id, l) in todo.iter().zip(lifts) {
            let Some(l) = l else { continue };
            for f in &l.found {
                if !known[id].contains(f) {
                    known[id].push(*f);
                    grown[id] = true;
                }
            }
            let differs = match &best[id] {
                Some(b) => !same_lifted(b, &l) || b.extra != l.extra,
                None => true,
            };
            let mut new_alt = false;
            if !same_lifted_raw(&base_ctx.raw[id], &l)
                && !alts[id].iter().any(|a| {
                    a.raw.ok == true
                        && a.raw.params == l.function.params
                        && a.raw.is_vararg == l.function.is_vararg
                        && a.raw.flags.len() == l.function.params.len()
                        && l.function.params.iter().enumerate().all(|(i, &p)| a.raw.flags[i] == (l.function.types.get(p as usize) == Some(&1)))
                        && a.raw.body == l.raw
                        && a.extra == l.extra
                })
            {
                // (the first later body, and the latest: the ones in between are half done)
                alts[id].truncate(1);
                alts[id].push(inline::Alt { raw: lift_raw(&l), extra: l.extra.clone() });
                next_fresh[id] = true;
                new_alt = true;
            }
            if differs || new_alt {
                let before = best[id].replace(l);
                replaced.entry(id).or_insert(before);
                best_with[id] = c.clone();
                changed = true;
                improved = true;
            }
        }
        rounds += 1;
        fresh = next_fresh;
        ctx_final = c;
        if !changed && !grown.contains(&true) || !fresh.contains(&true) && !grown.contains(&true) {
            break;
        }
    }
    if improved {
        let final_extra = best.iter().map(|l| l.as_ref().map(|l| l.extra.clone()).unwrap_or_default()).collect::<Vec<_>>();
        let mut final_out: Option<Vec<ast::Function>> = None;
        let ok = if final_extra.iter().all(Vec::is_empty) {
            true
        } else {
            let mut out = build_folded(&best);
            if !inline::add_captures(chunk, &ctx_final, &mut out, &final_extra).contains(&false) {
                final_out = Some(out);
                true
            } else {
                false
            }
        };
        if ok {
            let lifts = best.iter().map(Option::as_ref).collect::<Vec<_>>();
            let folded = || final_out.clone().unwrap_or_else(|| build_folded(&best));
            return Ok(keep(&folded, &lifts, &best_with.iter().map(|c| &**c).collect::<Vec<_>>(), &ctx_final));
        }
    }
    for (id, l) in replaced {
        best[id] = l;
    }
    Ok(base(&best, &base_ctx))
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
pub(crate) fn name_called_closures(body: &mut Vec<ast::Stmt>, local: &mut dyn FnMut() -> u32) {
    use ast::{Expr, Field, Stmt};
    fn take(e: &mut Expr, new: &mut dyn FnMut() -> u32, found: &mut Vec<(u32, Expr)>) {
        match e {
            Expr::Call { func, args, .. } => {
                if matches!(**func, Expr::Closure(_)) {
                    let local = new();
                    found.push((local, std::mem::replace(&mut **func, Expr::Local(local))));
                } else {
                    take(func, new, found);
                }
                args.iter_mut().for_each(|a| take(a, new, found));
            }
            Expr::MethodCall { object, args, .. } => {
                take(object, new, found);
                args.iter_mut().for_each(|a| take(a, new, found));
            }
            Expr::Index(a, b) | Expr::Binary(_, a, b) => {
                take(a, new, found);
                take(b, new, found);
            }
            Expr::Unary(_, a) => take(a, new, found),
            Expr::IfElse(a, b, c) => {
                take(a, new, found);
                take(b, new, found);
                take(c, new, found);
            }
            Expr::Table(fields) => fields.iter_mut().for_each(|f| match f {
                Field::Positional(v) => take(v, new, found),
                Field::Keyed(k, v) => {
                    take(k, new, found);
                    take(v, new, found);
                }
            }),
            _ => {}
        }
    }
    let mut i = 0;
    while i < body.len() {
        for nested in body[i].bodies_mut() {
            name_called_closures(nested, local);
        }
        let mut found = Vec::new();
        match &mut body[i] {
            Stmt::Call(e) | Stmt::If { cond: e, .. } => take(e, local, &mut found),
            Stmt::Local { values, .. } | Stmt::Return(values) | Stmt::GenericFor { values, .. } | Stmt::Class { values, .. } => values.iter_mut().for_each(|v| take(v, local, &mut found)),
            Stmt::Assign { targets, values } => targets.iter_mut().chain(values.iter_mut()).for_each(|v| take(v, local, &mut found)),
            Stmt::NumericFor { from, to, step, .. } => {
                take(from, local, &mut found);
                take(to, local, &mut found);
                step.iter_mut().for_each(|s| take(s, local, &mut found));
            }
            _ => {}
        }
        let n = found.len();
        for (k, (local, closure)) in found.into_iter().enumerate() {
            body.insert(i + k, Stmt::Local { locals: vec![local], values: vec![closure].into() });
        }
        i += n + 1;
    }
}

fn flags(function: &ast::Function) -> Vec<bool> {
    function.params.iter().map(|&p| function.types.get(p as usize) == Some(&1)).collect()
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
    body.retain(|stmt| !matches!(stmt, Stmt::If { cond, then_body, else_body, .. } if then_body.is_empty() && else_body.is_empty() && inert(cond)));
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
