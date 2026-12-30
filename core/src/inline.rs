// De-inlining. From O2 Luau copies small local functions into their callers: the arguments
// are evaluated as usual, then the callee's body is compiled in place with its parameters
// bound to registers (or folded, when the argument is a constant) and `return` writing the
// call's result registers. Nothing marks the copy, but its instructions keep the callee's
// line numbers, which says where to look.
//
// A candidate region is lifted on its own and compared with the callee's own lifted body.
// `f(args)` replaces it only when the two are the same statements and values, with each
// parameter standing for one register or constant throughout, the callee's upvalues being
// the same variables, and `f` the never-reassigned local holding the callee. Then the call
// computes exactly what the region did, whatever the line numbers suggested.

use std::{
    cell::OnceCell,
    hash::{BuildHasher, BuildHasherDefault},
    sync::OnceLock,
};

use crate::map::{self, HashMap, HashSet};

use crate::{
    ast::{After, BinOp, Capture, Closure, Expr, Field, Function, Stmt, UnOp},
    bytecode::{Chunk, Constant, Insn, Op, Proto},
};

// diagnostics: runs tried at their start, and calls made back
pub static RUNS_TRIED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub static CALLS_MADE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

// diagnostics: why runs stayed inlined (the first reason for each run)
pub static REASONS: std::sync::Mutex<Vec<(&'static str, usize)>> = std::sync::Mutex::new(Vec::new());
pub fn reason(why: &'static str) {
    let mut r = REASONS.lock().unwrap();
    match r.iter_mut().find(|(w, _)| *w == why) {
        Some((_, n)) => *n += 1,
        None => r.push((why, 1)),
    }
}

// a function as lifted, before the output-only passes (pinning, `do` scoping)
#[derive(Clone)]
pub struct Raw {
    // false for a function whose first lift failed: nothing is known about its body
    pub ok: bool,
    pub params: Vec<u32>,
    pub is_vararg: bool,
    pub body: Vec<Stmt>,
    // parameters the compiler's type info says are booleans
    pub flags: Vec<bool>,
}

// another body of a function, from a lift that made some of its own inlined calls back into
// calls; tried when the first body doesn't match a copy
#[derive(Clone)]
pub struct Alt {
    pub raw: Raw,
    // functions the body calls through upvalues it got for those calls (numbered after the
    // function's own upvalues, in order)
    pub extra: Vec<usize>,
}

// a copy that an earlier lift of a function made a call again
#[derive(Clone, Copy, PartialEq)]
pub struct Found {
    pub at: usize,
    pub end: usize,
    pub returns: bool,
    pub callee: usize,
}

// How much a function does of what a copy of it can't do more of: calls, methods called, tables,
// fields written, lists, strings joined, loops, globals written, varargs
pub const KINDS: usize = 9;

pub fn kind(op: Op) -> Option<usize> {
    use Op::*;
    Some(match op {
        CALL | CALLFB => 0,
        NAMECALL | NAMECALLUDATA => 1,
        NEWTABLE | DUPTABLE => 2,
        SETTABLE | SETTABLEKS | SETTABLEN | SETUDATAKS => 3,
        SETLIST => 4,
        CONCAT => 5,
        FORNPREP | FORGPREP | FORGPREP_INEXT | FORGPREP_NEXT => 6,
        SETGLOBAL => 7,
        GETVARARGS => 8,
        _ => return None,
    })
}

// A function's body as its copies are compared to it
struct Ready {
    // which of its parameters it assigns
    mutated: Vec<bool>,
    // a closure called right away is in a local first, and an early `return` puts the rest in
    // the `else` (see `normalize`)
    body: Vec<Stmt>,
    // the same where the copy returns too: with the `return` it ends in, and that one moved into
    // the branches before it
    returns: OnceLock<(Vec<Stmt>, Vec<Stmt>)>,
    // what every copy of it names, whatever was folded in it
    says: Vec<Box<[u8]>>,
    // (the same as `Ctx::names` has them)
    hashes: Vec<u64>,
}

fn hash(name: &[u8]) -> u64 {
    BuildHasherDefault::<map::Quick>::default().hash_one(name)
}

// The names each copy of a function has in it too: its methods and the fields it reads, but not
// what only one side of something has that can be known where it's copied (see `Matcher::stmts`)
struct Says<'a> {
    all: bool,
    out: Vec<&'a [u8]>,
}

impl<'a> Says<'a> {
    // could it be nothing but constants, once the parameters are?
    fn foldable(e: &Expr) -> bool {
        match e {
            Expr::Local(_) => true,
            // (`p and p.x`, and what's compared with it, is nothing for a p that's nil)
            Expr::Unary(_, a) | Expr::Binary(BinOp::And | BinOp::Or, a, _) | Expr::IfElse(a, ..) => Self::foldable(a),
            Expr::Binary(_, a, b) => Self::foldable(a) && Self::foldable(b),
            e => literal(e),
        }
    }

    // globals nothing of is ever worked out while compiling
    fn stays(global: &[u8]) -> bool {
        const STAY: [&[u8]; 27] = [
            b"table", b"task", b"coroutine", b"os", b"debug", b"game", b"workspace", b"script", b"Instance", b"Enum", b"pairs", b"ipairs", b"next", b"error", b"assert", b"pcall", b"xpcall", b"print", b"warn", b"require",
            b"setmetatable", b"getmetatable", b"rawget", b"rawset", b"unpack", b"tostring", b"tonumber",
        ];
        STAY.contains(&global)
    }

    fn expr(&mut self, e: &'a Expr) {
        match e {
            Expr::Global(g) if self.all || Self::stays(g) => self.out.push(g),
            Expr::Index(t, k) => {
                // (what's read from a library or a vector can be a constant)
                if let Expr::String(k) = &**k
                    && (self.all || !matches!(&**t, Expr::Global(g) if !Self::stays(g)) && !(k.len() == 1 && b"xyzwXYZW".contains(&k[0])))
                {
                    self.out.push(k);
                }
                if let Expr::RuntimeKey(k) = &**k
                    && self.all
                {
                    self.out.push(k);
                }
                self.expr(t);
                self.expr(k);
            }
            Expr::MethodCall { object, method, args, .. } => {
                self.out.push(method);
                self.expr(object);
                args.iter().for_each(|a| self.expr(a));
            }
            Expr::Call { func, args, .. } => {
                self.expr(func);
                // (Luau works some of its own functions out)
                let library = match &**func {
                    Expr::Global(g) => Some(g),
                    Expr::Index(t, _) => if let Expr::Global(g) = &**t { Some(g) } else { None },
                    _ => None,
                };
                if self.all || library.is_none_or(|g| Self::stays(g)) {
                    args.iter().for_each(|a| self.expr(a));
                }
            }
            Expr::Binary(BinOp::And | BinOp::Or, a, b) => {
                self.expr(a);
                if self.all || !Self::foldable(a) {
                    self.expr(b);
                }
            }
            Expr::Binary(_, a, b) => {
                self.expr(a);
                self.expr(b);
            }
            Expr::Unary(_, a) => self.expr(a),
            Expr::IfElse(a, b, c) => {
                self.expr(a);
                if self.all || !Self::foldable(a) {
                    self.expr(b);
                    self.expr(c);
                }
            }
            Expr::Table(fields) => {
                for f in fields {
                    match f {
                        Field::Positional(v) => self.expr(v),
                        Field::Keyed(k, v) => {
                            if let Expr::String(k) = k
                                && self.all
                            {
                                self.out.push(k);
                            }
                            self.expr(k);
                            self.expr(v);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn body(&mut self, body: &'a [Stmt]) {
        for s in body {
            match s {
                // (only one side of it may be there)
                Stmt::If { cond, then_body, else_body, .. } if !self.all && Self::foldable(cond) => {
                    let side = |body| {
                        let mut says = Says { all: false, out: Vec::new() };
                        says.body(body);
                        says.out
                    };
                    let (a, b) = (side(then_body), side(else_body));
                    self.out.extend(a.into_iter().filter(|n| b.contains(n)));
                }
                // (a table's first fields can be written with it)
                Stmt::Assign { targets, values } if !self.all => {
                    for t in targets {
                        if let Expr::Index(t, k) = t {
                            self.expr(t);
                            self.expr(k);
                        }
                    }
                    values.iter().for_each(|v| self.expr(v));
                }
                // (rounds of a loop can be written out, or be none)
                Stmt::NumericFor { .. } if !self.all => {}
                s => {
                    match s {
                        Stmt::Local { values, .. } | Stmt::Return(values) | Stmt::Class { values, .. } | Stmt::GenericFor { values, .. } => values.iter().for_each(|v| self.expr(v)),
                        Stmt::Assign { targets, values } => targets.iter().chain(values).for_each(|e| self.expr(e)),
                        Stmt::Call(e) | Stmt::If { cond: e, .. } | Stmt::While { cond: e, .. } | Stmt::Repeat { cond: e, .. } => self.expr(e),
                        Stmt::NumericFor { from, to, step, .. } => [from, to].into_iter().chain(step).for_each(|e| self.expr(e)),
                        Stmt::LocalFunction { .. } | Stmt::Break | Stmt::Continue | Stmt::Do(_) => {}
                    }
                    s.bodies().into_iter().for_each(|b| self.body(b));
                }
            }
        }
    }
}

// instructions whose lines belong to other functions' bodies, in runs without control flow
pub struct Run {
    pub start: usize,
    pub end: usize,
}

pub struct Ctx {
    pub raw: Vec<Raw>,
    // each body as `unify` compares it, first bodies and alternate ones, once one is
    ready: Vec<OnceLock<Ready>>,
    alt_ready: Vec<Vec<OnceLock<Ready>>>,
    // SUNBERRY_TRACE_INLINE: say what's tried
    pub trace: bool,
    // where each function is created, when that is exactly one place: an inlined copy of a
    // function creates the same nested functions again, with other captures
    pub site: Vec<Option<usize>>,
    // the variable each function's upvalue captures: (function, local) where it is declared
    pub origin: Vec<Vec<Option<(usize, u32)>>>,
    // the local each function is created into, when it is `local f = function` / `local function f`
    pub holder: Vec<Option<(usize, u32)>>,
    // the variable that holds it gets another value too
    pub reassigned: Vec<bool>,
    // functions nothing creates: Luau inlined the only use of `(function() ... end)()`, and
    // a copy that matches is called again as that expression, capturing the caller's upvalues
    pub orphan: Vec<bool>,
    pub runs: Vec<Vec<Run>>,
    // for each function, instruction index -> candidate callees there (innermost first)
    pub callees: Vec<HashMap<usize, Vec<usize>>>,
    // for each function, the functions it calls by the local they're kept in (which an
    // inlined copy of it may have had inlined into it too)
    pub calls: Vec<Vec<usize>>,
    // how many of each kind its code has, and whether it never jumps
    pub kinds: Vec<([usize; KINDS], bool)>,
    // the names in its code, and whether it has keys that aren't constants (a copy can know them)
    names: Vec<(HashSet<u64>, bool)>,
    // each constant of each function: the names it is
    named: Vec<Vec<Vec<u64>>>,
    // where each function's code has each name (None: it has instructions that name things in
    // their own way)
    places: Vec<OnceLock<Option<HashMap<u64, Vec<usize>>>>>,
    // whether another function may have a copy of it, or may get one when the output is compiled
    pasted: Vec<bool>,
    // the functions that change each variable as an upvalue
    writers: HashMap<(usize, u32), Vec<usize>>,
    // whether it calls one of its parameters (a function passed in can be inlined with it)
    pub calls_param: Vec<bool>,
    // functions the first body calls through upvalues it got when it lifted again
    pub extras: Vec<Vec<usize>>,
    // other bodies of each function, tried after its first one finds nothing (see `Alt`)
    pub alts: Vec<Vec<Alt>>,
    // the copies found in each function so far: one that has them inside is matched with those
    // made calls, and doesn't have to look for them again
    pub known: Vec<Vec<Found>>,
    // what `calls` and `calls_param` are for each alternate body
    // the functions each body makes closures of, first bodies and alternate ones
    makes: Vec<Vec<usize>>,
    alt_makes: Vec<Vec<Vec<usize>>>,
    alt_calls: Vec<Vec<Vec<usize>>>,
    alt_calls_param: Vec<Vec<bool>>,
    // tables of constants nothing ever changes, by the local each is made in: Luau folds a
    // read of one in the function itself, but not always in an inlined copy
    pub fields: HashMap<(usize, u32), Vec<(Vec<u8>, Expr)>>,
}

impl Ctx {
    // Whether a copy of `f` could tell when `f` reads the upvalue `u`: the variable is a local where
    // the copy is, and Luau reads a local's register as late as it can, after what a call in the
    // same expression did to it. `sets` is whether the call itself does, or it calls something else
    pub fn read_late(&self, f: usize, u: u8, sets: bool) -> bool {
        self.pasted[f]
            && (sets
                || self.origin[f].get(u as usize).copied().flatten().is_none_or(|var| {
                    let writers = self.writers.get(&var).map_or(&[][..], Vec::as_slice);
                    writers.iter().any(|&w| w != f) || !writers.is_empty() && self.holder[f].is_none_or(|h| self.origin.iter().any(|o| o.contains(&Some(h))))
                }))
    }

    pub fn run_at(&self, proto: usize, at: usize) -> Option<&Run> {
        self.runs[proto].iter().find(|r| r.start <= at && at < r.end)
    }

    // whether everything that has to be in a copy of `callee` is named in insns[at..end] of `proto`
    pub fn has_names(&self, chunk: &Chunk, proto: usize, at: usize, end: usize, callee: usize, alt: Option<usize>) -> bool {
        use Op::*;
        let places = self.places[proto].get_or_init(|| {
            let mut out = HashMap::<u64, Vec<usize>>::default();
            let p = &chunk.protos[proto];
            for (k, i) in p.insns().iter().enumerate() {
                let constant = match i.op {
                    GETIMPORT | LOADK => i.d() as usize,
                    NAMECALL | GETGLOBAL | SETGLOBAL | GETTABLEKS | SETTABLEKS | LOADKX => i.aux as usize,
                    NAMECALLUDATA | GETUDATAKS | SETUDATAKS | GETPRIVATEFIELD | SETPRIVATEFIELD => return None,
                    _ => continue,
                };
                self.named[proto].get(constant).into_iter().flatten().for_each(|&n| out.entry(n).or_default().push(k));
            }
            Some(out)
        });
        let Some(places) = places else { return true };
        self.ready(callee, alt).hashes.iter().all(|n| places.get(n).is_some_and(|ks| ks.get(ks.partition_point(|&k| k < at)).is_some_and(|&k| k < end)))
    }

    // whether an instruction of `proto` names something `callee` never does: then it's in no copy
    pub fn is_strange(&self, proto: usize, insn: &Insn, callee: usize) -> bool {
        use Op::*;
        let constant = match insn.op {
            GETIMPORT => insn.d() as usize,
            NAMECALL | GETGLOBAL | SETGLOBAL => insn.aux as usize,
            GETTABLEKS | SETTABLEKS if !self.names[callee].1 => insn.aux as usize,
            _ => return false,
        };
        self.named[proto].get(constant).is_some_and(|names| names.iter().any(|n| !self.names[callee].0.contains(n)))
    }

    pub fn raw_of(&self, callee: usize, alt: Option<usize>) -> &Raw {
        match alt {
            Some(i) => &self.alts[callee][i].raw,
            None => &self.raw[callee],
        }
    }

    fn ready(&self, callee: usize, alt: Option<usize>) -> &Ready {
        let ready = match alt {
            Some(i) => &self.alt_ready[callee][i],
            None => &self.ready[callee],
        };
        ready.get_or_init(|| {
            let raw = self.raw_of(callee, alt);
            let mutated = raw.params.iter().map(|&p| assigned(&self.raw, &raw.body, &Expr::Local(p))).collect();
            let body = if self.makes_of(callee, alt).is_empty() { normalize(&raw.body) } else { normalize(&named(&raw.body, None).0) };
            let mut says = Says { all: false, out: Vec::new() };
            says.body(&body);
            says.out.sort_unstable();
            says.out.dedup();
            let hashes = says.out.iter().map(|n| hash(n)).collect();
            let says = says.out.into_iter().map(Into::into).collect();
            Ready { mutated, body, returns: OnceLock::new(), says, hashes }
        })
    }

    pub fn makes_of(&self, callee: usize, alt: Option<usize>) -> &[usize] {
        match alt {
            Some(i) => &self.alt_makes[callee][i],
            None => &self.makes[callee],
        }
    }

    pub fn calls_of(&self, callee: usize, alt: Option<usize>) -> &[usize] {
        match alt {
            Some(i) => &self.alt_calls[callee][i],
            None => &self.calls[callee],
        }
    }

    pub fn calls_param_of(&self, callee: usize, alt: Option<usize>) -> bool {
        match alt {
            Some(i) => self.alt_calls_param[callee][i],
            None => self.calls_param[callee],
        }
    }

    // the variable an upvalue of the callee (or its alternate body) captures
    pub fn origin_of(&self, callee: usize, alt: Option<usize>, u: usize) -> Option<(usize, u32)> {
        let own = &self.origin[callee];
        if u < own.len() {
            own[u]
        } else {
            let extra = match alt {
                Some(i) => self.alts.get(callee)?.get(i)?.extra.as_slice(),
                None => self.extras.get(callee)?.as_slice(),
            };
            self.holder[*extra.get(u - own.len())?]
        }
    }
}

// an inlined body never contains a RETURN of its own (its returns jump to the end), except
// where Luau copied the RETURN a jump went to over the jump: one with a copy further on
fn breaks_run(insns: &[crate::bytecode::Insn], i: usize) -> bool {
    let r = &insns[i];
    r.op == Op::RETURN && (r.b == 0 || !insns[i + 1..].iter().any(|o| o.op == Op::RETURN && o.a == r.a && o.b == r.b))
}

pub fn context(chunk: &Chunk, raw: Vec<Raw>, functions: &[Function], extras: Vec<Vec<usize>>, alts: Vec<Vec<Alt>>, known: Vec<Vec<Found>>) -> Ctx {
    let n = chunk.protos.len();
    // (a function that makes closures makes them wherever it's inlined too: those come after it)
    let mut parent = vec![usize::MAX; n];
    for (i, p) in chunk.protos.iter().enumerate().rev() {
        for &c in &p.children {
            parent[c] = i;
        }
    }
    // a function's own lines: from where it starts to its last instruction (lines outside
    // that came from something inlined into it)
    let mut by_line = HashMap::<u32, Vec<usize>>::default();
    let mut span = vec![0u32; n];
    // where a function that ends in an inlined call still has lines its own code doesn't show
    let mut hidden = vec![0..0; n];
    // the functions whose first instruction is on each line, where that isn't one of their own:
    // another function was pasted in there, and a copy of theirs starts with its line too
    let mut pasted_first = HashMap::<u32, Vec<usize>>::default();
    // The least positive line defined by any descendant, and the protos ordered by line:
    // answering the two "next line outside this function" questions without scanning all n
    // protos for each one (quadratic on a chunk of thousands of small functions).
    let mut line_order = (0..n).map(|q| (chunk.protos[q].line_defined, q)).collect::<Vec<_>>();
    line_order.sort_unstable();
    let mut subtree_min = vec![u32::MAX; n];
    let mut desc_min = vec![u32::MAX; n];
    for q in 0..n {
        let line = chunk.protos[q].line_defined;
        let mut least = if line > 0 { line } else { u32::MAX };
        for &c in &chunk.protos[q].children {
            least = least.min(subtree_min[c]);
            desc_min[q] = desc_min[q].min(subtree_min[c]);
        }
        subtree_min[q] = least;
    }
    for (q, proto) in chunk.protos.iter().enumerate() {
        let Some(lines) = &proto.lines else { continue };
        if proto.is_vararg || proto.code.is_empty() {
            continue;
        }
        let insns = proto.insns();
        let first = proto.line_defined;
        // (its instructions can carry an inlined function's lines: then its own lines end
        // before the next function defined after it that isn't inside it)
        let mut last = lines[insns.last().unwrap().pc];
        let end = last;
        let inside = |mut x: usize| {
            while x != usize::MAX {
                if x == q {
                    return true;
                }
                x = parent[x];
            }
            false
        };
        let next = line_order[line_order.partition_point(|&(l, _)| l <= first)..]
            .iter()
            .find(|&&(_, o)| !inside(o))
            .map_or(u32::MAX, |&(l, _)| l);
        // (with no inlined function's lines in it, its own lines go as far as its instructions
        // say, whatever order the compiler put them in: an early return can come last)
        let own_only = insns.iter().all(|i| lines[i.pc] >= first && lines[i.pc] < next);
        if last < first || last < next && own_only {
            last = insns.iter().map(|i| lines[i.pc]).filter(|&l| l >= first && l < next).max().unwrap_or(first);
        }
        if end < first || desc_min[q] <= end {
            hidden[q] = last + 1..next;
        }
        span[q] = last.saturating_sub(first);
        let mut own = insns.iter().map(|i| lines[i.pc]).filter(|&l| l >= first && l <= last).collect::<Vec<_>>();
        own.sort_unstable();
        own.dedup();
        let starts_own = own.contains(&lines[0]);
        for l in own {
            by_line.entry(l).or_default().push(q);
        }
        if q != chunk.main && !starts_own {
            pasted_first.entry(lines[0]).or_default().push(q);
        }
    }
    for list in by_line.values_mut() {
        list.sort_by_key(|&q| (span[q], q));
    }
    let mut runs = Vec::with_capacity(n);
    let mut callees = Vec::with_capacity(n);
    for (c, proto) in chunk.protos.iter().enumerate() {
        let mut list = Vec::new();
        let mut at = HashMap::default();
        if let Some(lines) = &proto.lines {
            let mut ancestors = Vec::new();
            let mut x = parent[c];
            while x != usize::MAX {
                ancestors.push(x);
                x = parent[x];
            }
            let insns = proto.insns();
            let mut i = 0;
            while i < insns.len() {
                let start = i;
                while i < insns.len() && !breaks_run(&insns, i) {
                    let found = by_line
                        .get(&lines[insns[i].pc])
                        .map(|qs| qs.iter().copied().filter(|&q| q != c && !ancestors.contains(&q)).collect::<Vec<_>>())
                        .unwrap_or_default();
                    if found.is_empty() {
                        break;
                    }
                    at.insert(i, found);
                    i += 1;
                }
                if i > start {
                    // (`return helper(x) + 1`: the `+ 1` is on a line only the copy has)
                    let before = &at[&(i - 1)];
                    while i < insns.len() && !breaks_run(&insns, i) && before.iter().any(|&q| hidden[q].contains(&lines[insns[i].pc])) {
                        i += 1;
                    }
                    // (tried after the ones the run starts in, the longest first)
                    let cand = at.get_mut(&start).unwrap();
                    let mut more = pasted_first.get(&lines[insns[start].pc]).into_iter().flatten().copied().filter(|q| *q != c && !ancestors.contains(q) && !cand.contains(q)).collect::<Vec<_>>();
                    more.sort_by_key(|&q| (std::cmp::Reverse(chunk.protos[q].code.len()), q));
                    cand.extend(more);
                    list.push(Run { start, end: i });
                } else {
                    i += 1;
                }
            }
        }
        runs.push(list);
        callees.push(at);
    }
    // closures as the first lift found them: what each captures and where it is kept
    // (not in a function nothing creates: an inlined `(function() ... end)()` whose copy in its
    // caller makes the same closures again is never run itself)
    let orphan: Vec<bool> = crate::created(chunk).into_iter().map(|c| !c).collect();
    let mut sites = vec![0usize; n];
    let mut site = vec![None; n];
    let mut captures = vec![None; n];
    let mut holder = vec![None; n];
    for (f, function) in functions.iter().enumerate() {
        if orphan[f] {
            continue;
        }
        visit_closures(&function.body, &mut |closure, kept| {
            sites[closure.proto] += 1;
            site[closure.proto] = Some(f);
            captures[closure.proto] = Some(closure.captures.clone());
            holder[closure.proto] = kept.map(|l| (f, l));
        });
    }
    for x in 0..n {
        if sites[x] != 1 {
            site[x] = None;
            captures[x] = None;
            holder[x] = None;
        }
    }
    // (a variable given another value later doesn't name the function it started with:
    // `local f = g; f = function() g() end` keeps both in one variable, and g() isn't f())
    let mut reassigned = vec![false; n];
    for x in 0..n {
        if let Some((f, l)) = holder[x]
            && assigned(&raw, &functions[f].body, &Expr::Local(l))
        {
            reassigned[x] = true;
            holder[x] = None;
        }
    }
    // only along functions created in one place: otherwise the variable depends on which
    fn resolve(x: usize, u: usize, site: &[Option<usize>], captures: &[Option<Vec<Capture>>], depth: usize) -> Option<(usize, u32)> {
        if depth > 64 {
            return None;
        }
        let parent = site[x]?;
        match captures[x].as_ref()?.get(u)? {
            Capture::Local(l) => Some((parent, *l)),
            Capture::Upvalue(k) => resolve(parent, *k as usize, site, captures, depth + 1),
        }
    }
    let origin: Vec<Vec<Option<(usize, u32)>>> = chunk
        .protos
        .iter()
        .enumerate()
        .map(|(x, proto)| (0..proto.num_upvalues as usize).map(|u| resolve(x, u, &site, &captures, 0)).collect())
        .collect();
    // what each function calls through an upvalue, as the functions kept there
    let held = (0..n).filter(|&q| holder[q].is_some()).collect::<Vec<_>>();
    let mut calls = Vec::with_capacity(n);
    let mut calls_param = Vec::with_capacity(n);
    for f in 0..n {
        let mut funcs = Vec::new();
        for stmt in &raw[f].body {
            called(stmt, &mut funcs);
        }
        let var = |u: usize| match origin[f].get(u) {
            Some(v) => *v,
            None => extras[f].get(u - origin[f].len()).and_then(|&p| holder[p]),
        };
        calls.push(
            held.iter()
                .copied()
                .filter(|&q| holder[q].is_some_and(|h| funcs.iter().any(|e| matches!(e, Expr::Upvalue(u) if var(*u as usize) == Some(h)))))
                .collect(),
        );
        calls_param.push(funcs.iter().any(|e| matches!(e, Expr::Local(l) if raw[f].params.contains(l))));
    }
    // the same for each alternate body, whose new upvalues are in its `extra`
    let mut alt_calls = Vec::with_capacity(n);
    let mut alt_calls_param = Vec::with_capacity(n);
    for f in 0..n {
        let mut fcalls = Vec::with_capacity(alts[f].len());
        let mut fparam = Vec::with_capacity(alts[f].len());
        for alt in &alts[f] {
            let mut funcs = Vec::new();
            for stmt in &alt.raw.body {
                called(stmt, &mut funcs);
            }
            fcalls.push(
                held.iter()
                    .copied()
                    .filter(|&q| {
                        holder[q].is_some_and(|h| {
                            funcs.iter().any(|e| {
                                let Expr::Upvalue(u) = e else { return false };
                                let u = *u as usize;
                                if u < origin[f].len() {
                                    origin[f][u] == Some(h)
                                } else {
                                    alt.extra.get(u - origin[f].len()).is_some_and(|&p| holder[p] == Some(h))
                                }
                            })
                        })
                    })
                    .collect(),
            );
            fparam.push(funcs.iter().any(|e| matches!(e, Expr::Local(l) if alt.raw.params.contains(l))));
        }
        alt_calls.push(fcalls);
        alt_calls_param.push(fparam);
    }
    let fields = constant_tables(&raw, &site, &origin);
    let made = |body: &[Stmt]| {
        let mut out = Vec::new();
        visit_closures(body, &mut |c, _| out.push(c.proto));
        out
    };
    let makes = raw.iter().map(|r| made(&r.body)).collect();
    let alt_makes = alts.iter().map(|a| a.iter().map(|a| made(&a.raw.body)).collect()).collect();
    let kinds = chunk.protos.iter().map(|p| {
        let insns = p.insns();
        let mut count = [0; KINDS];
        insns.iter().filter_map(|i| kind(i.op)).for_each(|k| count[k] += 1);
        // (Luau can put a table's constant fields in with it, and which ones are constant is up to
        // what a copy is given)
        for i in insns.iter().filter(|i| i.op == Op::DUPTABLE) {
            if let Some(Constant::Table(fields)) = p.constants.get(i.d() as usize) {
                count[3] += fields.len();
            }
        }
        // (and it can write out the rounds of a loop when a copy says how many there are)
        if count[6] > 0 {
            count = count.map(|c| if c > 0 { usize::MAX } else { 0 });
        }
        (count, insns.iter().all(|i| i.target().is_none() || matches!(i.op, Op::FASTCALL | Op::FASTCALL1 | Op::FASTCALL2 | Op::FASTCALL2K | Op::FASTCALL3 | Op::FASTPCALL)))
    });
    let kinds = kinds.collect();
    let named = |p: &Proto| {
        let string = |k: u32| p.string(k).map(hash);
        let names = |c: &Constant| match c {
            Constant::String(s) => vec![hash(s)],
            Constant::Import(path) => path.iter().filter_map(|&k| string(k)).collect(),
            _ => Vec::new(),
        };
        p.constants.iter().map(names).collect::<Vec<_>>()
    };
    let named = chunk.protos.iter().map(named).collect::<Vec<_>>();
    // (what's read from a table of constants can be written out in one and not in the other)
    let folded = fields.values().flatten().map(|(k, _)| hash(k)).collect::<Vec<_>>();
    let names = chunk.protos.iter().zip(&named).map(|(p, named)| {
        let any = p.insns().iter().any(|i| matches!(i.op, Op::GETTABLE | Op::SETTABLE));
        (named.iter().flatten().chain(&folded).copied().collect(), any)
    });
    let names = names.collect();
    let places = chunk.protos.iter().map(|_| OnceLock::new()).collect();
    let ready = raw.iter().map(|_| OnceLock::new()).collect();
    let alt_ready = alts.iter().map(|a| a.iter().map(|_| OnceLock::new()).collect()).collect();
    let trace = std::env::var_os("SUNBERRY_TRACE_INLINE").is_some();
    let mut pasted = vec![false; n];
    callees.iter().flat_map(|c| c.values().flatten()).for_each(|&q| pasted[q] = true);
    // (one Luau found too big to paste may no longer be, once what it folds is written folded: it
    // stops at a cost of about 75)
    for (f, proto) in chunk.protos.iter().enumerate() {
        pasted[f] |= holder[f].is_some() && !reassigned[f] && !proto.is_vararg && proto.code.len() < 100;
    }
    let mut writers = HashMap::<_, Vec<usize>>::default();
    for (f, proto) in chunk.protos.iter().enumerate() {
        for var in proto.insns().iter().filter(|i| i.op == Op::SETUPVAL).filter_map(|i| *origin[f].get(i.b as usize)?) {
            let writers = writers.entry(var).or_default();
            if writers.last() != Some(&f) {
                writers.push(f);
            }
        }
    }
    Ctx { trace, pasted, writers, ready, alt_ready, kinds, names, named, places, raw, site, origin, holder, reassigned, orphan, runs, callees, calls, calls_param, extras, alts, known, makes, alt_makes, alt_calls, alt_calls_param, fields }
}

// Locals holding a table made with constant fields that is only ever read by field: never
// assigned, written into, passed on, returned or captured by a function that can't be followed.
fn constant_tables(raw: &[Raw], site: &[Option<usize>], origin: &[Vec<Option<(usize, u32)>>]) -> HashMap<(usize, u32), Vec<(Vec<u8>, Expr)>> {
    struct Walk<'a> {
        raw: &'a [Raw],
        site: &'a [Option<usize>],
        origin: &'a [Vec<Option<(usize, u32)>>],
        at: usize,
        made: HashMap<(usize, u32), Vec<(Vec<u8>, Expr)>>,
        // used in some other way than reading a field
        other: HashSet<(usize, u32)>,
    }
    impl Walk<'_> {
        fn variable(&self, e: &Expr) -> Option<(usize, u32)> {
            match e {
                Expr::Local(l) => Some((self.at, *l)),
                Expr::Upvalue(u) => *self.origin[self.at].get(*u as usize)?,
                _ => None,
            }
        }
        fn closure(&mut self, c: &Closure) {
            if self.site[c.proto] == Some(self.at) && self.raw[c.proto].ok {
                return;
            }
            for capture in &c.captures {
                let e = match capture {
                    Capture::Local(l) => Expr::Local(*l),
                    Capture::Upvalue(u) => Expr::Upvalue(*u),
                };
                self.other.extend(self.variable(&e));
            }
        }
        fn expr(&mut self, e: &Expr) {
            match e {
                Expr::Local(_) | Expr::Upvalue(_) => self.other.extend(self.variable(e)),
                Expr::Index(a, b) => {
                    if self.variable(a).is_none() {
                        self.expr(a);
                    }
                    self.expr(b);
                }
                Expr::Binary(_, a, b) => {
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
                Expr::Closure(c) => self.closure(c),
                _ => {}
            }
        }
        fn body(&mut self, body: &[Stmt]) {
            for stmt in body {
                match stmt {
                    Stmt::Local { locals, values } => {
                        if let ([l], [Expr::Table(fields)]) = (&locals[..], &values[..])
                            && let Some(fields) = constant_fields(fields)
                        {
                            self.made.insert((self.at, *l), fields);
                        }
                        values.iter().for_each(|v| self.expr(v));
                    }
                    Stmt::LocalFunction { closure, .. } => self.closure(closure),
                    Stmt::Assign { targets, values } => {
                        for t in targets {
                            // (a field written is the table used some other way)
                            if let Expr::Index(a, _) = t {
                                self.expr(a);
                            }
                            self.expr(t);
                        }
                        values.iter().for_each(|v| self.expr(v));
                    }
                    Stmt::Call(e) => self.expr(e),
                    Stmt::Return(values) | Stmt::Class { values, .. } => values.iter().for_each(|v| self.expr(v)),
                    Stmt::If { cond, .. } | Stmt::While { cond, .. } | Stmt::Repeat { cond, .. } => self.expr(cond),
                    Stmt::NumericFor { from, to, step, .. } => {
                        self.expr(from);
                        self.expr(to);
                        step.iter().for_each(|s| self.expr(s));
                    }
                    Stmt::GenericFor { values, .. } => values.iter().for_each(|v| self.expr(v)),
                    Stmt::Break | Stmt::Continue | Stmt::Do(_) => {}
                }
                for b in stmt.bodies() {
                    self.body(b);
                }
            }
        }
    }
    // the constant ones, when every key is a different name
    fn constant_fields(fields: &[Field]) -> Option<Vec<(Vec<u8>, Expr)>> {
        let mut seen = HashSet::default();
        let mut out = Vec::new();
        for field in fields {
            let Field::Keyed(Expr::String(k), v) = field else { return None };
            if !seen.insert(k) {
                return None;
            }
            if literal(v) {
                out.push((k.clone(), v.clone()));
            }
        }
        (!out.is_empty()).then_some(out)
    }
    let mut walk = Walk { raw, site, origin, at: 0, made: HashMap::default(), other: HashSet::default() };
    for (at, r) in raw.iter().enumerate() {
        walk.at = at;
        walk.body(&r.body);
    }
    let Walk { mut made, other, .. } = walk;
    made.retain(|v, _| !other.contains(v));
    made
}

// the function expressions a statement calls, nested statements included (not closures')
fn called(stmt: &Stmt, out: &mut Vec<Expr>) {
    fn expr(e: &Expr, out: &mut Vec<Expr>) {
        match e {
            Expr::Index(a, b) | Expr::Binary(_, a, b) => {
                expr(a, out);
                expr(b, out);
            }
            Expr::Unary(_, a) => expr(a, out),
            Expr::IfElse(a, b, c) => {
                expr(a, out);
                expr(b, out);
                expr(c, out);
            }
            Expr::Call { func, args, .. } => {
                out.push((**func).clone());
                expr(func, out);
                args.iter().for_each(|a| expr(a, out));
            }
            Expr::MethodCall { object, args, .. } => {
                expr(object, out);
                args.iter().for_each(|a| expr(a, out));
            }
            Expr::Table(fields) => fields.iter().for_each(|f| match f {
                Field::Positional(v) => expr(v, out),
                Field::Keyed(k, v) => {
                    expr(k, out);
                    expr(v, out);
                }
            }),
            _ => {}
        }
    }
    match stmt {
        Stmt::Local { values, .. } | Stmt::Return(values) | Stmt::Class { values, .. } => values.iter().for_each(|v| expr(v, out)),
        Stmt::Assign { targets, values } => targets.iter().chain(values).for_each(|v| expr(v, out)),
        Stmt::Call(e) => expr(e, out),
        Stmt::If { cond, .. } | Stmt::While { cond, .. } | Stmt::Repeat { cond, .. } => expr(cond, out),
        Stmt::NumericFor { from, to, step, .. } => {
            expr(from, out);
            expr(to, out);
            step.iter().for_each(|s| expr(s, out));
        }
        Stmt::GenericFor { values, .. } => values.iter().for_each(|v| expr(v, out)),
        Stmt::LocalFunction { .. } | Stmt::Break | Stmt::Continue | Stmt::Do(_) => {}
    }
    for body in stmt.bodies() {
        for s in body {
            called(s, out);
        }
    }
}

fn visit_closures(body: &[Stmt], f: &mut dyn FnMut(&Closure, Option<u32>)) {
    fn expr(e: &Expr, f: &mut dyn FnMut(&Closure, Option<u32>)) {
        match e {
            Expr::Closure(c) => f(c, None),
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
                args.iter().for_each(|a| expr(a, f));
            }
            Expr::MethodCall { object, args, .. } => {
                expr(object, f);
                args.iter().for_each(|a| expr(a, f));
            }
            Expr::Table(fields) => fields.iter().for_each(|field| match field {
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
            Stmt::Local { locals, values } if locals.len() == 1 && values.len() == 1 && matches!(values[0], Expr::Closure(_)) => {
                let Expr::Closure(c) = &values[0] else { unreachable!() };
                f(c, Some(locals[0]));
            }
            Stmt::LocalFunction { local, closure } => f(closure, Some(*local)),
            Stmt::Local { values, .. } | Stmt::Return(values) | Stmt::Class { values, .. } => values.iter().for_each(|v| expr(v, f)),
            Stmt::Assign { targets, values } => targets.iter().chain(values).for_each(|v| expr(v, f)),
            Stmt::Call(e) => expr(e, f),
            Stmt::If { cond, .. } | Stmt::While { cond, .. } | Stmt::Repeat { cond, .. } => expr(cond, f),
            Stmt::NumericFor { from, to, step, .. } => {
                expr(from, f);
                expr(to, f);
                step.iter().for_each(|s| expr(s, f));
            }
            Stmt::GenericFor { values, .. } => values.iter().for_each(|v| expr(v, f)),
            Stmt::Break | Stmt::Continue | Stmt::Do(_) => {}
        }
        for nested in stmt.bodies() {
            visit_closures(nested, f);
        }
    }
}

// Whether `local` is visible at every closure of `proto` made in `body` (`visible`: whether
// it is on entry)
fn in_scope_at(body: &[Stmt], local: u32, proto: usize, mut visible: bool) -> bool {
    fn makes(e: &Expr, proto: usize) -> bool {
        match e {
            Expr::Closure(c) => c.proto == proto,
            Expr::Index(a, b) | Expr::Binary(_, a, b) => makes(a, proto) || makes(b, proto),
            Expr::Unary(_, a) => makes(a, proto),
            Expr::IfElse(a, b, c) => makes(a, proto) || makes(b, proto) || makes(c, proto),
            Expr::Call { func, args, .. } => makes(func, proto) || args.iter().any(|a| makes(a, proto)),
            Expr::MethodCall { object, args, .. } => makes(object, proto) || args.iter().any(|a| makes(a, proto)),
            Expr::Table(fields) => fields.iter().any(|field| match field {
                Field::Positional(v) => makes(v, proto),
                Field::Keyed(k, v) => makes(k, proto) || makes(v, proto),
            }),
            _ => false,
        }
    }
    for stmt in body {
        let own: Vec<&Expr> = match stmt {
            Stmt::Local { values, .. } | Stmt::Return(values) | Stmt::Class { values, .. } => values.iter().collect(),
            Stmt::LocalFunction { closure, .. } => {
                if closure.proto == proto && !visible {
                    return false;
                }
                Vec::new()
            }
            Stmt::Assign { targets, values } => targets.iter().chain(values).collect(),
            Stmt::Call(e) => vec![e],
            Stmt::If { cond, .. } | Stmt::While { cond, .. } | Stmt::Repeat { cond, .. } => vec![cond],
            Stmt::NumericFor { from, to, step, .. } => [from, to].into_iter().chain(step).collect(),
            Stmt::GenericFor { values, .. } => values.iter().collect(),
            Stmt::Break | Stmt::Continue | Stmt::Do(_) => Vec::new(),
        };
        if !visible && own.iter().any(|e| makes(e, proto)) {
            return false;
        }
        let declares = match stmt {
            Stmt::Local { locals, .. } => locals.contains(&local),
            Stmt::LocalFunction { local: l, .. } => *l == local,
            _ => false,
        };
        let in_body = match stmt {
            Stmt::NumericFor { var, .. } => *var == local,
            Stmt::GenericFor { vars, .. } => vars.contains(&local),
            _ => false,
        };
        if stmt.bodies().into_iter().any(|b| !in_scope_at(b, local, proto, visible || in_body)) {
            return false;
        }
        visible |= declares;
    }
    true
}

// what lifting a candidate region on its own gave
pub struct Sub {
    pub stmts: Vec<Stmt>,
    // the result registers' values, one per register, or one value list over all of them
    pub values: Vec<Expr>,
    pub many: bool,
    pub targets: Vec<u8>,
    // values the region computed and left in registers nothing reads after: the callee's
    // return values, when the call's result is not used (register, value)
    pub dropped: Vec<(u8, Expr)>,
    // locals holding what was in registers when the region started: register, and whether
    // it was a temporary (an argument evaluated for this call) rather than a local
    pub start: HashMap<u32, (u8, bool)>,
    // lifted with jumps to the end as `return`s of the results (see `Lifter::sandbox`)
    pub returns: bool,
    pub laid: Laid,
}

// the same region as `unify` compares it, once it has been
#[derive(Default)]
pub struct Laid {
    names: OnceCell<HashSet<Box<[u8]>>>,
    named: OnceCell<(Vec<Stmt>, Vec<Expr>)>,
    // (as it is and with closures in locals first, see `named`)
    returns: [OnceCell<(Vec<Stmt>, Vec<Stmt>)>; 2],
}

#[derive(Clone, Debug, PartialEq)]
pub enum Bind {
    Unbound,
    Const(Expr),
    Reg(u8),
}

pub struct Plan {
    pub binds: Vec<Bind>,
}

// how the callee's upvalues look from the caller
pub enum Upvalues<'a> {
    // created in the caller: its closure's captures there, and the caller's new upvalues
    Here { caps: &'a [Capture], extra: &'a [usize] },
    // created in an enclosing function: the caller sees the same variables as its upvalues
    // (its own, then the new ones in `extra`, see `Lifter::extra`)
    Outer { callee: usize, caller: usize, extra: &'a [usize] },
    // created nowhere (see `Ctx::orphan`): each is whichever of the caller's own `count`
    // upvalues it is first matched with, and that one from then on
    Infer { found: &'a std::cell::RefCell<Vec<Option<u8>>>, count: usize },
}

pub fn unify(ctx: &Ctx, callee: usize, alt: Option<usize>, caller: usize, upvalues: Upvalues, sub: &Sub) -> Option<Plan> {
    let raw = ctx.raw_of(callee, alt);
    if raw.is_vararg || !raw.ok {
        return None;
    }
    let Ready { mutated, body, returns, says, .. } = ctx.ready(callee, alt);
    let said = sub.laid.names.get_or_init(|| {
        let mut said = Says { all: true, out: Vec::new() };
        said.body(&sub.stmts);
        sub.values.iter().chain(sub.dropped.iter().map(|d| &d.1)).for_each(|e| said.expr(e));
        said.out.into_iter().map(Into::into).collect()
    });
    if says.iter().any(|n| !said.contains(n)) {
        if ctx.trace {
            eprintln!("   (no match: names missing)");
        }
        return None;
    }
    let upvalue = |u: u8, s: &Expr| -> bool {
        match &upvalues {
            Upvalues::Here { caps, extra } => match caps.get(u as usize) {
                Some(Capture::Local(l)) => *s == Expr::Local(*l),
                Some(Capture::Upvalue(k)) => *s == Expr::Upvalue(*k),
                None => {
                    // an upvalue the callee got for a call made back: the caller names the
                    // variable it holds itself
                    if alt.is_none() && (u as usize) < ctx.origin[callee].len() {
                        return false;
                    }
                    let Some(var) = ctx.origin_of(callee, alt, u as usize) else { return false };
                    let own = &ctx.origin[caller];
                    match *s {
                        Expr::Upvalue(k) if (k as usize) < own.len() => own[k as usize] == Some(var),
                        Expr::Upvalue(k) => extra.get(k as usize - own.len()).is_some_and(|&p| ctx.holder[p] == Some(var)),
                        Expr::Local(l) => var == (caller, l),
                        _ => false,
                    }
                }
            },
            Upvalues::Outer { callee, caller, extra } => {
                let Some(var) = ctx.origin_of(*callee, alt, u as usize) else { return false };
                let own = &ctx.origin[*caller];
                match *s {
                    Expr::Upvalue(k) if (k as usize) < own.len() => own[k as usize] == Some(var),
                    // one the caller gets for a function it calls made back (one level down)
                    Expr::Upvalue(k) => extra.get(k as usize - own.len()).is_some_and(|&p| ctx.holder[p] == Some(var)),
                    // the local itself, where the caller declares it
                    Expr::Local(l) => var == (*caller, l),
                    _ => false,
                }
            }
            Upvalues::Infer { found, count } => match *s {
                Expr::Upvalue(k) if (k as usize) < *count => {
                    let mut found = found.borrow_mut();
                    match found.get_mut(u as usize) {
                        Some(slot) => *slot.get_or_insert(k) == k,
                        None => false,
                    }
                }
                _ => false,
            },
        }
    };
    // the constant the caller reads from a table nothing changes (see `Ctx::fields`)
    let field = |table: &Expr, key: &[u8]| -> Option<Expr> {
        let var = match table {
            Expr::Local(l) => (caller, *l),
            Expr::Upvalue(u) => (*ctx.origin[caller].get(*u as usize)?)?,
            _ => return None,
        };
        ctx.fields.get(&var)?.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone())
    };
    let why = ctx.trace;
    let matcher = || Matcher {
        ctx,
        params: raw.params.clone(),
        binds: vec![Bind::Unbound; raw.params.len()],
        mutated: mutated.clone(),
        start: &sub.start,
        upvalue: &upvalue,
        field: &field,
        map: HashMap::default(),
        taken: HashSet::default(),
        results: None,
        returns: false,
        flags: raw.flags.clone(),
        folded: HashMap::default(),
    };
    // (a closure called right away is in a local of its own on one side and not on the other)
    let closures = !ctx.makes_of(callee, alt).is_empty();
    let (stmts, values) = if closures {
        let (stmts, values) = sub.laid.named.get_or_init(|| named(&sub.stmts, Some(&sub.values[..])));
        (stmts, values)
    } else {
        (&sub.stmts, &sub.values)
    };
    let n = sub.targets.len();
    let mut m = matcher();
    // both as function bodies, laid out alike: falling off the end returns nothing
    if sub.returns {
        let (body, sunk) = returns.get_or_init(|| {
            let mut body = if ctx.makes_of(callee, alt).is_empty() { raw.body.clone() } else { self::named(&raw.body, None).0 };
            if !ends_in_return(&body) {
                body.push(Stmt::Return(Vec::new().into()));
            }
            let body = normalize(&body);
            (body.clone(), sink(body))
        });
        m.returns = true;
        let (stmts, sunk_stmts) = sub.laid.returns[closures as usize].get_or_init(|| {
            let stmts = normalize(stmts);
            (stmts.clone(), sink(stmts))
        });
        let mut matched = m.stmts(sunk, sunk_stmts);
        // (`if c then return false end return true` can be `return not c` in the copy)
        if !matched
            && let Some((last @ Stmt::If { .. }, prefix)) = body.split_last()
            && let Some((Stmt::Return(vals), before)) = stmts.split_last()
            && let [value] = &vals[..]
            && returns_everywhere(last)
            && let Some(v) = value_of(last)
        {
            m = matcher();
            m.returns = true;
            matched = m.stmts(prefix, before) && m.expr(&v, value);
        }
        if !matched {
            if why {
                eprintln!("   (no match as returns; binds {:?})", m.binds);
            }
            return None;
        }
    }
    let mut matched = sub.returns || match_value_body(&mut m, body, stmts, values, n, sub);
    if !matched && !sub.returns
        && let Some((body2, mutated2)) = forwarded_body(ctx, callee, alt, raw)
    {
        let mut m2 = matcher();
        m2.mutated = mutated2;
        if match_value_body(&mut m2, &body2, stmts, values, n, sub) {
            m = m2;
            matched = true;
        }
    }
    if !matched {
        if why {
            eprintln!("   (no match; binds {:?})", m.binds);
        }
        return None;
    }
    // A local left out of the copy as a constant has to come to one with the arguments found.
    // (nothing may read it, and then nothing says what the argument was: without it, the call
    // could do what the copy didn't, like fail on `-nil`)
    if !m.folded.is_empty() {
        let mut given = m.binds.clone();
        given.iter_mut().filter(|b| **b == Bind::Unbound).for_each(|b| *b = Bind::Const(Expr::Nil));
        let binds = std::mem::replace(&mut m.binds, given);
        let constant = m.folded.values().all(|e| m.eval(e).is_some());
        m.binds = binds;
        if !constant {
            return None;
        }
    }
    // a parameter bound to a local the region assigns (the callee writing it as an upvalue:
    // `x = f(x)` where f changes x) is the local's value before the region, which the
    // region's later reads of it don't see
    for (i, bind) in m.binds.iter().enumerate() {
        if let Bind::Reg(r) = bind
            && !m.mutated[i]
            && sub.start.iter().any(|(l, &(reg, _))| reg == *r && assigned(&ctx.raw, &sub.stmts, &Expr::Local(*l)))
        {
            return None;
        }
    }
    // a parameter the callee assigns has a register of its own
    for (i, bind) in m.binds.iter().enumerate() {
        if let Bind::Reg(r) = bind
            && m.mutated[i]
            && m.binds.iter().enumerate().any(|(j, b)| j != i && *b == Bind::Reg(*r))
        {
            return None;
        }
    }
    Some(Plan { binds: m.binds })
}

// the values a callee with no control flow of its own returns, against the subject's
fn match_value_body(m: &mut Matcher, body: &[Stmt], stmts: &[Stmt], values: &[Expr], n: usize, sub: &Sub) -> bool {
    match body.split_last() {
        // straight to one `return` at the end: its values are the result registers'
        Some((Stmt::Return(vals), prefix)) => {
            m.stmts(prefix, stmts) && {
                if n == 0 {
                    if sub.dropped.is_empty() {
                        vals.iter().all(|v| m.pure(v))
                    } else {
                        let dropped = sub.dropped.iter().map(|(_, e)| e.clone()).collect::<Vec<_>>();
                        m.result_list(vals, &dropped)
                    }
                } else if !sub.dropped.is_empty() {
                    false
                } else if sub.many {
                    vals.len() == 1 && vals[0].expands() && m.expr(&vals[0], &values[0])
                } else {
                    m.result_list(vals, values)
                }
            }
        }
        // the returns at the ends of branches: one value built the way the lifter builds it,
        // or each branch assigning the results
        Some((last @ Stmt::If { .. }, prefix)) if returns_everywhere(last) && (sub.dropped.is_empty() || sub.returns) => {
            let value = (n == 1 && !sub.many).then(|| value_of(last)).flatten();
            let as_value = value.is_some_and(|v| m.stmts(prefix, stmts) && m.expr(&v, &values[0]));
            as_value || {
                m.binds.fill(Bind::Unbound);
                m.map.clear();
                m.taken.clear();
                m.results = None;
                m.returns = false;
                m.folded.clear();
                let mut stmts = stmts.to_vec();
                let mut results = Vec::new();
                for v in values {
                    let Expr::Local(r) = v else { return false };
                    // the variable the branches assign, declared before them
                    let Some(at) = stmts.iter().position(|s| matches!(s, Stmt::Local { locals, values } if values.is_empty() && locals[..] == [*r])) else {
                        return false;
                    };
                    stmts.remove(at);
                    results.push(v.clone());
                }
                m.results = Some(results);
                !sub.many && m.stmts(body, &stmts)
            }
        }
        // no `return` at all: the results are nil
        _ => {
            sub.dropped.is_empty()
                && m.stmts(body, stmts)
                && (n == 0 || (!sub.many && values.iter().all(|v| *v == Expr::Nil)))
        }
    }
}

// The callee's body as its copy may have been optimized from a folded condition: the return
// at the end moved into the branches before it, and an assignment to a parameter right before
// that parameter is returned written as that return's value. (The parameter must not be
// captured: then its assignment could be seen.)
fn forwarded_body(ctx: &Ctx, callee: usize, alt: Option<usize>, raw: &Raw) -> Option<(Vec<Stmt>, Vec<bool>)> {
    if !raw.params.iter().any(|p| assigns_directly(&raw.body, &Expr::Local(*p))) || !ends_in_return(&raw.body) {
        return None;
    }
    let body = if ctx.makes_of(callee, alt).is_empty() { raw.body.clone() } else { named(&raw.body, None).0 };
    if !ends_in_return(&body) {
        return None;
    }
    let mut captured = vec![false; raw.params.len()];
    visit_closures(&body, &mut |c, _| {
        for cap in &c.captures {
            if let Capture::Local(l) = cap
                && let Some(i) = raw.params.iter().position(|p| p == l)
            {
                captured[i] = true;
            }
        }
    });
    fn forward(stmts: &mut Vec<Stmt>, params: &[u32], captured: &[bool]) -> bool {
        let mut changed = false;
        for s in stmts.iter_mut() {
            for b in s.bodies_mut() {
                changed |= forward(b, params, captured);
            }
        }
        let n = stmts.len();
        if n >= 2
            && let (Stmt::Assign { targets, values }, Stmt::Return(vals)) = (&stmts[n - 2], &stmts[n - 1])
            && let ([Expr::Local(p)], [e]) = (&targets[..], &values[..])
            && let [Expr::Local(q)] = &vals[..]
            && p == q
            && let Some(i) = params.iter().position(|x| x == p)
            && !captured[i]
        {
            let e = e.clone();
            stmts.truncate(n - 2);
            stmts.push(Stmt::Return(vec![e].into()));
            changed = true;
        }
        changed
    }
    let mut body = sink(normalize(&body));
    if !forward(&mut body, &raw.params, &captured) {
        return None;
    }
    let mutated = raw.params.iter().map(|&p| assigned(&ctx.raw, &body, &Expr::Local(p))).collect();
    Some((body, mutated))
}

// Statements, and the values they end with, where a closure called right away is in a local first
fn named(stmts: &[Stmt], values: Option<&[Expr]>) -> (Vec<Stmt>, Vec<Expr>) {
    let mut out = stmts.to_vec();
    out.extend(values.map(|v| Stmt::Return(v.to_vec().into())));
    // (numbers no function has that many locals to reach)
    let mut next = 1 << 30;
    crate::name_called_closures(&mut out, &mut || {
        next += 1;
        next
    });
    let values = match values.and_then(|_| out.pop()) {
        Some(Stmt::Return(values)) => values,
        _ => Default::default(),
    };
    (out, values.to_vec())
}

// The callee as its inlined copy is laid out: an early `return` jumps to the end, so what
// follows its `if` is the `else` (`if c then return a end; rest` is
// `if c then return a else rest end`); an `if` with only an `else` is the negated `if`.
fn normalize(body: &[Stmt]) -> Vec<Stmt> {
    // A split whose non-returning branch contains the rest of this body is followed
    // iteratively, rather than cloning the whole tail into that branch at every returning
    // `if` (an `if ... then return end; if ...` chain used to copy a quadratic amount).
    struct Frame {
        out: Vec<Stmt>,
        cond: Expr,
        done: Vec<Stmt>,
        cont_is_else: bool,
    }
    let mut frames = Vec::<Frame>::new();
    let mut pending = Vec::<&[Stmt]>::new();
    let mut current = body;
    let mut at = 0;
    let mut out = Vec::new();
    loop {
        if at >= current.len() {
            if let Some(next) = pending.pop() {
                current = next;
                at = 0;
                continue;
            }
            let Some(Frame { out: prefix, cond, done, cont_is_else }) = frames.pop() else {
                return out;
            };
            let node = if cont_is_else { if_stmt(cond, done, out) } else { if_stmt(cond, out, done) };
            out = prefix;
            out.push(node);
            current = &[];
            at = 0;
            continue;
        }
        let stmt = &current[at];
        at += 1;
        let Stmt::If { cond, then_body, else_body, .. } = stmt else {
            out.push(stmt.clone());
            continue;
        };
        let (t_ends, e_ends) = (ends_in_return(then_body), ends_in_return(else_body));
        if (t_ends || e_ends) && (at < current.len() || !pending.is_empty()) {
            let rest = &current[at..];
            if t_ends && e_ends {
                let t = normalize(then_body);
                let e = normalize(else_body);
                out.push(if_stmt(cond.clone(), t, e));
                pending.clear();
                current = &[];
                at = 0;
                continue;
            }
            let (continuation, done, cont_is_else) = if t_ends {
                (else_body, normalize(then_body), true)
            } else {
                (then_body, normalize(else_body), false)
            };
            frames.push(Frame { out: std::mem::take(&mut out), cond: cond.clone(), done, cont_is_else });
            if !rest.is_empty() {
                pending.push(rest);
            }
            current = continuation;
            at = 0;
            continue;
        }
        let t = normalize(then_body);
        let e = normalize(else_body);
        out.push(if_stmt(cond.clone(), t, e));
    }
}

// A body's last `return` after an `if` goes into the branches that don't end in one
// (`if c then a() end; return` is `if c then a(); return else return end`), all the way
// down: a branch reaching the end returns whether or not the code spells it out.
fn sink(mut body: Vec<Stmt>) -> Vec<Stmt> {
    let n = body.len();
    if n >= 2 && matches!(body[n - 1], Stmt::Return(_)) && matches!(body[n - 2], Stmt::If { .. }) {
        let ret = body.pop().unwrap();
        let Some(Stmt::If { cond, then_body, else_body, .. }) = body.pop() else { unreachable!() };
        let with = |mut b: Vec<Stmt>| {
            if !ends_in_return(&b) {
                b.push(ret.clone());
            }
            sink(b)
        };
        body.push(Stmt::If { cond, then_body: with(then_body), else_body: with(else_body), after: After::Unknown, at: crate::ast::At(0) });
    } else if let Some(Stmt::If { then_body, else_body, .. }) = body.last_mut() {
        *then_body = sink(std::mem::take(then_body));
        *else_body = sink(std::mem::take(else_body));
    }
    body
}

fn if_stmt(cond: Expr, t: Vec<Stmt>, e: Vec<Stmt>) -> Stmt {
    if t.is_empty() && !e.is_empty() {
        Stmt::If { cond: Expr::Unary(UnOp::Not, Box::new(cond)), then_body: e, else_body: t, after: After::Unknown, at: crate::ast::At(0) }
    } else {
        Stmt::If { cond, then_body: t, else_body: e, after: After::Unknown, at: crate::ast::At(0) }
    }
}

pub fn ends_in_return(body: &[Stmt]) -> bool {
    match body.last() {
        Some(Stmt::Return(_)) => true,
        Some(Stmt::If { then_body, else_body, .. }) => ends_in_return(then_body) && ends_in_return(else_body),
        _ => false,
    }
}

fn returns_everywhere(stmt: &Stmt) -> bool {
    matches!(stmt, Stmt::If { then_body, else_body, .. } if ends_in_return(then_body) && ends_in_return(else_body))
}

// an `if` tree whose branches only return one value each, as one value. (Or more, where the others
// take nothing to work out: the caller wants one)
fn value_of(stmt: &Stmt) -> Option<Expr> {
    fn branch(body: &[Stmt]) -> Option<Expr> {
        match body {
            [Stmt::Return(v)] if !v.is_empty() && v[1..].iter().all(free) => Some(v[0].clone().single()),
            [s @ Stmt::If { .. }] => value_of(s),
            _ => None,
        }
    }
    let Stmt::If { cond, then_body, else_body, .. } = stmt else { return None };
    Some(choose(cond, branch(then_body)?, branch(else_body)?))
}

// `if c then t else f`, with c's and/or/not laid out as tests the way Luau compiles them
fn choose(c: &Expr, t: Expr, f: Expr) -> Expr {
    match c {
        Expr::Unary(UnOp::Not, x) => choose(x, f, t),
        Expr::Binary(BinOp::And, a, b) => {
            let inner = choose(b, t, f.clone());
            choose(a, inner, f)
        }
        Expr::Binary(BinOp::Or, a, b) => {
            let inner = choose(b, t.clone(), f);
            choose(a, t, inner)
        }
        Expr::Binary(BinOp::Ne, a, b) => choose(&Expr::Unary(UnOp::Not, Box::new(Expr::Binary(BinOp::Eq, a.clone(), b.clone()))), t, f),
        atom => crate::lift::simplify_choice(atom.clone(), t, f),
    }
}

// a condition as tests: what it says about truthiness, whatever and/or/not spell it
enum CondTree {
    Leaf(bool),
    Test(Expr, Box<CondTree>, Box<CondTree>),
}

fn cond_tree(c: &Expr, t: CondTree, f: CondTree) -> CondTree {
    fn dup(t: &CondTree) -> CondTree {
        match t {
            CondTree::Leaf(b) => CondTree::Leaf(*b),
            CondTree::Test(e, a, b) => CondTree::Test(e.clone(), Box::new(dup(a)), Box::new(dup(b))),
        }
    }
    match c {
        Expr::Unary(UnOp::Not, x) => cond_tree(x, f, t),
        Expr::Binary(BinOp::And, a, b) => {
            let inner = cond_tree(b, t, dup(&f));
            cond_tree(a, inner, f)
        }
        Expr::Binary(BinOp::Or, a, b) => {
            let inner = cond_tree(b, dup(&t), f);
            cond_tree(a, t, inner)
        }
        Expr::Binary(BinOp::Ne, a, b) => cond_tree(&Expr::Binary(BinOp::Eq, a.clone(), b.clone()), f, t),
        e if literal(e) => {
            if truthy(e) {
                t
            } else {
                f
            }
        }
        atom => CondTree::Test(atom.clone(), Box::new(t), Box::new(f)),
    }
}

// whether `target` (a local of this body, or an upvalue) is assigned in it or by a closure
// it creates
fn assigned(raw: &[Raw], body: &[Stmt], target: &Expr) -> bool {
    fn in_closure(raw: &[Raw], c: &Closure, target: &Expr, memo: &mut HashMap<(usize, u8), bool>) -> bool {
        c.captures.iter().enumerate().any(|(u, cap)| {
            let seen = match cap {
                Capture::Local(l) => Expr::Local(*l),
                Capture::Upvalue(k) => Expr::Upvalue(*k),
            };
            if seen != *target {
                return false;
            }
            if !raw[c.proto].ok {
                return true;
            }
            let key = (c.proto, u as u8);
            if let Some(&found) = memo.get(&key) {
                return found;
            }
            // (a closure graph has no cycles for valid bytecode; the key is what is checked)
            let found = assigned_at(raw, &raw[c.proto].body, &Expr::Upvalue(u as u8), memo);
            memo.insert(key, found);
            found
        })
    }
    fn assigned_at(raw: &[Raw], body: &[Stmt], target: &Expr, memo: &mut HashMap<(usize, u8), bool>) -> bool {
        let mut found = false;
        visit_closures(body, &mut |c, _| {
            if !found {
                found = in_closure(raw, c, target, memo);
            }
        });
        found || assigns_directly(body, target)
    }
    assigned_at(raw, body, target, &mut HashMap::default())
}

fn assigns_directly(body: &[Stmt], target: &Expr) -> bool {
    body.iter().any(|s| {
        matches!(s, Stmt::Assign { targets, .. } if targets.contains(target)) || s.bodies().iter().any(|b| assigns_directly(b, target))
    })
}

struct Matcher<'a> {
    ctx: &'a Ctx,
    params: Vec<u32>,
    binds: Vec<Bind>,
    mutated: Vec<bool>,
    start: &'a HashMap<u32, (u8, bool)>,
    upvalue: &'a dyn Fn(u8, &Expr) -> bool,
    field: &'a dyn Fn(&Expr, &[u8]) -> Option<Expr>,
    // the pattern's locals and the subject's, declared in the same places
    map: HashMap<u32, u32>,
    taken: HashSet<u32>,
    // the variables the region's branches assign the results to (`return` assigns them)
    results: Option<Vec<Expr>>,
    // a `return` against one of the region's returns of its result registers
    returns: bool,
    // parameters typed boolean: one an inlined call left out was false, not nil
    flags: Vec<bool>,
    // locals of the callee's that are a constant in the copy, which leaves them out, and what
    // the callee works them out from
    folded: HashMap<u32, Expr>,
}

fn flipped(s: &Stmt) -> Stmt {
    match s {
        Stmt::If { cond, then_body, else_body, .. } => if_stmt(cond.clone(), then_body.clone(), else_body.clone()),
        s => s.clone(),
    }
}

fn literal(e: &Expr) -> bool {
    matches!(e, Expr::Nil | Expr::Bool(_) | Expr::Number(_) | Expr::String(_) | Expr::Vector(_))
}

// a value that's there already
fn free(e: &Expr) -> bool {
    matches!(e, Expr::Local(_) | Expr::Upvalue(_)) || literal(e)
}

fn same_literal(a: &Expr, b: &Expr) -> bool {
    match (a, b) {
        (Expr::Number(x), Expr::Number(y)) => x.to_bits() == y.to_bits(),
        (Expr::Vector(x), Expr::Vector(y)) => x.iter().zip(y).all(|(p, q)| p.to_bits() == q.to_bits()),
        (a, b) => literal(a) && a == b,
    }
}

fn truthy(e: &Expr) -> bool {
    !matches!(e, Expr::Nil | Expr::Bool(false))
}

impl Matcher<'_> {
    fn declare(&mut self, p: u32, s: u32) -> bool {
        if self.params.contains(&p) || self.start.contains_key(&s) || self.taken.contains(&s) || self.map.contains_key(&p) {
            return false;
        }
        self.map.insert(p, s);
        self.taken.insert(s);
        true
    }

    // an expression the callee evaluates for nothing, that the region can leave out
    fn pure(&self, e: &Expr) -> bool {
        free(e)
    }

    fn param(&mut self, i: usize, s: &Expr) -> bool {
        match &self.binds[i] {
            Bind::Const(c) => same_literal(c, s),
            Bind::Reg(r) => matches!(s, Expr::Local(l) if self.start.get(l).map(|x| x.0) == Some(*r)),
            Bind::Unbound => {
                if literal(s) && !self.mutated[i] {
                    self.binds[i] = Bind::Const(s.clone());
                    true
                } else if let Expr::Local(l) = s
                    && let Some(&(r, fresh)) = self.start.get(l)
                    && (fresh || !self.mutated[i])
                {
                    self.binds[i] = Bind::Reg(r);
                    true
                } else {
                    false
                }
            }
        }
    }

    // The parameter `p` reads besides constants, given that the copy has the literal `want` in its
    // place: `10 ^ places` is 100 with places 2
    fn solve(&mut self, p: &Expr, want: &Expr) -> bool {
        let mut open = Vec::new();
        self.unknown(p, &mut open);
        let &[i] = &open[..] else { return false };
        if self.mutated[i] {
            return false;
        }
        for guess in self.guesses(p, want) {
            self.binds[i] = Bind::Const(guess);
            if self.eval(p).is_some_and(|v| same_literal(&v, want)) {
                return true;
            }
        }
        self.binds[i] = Bind::Unbound;
        false
    }

    // the parameters an expression reads that aren't bound yet
    fn unknown(&self, e: &Expr, out: &mut Vec<usize>) {
        self.unknown_in(e, out, &mut HashSet::default());
    }

    // (`seen`: a local that's worked out from the one before it twice, which is too, has as many
    // ways to the first as there are numbers in so many bits)
    fn unknown_in(&self, e: &Expr, out: &mut Vec<usize>, seen: &mut HashSet<u32>) {
        match e {
            Expr::Local(l) => match self.params.iter().position(|p| p == l) {
                Some(i) if self.binds[i] == Bind::Unbound && !out.contains(&i) => out.push(i),
                Some(_) => {}
                None => {
                    if let Some(e) = self.folded.get(l).filter(|_| seen.insert(*l)) {
                        self.unknown_in(e, out, seen)
                    }
                }
            },
            Expr::Unary(_, a) => self.unknown_in(a, out, seen),
            Expr::Binary(_, a, b) | Expr::Index(a, b) => {
                self.unknown_in(a, out, seen);
                self.unknown_in(b, out, seen);
            }
            Expr::IfElse(a, b, c) => [a, b, c].into_iter().for_each(|e| self.unknown_in(e, out, seen)),
            _ => {}
        }
    }

    // what the one unbound parameter in `e` could be for it to give `want`: each step undone
    fn guesses(&self, e: &Expr, want: &Expr) -> Vec<Expr> {
        let number = |e: &Expr| if let Expr::Number(n) = e { Some(*n) } else { None };
        match e {
            Expr::Local(l) => match self.folded.get(l) {
                Some(e) => self.guesses(e, want),
                None => vec![want.clone()],
            },
            Expr::Unary(UnOp::Neg, a) => number(want).map(|w| self.guesses(a, &Expr::Number(-w))).unwrap_or_default(),
            // (a choice: what it's compared with, what it gives, or what an argument left out is)
            Expr::IfElse(..) | Expr::Unary(UnOp::Not, _) | Expr::Binary(BinOp::And | BinOp::Or | BinOp::Eq | BinOp::Ne, ..) => {
                let mut out = Vec::new();
                self.compared(e, &mut out);
                out.extend([want.clone(), Expr::Nil, Expr::Bool(true), Expr::Bool(false)]);
                out
            }
            Expr::Binary(op, a, b) => {
                let (ka, kb) = (self.eval(a), self.eval(b));
                let (inner, known, left) = match (&ka, &kb) {
                    (None, Some(k)) => (a, k, true),
                    (Some(k), None) => (b, k, false),
                    _ => return Vec::new(),
                };
                if let (BinOp::Concat, Expr::String(w), Expr::String(k)) = (op, want, known) {
                    let rest = if left { w.strip_suffix(&k[..]) } else { w.strip_prefix(&k[..]) };
                    return rest.map(|r| self.guesses(inner, &Expr::String(r.to_vec()))).unwrap_or_default();
                }
                let (Some(w), Some(k)) = (number(want), number(known)) else { return Vec::new() };
                let x = match (op, left) {
                    (BinOp::Add, _) => w - k,
                    (BinOp::Sub, true) => w + k,
                    (BinOp::Sub, false) => k - w,
                    (BinOp::Mul, _) => w / k,
                    (BinOp::Div, true) => w * k,
                    (BinOp::Div, false) => k / w,
                    (BinOp::Pow, true) => w.powf(1.0 / k),
                    (BinOp::Pow, false) => w.ln() / k.ln(),
                    _ => return Vec::new(),
                };
                // (undoing it can be off in the last digits)
                [x, x.round(), (x * 1e6).round() / 1e6].into_iter().filter(|x| x.is_finite()).flat_map(|x| self.guesses(inner, &Expr::Number(x))).collect()
            }
            _ => Vec::new(),
        }
    }

    // the constants an expression compares something with
    fn compared(&self, e: &Expr, out: &mut Vec<Expr>) {
        match e {
            Expr::Binary(op, a, b) => {
                if matches!(op, BinOp::Eq | BinOp::Ne) {
                    out.extend([a, b].into_iter().filter(|e| literal(e)).map(|e| (**e).clone()));
                }
                self.compared(a, out);
                self.compared(b, out);
            }
            Expr::Unary(_, a) => self.compared(a, out),
            Expr::IfElse(a, b, c) => [a, b, c].into_iter().for_each(|e| self.compared(e, out)),
            _ => {}
        }
    }

    // what Luau's constant folding makes of `p` once constant parameters are substituted
    fn eval(&self, p: &Expr) -> Option<Expr> {
        self.eval_in(p, &mut HashMap::default())
    }

    // (`known`: what each folded local comes to, once it's worked out)
    fn eval_in(&self, p: &Expr, known: &mut HashMap<u32, Option<Expr>>) -> Option<Expr> {
        let number = |e: Option<Expr>| match e {
            Some(Expr::Number(n)) => Some(n),
            _ => None,
        };
        Some(match p {
            e if literal(e) => e.clone(),
            Expr::Local(l) => match self.params.iter().position(|x| x == l).map(|i| &self.binds[i]) {
                Some(Bind::Const(c)) => c.clone(),
                Some(_) => return None,
                None => {
                    if let Some(value) = known.get(l) {
                        return value.clone();
                    }
                    let value = self.eval_in(self.folded.get(l)?, known);
                    known.insert(*l, value.clone());
                    value?
                }
            },
            Expr::Unary(UnOp::Neg, a) => Expr::Number(-number(self.eval_in(a, known))?),
            Expr::Unary(UnOp::Not, a) => Expr::Bool(!truthy(&self.eval_in(a, known)?)),
            Expr::Unary(UnOp::Len, a) => match self.eval_in(a, known)? {
                Expr::String(s) => Expr::Number(s.len() as f64),
                _ => return None,
            },
            Expr::Binary(op @ (BinOp::And | BinOp::Or), a, b) => {
                let a = self.eval_in(a, known)?;
                match (op, truthy(&a)) {
                    (BinOp::And, true) | (BinOp::Or, false) => self.eval_in(b, known)?,
                    _ => a,
                }
            }
            Expr::Binary(op @ (BinOp::Eq | BinOp::Ne), a, b) => {
                let (a, b) = (self.eval_in(a, known)?, self.eval_in(b, known)?);
                let eq = match (&a, &b) {
                    (Expr::Number(x), Expr::Number(y)) => x == y,
                    (Expr::Vector(_), _) | (_, Expr::Vector(_)) => return None,
                    _ => a == b,
                };
                Expr::Bool(eq == (*op == BinOp::Eq))
            }
            Expr::Binary(BinOp::Concat, a, b) => match (self.eval_in(a, known)?, self.eval_in(b, known)?) {
                (Expr::String(mut x), Expr::String(y)) if x.len() + y.len() <= 1 << 16 => {
                    x.extend(y);
                    Expr::String(x)
                }
                _ => return None,
            },
            Expr::Binary(op, a, b) => {
                let (x, y) = (number(self.eval_in(a, known))?, number(self.eval_in(b, known))?);
                match op {
                    BinOp::Add => Expr::Number(x + y),
                    BinOp::Sub => Expr::Number(x - y),
                    BinOp::Mul => Expr::Number(x * y),
                    BinOp::Div => Expr::Number(x / y),
                    BinOp::IDiv => Expr::Number((x / y).floor()),
                    BinOp::Mod => Expr::Number(x - (x / y).floor() * y),
                    BinOp::Pow => Expr::Number(x.powf(y)),
                    BinOp::Lt => Expr::Bool(x < y),
                    BinOp::Le => Expr::Bool(x <= y),
                    BinOp::Gt => Expr::Bool(x > y),
                    BinOp::Ge => Expr::Bool(x >= y),
                    _ => return None,
                }
            }
            Expr::IfElse(c, a, b) => {
                if truthy(&self.eval_in(c, known)?) {
                    self.eval_in(a, known)?
                } else {
                    self.eval_in(b, known)?
                }
            }
            _ => return None,
        })
    }

    // the literal constants `e` compares parameter `i` with, either way round
    fn compared_with(&self, e: &Expr, i: usize, out: &mut Vec<Expr>) {
        let is_param = |x: &Expr| matches!(x, Expr::Local(l) if self.params.get(i) == Some(l));
        match e {
            Expr::Binary(BinOp::Eq | BinOp::Ne, a, b) => {
                if is_param(a) && literal(b) && !out.contains(b) {
                    out.push((**b).clone());
                }
                if is_param(b) && literal(a) && !out.contains(a) {
                    out.push((**a).clone());
                }
                self.compared_with(a, i, out);
                self.compared_with(b, i, out);
            }
            Expr::Binary(_, a, b) | Expr::Index(a, b) => {
                self.compared_with(a, i, out);
                self.compared_with(b, i, out);
            }
            Expr::Unary(_, a) => self.compared_with(a, i, out),
            Expr::IfElse(a, b, c) => {
                self.compared_with(a, i, out);
                self.compared_with(b, i, out);
                self.compared_with(c, i, out);
            }
            _ => {}
        }
    }

    // what an unbound parameter in a condition could be: the constants it is compared with,
    // and values that make it true or false when tested by itself
    fn param_options(&self, cond: &Expr, i: usize) -> Vec<Expr> {
        let mut out = Vec::new();
        self.compared_with(cond, i, &mut out);
        let mut push = |e: Expr| {
            if !out.contains(&e) {
                out.push(e);
            }
        };
        if self.flags.get(i) == Some(&true) {
            push(Expr::Bool(false));
        } else {
            push(Expr::Nil);
        }
        push(Expr::Bool(true));
        out
    }

    // bindings of the unbound parameters `cond` reads that make it a value `eval` can work out
    fn condition_assignments(&self, cond: &Expr) -> Vec<Vec<(usize, Expr)>> {
        let mut uses = Vec::new();
        visit_params(cond, &self.params, &mut uses);
        if uses.iter().any(|&i| self.mutated[i] || matches!(self.binds[i], Bind::Reg(_))) {
            return Vec::new();
        }
        let free: Vec<usize> = uses.iter().copied().filter(|&i| self.binds[i] == Bind::Unbound).collect();
        if free.is_empty() {
            return vec![Vec::new()];
        }
        let options: Vec<Vec<Expr>> = free.iter().map(|&i| self.param_options(cond, i)).collect();
        let mut total = 1usize;
        for o in &options {
            total = total.saturating_mul(o.len());
        }
        if total > 64 {
            let mut out = Vec::new();
            for truthy_guess in [false, true] {
                let mut combo = Vec::new();
                for &i in &free {
                    let falsy = if self.flags.get(i) == Some(&true) { Expr::Bool(false) } else { Expr::Nil };
                    combo.push((i, if truthy_guess { Expr::Bool(true) } else { falsy }));
                }
                out.push(combo);
            }
            return out;
        }
        let mut out = vec![Vec::new()];
        for (idx, &i) in free.iter().enumerate() {
            let mut next = Vec::new();
            for base in &out {
                for opt in &options[idx] {
                    let mut combo = base.clone();
                    combo.push((i, opt.clone()));
                    next.push(combo);
                }
            }
            out = next;
        }
        out
    }

    // an `if c then t else f` in the pattern, folded to a branch whose condition is settled
    fn choice(&mut self, cond: &Expr, t: &Expr, f: &Expr, s: &Expr) -> bool {
        let saved = self.binds.clone();
        for assigns in self.condition_assignments(cond) {
            self.binds = saved.clone();
            for (i, v) in &assigns {
                self.binds[*i] = Bind::Const(v.clone());
            }
            let Some(v) = self.eval(cond) else { continue };
            let branch = if truthy(&v) { t } else { f };
            if self.expr(branch, s) {
                return true;
            }
        }
        self.binds = saved;
        false
    }

    fn expr(&mut self, p: &Expr, s: &Expr) -> bool {
        if let Expr::Local(pl) = p
            && let Some(i) = self.params.iter().position(|x| x == pl)
        {
            return self.param(i, s);
        }
        // a part folded to a constant: only a constant pattern can match it
        if literal(s) && !literal(p) {
            // (not by guessing which way a choice went: some way gives nearly any constant)
            return self.eval(p).is_some_and(|v| same_literal(&v, s)) || self.solve(p, s);
        }
        if let Expr::IfElse(c, a, b) = p {
            let saved = self.binds.clone();
            if let Expr::IfElse(d, e, f) = s
                && self.expr(c, d)
                && self.expr(a, e)
                && self.expr(b, f)
            {
                return true;
            }
            self.binds = saved;
            return self.choice(c, a, b, s);
        }
        // folded in the callee, still a read in the copy
        if literal(p)
            && let Expr::Index(table, key) = s
            && let Expr::String(key) = &**key
        {
            return (self.field)(table, key).is_some_and(|v| same_literal(p, &v));
        }
        // `c and x or y` with a constant x that counts as true is `if c then x else y`
        if let (Expr::Binary(BinOp::Or, both, y), Expr::IfElse(d, e, f)) = (p, s)
            && let Expr::Binary(BinOp::And, c, x) = &**both
            && literal(e)
            && truthy(e)
        {
            return self.expr(c, d) && self.expr(x, e) && self.expr(y, f);
        }
        match (p, s) {
            (Expr::Local(a), Expr::Local(b)) => self.map.get(a) == Some(b),
            (Expr::Upvalue(u), s) => (self.upvalue)(*u, s),
            (Expr::Global(a), Expr::Global(b)) => a == b,
            (Expr::VarArg { multret: a }, Expr::VarArg { multret: b }) => a == b,
            (Expr::Index(a, b), Expr::Index(c, d)) => self.expr(a, c) && self.expr(b, d),
            (Expr::Call { func: f, args: a, multret: m, .. }, Expr::Call { func: g, args: b, multret: n, .. }) => {
                m == n && self.expr(f, g) && self.list(a, b)
            }
            (
                Expr::MethodCall { object: o, method: x, args: a, multret: m, .. },
                Expr::MethodCall { object: p, method: y, args: b, multret: n, .. },
            ) => m == n && x == y && self.expr(o, p) && self.list(a, b),
            (Expr::Binary(o1, a, b), Expr::Binary(o2, c, d)) => {
                if o1 != o2 {
                    // `a > b` is `b < a` in the bytecode, and which was written shows only in which
                    // side is read first. The copy has the caller's variables and constants in place
                    // of upvalues, and those aren't read at all
                    let turned = matches!((o1, o2), (BinOp::Gt, BinOp::Lt) | (BinOp::Lt, BinOp::Gt) | (BinOp::Ge, BinOp::Le) | (BinOp::Le, BinOp::Ge));
                    let unread = |e: &Expr| matches!(e, Expr::Local(_)) || literal(e);
                    return turned && (unread(c) || unread(d)) && self.expr(a, d) && self.expr(b, c);
                }
                // (a side that binds an unbound parameter first lets the other side, folded
                // like `#p` against a constant, be worked out)
                let open = |m: &Self, e: &Expr| match e {
                    Expr::Local(l) => m.params.iter().position(|p| p == l).is_some_and(|i| m.binds[i] == Bind::Unbound),
                    _ => false,
                };
                if !open(self, a) && open(self, b) {
                    self.expr(b, d) && self.expr(a, c)
                } else {
                    self.expr(a, c) && self.expr(b, d)
                }
            }
            (Expr::Unary(o1, a), Expr::Unary(o2, b)) => o1 == o2 && self.expr(a, b),
            (Expr::IfElse(a, b, c), Expr::IfElse(d, e, f)) => self.expr(a, d) && self.expr(b, e) && self.expr(c, f),
            (Expr::Table(a), Expr::Table(b)) => {
                a.len() == b.len()
                    && a.iter().zip(b).all(|(x, y)| match (x, y) {
                        (Field::Positional(v), Field::Positional(w)) => self.expr(v, w),
                        (Field::Keyed(k, v), Field::Keyed(j, w)) => self.expr(k, j) && self.expr(v, w),
                        _ => false,
                    })
            }
            (Expr::Closure(a), Expr::Closure(b)) => self.closure(a, b),
            (Expr::RuntimeKey(a) | Expr::String(a), Expr::RuntimeKey(b) | Expr::String(b)) => a == b,
            (p, s) => literal(p) && same_literal(p, s),
        }
    }

    // a `return`'s values against the result registers': extra values have to be ones the
    // region could leave out, missing ones are nil
    fn result_list(&mut self, vals: &[Expr], values: &[Expr]) -> bool {
        let (k, n) = (vals.len(), values.len());
        let expands = vals.last().is_some_and(Expr::expands);
        (0..n).all(|i| {
            if i + 1 < k {
                self.expr(&vals[i], &values[i])
            } else if i + 1 == k {
                self.expr(&vals[i].clone().single(), &values[i].clone().single())
            } else {
                !expands && values[i] == Expr::Nil
            }
        }) && vals.iter().skip(n).all(|v| self.pure(v))
    }

    fn cond(&mut self, p: &Expr, s: &Expr) -> bool {
        let (a, b) = (cond_tree(p, CondTree::Leaf(true), CondTree::Leaf(false)), cond_tree(s, CondTree::Leaf(true), CondTree::Leaf(false)));
        self.cond_trees(&a, &b)
    }

    fn cond_trees(&mut self, a: &CondTree, b: &CondTree) -> bool {
        match (a, b) {
            (CondTree::Leaf(x), CondTree::Leaf(y)) => x == y,
            (CondTree::Test(p, t1, f1), CondTree::Test(s, t2, f2)) => self.expr(p, s) && self.cond_trees(t1, t2) && self.cond_trees(f1, f2),
            _ => false,
        }
    }

    fn list(&mut self, a: &[Expr], b: &[Expr]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(x, y)| self.expr(x, y))
    }

    fn closure(&mut self, a: &Closure, b: &Closure) -> bool {
        let (qa, qb) = (&self.ctx.raw[a.proto], &self.ctx.raw[b.proto]);
        if !qa.ok || !qb.ok || a.captures.len() != b.captures.len() || qa.params.len() != qb.params.len() || qa.is_vararg != qb.is_vararg {
            return false;
        }
        let as_expr = |c: &Capture| match c {
            Capture::Local(l) => Expr::Local(*l),
            Capture::Upvalue(u) => Expr::Upvalue(*u),
        };
        for (x, y) in a.captures.iter().zip(&b.captures) {
            if !self.expr(&as_expr(x), &as_expr(y)) {
                return false;
            }
        }
        if a.proto == b.proto {
            return true;
        }
        // inside, upvalue k is the same capture on both sides
        let same = |u: u8, s: &Expr| *s == Expr::Upvalue(u);
        let empty = HashMap::default();
        let mut inner = Matcher {
            ctx: self.ctx,
            params: Vec::new(),
            binds: Vec::new(),
            mutated: Vec::new(),
            start: &empty,
            upvalue: &same,
            field: &|_, _| None,
            map: HashMap::default(),
            taken: HashSet::default(),
            results: None,
            returns: false,
            flags: Vec::new(),
            folded: HashMap::default(),
        };
        qa.params.iter().zip(&qb.params).all(|(x, y)| inner.declare(*x, *y)) && inner.stmts(&qa.body, &qb.body)
    }

    fn stmts(&mut self, a: &[Stmt], b: &[Stmt]) -> bool {
        // a branch's `return` assigns the results (or, with none, is just the end)
        if let Some(results) = self.results.clone()
            && let Some((Stmt::Return(vals), a)) = a.split_last()
        {
            if results.is_empty() {
                return vals.iter().all(|v| self.pure(v)) && self.stmts(a, b);
            }
            let Some((Stmt::Assign { targets, values }, b)) = b.split_last() else { return false };
            return *targets == results && self.stmts(a, b) && self.result_list(vals, values);
        }
        let saved = (self.binds.clone(), self.map.clone(), self.taken.clone());
        // Whatever is folded below, the statements before it have to be in the copy (up to an `if`,
        // which may be laid out anew). Where they aren't, no way to fold the rest is worth trying
        let ahead = a.iter().take_while(|s| !matches!(s, Stmt::If { .. })).count();
        let compared = if a.len() == b.len() { a.len() } else { ahead.min(b.len()) };
        let same = (0..compared).take_while(|&i| self.stmt(&a[i], &b[i])).count();
        if same == a.len() && a.len() == b.len() {
            return true;
        }
        let same = same.min(ahead);
        (self.binds, self.map, self.taken) = saved;
        // A local worked out from nothing but constant arguments is a constant too: the copy has
        // what it comes to wherever it's read
        let constant = |s: &Stmt| match s {
            Stmt::Local { locals, values } => match (&locals[..], &values[..]) {
                ([l], [e]) if !literal(e) && self.could_fold(e) && !self.folded.contains_key(l) => Some((*l, e.clone())),
                _ => None,
            },
            _ => None,
        };
        if let Some((k, (l, e))) = a.iter().enumerate().find_map(|(k, s)| Some((k, constant(s)?)))
            && (k <= same || same == ahead)
            && !assigned(&self.ctx.raw, a, &Expr::Local(l))
        {
            let saved = (self.binds.clone(), self.map.clone(), self.taken.clone());
            self.folded.insert(l, e);
            let rest = a[..k].iter().chain(&a[k + 1..]).cloned().collect::<Vec<_>>();
            if self.stmts(&rest, b) {
                return true;
            }
            self.folded.remove(&l);
            (self.binds, self.map, self.taken) = saved;
        }
        // Luau inlines a call with missing arguments as if they were nil (and constant ones
        // as those constants), and folds the branches that test them: `if dictionary then
        // ... end` is gone from the copy. A parameter only such tests read was nil (false
        // where it's typed boolean) or, if the branch for a truthy one is what's left, true.
        if same < ahead {
            return false;
        }
        let Some(k) = (0..a.len()).find(|&k| matches!(&a[k], Stmt::If { cond, .. } if self.foldable(cond))) else { return false };
        let Stmt::If { cond, then_body, else_body, .. } = &a[k] else { unreachable!() };
        for assigns in self.condition_assignments(cond) {
            let saved = (self.binds.clone(), self.map.clone(), self.taken.clone());
            for (i, v) in &assigns {
                self.binds[*i] = Bind::Const(v.clone());
            }
            if let Some(v) = self.eval(cond) {
                let branch = if truthy(&v) { then_body } else { else_body };
                let folded = a[..k].iter().chain(branch).chain(&a[k + 1..]).cloned().collect::<Vec<_>>();
                // laid out again the way both sides were (a return the fold brought up)
                let folded = normalize(&folded);
                let folded = if self.returns { sink(folded) } else { folded };
                if self.stmts(&folded, b) {
                    return true;
                }
            }
            (self.binds, self.map, self.taken) = saved;
        }
        false
    }

    // whether an expression has nothing in it but constants, operators, and parameters that are
    // or could be constant (at least one)
    fn could_fold(&self, e: &Expr) -> bool {
        fn walk(m: &Matcher, e: &Expr, params: &mut bool) -> bool {
            match e {
                Expr::Local(l) => match m.params.iter().position(|p| p == l) {
                    Some(i) => {
                        *params = true;
                        !m.mutated[i] && !matches!(m.binds[i], Bind::Reg(_))
                    }
                    None => m.folded.contains_key(l),
                },
                Expr::Unary(_, a) => walk(m, a, params),
                Expr::Binary(_, a, b) => walk(m, a, params) && walk(m, b, params),
                Expr::IfElse(a, b, c) => walk(m, a, params) && walk(m, b, params) && walk(m, c, params),
                e => literal(e),
            }
        }
        let mut params = false;
        walk(self, e, &mut params) && (params || matches!(e, Expr::Binary(..) | Expr::Unary(..)))
    }

    // a condition that reads parameters (none of them assigned in the callee) and nothing else
    // that isn't constant
    fn foldable(&mut self, cond: &Expr) -> bool {
        let mut uses = Vec::new();
        visit_params(cond, &self.params, &mut uses);
        if uses.is_empty() || uses.iter().any(|&i| self.mutated[i] || matches!(self.binds[i], Bind::Reg(_))) {
            return false;
        }
        // with the unbound ones as nil, everything else in it has to fold too
        let saved = self.binds.clone();
        for &i in &uses {
            if self.binds[i] == Bind::Unbound {
                self.binds[i] = Bind::Const(Expr::Nil);
            }
        }
        let ok = self.eval(cond).is_some();
        self.binds = saved;
        ok
    }

    fn stmt(&mut self, p: &Stmt, s: &Stmt) -> bool {
        // a `return` inside a loop leaves the loop too: not a plain assignment of the results
        if matches!(p, Stmt::While { .. } | Stmt::Repeat { .. } | Stmt::NumericFor { .. } | Stmt::GenericFor { .. }) {
            let results = self.results.take();
            let ok = self.stmt_inner(p, s);
            self.results = results;
            return ok;
        }
        self.stmt_inner(p, s)
    }

    fn stmt_inner(&mut self, p: &Stmt, s: &Stmt) -> bool {
        match (p, s) {
            (Stmt::Local { locals: a, values: va }, Stmt::Local { locals: b, values: vb }) => {
                a.len() == b.len() && self.list(va, vb) && a.iter().zip(b).all(|(x, y)| self.declare(*x, *y))
            }
            (Stmt::LocalFunction { local: a, closure: ca }, Stmt::LocalFunction { local: b, closure: cb }) => {
                self.declare(*a, *b) && self.closure(ca, cb)
            }
            (Stmt::Assign { targets: ta, values: va }, Stmt::Assign { targets: tb, values: vb }) => {
                self.list(va, vb) && self.list(ta, tb)
            }
            (Stmt::Call(a), Stmt::Call(b)) => self.expr(a, b),
            (Stmt::Return(a), Stmt::Return(b)) if self.returns => self.result_list(a, b),
            (Stmt::Return(a), Stmt::Return(b)) => self.list(a, b),
            (Stmt::If { .. }, s @ Stmt::If { .. }) => {
                let (Stmt::If { cond: c, then_body: t, else_body: e, .. }, Stmt::If { cond: d, then_body: u, else_body: f, .. }) = (p, &flipped(s)) else {
                    unreachable!()
                };
                // either way round: `if c then A else B` is `if not c then B else A`
                let saved = (self.binds.clone(), self.map.clone(), self.taken.clone());
                if self.cond(c, d) && self.stmts(t, u) && self.stmts(e, f) {
                    return true;
                }
                (self.binds, self.map, self.taken) = saved;
                self.cond(&Expr::Unary(UnOp::Not, Box::new(c.clone())), d) && self.stmts(e, u) && self.stmts(t, f)
            }
            (Stmt::While { cond: c, body: a, .. }, Stmt::While { cond: d, body: b, .. }) => self.cond(c, d) && self.stmts(a, b),
            (Stmt::Repeat { body: a, cond: c }, Stmt::Repeat { body: b, cond: d }) => self.stmts(a, b) && self.cond(c, d),
            (
                Stmt::NumericFor { var: v, from: f1, to: t1, step: s1, body: a, .. },
                Stmt::NumericFor { var: w, from: f2, to: t2, step: s2, body: b, .. },
            ) => {
                self.expr(f1, f2)
                    && self.expr(t1, t2)
                    && match (s1, s2) {
                        (Some(x), Some(y)) => self.expr(x, y),
                        (None, None) => true,
                        _ => false,
                    }
                    && self.declare(*v, *w)
                    && self.stmts(a, b)
            }
            (Stmt::GenericFor { vars: v, values: x, body: a }, Stmt::GenericFor { vars: w, values: y, body: b }) => {
                v.len() == w.len() && self.list(x, y) && v.iter().zip(w).all(|(p, q)| self.declare(*p, *q)) && self.stmts(a, b)
            }
            (Stmt::Break, Stmt::Break) | (Stmt::Continue, Stmt::Continue) => true,
            (Stmt::Do(a), Stmt::Do(b)) => self.stmts(a, b),
            _ => false,
        }
    }
}

// Gives functions the upvalues their de-inlined calls use (`Lifted::extra`): the closure
// that creates each one captures the callee's local, or an upvalue for it, which may in turn
// need a new upvalue in the function around it. Returns, for each function, whether all of
// its new upvalues were provided (one that wasn't has to keep its first lift).
pub fn add_captures(chunk: &Chunk, ctx: &Ctx, functions: &mut [Function], extra: &[Vec<usize>]) -> Vec<bool> {
    let n = chunk.protos.len();
    let parent = ctx.site.iter().map(|s| s.unwrap_or(usize::MAX)).collect::<Vec<_>>();
    let mut added = extra.to_vec();
    // (function, capture) for the new upvalues of each function, in order
    let mut captures: Vec<Vec<Capture>> = vec![Vec::new(); n];
    let mut ok = vec![true; n];
    let mut work = (0..n).filter(|&f| !added[f].is_empty()).collect::<Vec<_>>();
    while let Some(e) = work.pop() {
        let par = parent[e];
        while captures[e].len() < added[e].len() {
            let callee = added[e][captures[e].len()];
            let capture = if par == usize::MAX || ctx.holder[callee].is_none() {
                None
            } else if Some(par) == ctx.holder[callee].map(|h| h.0) {
                let mut found = None;
                visit_closures(&functions[par].body, &mut |c, kept| {
                    if c.proto == callee && kept.is_some() {
                        found = kept;
                    }
                });
                // (the callee's local can be out of scope where this closure is made: the
                // compiler inlined the call, so nothing kept the local alive that far)
                found.filter(|&l| in_scope_at(&functions[par].body, l, e, false) && !assigned(&ctx.raw, &functions[par].body, &Expr::Local(l))).map(Capture::Local)
            } else if let Some(k) = ctx.holder[callee].and_then(|h| ctx.origin[par].iter().position(|o| *o == Some(h))) {
                Some(Capture::Upvalue(k as u8))
            } else {
                let pos = match added[par].iter().position(|&p| p == callee) {
                    Some(pos) => pos,
                    None => {
                        added[par].push(callee);
                        work.push(par);
                        added[par].len() - 1
                    }
                };
                let k = chunk.protos[par].num_upvalues as usize + pos;
                (k <= 255).then_some(Capture::Upvalue(k as u8))
            };
            match capture {
                Some(c) => captures[e].push(c),
                None => {
                    ok[e] = false;
                    break;
                }
            }
        }
    }
    // a function whose chain broke anywhere keeps its first lift
    for f in 0..n {
        let mut x = f;
        while x != usize::MAX && !added[x].is_empty() {
            if !ok[x] {
                ok[f] = false;
                break;
            }
            x = parent[x];
        }
    }
    if std::env::var_os("SUNBERRY_TRACE").is_some() {
        for e in 0..n {
            if !added[e].is_empty() {
                eprintln!("f{e} new upvalues for {:?}: {:?} ok {}", added[e], captures[e], ok[e]);
            }
        }
    }
    for e in 0..n {
        if captures[e].is_empty() || !ok[e] {
            continue;
        }
        let new = std::mem::take(&mut captures[e]);
        let par = parent[e];
        visit_closures_mut(&mut functions[par].body, &mut |c| {
            if c.proto == e {
                c.captures.extend(new.iter().copied());
            }
        });
    }
    ok
}

pub(crate) fn visit_closures_mut(body: &mut [Stmt], f: &mut dyn FnMut(&mut Closure)) {
    fn expr(e: &mut Expr, f: &mut dyn FnMut(&mut Closure)) {
        match e {
            Expr::Closure(c) => f(c),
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
            Stmt::LocalFunction { closure, .. } => f(closure),
            Stmt::Local { values, .. } | Stmt::Return(values) | Stmt::Class { values, .. } => values.iter_mut().for_each(|v| expr(v, f)),
            Stmt::Assign { targets, values } => targets.iter_mut().chain(values.iter_mut()).for_each(|v| expr(v, f)),
            Stmt::Call(e) => expr(e, f),
            Stmt::If { cond, .. } | Stmt::While { cond, .. } | Stmt::Repeat { cond, .. } => expr(cond, f),
            Stmt::NumericFor { from, to, step, .. } => {
                expr(from, f);
                expr(to, f);
                step.iter_mut().for_each(|s| expr(s, f));
            }
            Stmt::GenericFor { values, .. } => values.iter_mut().for_each(|v| expr(v, f)),
            Stmt::Break | Stmt::Continue | Stmt::Do(_) => {}
        }
        for nested in stmt.bodies_mut() {
            visit_closures_mut(nested, f);
        }
    }
}

// the parameters (by index) `e` reads
fn visit_params(e: &Expr, params: &[u32], out: &mut Vec<usize>) {
    match e {
        Expr::Local(l) => {
            if let Some(i) = params.iter().position(|p| p == l)
                && !out.contains(&i)
            {
                out.push(i);
            }
        }
        Expr::Unary(_, a) => visit_params(a, params, out),
        Expr::Binary(_, a, b) | Expr::Index(a, b) => {
            visit_params(a, params, out);
            visit_params(b, params, out);
        }
        Expr::IfElse(a, b, c) => {
            visit_params(a, params, out);
            visit_params(b, params, out);
            visit_params(c, params, out);
        }
        _ => {}
    }
}
