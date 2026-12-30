// The last resort for a function nothing else can lift: control flow no nesting of ifs and loops can
// say (obfuscators and Rosetta's hostile tier write such code; Luau has no goto). Its registers
// become locals and its basic blocks numbered steps of one loop, each saying which comes next:
//
//     while true do
//         if step < 3 then ...
//
// It reads badly, and it does exactly what the bytecode does, whatever shape that has. A block
// only one other leads to goes right where that one ends, so steps are only the places control
// flow really meets.
//
// A register a closure captures by reference is a cell, a one-field table, since the bytecode can
// give the register a new variable at any point (CLOSEUPVALS), which no scope of a local here
// lines up with. The closures that share it use the cell too (see `Cells`).

use crate::{
    Error,
    ast::{After, BinOp, Capture, Closure, Expr, Field, Function, Stmt, UnOp},
    bytecode::{Chunk, Constant, Op, Proto},
    normalize::{N, decode, ends, falls},
    print::is_identifier,
};

// which functions are written flat, and which upvalues of each function are cells
pub struct Cells {
    pub flat: Vec<bool>,
    pub upvalues: Vec<Vec<bool>>,
}

fn is_fast(op: Op) -> bool {
    matches!(op, Op::FASTCALL | Op::FASTCALL1 | Op::FASTCALL2 | Op::FASTCALL2K | Op::FASTCALL3 | Op::FASTPCALL)
}

fn is_call(op: Op) -> bool {
    matches!(op, Op::CALL | Op::CALLFB)
}

// the function a closure instruction makes
fn made(p: &Proto, n: &N) -> Option<usize> {
    match n.op {
        Op::NEWCLOSURE => p.children.get(n.d as usize).copied(),
        Op::DUPCLOSURE => match p.constants.get(n.d as u16 as usize) {
            Some(Constant::Closure(f)) => Some(*f as usize),
            _ => None,
        },
        _ => None,
    }
}

// Works out which upvalues are cells, starting from the functions that have to be flat. One that
// captures a register for an upvalue that's a cell elsewhere has to make cells as well, so it
// becomes flat too
pub fn cells(chunk: &Chunk, mut flat: Vec<bool>) -> Cells {
    let mut upvalues = chunk.protos.iter().map(|p| vec![false; p.num_upvalues as usize]).collect::<Vec<_>>();
    // (parent, child, the child's upvalue, how it's captured and what)
    let mut sites = Vec::new();
    for (id, p) in chunk.protos.iter().enumerate() {
        let ns = decode(p);
        for k in 0..ns.len() {
            let Some(child) = made(p, &ns[k]).filter(|&c| c < chunk.protos.len()) else { continue };
            for (u, c) in ns[k + 1..].iter().take_while(|n| n.op == Op::CAPTURE).enumerate() {
                if u < upvalues[child].len() && (c.a != 2 || (c.b as usize) < upvalues[id].len()) {
                    sites.push((id, child, u, c.a, c.b as usize));
                }
            }
        }
    }
    loop {
        let mut changed = false;
        for &(parent, child, u, how, what) in &sites {
            match how {
                1 if flat[parent] && !upvalues[child][u] => {
                    upvalues[child][u] = true;
                    changed = true;
                }
                0 | 1 if upvalues[child][u] && !flat[parent] => {
                    flat[parent] = true;
                    changed = true;
                }
                2 if upvalues[child][u] != upvalues[parent][what] => {
                    upvalues[child][u] = true;
                    upvalues[parent][what] = true;
                    changed = true;
                }
                _ => {}
            }
        }
        if !changed {
            return Cells { flat, upvalues };
        }
    }
}

// makes a lifted function's uses of its upvalues that are cells go through them
pub fn use_cells(body: &mut [Stmt], cells: &[bool]) {
    fn expr(e: &mut Expr, cells: &[bool]) {
        match e {
            Expr::Upvalue(u) if cells.get(*u as usize) == Some(&true) => *e = field(Expr::Upvalue(*u)),
            Expr::Index(a, b) | Expr::Binary(_, a, b) => {
                expr(a, cells);
                expr(b, cells);
            }
            Expr::Unary(_, a) => expr(a, cells),
            Expr::IfElse(a, b, c) => {
                expr(a, cells);
                expr(b, cells);
                expr(c, cells);
            }
            Expr::Call { func, args, .. } => {
                expr(func, cells);
                args.iter_mut().for_each(|a| expr(a, cells));
            }
            Expr::MethodCall { object, args, .. } => {
                expr(object, cells);
                args.iter_mut().for_each(|a| expr(a, cells));
            }
            Expr::Table(fields) => fields.iter_mut().for_each(|f| match f {
                Field::Positional(v) => expr(v, cells),
                Field::Keyed(k, v) => {
                    expr(k, cells);
                    expr(v, cells);
                }
            }),
            _ => {}
        }
    }
    for s in body {
        match s {
            Stmt::Local { values, .. } | Stmt::Return(values) | Stmt::GenericFor { values, .. } | Stmt::Class { values, .. } => values.iter_mut().for_each(|v| expr(v, cells)),
            Stmt::Assign { targets, values } => targets.iter_mut().chain(values).for_each(|v| expr(v, cells)),
            Stmt::Call(e) | Stmt::If { cond: e, .. } | Stmt::While { cond: e, .. } | Stmt::Repeat { cond: e, .. } => expr(e, cells),
            Stmt::NumericFor { from, to, step, .. } => {
                expr(from, cells);
                expr(to, cells);
                step.iter_mut().for_each(|s| expr(s, cells));
            }
            _ => {}
        }
        for b in s.bodies_mut() {
            use_cells(b, cells);
        }
    }
}

// what a cell holds
fn field(cell: Expr) -> Expr {
    Expr::Index(Box::new(cell), Box::new(Expr::Number(1.0)))
}

fn index(t: Expr, key: &str) -> Expr {
    Expr::Index(Box::new(t), Box::new(Expr::String(key.as_bytes().to_vec())))
}

fn global(name: &str) -> Expr {
    Expr::Global(name.as_bytes().to_vec())
}

fn call(func: Expr, args: Vec<Expr>, multret: bool) -> Expr {
    Expr::Call { func: Box::new(func), args, multret, at: crate::ast::At(0) }
}

fn binary(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Binary(op, Box::new(a), Box::new(b))
}

fn assign(target: Expr, value: Expr) -> Stmt {
    Stmt::Assign { targets: vec![target], values: vec![value].into() }
}

fn not(e: Expr) -> Expr {
    Expr::Unary(UnOp::Not, Box::new(e))
}

// how deep blocks go into each other before one becomes a step of its own
const DEPTH: usize = 24;

struct Flat<'a> {
    chunk: &'a Chunk,
    id: usize,
    p: &'a Proto,
    ns: Vec<N>,
    cells: &'a Cells,
    // each register's local (or, past what a function has room for, its place in `spill`)
    regs: Vec<Option<u32>>,
    shared: [bool; 256],
    spill: Option<u32>,
    names: Vec<Option<Vec<u8>>>,
    step: Option<u32>,
    // an open list of results kept for later, and whether a numeric loop runs at all
    kept: Option<u32>,
    runs: Option<u32>,
    // blocks: where each starts and ends, by instruction; the number of each that's a step
    starts: Vec<usize>,
    block_at: Vec<usize>,
    label: Vec<Option<usize>>,
    // the first register of an open list on the way into each block, and the blocks where that
    // differs by the way there
    open_in: Vec<Option<u8>>,
    // the registers read later, after each instruction
    live: Vec<crate::liveness::Regs>,
    unclear: Vec<bool>,
    // FORGLOOPs over a table whose first register something still reads after them
    leaves_nil: Vec<bool>,
}

// an open list, while it's still the expression that makes it, or in `kept`
enum Open {
    Expr(u8, Expr),
    Kept(u8),
    // in `kept`, but from a register that depends on the way here
    Unclear,
}

pub fn lift(chunk: &Chunk, id: usize, cells: &Cells) -> Result<Function, Error> {
    let p = &chunk.protos[id];
    let err = |what: &str| Error::Unsupported { proto: id, pc: 0, what: what.into() };
    let mut ns = decode(p);
    // (as the other lifter checks: bytecode broken on purpose stops here)
    for (n, i) in ns.iter().zip(p.insns()) {
        if i.target().is_some() && n.target.is_none() {
            return Err(err("a jump out of the function or into an instruction"));
        }
        if matches!(n.op, Op::GETUPVAL | Op::SETUPVAL) && n.b >= p.num_upvalues || n.op == Op::CAPTURE && n.a == 2 && n.b >= p.num_upvalues {
            return Err(err("an upvalue the function doesn't have"));
        }
    }
    for n in ns.iter_mut() {
        if is_fast(n.op) || matches!(n.op, Op::NOP | Op::COVERAGE | Op::PREPVARARGS) {
            n.gone = true;
            n.target = None;
        }
    }
    let n = ns.len();
    if n == 0 {
        return Err(err("no code"));
    }
    // For a table, FORGPREP leaves nil where the iterator would be, which tells FORGLOOP to walk it
    // itself. `next` does the same there, except where other code gets to read that register
    let mut leaves_nil = vec![false; n];
    let highest = crate::simplify::highest_list(&ns);
    // (a closure that shares it can read it any time)
    let captured = |a: u8| ns.iter().any(|i| !i.gone && i.op == Op::CAPTURE && i.a == 1 && i.b == a);
    for (a, t) in ns.iter().filter(|i| i.op == Op::FORGPREP && !i.gone).filter_map(|i| Some((i.a, i.target?))) {
        if captured(a) {
            leaves_nil[t] = true;
            continue;
        }
        let mut seen = vec![false; n];
        let mut work = vec![t];
        while let Some(k) = work.pop() {
            if std::mem::replace(&mut seen[k], true) {
                continue;
            }
            let own = ns[k].op == Op::FORGLOOP && ns[k].a == a;
            if !own && crate::simplify::reads(&ns, k, highest).has(a) {
                leaves_nil[t] = true;
                break;
            }
            if !crate::simplify::writes(&ns[k]).has(a) {
                work.extend(crate::simplify::next_of(&ns, k).into_iter().chain(crate::simplify::jump_of(&ns, k)));
            }
        }
    }
    // what runs, and where blocks start
    let mut reached = vec![false; n];
    let mut leader = vec![false; n + 1];
    leader[0] = true;
    let mut work = vec![0];
    while let Some(k) = work.pop() {
        if k >= n {
            return Err(err("code that runs off its end"));
        }
        if std::mem::replace(&mut reached[k], true) {
            continue;
        }
        if let Some(t) = ns[k].target {
            leader[t] = true;
            leader[k + 1] = true;
            work.push(t);
        }
        if ns[k].gone || falls(&ns[k]) {
            work.push(k + 1);
        }
    }
    let starts = (0..n).filter(|&k| leader[k] && reached[k]).collect::<Vec<_>>();
    let mut block_at = vec![usize::MAX; n + 1];
    for (b, &s) in starts.iter().enumerate() {
        block_at[s] = b;
    }
    let mut shared = [false; 256];
    for (n, _) in ns.iter().zip(&reached).filter(|(n, r)| **r && n.op == Op::CAPTURE && n.a == 1) {
        shared[n.b as usize] = true;
    }
    let mut f = Flat {
        chunk,
        id,
        p,
        cells,
        regs: vec![None; 256],
        shared,
        spill: None,
        names: Vec::new(),
        step: None,
        kept: None,
        runs: None,
        label: vec![None; starts.len()],
        live: crate::simplify::live_after(&ns),
        open_in: vec![None; starts.len()],
        unclear: vec![false; starts.len()],
        leaves_nil,
        starts,
        block_at,
        ns,
    };
    let mut body = Vec::new();
    // parameters, then every other register the code names, declared up front
    let params = (0..p.num_params).map(|_| f.local()).collect::<Vec<_>>();
    let mut used = [false; 256];
    let mut widest = 0;
    for (k, n) in f.ns.iter().enumerate() {
        if reached[k] && !n.gone {
            let mut m = *n;
            // (an open list's end isn't a register)
            if is_call(m.op) || matches!(m.op, Op::RETURN | Op::GETVARARGS | Op::SETLIST) {
                m.op = if is_call(m.op) { Op::CALL } else { m.op };
                widest = widest.max(m.b as usize).max(m.c as usize);
            }
            for r in crate::normalize::regs_of(&m) {
                used[r as usize] = true;
            }
        }
    }
    let count = (p.num_params as usize..256).filter(|&r| used[r]).count();
    // (a function has 200 locals and 255 registers, and calls need some of those)
    let room = 180usize.min(235usize.saturating_sub(widest)).saturating_sub(p.num_params as usize);
    let (mut plain, mut cell) = (Vec::new(), Vec::new());
    for r in 0..256 {
        if r < p.num_params as usize {
            if f.shared[r] {
                let l = f.local();
                f.regs[r] = Some(l);
                body.push(Stmt::Local { locals: vec![l], values: vec![Expr::Table(vec![Field::Positional(Expr::Local(params[r]))])].into() });
            } else {
                f.regs[r] = Some(params[r]);
            }
        } else if used[r] && plain.len() + cell.len() < room {
            let l = f.local();
            f.regs[r] = Some(l);
            if f.shared[r] { cell.push(l) } else { plain.push(l) }
        }
    }
    if count > room {
        let l = f.local();
        f.spill = Some(l);
        body.push(Stmt::Local { locals: vec![l], values: vec![Expr::Table(Vec::new())].into() });
        for r in (p.num_params as usize..256).filter(|&r| used[r] && f.regs[r].is_none() && f.shared[r]) {
            body.push(assign(f.cell(r as u8), Expr::Table(Vec::new())));
        }
    }
    if !plain.is_empty() {
        body.push(Stmt::Local { locals: plain, values: Vec::new().into() });
    }
    for l in cell {
        body.push(Stmt::Local { locals: vec![l], values: vec![Expr::Table(Vec::new())].into() });
    }
    f.open_lists();
    // the blocks more than one other leads to, or that lead to themselves, are steps
    let mut into = vec![0usize; f.starts.len()];
    into[0] = 1;
    for b in 0..f.starts.len() {
        for s in f.next(b) {
            into[s] += 1;
        }
    }
    let mut steps = (0..f.starts.len()).filter(|&b| into[b] > 1 || b == 0 && into[0] > 1).collect::<Vec<_>>();
    for (i, &b) in steps.iter().enumerate() {
        f.label[b] = Some(i + 1);
    }
    // (blocks nested too deep become steps as they come up)
    let mut code = Vec::new();
    let first = if f.label[0].is_some() { f.go(0, 0, &mut steps)? } else { f.block(0, 0, &mut steps)? };
    let mut i = 0;
    while i < steps.len() {
        let b = steps[i];
        code.push(f.block(b, 0, &mut steps)?);
        i += 1;
    }
    for l in [f.step, f.kept, f.runs].into_iter().flatten() {
        body.push(Stmt::Local { locals: vec![l], values: Vec::new().into() });
    }
    body.extend(first);
    if !code.is_empty() {
        let step = f.step;
        let mut code = code.into_iter().map(Some).collect::<Vec<_>>();
        let n = code.len();
        body.push(Stmt::While { cond: Expr::Bool(true), body: tree(step, &mut code, 1, n + 1), at: crate::ast::At(0) });
    }
    Ok(Function { params, is_vararg: p.is_vararg, body, names: f.names, regs: Vec::new(), types: Vec::new(), upvalue_types: Vec::new(), beside: Vec::new(), by_value: Vec::new() })
}

// the steps from `from` up to `to`, found by halves
fn tree(step: Option<u32>, code: &mut [Option<Vec<Stmt>>], from: usize, to: usize) -> Vec<Stmt> {
    let Some(step) = step.filter(|_| to - from > 1) else { return code[from - 1].take().unwrap_or_default() };
    let mid = (from + to) / 2;
    vec![Stmt::If {
        cond: binary(BinOp::Lt, Expr::Local(step), Expr::Number(mid as f64)),
        then_body: tree(Some(step), code, from, mid),
        else_body: tree(Some(step), code, mid, to),
        after: After::Unknown,
        at: crate::ast::At(0),
    }]
}

impl Flat<'_> {
    fn err<T>(&self, k: usize, what: impl Into<String>) -> Result<T, Error> {
        Err(Error::Unsupported { proto: self.id, pc: self.ns.get(k).map_or(0, |n| n.old_pc), what: what.into() })
    }

    fn local(&mut self) -> u32 {
        self.names.push(None);
        self.names.len() as u32 - 1
    }

    fn step(&mut self) -> u32 {
        if self.step.is_none() {
            self.step = Some(self.local());
        }
        self.step.unwrap()
    }

    fn kept(&mut self) -> u32 {
        if self.kept.is_none() {
            self.kept = Some(self.local());
        }
        self.kept.unwrap()
    }

    // where a register lives: a local, or the cell in it
    fn cell(&self, r: u8) -> Expr {
        match (self.regs[r as usize], self.spill) {
            (Some(l), _) => Expr::Local(l),
            (None, Some(s)) => Expr::Index(Box::new(Expr::Local(s)), Box::new(Expr::Number(r as f64))),
            // (one nothing reachable names)
            (None, None) => Expr::Nil,
        }
    }

    fn reg(&self, r: u8) -> Expr {
        if self.shared[r as usize] { field(self.cell(r)) } else { self.cell(r) }
    }

    fn upvalue(&self, u: u8) -> Expr {
        if self.cells.upvalues[self.id][u as usize] { field(Expr::Upvalue(u)) } else { Expr::Upvalue(u) }
    }

    fn constant(&self, k: usize, i: u32) -> Result<Expr, Error> {
        match self.p.constants.get(i as usize) {
            Some(Constant::Nil) => Ok(Expr::Nil),
            Some(Constant::Boolean(b)) => Ok(Expr::Bool(*b)),
            Some(Constant::Number(n)) if !n.is_nan() || matches!(n.to_bits(), 0xfff8_0000_0000_0000 | 0x7ff8_0000_0000_0000) => Ok(Expr::Number(*n)),
            Some(Constant::String(s)) => Ok(Expr::String(s.clone())),
            Some(Constant::Vector(v)) => Ok(Expr::Vector(*v)),
            other => self.err(k, format!("constant {other:?}")),
        }
    }

    fn string(&self, k: usize, i: u32) -> Result<Vec<u8>, Error> {
        self.p.string(i).map(<[u8]>::to_vec).ok_or_else(|| self.err::<()>(k, "a name that isn't a string").unwrap_err())
    }

    fn global(&self, k: usize, i: u32) -> Result<Expr, Error> {
        let name = self.string(k, i)?;
        if !is_identifier(&name) {
            return self.err(k, "a global whose name is not an identifier");
        }
        Ok(Expr::Global(name))
    }

    // a block's instructions, up to where the next begins or control leaves
    fn end(&self, b: usize) -> usize {
        let mut k = self.starts[b];
        loop {
            let n = &self.ns[k];
            if !n.gone && (n.target.is_some() || ends(n)) || self.block_at.get(k + 1).is_none_or(|&x| x != usize::MAX) {
                return k;
            }
            k += 1;
        }
    }

    // where a block goes: on the jump taken, and on
    fn next(&self, b: usize) -> Vec<usize> {
        let k = self.end(b);
        let n = &self.ns[k];
        let mut out = Vec::new();
        if let Some(t) = n.target {
            out.push(self.block_at[t]);
        }
        if n.gone || falls(n) {
            out.push(self.block_at[k + 1]);
        }
        out
    }

    // An open list can be made in one block and read in another. Where ways there have it start at
    // different registers it's kept from the lowest of them (see `leave`). A way without one (junk
    // behind a branch that's never taken) can't get to its reader, so it has no say
    fn open_lists(&mut self) {
        let blocks = self.starts.len();
        // (the lowest and highest register it starts at, on the way in)
        let mut ways: Vec<Option<(u8, u8)>> = vec![None; blocks];
        loop {
            let mut changed = false;
            for b in 0..blocks {
                let mut open = ways[b];
                for n in self.ns[self.starts[b]..=self.end(b)].iter().filter(|n| !n.gone) {
                    match n.op {
                        op if is_call(op) => open = (n.c == 0).then_some((n.a, n.a)),
                        Op::GETVARARGS if n.b == 0 => open = Some((n.a, n.a)),
                        Op::SETLIST if n.c == 0 => open = None,
                        _ => {}
                    }
                }
                let Some((mut low, high)) = open else { continue };
                let next = self.next(b);
                low = next.iter().filter_map(|&s| ways[s]).fold(low, |l, w| l.min(w.0));
                for s in next {
                    let joined = Some((low, ways[s].map_or(high, |w| w.1.max(high))));
                    if ways[s] != joined {
                        ways[s] = joined;
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        for b in 0..blocks {
            let Some((low, high)) = ways[b] else { continue };
            self.open_in[b] = Some(low);
            // (a register that's in the list already on one way can't change on another)
            for n in self.ns[self.starts[b]..=self.end(b)].iter().filter(|n| !n.gone) {
                let writes = crate::liveness::writes(&crate::bytecode::Insn::from_parts(n.op, n.a, n.b, n.c, n.aux, 0).besides(self.p.own));
                if is_call(n.op) || n.op == Op::SETLIST && n.c == 0 || n.op == Op::GETVARARGS && n.b == 0 {
                    break;
                }
                self.unclear[b] |= (low..high).any(|r| writes.has(r));
            }
        }
    }

    // a list still open at a block's end goes with whoever comes next
    fn leave(&mut self, b: usize, open: Option<Open>, out: &mut Vec<Stmt>) {
        let from = self.next(b).into_iter().filter_map(|s| self.open_in[s]).min();
        let start = match open {
            Some(Open::Expr(start, e)) => {
                let kept = self.kept();
                out.push(assign(Expr::Local(kept), call(index(global("table"), "pack"), vec![e], false)));
                start
            }
            Some(Open::Kept(start)) => start,
            _ => return,
        };
        if let Some(from) = from.filter(|&f| f < start) {
            let mut values = (from..start).map(|r| self.reg(r)).collect::<Vec<_>>();
            values.push(self.unpacked());
            let kept = self.kept();
            out.push(assign(Expr::Local(kept), call(index(global("table"), "pack"), values, false)));
        }
    }

    // control going on to block b: its code, or its number
    fn go(&mut self, b: usize, depth: usize, steps: &mut Vec<usize>) -> Result<Vec<Stmt>, Error> {
        if self.label[b].is_none() {
            if depth < DEPTH {
                return self.block(b, depth + 1, steps);
            }
            steps.push(b);
            self.label[b] = Some(steps.len());
        }
        let step = self.step();
        Ok(vec![assign(Expr::Local(step), Expr::Number(self.label[b].unwrap() as f64))])
    }

    fn block(&mut self, b: usize, depth: usize, steps: &mut Vec<usize>) -> Result<Vec<Stmt>, Error> {
        let (start, end) = (self.starts[b], self.end(b));
        let mut out = Vec::new();
        let mut open = self.open_in[b].map(|r| if self.unclear[b] { Open::Unclear } else { Open::Kept(r) });
        let mut k = start;
        while k <= end {
            if !self.ns[k].gone && (self.ns[k].target.is_some() || ends(&self.ns[k])) && self.ns[k].op != Op::RETURN {
                break;
            }
            k += self.straight(k, end, &mut open, &mut out)?;
        }
        if self.ns[end].op != Op::RETURN {
            self.leave(b, open, &mut out);
        }
        let n = self.ns[end];
        if n.op == Op::RETURN && !n.gone {
            return Ok(out);
        }
        if n.gone || n.target.is_none() {
            let on = self.block_at[end + 1];
            out.extend(self.go(on, depth, steps)?);
            return Ok(out);
        }
        let to = self.block_at[n.target.unwrap()];
        if ends(&n) && !matches!(n.op, Op::FORGPREP | Op::FORGPREP_INEXT | Op::FORGPREP_NEXT) {
            if n.op == Op::LOADB {
                out.push(assign(self.reg(n.a), Expr::Bool(n.b != 0)));
            }
            out.extend(self.go(to, depth, steps)?);
            return Ok(out);
        }
        let on = |f: &Self| f.block_at[end + 1];
        // (condition, where it goes when that holds, where when not)
        let (cond, yes, other) = match n.op {
            Op::FORGPREP | Op::FORGPREP_INEXT | Op::FORGPREP_NEXT => {
                if n.op == Op::FORGPREP {
                    self.iterate(n.a, self.leaves_nil[n.target.unwrap()], &mut out);
                }
                out.extend(self.go(to, depth, steps)?);
                return Ok(out);
            }
            Op::JUMPIF => (self.reg(n.a), to, on(self)),
            Op::JUMPIFNOT => (self.reg(n.a), on(self), to),
            Op::JUMPIFEQ => (binary(BinOp::Eq, self.reg(n.a), self.reg(n.aux as u8)), to, on(self)),
            Op::JUMPIFNOTEQ => (binary(BinOp::Eq, self.reg(n.a), self.reg(n.aux as u8)), on(self), to),
            Op::JUMPIFLE => (binary(BinOp::Le, self.reg(n.a), self.reg(n.aux as u8)), to, on(self)),
            Op::JUMPIFNOTLE => (binary(BinOp::Le, self.reg(n.a), self.reg(n.aux as u8)), on(self), to),
            Op::JUMPIFLT => (binary(BinOp::Lt, self.reg(n.a), self.reg(n.aux as u8)), to, on(self)),
            Op::JUMPIFNOTLT => (binary(BinOp::Lt, self.reg(n.a), self.reg(n.aux as u8)), on(self), to),
            Op::JUMPXEQKNIL | Op::JUMPXEQKB | Op::JUMPXEQKN | Op::JUMPXEQKS => {
                let value = match n.op {
                    Op::JUMPXEQKNIL => Expr::Nil,
                    Op::JUMPXEQKB => Expr::Bool(n.aux & 1 != 0),
                    _ => self.constant(end, n.aux & 0xff_ffff)?,
                };
                let cond = binary(BinOp::Eq, self.reg(n.a), value);
                if n.aux >> 31 == 0 { (cond, to, on(self)) } else { (cond, on(self), to) }
            }
            Op::FORNPREP => {
                // the loop's own rules decide whether it runs, and what's wrong with its bounds
                if self.runs.is_none() {
                    self.runs = Some(self.local());
                }
                let runs = Expr::Local(self.runs.unwrap());
                let var = self.local();
                out.push(assign(runs.clone(), Expr::Bool(false)));
                out.push(Stmt::NumericFor {
                    var,
                    from: self.reg(n.a + 2),
                    to: self.reg(n.a),
                    step: Some(self.reg(n.a + 1)),
                    body: vec![assign(self.reg(n.a + 2), Expr::Local(var)), assign(runs.clone(), Expr::Bool(true)), Stmt::Break],
                    at: crate::ast::At(0),
                });
                (runs, on(self), to)
            }
            Op::FORNLOOP => {
                let (limit, step, at) = (self.reg(n.a), self.reg(n.a + 1), self.reg(n.a + 2));
                out.push(assign(at.clone(), binary(BinOp::Add, at.clone(), step.clone())));
                let up = binary(BinOp::Le, at.clone(), limit.clone());
                let down = binary(BinOp::Le, limit, at);
                let cond = Expr::IfElse(Box::new(binary(BinOp::Gt, step, Expr::Number(0.0))), Box::new(up), Box::new(down));
                (cond, to, on(self))
            }
            Op::FORGLOOP => {
                let count = ((n.aux & 0xff) as u8).max(1);
                let targets = (0..count).map(|i| self.reg(n.a + 3 + i)).collect::<Vec<_>>();
                let g = self.reg(n.a);
                let f = if self.leaves_nil[end] {
                    Expr::IfElse(Box::new(binary(BinOp::Eq, g.clone(), Expr::Nil)), Box::new(global("next")), Box::new(g))
                } else {
                    g
                };
                let got = call(f, vec![self.reg(n.a + 1), self.reg(n.a + 2)], count > 1);
                out.push(Stmt::Assign { targets, values: vec![got].into() });
                let cond = binary(BinOp::Ne, self.reg(n.a + 3), Expr::Nil);
                let mut then_body = vec![assign(self.reg(n.a + 2), self.reg(n.a + 3))];
                then_body.extend(self.go(to, depth, steps)?);
                let on = on(self);
                let else_body = self.go(on, depth, steps)?;
                out.push(Stmt::If { cond, then_body, else_body, after: After::Unknown, at: crate::ast::At(0) });
                return Ok(out);
            }
            op => return self.err(end, op.name()),
        };
        let then_body = self.go(yes, depth, steps)?;
        let else_body = self.go(other, depth, steps)?;
        out.push(Stmt::If { cond, then_body, else_body, after: After::Unknown, at: crate::ast::At(0) });
        Ok(out)
    }

    // What FORGPREP makes of a value that isn't a function: its __iter's results, or `next` over
    // a table (nil where that shows, see leaves_nil). Anything else is an error, which a loop over
    // it gives
    fn iterate(&mut self, a: u8, leaves_nil: bool, out: &mut Vec<Stmt>) {
        let (g, s, c) = (self.reg(a), self.reg(a + 1), self.reg(a + 2));
        let is = |e: Expr, name: &str| binary(BinOp::Eq, call(global("type"), vec![e], false), Expr::String(name.as_bytes().to_vec()));
        let meta = self.local();
        let item = self.local();
        let m = Expr::Local(meta);
        let targets = vec![g.clone(), s, c];
        let has = |key: &str| binary(BinOp::And, is(m.clone(), "table"), index(m.clone(), key));
        out.push(Stmt::If {
            after: After::Unknown,
            cond: not(is(g.clone(), "function")),
            then_body: vec![
                Stmt::Local { locals: vec![meta], values: vec![call(global("getmetatable"), vec![g.clone()], false)].into() },
                Stmt::If {
                    after: After::Unknown,
                    cond: has("__iter"),
                    then_body: vec![Stmt::Assign { targets: targets.clone(), values: vec![call(index(m.clone(), "__iter"), vec![g.clone()], true)].into() }],
                    else_body: vec![Stmt::If {
                        cond: not(has("__call")),
                        after: After::Unknown,
                        then_body: vec![Stmt::If {
                            after: After::Unknown,
                            cond: is(g.clone(), "table"),
                            then_body: vec![Stmt::Assign { targets, values: vec![if leaves_nil { Expr::Nil } else { global("next") }, g.clone(), Expr::Nil].into() }],
                            else_body: vec![Stmt::GenericFor { vars: vec![item], values: vec![g].into(), body: vec![Stmt::Break] }],
                            at: crate::ast::At(0),
                        }],
                        else_body: Vec::new(),
                        at: crate::ast::At(0),
                    }],
                    at: crate::ast::At(0),
                },
            ],
            else_body: Vec::new(),
            at: crate::ast::At(0),
        });
    }

    // the registers from `from` on, up to where an open list starts, and the list
    fn list(&mut self, k: usize, from: u8, open: &mut Option<Open>, out: &mut Vec<Stmt>) -> Result<Vec<Expr>, Error> {
        let (start, last) = match open.take() {
            Some(Open::Expr(start, e)) => {
                // (a register the list's own call could change is read after it, so then it's made
                // first)
                if (from..start).any(|r| self.shared[r as usize]) {
                    let kept = self.kept();
                    out.push(assign(Expr::Local(kept), call(index(global("table"), "pack"), vec![e], false)));
                    (start, self.unpacked())
                } else {
                    (start, e)
                }
            }
            Some(Open::Kept(start)) => (start, self.unpacked()),
            // (only on a way nothing ever takes: any code will do)
            None => (from, self.unpacked()),
            Some(Open::Unclear) => return self.err(k, "an open list whose registers change on the way"),
        };
        if start < from {
            return self.err(k, "an open list that starts before what reads it");
        }
        let mut values = (from..start).map(|r| self.reg(r)).collect::<Vec<_>>();
        values.push(last);
        Ok(values)
    }

    fn unpacked(&mut self) -> Expr {
        let kept = Expr::Local(self.kept());
        call(index(global("table"), "unpack"), vec![kept.clone(), Expr::Number(1.0), index(kept, "n")], true)
    }

    // One instruction that isn't a jump (or a few that belong together); returns how many it took
    fn straight(&mut self, k: usize, end: usize, open: &mut Option<Open>, out: &mut Vec<Stmt>) -> Result<usize, Error> {
        use Op::*;
        let n = self.ns[k];
        if n.gone {
            return Ok(1);
        }
        let (a, b, c) = (n.a, n.b, n.c);
        // a list waiting for its reader: only what can't change it, or be changed by it, comes first
        let reads_list = is_call(n.op) && b == 0 || n.op == RETURN && b == 0 || n.op == SETLIST && c == 0;
        if !reads_list && matches!(open, Some(Open::Expr(..))) && !matches!(n.op, GETIMPORT | LOADNIL | LOADB | LOADN | LOADK | LOADKX) {
            let Some(Open::Expr(start, e)) = open.take() else { unreachable!() };
            let kept = self.kept();
            out.push(assign(Expr::Local(kept), call(index(global("table"), "pack"), vec![e], false)));
            *open = Some(Open::Kept(start));
        }
        let mut used = 1;
        let arith = |op| match op {
            ADD | ADDK => BinOp::Add,
            SUB | SUBK | SUBRK => BinOp::Sub,
            MUL | MULK => BinOp::Mul,
            DIV | DIVK | DIVRK => BinOp::Div,
            IDIV | IDIVK => BinOp::IDiv,
            MOD | MODK => BinOp::Mod,
            POW | POWK => BinOp::Pow,
            AND | ANDK => BinOp::And,
            _ => BinOp::Or,
        };
        let value = match n.op {
            LOADNIL => Expr::Nil,
            LOADB => Expr::Bool(b != 0),
            LOADN => Expr::Number(n.d as f64),
            LOADK => self.constant(k, n.d as u16 as u32)?,
            LOADKX => self.constant(k, n.aux)?,
            MOVE => self.reg(b),
            GETGLOBAL => self.global(k, n.aux)?,
            SETGLOBAL => {
                out.push(assign(self.global(k, n.aux)?, self.reg(a)));
                return Ok(1);
            }
            GETUPVAL => self.upvalue(b),
            SETUPVAL => {
                out.push(assign(self.upvalue(b), self.reg(a)));
                return Ok(1);
            }
            CLOSEUPVALS => {
                for r in a..=255 {
                    if self.shared[r as usize] {
                        out.push(assign(self.cell(r), Expr::Table(vec![Field::Positional(self.reg(r))])));
                    }
                }
                return Ok(1);
            }
            GETIMPORT => {
                let Some(Constant::Import(path)) = self.p.constants.get(n.d as u16 as usize) else { return self.err(k, "GETIMPORT of a non-import constant") };
                let Some((&root, rest)) = path.split_first() else { return self.err(k, "an empty import path") };
                let mut e = self.global(k, root)?;
                for &part in rest {
                    e = Expr::Index(Box::new(e), Box::new(Expr::String(self.string(k, part)?)));
                }
                e
            }
            GETTABLE => Expr::Index(Box::new(self.reg(b)), Box::new(self.reg(c))),
            GETTABLEKS | GETUDATAKS => {
                let key = self.string(k, if n.op == GETUDATAKS { n.aux & 0xffff } else { n.aux })?;
                Expr::Index(Box::new(self.reg(b)), Box::new(Expr::String(key)))
            }
            GETTABLEN => Expr::Index(Box::new(self.reg(b)), Box::new(Expr::Number(c as f64 + 1.0))),
            SETTABLE => {
                out.push(assign(Expr::Index(Box::new(self.reg(b)), Box::new(self.reg(c))), self.reg(a)));
                return Ok(1);
            }
            SETTABLEKS | SETUDATAKS => {
                let key = self.string(k, if n.op == SETUDATAKS { n.aux & 0xffff } else { n.aux })?;
                out.push(assign(Expr::Index(Box::new(self.reg(b)), Box::new(Expr::String(key))), self.reg(a)));
                return Ok(1);
            }
            SETTABLEN => {
                out.push(assign(Expr::Index(Box::new(self.reg(b)), Box::new(Expr::Number(c as f64 + 1.0))), self.reg(a)));
                return Ok(1);
            }
            ADD | SUB | MUL | DIV | MOD | POW | IDIV | AND | OR => binary(arith(n.op), self.reg(b), self.reg(c)),
            ADDK | SUBK | MULK | DIVK | MODK | POWK | IDIVK | ANDK | ORK => binary(arith(n.op), self.reg(b), self.constant(k, c as u32)?),
            SUBRK | DIVRK => binary(arith(n.op), self.constant(k, b as u32)?, self.reg(c)),
            CONCAT => {
                if c < b {
                    return self.err(k, "a CONCAT over no registers");
                }
                let mut e = self.reg(c);
                for r in (b..c).rev() {
                    e = binary(BinOp::Concat, self.reg(r), e);
                }
                e
            }
            NOT => not(self.reg(b)),
            MINUS => Expr::Unary(UnOp::Neg, Box::new(self.reg(b))),
            LENGTH => Expr::Unary(UnOp::Len, Box::new(self.reg(b))),
            NEWTABLE => {
                if let Some((took, table)) = self.whole_table(k, end) {
                    // (the values are all in registers by the time the table is filled)
                    for j in k + 1..k + took - 1 {
                        self.straight(j, end, open, out)?;
                    }
                    used = took;
                    table
                } else {
                    let keys = self.keys_ahead(k, end);
                    if b != 0 && !keys.is_empty() {
                        Expr::Table(keys.into_iter().map(|s| Field::Keyed(Expr::String(s), Expr::Nil)).collect())
                    } else if n.aux != 0 {
                        call(index(global("table"), "create"), vec![Expr::Number(n.aux as f64)], false)
                    } else {
                        Expr::Table(Vec::new())
                    }
                }
            }
            DUPTABLE => {
                let Some(Constant::Table(keys)) = self.p.constants.get(n.d as u16 as usize) else { return self.err(k, "DUPTABLE of a non-table constant") };
                let mut fields = Vec::new();
                for &(key, v) in keys {
                    let v = v.map_or(Ok(Expr::Nil), |v| self.constant(k, v))?;
                    fields.push(Field::Keyed(self.constant(k, key)?, v));
                }
                Expr::Table(fields)
            }
            SETLIST => {
                let table = self.reg(a);
                if c == 0 {
                    let values = self.list(k, b, open, out)?;
                    let kept = self.kept();
                    out.push(assign(Expr::Local(kept), call(index(global("table"), "pack"), values, false)));
                    let kept = Expr::Local(kept);
                    let args = vec![kept.clone(), Expr::Number(1.0), index(kept, "n"), Expr::Number(n.aux as f64), table];
                    out.push(Stmt::Call(call(index(global("table"), "move"), args, false)));
                    // (the values stay in their registers, and rewritten code can read them there)
                    let live = self.live[k];
                    for r in live.iter().filter(|&r| r >= b && !self.p.own.has(r)) {
                        let kept = Expr::Local(self.kept());
                        out.push(assign(self.reg(r), Expr::Index(Box::new(kept), Box::new(Expr::Number((r - b) as f64 + 1.0)))));
                    }
                } else {
                    for i in 0..c - 1 {
                        out.push(assign(Expr::Index(Box::new(table.clone()), Box::new(Expr::Number(n.aux as f64 + i as f64))), self.reg(b + i)));
                    }
                }
                return Ok(1);
            }
            GETVARARGS => {
                match b {
                    0 => *open = Some(Open::Expr(a, Expr::VarArg { multret: true })),
                    1 => {}
                    2 => out.push(assign(self.reg(a), Expr::VarArg { multret: false })),
                    _ => out.push(Stmt::Assign { targets: (a..a + b - 1).map(|r| self.reg(r)).collect(), values: vec![Expr::VarArg { multret: true }].into() }),
                }
                return Ok(1);
            }
            NAMECALL | NAMECALLUDATA => {
                let key = self.string(k, if n.op == NAMECALLUDATA { n.aux & 0xffff } else { n.aux })?;
                let next = (k + 1..=end).find(|&j| !self.ns[j].gone).filter(|&j| is_call(self.ns[j].op) && self.ns[j].a == a);
                let Some(next) = next.filter(|_| is_identifier(&key)) else {
                    let object = self.reg(b);
                    out.push(Stmt::Assign {
                        targets: vec![self.reg(a + 1), self.reg(a)],
                        values: vec![object.clone(), Expr::Index(Box::new(object), Box::new(Expr::String(key)))].into(),
                    });
                    return Ok(1);
                };
                let m = self.ns[next];
                let args = if m.b == 0 { self.list(next, a + 2, open, out)? } else { (a + 2..a + m.b.max(2)).map(|r| self.reg(r)).collect() };
                let made = Expr::MethodCall { object: Box::new(self.reg(b)), method: key, args, multret: m.c == 0 || m.c > 2, at: crate::ast::At(0) };
                self.results(a, m.c, made, open, out);
                return Ok(next - k + 1);
            }
            CALL | CALLFB => {
                let args = if b == 0 { self.list(k, a + 1, open, out)? } else { (a + 1..a + b).map(|r| self.reg(r)).collect() };
                let made = call(self.reg(a), args, c == 0 || c > 2);
                self.results(a, c, made, open, out);
                return Ok(1);
            }
            RETURN => {
                let values = if b == 0 { self.list(k, a, open, out)? } else { (a..a + b - 1).map(|r| self.reg(r)).collect() };
                // (one call returned alone: every value of it, as an open list is)
                out.push(Stmt::Return(values.into()));
                return Ok(1);
            }
            NEWCLOSURE | DUPCLOSURE => return self.closure(k, out),
            op => return self.err(k, op.name()),
        };
        out.push(assign(self.reg(a), value));
        Ok(used)
    }

    fn results(&mut self, a: u8, c: u8, made: Expr, open: &mut Option<Open>, out: &mut Vec<Stmt>) {
        match c {
            0 => *open = Some(Open::Expr(a, made)),
            1 => out.push(Stmt::Call(made)),
            _ => out.push(Stmt::Assign { targets: (a..a + c - 1).map(|r| self.reg(r)).collect(), values: vec![made].into() }),
        }
    }

    // A table made and filled by one SETLIST in the same block, with nothing looking at it in
    // between: a constructor, whose array is as long as the bytecode's
    fn whole_table(&self, k: usize, end: usize) -> Option<(usize, Expr)> {
        let a = self.ns[k].a;
        if self.shared[a as usize] {
            return None;
        }
        for j in k + 1..=end {
            let n = &self.ns[j];
            if n.gone {
                continue;
            }
            if n.op == Op::SETLIST && n.a == a {
                return (n.c > 0 && n.aux == 1).then(|| (j - k + 1, Expr::Table((0..n.c - 1).map(|i| Field::Positional(self.reg(n.b + i))).collect())));
            }
            // (a call or a jump in between could be anything's: those stay as they are)
            if n.target.is_some() || is_call(n.op) || matches!(n.op, Op::NAMECALL | Op::NAMECALLUDATA | Op::NEWCLOSURE | Op::DUPCLOSURE | Op::CAPTURE | Op::NEWTABLE) || crate::normalize::regs_of(n).contains(&a) {
                return None;
            }
        }
        None
    }

    // The string keys a new table is given next, in order: a table that starts out with them keeps
    // them in the places the bytecode's own does, which is the order `next` visits them in
    fn keys_ahead(&self, k: usize, end: usize) -> Vec<Vec<u8>> {
        let a = self.ns[k].a;
        let room = if self.ns[k].b == 0 { 0 } else { 1usize << (self.ns[k].b - 1).min(8) };
        let mut keys = Vec::new();
        for n in &self.ns[k + 1..=end] {
            if n.gone {
                continue;
            }
            if n.op == Op::SETTABLEKS && n.b == a && n.a != a {
                match self.p.string(n.aux) {
                    Some(s) if keys.len() < room && !keys.contains(&s.to_vec()) => keys.push(s.to_vec()),
                    _ => break,
                }
            } else if crate::normalize::regs_of(n).contains(&a) || matches!(n.op, Op::RETURN) {
                break;
            }
        }
        keys
    }

    // A closure takes what it captures as it is now: values in locals of their own, and the cells
    // the registers are at the moment
    fn closure(&mut self, k: usize, out: &mut Vec<Stmt>) -> Result<usize, Error> {
        let n = self.ns[k];
        let Some(proto) = made(self.p, &n).filter(|&c| c < self.chunk.protos.len()) else { return self.err(k, "a closure of no function") };
        let captured = self.ns[k + 1..].iter().take_while(|n| n.op == Op::CAPTURE).copied().collect::<Vec<_>>();
        let cells = &self.cells.upvalues[proto];
        if captured.len() != cells.len() {
            return self.err(k, "capture count differs from the function's upvalues");
        }
        let mut inner = Vec::new();
        let mut captures = Vec::new();
        // the function captures itself by value: it's set before its captures are
        let mut itself = None;
        for (c, &is_cell) in captured.iter().zip(cells) {
            captures.push(match c.a {
                0 if c.b == n.a => {
                    let l = match itself {
                        Some((l, _)) => l,
                        None => {
                            let l = self.names.len() as u32;
                            self.names.push(None);
                            inner.push(Stmt::Local { locals: vec![l], values: if is_cell { vec![Expr::Table(Vec::new())].into() } else { Vec::new().into() } });
                            itself = Some((l, is_cell));
                            l
                        }
                    };
                    Capture::Local(l)
                }
                0 | 1 => {
                    let l = self.names.len() as u32;
                    self.names.push(None);
                    let value = match (c.a, is_cell) {
                        (1, true) => self.cell(c.b),
                        (0, true) => Expr::Table(vec![Field::Positional(self.reg(c.b))]),
                        (0, false) => self.reg(c.b),
                        _ => return self.err(k, "a capture by reference that isn't a cell"),
                    };
                    inner.push(Stmt::Local { locals: vec![l], values: vec![value].into() });
                    Capture::Local(l)
                }
                2 => Capture::Upvalue(c.b),
                t => return self.err(k, format!("capture type {t}")),
            });
        }
        let closure = Expr::Closure(Box::new(Closure { proto, captures }));
        match itself {
            Some((l, is_cell)) => {
                let own = if is_cell { field(Expr::Local(l)) } else { Expr::Local(l) };
                inner.push(assign(own.clone(), closure));
                inner.push(assign(self.reg(n.a), own));
            }
            None => inner.push(assign(self.reg(n.a), closure)),
        }
        if inner.len() == 1 { out.append(&mut inner) } else { out.push(Stmt::Do(inner)) }
        Ok(1 + captured.len())
    }
}
