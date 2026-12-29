// Bytecode says some things twice. A fast call names its builtin and is followed by the plain
// call it falls back to, and a pairs or ipairs loop says which it is in the call before it, in its
// FORGPREP and in its FORGLOOP. Luau's compiler always says the same both times, so the lifter
// reads the plain call and leaves the hints alone. Bytecode made to mislead (Rosetta's spoofs) has
// them disagree, and then the VM's fast path decides what runs, wherever its environment is safe,
// as Roblox's is. This rewrites such code to say in the plain call what the fast path does, so
// the lifter only ever sees the truth. Code whose hints agree is left exactly as it is.

use crate::{
    bytecode::{Constant, Op, Proto},
    liveness,
    normalize::{N, decode, encode, falls, live_from, reg_run, set_d},
};

// The builtins a fast call can name, by id (LuauBuiltinFunction in Luau's Bytecode.h): the paths a
// call to it can load, how many arguments its fast path needs, and how many results it can give
// at most (for the ones that give none, 0). The fast path of any other count is never taken
struct Builtin {
    paths: &'static [&'static str],
    needs: u8,
    gives: u8,
    // the argument types it goes on, one letter each: n(umber), s(tring), t(able), b(uffer),
    // v(ector), and . for anything. It turns the rest down, and then the plain call runs
    takes: &'static str,
}

// What else a fast path checks before it goes ahead, by the arguments' positions
#[derive(Clone, Copy, PartialEq)]
enum Check {
    Type(usize, u8),
    // argument >= constant, argument < constant
    AtLeast(usize, f64),
    Below(usize, f64),
    // argument <= #argument
    Within(usize, usize),
    // argument <= argument
    Ordered(usize, usize),
    // second - first == constant
    Apart(usize, usize, f64),
    // sum of two <= constant
    SumTo(usize, usize, f64),
    // getmetatable(argument) == nil
    Bare(usize),
    // argument <= select("#", ...)
    Given(usize),
}

fn checks(id: u8, args: usize, results: i32, takes: &str) -> Vec<Check> {
    let takes = takes.as_bytes();
    // (max, min and bit32's take any number of them)
    let more = if matches!(id, 18 | 19 | 29 | 31 | 32 | 33) { args } else { takes.len() };
    let mut out = (0..args.min(more)).map(|i| Check::Type(i, takes[i.min(takes.len() - 1)])).filter(|c| !matches!(c, Check::Type(_, b'.'))).collect::<Vec<_>>();
    match id {
        28 | 36 | 39 => out.extend([Check::AtLeast(1, 0.0), Check::Below(1, 32.0)]),
        34 if args == 2 => out.extend([Check::AtLeast(1, 0.0), Check::Below(1, 32.0)]),
        34 => out.extend([Check::AtLeast(1, 0.0), Check::AtLeast(2, 1.0), Check::SumTo(1, 2, 32.0)]),
        37 => out.extend([Check::AtLeast(2, 0.0), Check::Below(2, 32.0)]),
        // (only as many characters as results are asked for, or one)
        41 if args == 2 => out.extend([Check::AtLeast(1, 1.0), Check::Within(1, 0)]),
        41 => out.extend([Check::AtLeast(1, 1.0), Check::Apart(1, 2, if results < 0 { 0.0 } else { results as f64 - 1.0 }), Check::Within(2, 0)]),
        46 => out.push(Check::Ordered(1, 2)),
        61 => out.push(Check::Bare(0)),
        _ => {}
    }
    out
}

const fn b(paths: &'static [&'static str], needs: u8, gives: u8, takes: &'static str) -> Option<Builtin> {
    Some(Builtin { paths, needs, gives, takes })
}

fn builtin(id: u8) -> Option<Builtin> {
    match id {
        1 => b(&["assert"], 1, 0, "."),
        2 => b(&["math.abs"], 1, 1, "n"),
        3 => b(&["math.acos"], 1, 1, "n"),
        4 => b(&["math.asin"], 1, 1, "n"),
        5 => b(&["math.atan2"], 2, 1, "nn"),
        6 => b(&["math.atan"], 1, 1, "n"),
        7 => b(&["math.ceil"], 1, 1, "n"),
        8 => b(&["math.cosh"], 1, 1, "n"),
        9 => b(&["math.cos"], 1, 1, "n"),
        10 => b(&["math.deg"], 1, 1, "n"),
        11 => b(&["math.exp"], 1, 1, "n"),
        12 => b(&["math.floor"], 1, 1, "n"),
        13 => b(&["math.fmod"], 2, 1, "nn"),
        14 => b(&["math.frexp"], 1, 2, "n"),
        15 => b(&["math.ldexp"], 2, 1, "nn"),
        16 => b(&["math.log10"], 1, 1, "n"),
        17 => b(&["math.log"], 1, 1, "nn"),
        18 => b(&["math.max"], 2, 1, "nn"),
        19 => b(&["math.min"], 2, 1, "nn"),
        20 => b(&["math.modf"], 1, 2, "n"),
        21 => b(&["math.pow"], 2, 1, "nn"),
        22 => b(&["math.rad"], 1, 1, "n"),
        23 => b(&["math.sinh"], 1, 1, "n"),
        24 => b(&["math.sin"], 1, 1, "n"),
        25 => b(&["math.sqrt"], 1, 1, "n"),
        26 => b(&["math.tanh"], 1, 1, "n"),
        27 => b(&["math.tan"], 1, 1, "n"),
        28 => b(&["bit32.arshift"], 2, 1, "nn"),
        29 => b(&["bit32.band"], 2, 1, "nn"),
        30 => b(&["bit32.bnot"], 1, 1, "n"),
        31 => b(&["bit32.bor"], 2, 1, "nn"),
        32 => b(&["bit32.bxor"], 2, 1, "nn"),
        33 => b(&["bit32.btest"], 2, 1, "nn"),
        34 => b(&["bit32.extract"], 2, 1, "nnn"),
        35 => b(&["bit32.lrotate"], 2, 1, "nn"),
        36 => b(&["bit32.lshift"], 2, 1, "nn"),
        37 => b(&["bit32.replace"], 3, 1, "nnn"),
        38 => b(&["bit32.rrotate"], 2, 1, "nn"),
        39 => b(&["bit32.rshift"], 2, 1, "nn"),
        40 => b(&["type"], 1, 1, "."),
        41 => b(&["string.byte"], 2, 255, "snn"),
        42 => b(&["string.char"], 0, 1, "nnn"),
        43 => b(&["string.len"], 1, 1, "s"),
        44 => b(&["typeof"], 1, 1, "."),
        45 => b(&["string.sub"], 3, 1, "snn"),
        46 => b(&["math.clamp"], 3, 1, "nnn"),
        47 => b(&["math.sign"], 1, 1, "n"),
        48 => b(&["math.round"], 1, 1, "n"),
        49 => b(&["rawset"], 3, 1, "t"),
        50 => b(&["rawget"], 2, 1, "t"),
        51 => b(&["rawequal"], 2, 1, "."),
        52 => b(&["table.insert"], 2, 0, "t"),
        53 => b(&["table.unpack", "unpack"], 1, UNPACK, "t"),
        54 => b(&["vector.create", "Vector3.new"], 2, 1, "nnn"),
        55 => b(&["bit32.countlz"], 1, 1, "n"),
        56 => b(&["bit32.countrz"], 1, 1, "n"),
        57 => b(&["select"], 1, 1, "."),
        58 => b(&["rawlen"], 1, 1, "."),
        59 => b(&["bit32.extract"], 2, 1, "n"),
        60 => b(&["getmetatable"], 1, 1, "."),
        61 => b(&["setmetatable"], 2, 1, "tt"),
        62 => b(&["tonumber"], 1, 1, "."),
        63 => b(&["tostring"], 1, 1, "."),
        64 => b(&["bit32.byteswap"], 1, 1, "n"),
        65 => b(&["buffer.readi8"], 2, 1, "bn"),
        66 => b(&["buffer.readu8"], 2, 1, "bn"),
        67 => b(&["buffer.writeu8", "buffer.writei8"], 3, 0, "bnn"),
        68 => b(&["buffer.readi16"], 2, 1, "bn"),
        69 => b(&["buffer.readu16"], 2, 1, "bn"),
        70 => b(&["buffer.writeu16", "buffer.writei16"], 3, 0, "bnn"),
        71 => b(&["buffer.readi32"], 2, 1, "bn"),
        72 => b(&["buffer.readu32"], 2, 1, "bn"),
        73 => b(&["buffer.writeu32", "buffer.writei32"], 3, 0, "bnn"),
        74 => b(&["buffer.readf32"], 2, 1, "bn"),
        75 => b(&["buffer.writef32"], 3, 0, "bnn"),
        76 => b(&["buffer.readf64"], 2, 1, "bn"),
        77 => b(&["buffer.writef64"], 3, 0, "bnn"),
        78 => b(&["vector.magnitude"], 1, 1, "v"),
        79 => b(&["vector.normalize"], 1, 1, "v"),
        80 => b(&["vector.cross"], 2, 1, "vv"),
        81 => b(&["vector.dot"], 2, 1, "vv"),
        82 => b(&["vector.floor"], 1, 1, "v"),
        83 => b(&["vector.ceil"], 1, 1, "v"),
        84 => b(&["vector.abs"], 1, 1, "v"),
        85 => b(&["vector.sign"], 1, 1, "v"),
        86 => b(&["vector.clamp"], 3, 1, "vvv"),
        87 => b(&["vector.min"], 2, 1, "vv"),
        88 => b(&["vector.max"], 2, 1, "vv"),
        89 => b(&["math.lerp"], 3, 1, "nnn"),
        90 => b(&["vector.lerp"], 3, 1, "vvn"),
        91 => b(&["math.isnan"], 1, 1, "n"),
        92 => b(&["math.isinf"], 1, 1, "n"),
        93 => b(&["math.isfinite"], 1, 1, "n"),
        133 => b(&["table.create"], 1, 1, "n"),
        134 => b(&["table.clear"], 1, 0, "t"),
        // (anything newer isn't known here, and is taken at its call's word)
        _ => None,
    }
}

// (unpack's fast path only runs for an open list of results)
const UNPACK: u8 = 254;
const ASSERT: u8 = 1;
const SELECT: u8 = 57;
const EXTRACTK: u8 = 59;
const CROSS: u8 = 80;

fn is_fast(op: Op) -> bool {
    matches!(op, Op::FASTCALL | Op::FASTCALL1 | Op::FASTCALL2 | Op::FASTCALL2K | Op::FASTCALL3)
}

fn is_call(op: Op) -> bool {
    matches!(op, Op::CALL | Op::CALLFB)
}

// an instruction that only puts a value in register A, and can't do anything else
fn loads(op: Op) -> bool {
    matches!(op, Op::LOADNIL | Op::LOADN | Op::LOADK | Op::LOADKX | Op::MOVE | Op::GETUPVAL | Op::GETIMPORT)
}

fn import_path(p: &Proto, n: &N) -> Option<String> {
    let Some(Constant::Import(ids)) = p.constants.get(n.d as u16 as usize) else { return None };
    let parts = ids.iter().map(|&i| p.string(i).map(|s| String::from_utf8_lossy(s).into_owned())).collect::<Option<Vec<_>>>()?;
    Some(parts.join("."))
}

// Reading a path can't fail: a global is nil at worst, but a field of one that isn't there is an
// error, so only the libraries' count past that
fn safe_import(p: &Proto, n: &N) -> bool {
    import_path(p, n).is_some_and(|path| {
        path.split_once('.').is_none_or(|(root, rest)| {
            !rest.contains('.') && matches!(root, "math" | "bit32" | "string" | "table" | "buffer" | "vector" | "utf8" | "os" | "coroutine" | "debug" | "Vector3")
        })
    })
}

fn constant(p: &mut Proto, c: Constant) -> Option<i32> {
    let i = p.constants.iter().position(|x| *x == c).unwrap_or_else(|| {
        p.constants.push(c);
        p.constants.len() - 1
    });
    (i <= 32767).then_some(i as i32)
}

// points a GETIMPORT at a path (its AUX word only counts where the environment isn't safe, and
// the lifter doesn't read it)
fn set_import(p: &mut Proto, n: &mut N, path: &str) -> Option<()> {
    let ids = path.split('.').map(|s| constant(p, Constant::String(s.as_bytes().to_vec())).map(|i| i as u32)).collect::<Option<Vec<_>>>()?;
    let d = constant(p, Constant::Import(ids))?;
    n.op = Op::GETIMPORT;
    set_d(n, d);
    Some(())
}

#[derive(Clone, Copy, PartialEq)]
enum Arg {
    Reg(u8),
    Constant(u32),
    Number(i32),
    // the function's own varargs, from here on
    Rest,
}

// what a fast call reads, in order
fn arguments(n: &N, call: &N, p: &Proto) -> Option<Vec<Arg>> {
    let (x, y) = (n.aux as u8, (n.aux >> 8) as u8);
    Some(match n.op {
        Op::FASTCALL1 if n.a == SELECT => vec![Arg::Reg(n.b), Arg::Rest],
        Op::FASTCALL1 => vec![Arg::Reg(n.b)],
        Op::FASTCALL2 => vec![Arg::Reg(n.b), Arg::Reg(x)],
        Op::FASTCALL2K if n.a == EXTRACTK => {
            // (field and width packed in one constant)
            let Some(Constant::Number(k)) = p.constants.get(n.aux as usize) else { return None };
            let k = *k as u32;
            let mut args = vec![Arg::Reg(n.b), Arg::Number((k & 31) as i32)];
            if k >> 5 != 0 {
                args.push(Arg::Number((k >> 5) as i32 + 1));
            }
            args
        }
        Op::FASTCALL2K => vec![Arg::Reg(n.b), Arg::Constant(n.aux)],
        Op::FASTCALL3 => vec![Arg::Reg(n.b), Arg::Reg(x), Arg::Reg(y)],
        // (the call's own)
        Op::FASTCALL if call.b != 0 => (1..call.b).map(|i| Arg::Reg(call.a.wrapping_add(i))).collect(),
        _ => return None,
    })
}

// ---- what registers hold ----
// The type each register is sure to hold where a fast call runs: the letters above, plus B(oolean),
// 0 for nil, f(unction) and ? for anything. By the fast call's pc
type Kinds = crate::map::HashMap<usize, [u8; 256]>;

// what a library function returns first, whatever it's given
fn returns(path: &str) -> u8 {
    match path {
        "math.modf" | "math.frexp" => b'n',
        "bit32.btest" | "rawequal" | "math.isnan" | "math.isinf" | "math.isfinite" => b'B',
        "math.noise" | "string.byte" | "string.len" | "rawlen" | "vector.magnitude" | "vector.dot" | "os.clock" | "os.time" | "buffer.len" | "utf8.len" => b'n',
        "type" | "typeof" | "tostring" | "string.sub" | "string.char" | "string.format" | "string.rep" | "string.upper" | "string.lower"
        | "string.reverse" | "string.gsub" | "string.pack" | "table.concat" | "utf8.char" | "buffer.tostring" | "buffer.readstring" => b's',
        "setmetatable" | "table.create" | "table.pack" | "table.clone" | "table.freeze" | "string.split" | "rawset" => b't',
        "vector.create" | "Vector3.new" | "vector.normalize" | "vector.cross" | "vector.floor" | "vector.ceil" | "vector.abs" | "vector.sign"
        | "vector.clamp" | "vector.min" | "vector.max" | "vector.lerp" => b'v',
        "buffer.create" | "buffer.fromstring" => b'b',
        _ if path.starts_with("math.") || path.starts_with("bit32.") || path.starts_with("buffer.read") => b'n',
        _ => b'?',
    }
}

fn kind_of(c: Option<&Constant>) -> u8 {
    match c {
        Some(Constant::Number(_)) => b'n',
        Some(Constant::String(_)) => b's',
        Some(Constant::Vector(_)) => b'v',
        Some(Constant::Boolean(_)) => b'B',
        Some(Constant::Nil) => b'0',
        _ => b'?',
    }
}

// the kind of constant the straight run up to k put in a register
fn loaded_kind(ns: &[N], p: &Proto, targeted: &[bool], k: usize, r: u8) -> u8 {
    let mut j = k;
    while j > 0 && !targeted[j] {
        j -= 1;
        let n = &ns[j];
        if n.gone {
            continue;
        }
        if n.target.is_some() && !is_fast(n.op) || is_call(n.op) {
            break;
        }
        if liveness::writes(&crate::bytecode::Insn::from_parts(n.op, n.a, n.b, n.c, n.aux, 0).besides(p.own)).has(r) {
            return match n.op {
                Op::LOADN => b'n',
                Op::LOADK => kind_of(p.constants.get(n.d as u16 as usize)),
                _ => b'?',
            };
        }
    }
    b'?'
}

fn kinds(ns: &[N], p: &Proto) -> Kinds {
    let mut at_fast = Kinds::default();
    // (a register a closure can write to holds whatever it left there)
    let mut shared = [false; 256];
    for n in ns.iter().filter(|n| n.op == Op::CAPTURE && n.a == 1) {
        shared[n.b as usize] = true;
    }
    // the function each call's base was last loaded with, when it's an import
    let callee = |t: usize| {
        let load = (0..t).rev().find(|&j| loads(ns[j].op) && ns[j].a == ns[t].a)?;
        (ns[load].op == Op::GETIMPORT).then(|| import_path(p, &ns[load])).flatten()
    };
    let mut state: Vec<Option<Box<[u8; 256]>>> = vec![None; ns.len() + 1];
    state[0] = Some(Box::new([b'?'; 256]));
    let mut work = vec![0usize];
    fn feed(state: &mut [Option<Box<[u8; 256]>>], work: &mut Vec<usize>, to: usize, s: &[u8; 256]) {
        match &mut state[to] {
            Some(old) => {
                let mut changed = false;
                for (o, n) in old.iter_mut().zip(s) {
                    if *o != *n && *o != b'?' {
                        *o = b'?';
                        changed = true;
                    }
                }
                if changed {
                    work.push(to);
                }
            }
            empty => {
                *empty = Some(Box::new(*s));
                work.push(to);
            }
        }
    }
    while let Some(k) = work.pop() {
        let Some(n) = ns.get(k) else { continue };
        let mut s = **state[k].as_ref().unwrap();
        let (a, b, c) = (n.a as usize, n.b as usize, n.c as usize);
        let number = |x: u8| if x == b'n' { b'n' } else { b'?' };
        let set = |s: &mut [u8; 256], r: usize, v: u8| {
            if r < 256 {
                s[r] = if shared[r] { b'?' } else { v };
            }
        };
        match n.op {
            op if is_fast(op) => {
                at_fast.insert(n.old_pc, s);
                // past the call it skips to: the builtin's results are in place
                if let Some(t) = n.target.filter(|&t| t + 1 <= ns.len()) {
                    let mut past = s;
                    let base = ns[t].a as usize;
                    let count = if ns[t].c == 0 { 256 } else { ns[t].c as usize - 1 };
                    for r in base..(base + count).min(256) {
                        past[r] = b'?';
                    }
                    // (its first result is there even when none are asked for)
                    if let Some(b) = builtin(n.a).filter(|b| count > 0 || b.gives > 0) {
                        set(&mut past, base, returns(b.paths[0]));
                    }
                    feed(&mut state, &mut work, t + 1, &past);
                }
            }
            Op::LOADNIL => set(&mut s, a, b'0'),
            Op::LOADB => set(&mut s, a, b'B'),
            Op::LOADN => set(&mut s, a, b'n'),
            Op::LOADK => set(&mut s, a, kind_of(p.constants.get(n.d as u16 as usize))),
            Op::LOADKX => set(&mut s, a, kind_of(p.constants.get(n.aux as usize))),
            Op::MOVE => {
                let v = s[b];
                set(&mut s, a, v);
            }
            Op::NEWTABLE | Op::DUPTABLE => set(&mut s, a, b't'),
            Op::NEWCLOSURE | Op::DUPCLOSURE => set(&mut s, a, b'f'),
            Op::NOT => set(&mut s, a, b'B'),
            Op::LENGTH => {
                let v = if s[b] == b's' { b'n' } else { b'?' };
                set(&mut s, a, v);
            }
            Op::MINUS | Op::ADDK | Op::SUBK | Op::MULK | Op::DIVK | Op::MODK | Op::POWK | Op::IDIVK => {
                let v = number(s[b]);
                set(&mut s, a, v);
            }
            Op::SUBRK | Op::DIVRK => {
                let v = number(s[c]);
                set(&mut s, a, v);
            }
            Op::ADD | Op::SUB | Op::MUL | Op::DIV | Op::MOD | Op::POW | Op::IDIV => {
                let v = if s[b] == b'n' && s[c] == b'n' { b'n' } else { b'?' };
                set(&mut s, a, v);
            }
            Op::CONCAT => {
                let v = if (b..=c).all(|r| matches!(s[r], b's' | b'n')) { b's' } else { b'?' };
                set(&mut s, a, v);
            }
            op if is_call(op) => {
                for v in &mut s[a..] {
                    *v = b'?';
                }
                if c != 1
                    && let Some(path) = callee(k)
                {
                    set(&mut s, a, returns(&path));
                }
            }
            // (its limit, step and index are numbers once it has started)
            Op::FORNPREP | Op::FORNLOOP => {
                for r in a..a + 3 {
                    set(&mut s, r, b'n');
                }
            }
            Op::FORGPREP | Op::FORGPREP_INEXT | Op::FORGPREP_NEXT | Op::FORGLOOP => {
                for v in &mut s[a..] {
                    *v = b'?';
                }
            }
            _ => {
                let w = liveness::writes(&crate::bytecode::Insn::from_parts(n.op, n.a, n.b, n.c, n.aux, 0).besides(p.own));
                for r in w.iter() {
                    s[r as usize] = b'?';
                }
            }
        }
        if let Some(t) = n.target.filter(|_| !is_fast(n.op)) {
            feed(&mut state, &mut work, t, &s);
        }
        if falls(n) {
            feed(&mut state, &mut work, k + 1, &s);
        }
    }
    at_fast
}

// the number an argument is sure to be, from the last load of it in the same straight run
fn number(ns: &[N], p: &Proto, targeted: &[bool], k: usize, arg: Arg) -> Option<f64> {
    let from = |c: usize| match p.constants.get(c) {
        Some(Constant::Number(x)) => Some(*x),
        _ => None,
    };
    let mut r = match arg {
        Arg::Constant(c) => return from(c as usize),
        Arg::Number(v) => return Some(v as f64),
        Arg::Reg(r) => r,
        Arg::Rest => return None,
    };
    let mut j = k;
    while j > 0 && !targeted[j] {
        j -= 1;
        let n = &ns[j];
        if n.gone {
            continue;
        }
        if n.target.is_some() && !is_fast(n.op) || is_call(n.op) {
            return None;
        }
        if liveness::writes(&crate::bytecode::Insn::from_parts(n.op, n.a, n.b, n.c, n.aux, 0).besides(p.own)).has(r) {
            match n.op {
                Op::LOADN => return Some(n.d as f64),
                Op::LOADK => return from(n.d as u16 as usize),
                Op::MOVE => r = n.b,
                _ => return None,
            }
        }
    }
    None
}

// Whether a check holds, where that's certain
fn holds(check: Check, kinds: &[u8], numbers: &[Option<f64>]) -> Option<bool> {
    let both = |i: usize, j: usize| Some((numbers[i]?, numbers[j]?));
    match check {
        Check::Type(i, want) => (kinds[i] != b'?').then(|| kinds[i] == want),
        Check::AtLeast(i, c) => numbers[i].map(|x| x >= c),
        Check::Below(i, c) => numbers[i].map(|x| x < c),
        Check::Within(..) | Check::Bare(_) | Check::Given(_) => None,
        Check::Ordered(i, j) => both(i, j).map(|(x, y)| x <= y),
        Check::Apart(i, j, c) => both(i, j).map(|(x, y)| y - x == c),
        Check::SumTo(i, j, c) => both(i, j).map(|(x, y)| x + y <= c),
    }
}

// What's wrong with a fast call, if anything
enum Lie {
    // the plain call loads another function, at this instruction
    Callee(usize),
    // it takes other arguments, or skips past more than its own call
    Rest,
}

fn lie(ns: &[N], p: &Proto, k: usize, call: usize, known: &Builtin, args: Option<&[Arg]>, doubt: bool) -> Option<Lie> {
    let base = ns[call].a;
    let between = || (k + 1..call).filter(|&j| !ns[j].gone);
    // (a script that names getfenv or setfenv loads its builtins one name at a time)
    let global = global_path(ns, p, k, call);
    let honest = global.as_ref().is_some_and(|g| known.paths.contains(&g.1.as_str()));
    let loads = |j: usize| loads(ns[j].op) || honest && global.as_ref().is_some_and(|g| g.0.contains(&j));
    // anything but loads and the varargs select passes on: that's code of its own it skips
    if between().any(|j| !loads(j) && !(ns[j].op == Op::GETVARARGS && ns[k].a == SELECT)) {
        return Some(Lie::Rest);
    }
    // (an argument the call takes where it is has no load)
    let source = |r: u8| match between().filter(|&j| ns[j].a == r).last() {
        None => Some(Arg::Reg(r)),
        Some(j) => match ns[j].op {
            Op::MOVE => Some(Arg::Reg(ns[j].b)),
            Op::LOADK => Some(Arg::Constant(ns[j].d as u16 as u32)),
            _ => None,
        },
    };
    // (a register something in between has already loaded over isn't the argument any more)
    let stale = |r: u8| {
        let Some(j) = between().filter(|&j| ns[j].a == r).last() else { return false };
        ns[j].op == Op::MOVE && (k + 1..j).any(|i| !ns[i].gone && ns[i].a == ns[j].b)
    };
    if let Some(args) = args.filter(|_| ns[k].a != SELECT && ns[k].a != EXTRACTK) {
        for (i, want) in args.iter().enumerate() {
            if stale(base.wrapping_add(1 + i as u8)) {
                return Some(Lie::Rest);
            }
            let have = source(base.wrapping_add(1 + i as u8));
            // (a constant the compiler loads another way is left alone)
            let same = match (have, want) {
                (Some(h), w) if h == *w => true,
                (Some(Arg::Reg(_)), Arg::Reg(_)) => false,
                _ => true,
            };
            if !same {
                return Some(Lie::Rest);
            }
        }
    }
    if honest {
        return None;
    }
    // (every compiler loads the function after the fast call: one that was there already is a call
    // the fast one stands in for)
    let Some(load) = between().filter(|&j| ns[j].a == base).last() else { return Some(Lie::Rest) };
    if ns[load].op != Op::GETIMPORT {
        return doubt.then_some(Lie::Callee(load));
    }
    let path = import_path(p, &ns[load])?;
    (!known.paths.contains(&path.as_str())).then_some(Lie::Callee(load))
}

// Where the plain call after a fast one loads its function with GETGLOBAL (and GETTABLEKS, for a
// library's), the instructions that do and what it's called
fn global_path(ns: &[N], p: &Proto, k: usize, call: usize) -> Option<(Vec<usize>, String)> {
    let base = ns[call].a;
    let own = (k + 1..call).filter(|&j| !ns[j].gone && !matches!(ns[j].op, Op::GETVARARGS) && ns[j].a == base).collect::<Vec<_>>();
    let name = |j: usize| Some(String::from_utf8_lossy(p.string(ns[j].aux)?).into_owned());
    let path = match own[..] {
        [g] if ns[g].op == Op::GETGLOBAL => name(g)?,
        [g, f] if ns[g].op == Op::GETGLOBAL && ns[f].op == Op::GETTABLEKS && ns[f].b == base => format!("{}.{}", name(g)?, name(f)?),
        _ => return None,
    };
    Some((own, path))
}

fn import_disagrees(p: &Proto, d: i32, aux: u32) -> bool {
    let Some(Constant::Import(path)) = p.constants.get(d as u16 as usize) else { return false };
    let count = (aux >> 30) as usize;
    count != path.len() || (0..count).any(|k| p.string((aux >> (20 - 10 * k)) & 1023) != p.string(path[k]))
}

// Whether an import says two different things: its constant, which the VM takes in a safe
// environment, and the path in its AUX word, which it takes once the environment isn't safe.
// Where one does, a local a builtin was put in can't be taken at its word either
pub fn imports_disagree(p: &Proto) -> bool {
    p.insns().iter().filter(|i| i.op == Op::GETIMPORT).any(|i| import_disagrees(p, i.d(), i.aux))
}

// Whether any function names getfenv or setfenv. Calling setfenv makes the VM's environment
// unsafe from then on: fast paths aren't taken and imports go by their AUX word, so hints that
// disagree with the plain code can no longer be settled into source that behaves the same both
// ways. Whether or when the call runs can't be known from the bytecode.
pub fn touches_environment(protos: &[Proto]) -> bool {
    protos.iter().any(|p| p.constants.iter().any(|c| matches!(c, Constant::String(s) if s == b"getfenv" || s == b"setfenv")))
}

// Makes a function's plain code say what its hints make the VM do. False when nothing disagreed,
// and the function is untouched then. `doubt`: some import in the script lies (see above).
// `env`: the script touches environments, so where the environment is unsafe the plain code
// decides; a lie can't be settled then. An error is the pc of a call and why no source is the same
pub fn settle(p: &mut Proto, doubt: bool, env: bool) -> Result<bool, (usize, &'static str)> {
    let insns = p.insns();
    if env
        && let Some(i) = insns.iter().find(|i| i.op == Op::GETIMPORT && import_disagrees(p, i.d(), i.aux))
    {
        return Err((i.pc, "an import whose names differ, in code that can change its environment"));
    }
    if !insns.iter().any(|i| is_fast(i.op) || matches!(i.op, Op::FORGPREP_NEXT | Op::FORGPREP_INEXT)) {
        return Ok(false);
    }
    let before = p.clone();
    let mut ns = decode(p);
    let loops = settle_loops(&mut ns, p, env)?;
    let calls = settle_calls(&mut ns, p, doubt, env)?;
    if !(loops | calls) || encode(&ns, p).is_none() {
        *p = before;
        return Ok(false);
    }
    Ok(true)
}

fn targets(ns: &[N]) -> Vec<bool> {
    let mut targeted = vec![false; ns.len() + 1];
    for n in ns.iter().filter(|n| !n.gone && !is_fast(n.op)) {
        if let Some(t) = n.target {
            targeted[live_from(ns, t)] = true;
        }
    }
    targeted
}

// A closure that captures a register by value keeps what it held then. The compiler only does that
// to a local nothing writes again, so where a loop does write it again (a capture by reference
// made to look like one by value), the closure gets a copy of its own. The lifter refuses such a
// loop as it is, so this is only for code that didn't lift. False when nothing needed one
pub fn copy_captures(p: &mut Proto) -> bool {
    let before = p.clone();
    let mut ns = decode(p);
    if copies(&mut ns, p) && encode(&ns, p).is_some() {
        return true;
    }
    *p = before;
    false
}

fn copies(ns: &mut Vec<N>, p: &mut Proto) -> bool {
    let by_value = |n: &N| !n.gone && n.op == Op::CAPTURE && n.a == 0;
    if !ns.iter().any(by_value) {
        return false;
    }
    let live = liveness::analyze(&p.insns(), &index(p)).live_in;
    // (junk nothing reaches writes whatever it likes)
    let mut reached = vec![false; ns.len()];
    let mut work = vec![0];
    while let Some(k) = work.pop() {
        if k < ns.len() && !std::mem::replace(&mut reached[k], true) {
            work.extend(ns[k].target);
            if falls(&ns[k]) {
                work.push(k + 1);
            }
        }
    }
    let back = (0..ns.len()).filter(|&k| reached[k] && !is_fast(ns[k].op)).filter_map(|k| ns[k].target.filter(|&t| t <= k).map(|t| (t, k))).collect::<Vec<_>>();
    if back.is_empty() {
        return false;
    }
    let own = p.own;
    let writes = |n: &N| liveness::writes(&crate::bytecode::Insn::from_parts(n.op, n.a, n.b, n.c, n.aux, 0).besides(own));
    // (a for loop's own variables are new each time round, so its step isn't a write to one)
    let steps = |n: &N| matches!(n.op, Op::FORNPREP | Op::FORNLOOP | Op::FORGLOOP | Op::FORGPREP | Op::FORGPREP_INEXT | Op::FORGPREP_NEXT);
    let written = ns.iter().zip(&reached).map(|(n, &r)| if steps(n) || !r { liveness::Regs::default() } else { writes(n) }).collect::<Vec<_>>();
    let around = |k: usize, r: u8| back.iter().any(|&(from, to)| from <= k && k <= to && live[from].has(r) && written[from..=to].iter().any(|w| w.has(r)));
    // (each closure's captures that need one: where the closure is made, and the registers)
    let mut copies: Vec<(usize, Vec<u8>)> = Vec::new();
    for k in 0..ns.len() {
        if !matches!(ns[k].op, Op::NEWCLOSURE | Op::DUPCLOSURE) {
            continue;
        }
        let mut regs = (k + 1..ns.len()).take_while(|&j| ns[j].op == Op::CAPTURE).filter(|&j| by_value(&ns[j]) && ns[j].b != ns[k].a && around(k, ns[j].b)).map(|j| ns[j].b).collect::<Vec<_>>();
        regs.sort_unstable();
        regs.dedup();
        if !regs.is_empty() {
            copies.push((k, regs));
        }
    }
    give_copies(ns, p, copies)
}

// Puts the captured registers of the closures made at these places into registers of their own
// first
fn give_copies(ns: &mut Vec<N>, p: &mut Proto, copies: Vec<(usize, Vec<u8>)>) -> bool {
    let top = p.max_stack;
    let most = copies.iter().map(|(_, r)| r.len()).max().unwrap_or(0);
    if most == 0 || top as usize + most > 250 {
        return false;
    }
    p.add_registers(most);
    for (k, regs) in copies.into_iter().rev() {
        let mut j = k + 1;
        while j < ns.len() && ns[j].op == Op::CAPTURE {
            if ns[j].a == 0
                && let Some(i) = regs.iter().position(|&r| r == ns[j].b)
            {
                ns[j].b = top + i as u8;
            }
            j += 1;
        }
        let mut new = regs.iter().enumerate().map(|(i, &r)| N { op: Op::MOVE, a: top + i as u8, b: r, c: 0, d: 0, aux: 0, target: None, ..ns[k] }).collect::<Vec<_>>();
        new.push(ns[k]);
        splice(ns, k, new, None, &[]);
    }
    true
}

// The compiler captures a variable one way: by reference where anything writes it again, by value
// where nothing does. A closure that takes by value what another has by reference, or what the
// function goes on to write, was made to look that way, and it keeps the value from when it was
// made: it gets a copy. (Written after the variable is gone, a register is just used again.)
// Junk in branches never taken writes anything, so rewritten code has to be normalized first
pub fn settle_captures(p: &mut Proto) -> bool {
    let before = p.clone();
    let mut ns = decode(p);
    if own_captures(&mut ns, p) && encode(&ns, p).is_some() {
        return true;
    }
    *p = before;
    false
}

// A variable a closure shares goes on being its variable until it's closed, whatever its register is
// used for after that. Rewritten code uses it for something else right away, also in the middle of a
// branch, so the shared one gets a register of its own. False when nothing needed one
pub fn settle_shared(p: &mut Proto) -> bool {
    let before = p.clone();
    let mut ns = decode(p);
    if own_registers(&mut ns, p) && encode(&ns, p).is_some() {
        return true;
    }
    *p = before;
    false
}

// The straight stretches of a function, for looking at one register after another without going
// through every instruction each time
struct Blocks {
    ranges: Vec<std::ops::Range<usize>>,
    next: Vec<Vec<usize>>,
    // the ones that can be reached, each after what leads to it where there's no loop
    order: Vec<usize>,
    of: Vec<usize>,
    live: Vec<bool>,
}

impl Blocks {
    fn reached(&self, k: usize) -> bool {
        self.live[self.of[k]]
    }
}

fn blocks(next: &[Vec<usize>]) -> Blocks {
    let n = next.len();
    let mut starts = vec![false; n + 1];
    (starts[0], starts[n]) = (true, true);
    for (k, to) in next.iter().enumerate() {
        if to[..] != [k + 1] {
            starts[k + 1] = true;
            to.iter().for_each(|&t| starts[t] = true);
        }
    }
    let at = (0..=n).filter(|&k| starts[k]).collect::<Vec<_>>();
    let ranges = at.windows(2).map(|w| w[0]..w[1]).collect::<Vec<_>>();
    let of = ranges.iter().enumerate().flat_map(|(b, r)| r.clone().map(move |_| b)).collect::<Vec<_>>();
    let next = ranges.iter().map(|r| next[r.end - 1].iter().map(|&t| of[t]).collect::<Vec<_>>()).collect::<Vec<_>>();
    let mut live = vec![false; ranges.len()];
    let mut order = Vec::new();
    let mut path = vec![(0, 0)];
    live[0] = true;
    while let Some((b, i)) = path.last_mut() {
        match next[*b].get(*i) {
            Some(&s) => {
                *i += 1;
                if !std::mem::replace(&mut live[s], true) {
                    path.push((s, 0));
                }
            }
            None => {
                order.push(*b);
                path.pop();
            }
        }
    }
    order.reverse();
    Blocks { ranges, next, order, of, live }
}

fn own_registers(ns: &mut Vec<N>, p: &mut Proto) -> bool {
    let n = ns.len();
    let shared = ns.iter().filter(|c| !c.gone && c.op == Op::CAPTURE && c.a == 1 && c.b >= p.num_params).map(|c| c.b).collect::<std::collections::BTreeSet<_>>();
    if shared.is_empty() || !ns.iter().any(|c| c.op == Op::CLOSEUPVALS) {
        return false;
    }
    let own = p.own;
    let parts = |n: &N| crate::bytecode::Insn::from_parts(n.op, n.a, n.b, n.c, n.aux, 0).besides(own);
    let steps = |k: usize| {
        let jump = ns[k].target.filter(|_| !is_fast(ns[k].op));
        jump.into_iter().chain((falls(&ns[k]) || is_fast(ns[k].op)).then_some(k + 1)).filter(|&t| t < n).collect::<Vec<_>>()
    };
    let next = (0..n).map(steps).collect::<Vec<_>>();
    let written = ns.iter().map(|n| liveness::writes(&parts(n))).collect::<Vec<_>>();
    let read = ns.iter().map(|n| liveness::reads(&parts(n))).collect::<Vec<_>>();
    // (only registers written again once they've been closed can be two things)
    let mut closed = vec![liveness::Regs::default(); n];
    let mut work = (0..n).filter(|&k| ns[k].op == Op::CLOSEUPVALS).collect::<Vec<_>>();
    while let Some(k) = work.pop() {
        let mut out = closed[k];
        if ns[k].op == Op::CLOSEUPVALS {
            out.add_range(ns[k].a as usize, 256);
        }
        for &s in &next[k] {
            let joined = closed[s].union(out);
            if joined != closed[s] {
                closed[s] = joined;
                work.push(s);
            }
        }
    }
    let again = (0..n).fold(liveness::Regs::default(), |acc, k| acc.union(written[k].intersect(closed[k])));
    let mut moves: Vec<(u8, Vec<usize>, Vec<usize>)> = Vec::new();
    if !shared.iter().any(|&r| again.has(r)) {
        return false;
    }
    let blocks = blocks(&next);
    for &r in shared.iter().filter(|&&r| again.has(r)) {
        let defs = (0..n).filter(|&k| written[k].has(r)).count();
        if !(2..=400).contains(&defs) {
            continue;
        }
        // the only instructions the register says anything at, in order. Everything below is by
        // place in this list, and only has the ones that can be reached
        let reads_it = |k: usize| read[k].has(r) || ns[k].op == Op::CAPTURE && ns[k].a <= 1 && ns[k].b == r;
        let spots = (0..n).filter(|&k| written[k].has(r) || ns[k].op == Op::CLOSEUPVALS || reads_it(k)).filter(|&k| blocks.reached(k)).collect::<Vec<_>>();
        let reads = spots.iter().map(|&k| reads_it(k)).collect::<Vec<_>>();
        let mut defs = 0;
        let number = spots.iter().map(|&k| written[k].has(r).then(|| (defs, defs += 1).0)).collect::<Vec<Option<usize>>>();
        // what may be in the register on the way into each block, and whether it's shared
        let words = defs.div_ceil(64).max(1);
        let step = |j: usize, held: &mut [u64], open: &mut bool| {
            if let Some(i) = number[j] {
                // (someone else can still see the one before)
                if !*open {
                    held.fill(0);
                }
                held[i / 64] |= 1 << (i % 64);
            }
            let n = &ns[spots[j]];
            match n.op {
                Op::CAPTURE if n.a == 1 && n.b == r => *open = true,
                Op::CLOSEUPVALS if n.a <= r => *open = false,
                _ => {}
            }
        };
        let within = blocks.ranges.iter().map(|b| spots.partition_point(|&k| k < b.start)..spots.partition_point(|&k| k < b.end)).collect::<Vec<_>>();
        let mut entry = vec![0u64; words * within.len()];
        let mut entry_open = vec![false; within.len()];
        let mut stale = blocks.live.clone();
        let mut held = vec![0u64; words];
        while stale.contains(&true) {
            for &b in &blocks.order {
                if !std::mem::replace(&mut stale[b], false) {
                    continue;
                }
                held.copy_from_slice(&entry[b * words..][..words]);
                let mut open = entry_open[b];
                within[b].clone().for_each(|j| step(j, &mut held, &mut open));
                for &s in &blocks.next[b] {
                    let mut changed = open && !entry_open[s];
                    entry_open[s] |= open;
                    for (a, b) in entry[s * words..][..words].iter_mut().zip(&held) {
                        changed |= *b & !*a != 0;
                        *a |= b;
                    }
                    stale[s] |= changed;
                }
            }
        }
        // and on the way into each of those instructions
        let mut into = vec![0u64; words * spots.len()];
        let mut opened = vec![false; spots.len()];
        for &b in &blocks.order {
            held.copy_from_slice(&entry[b * words..][..words]);
            let mut open = entry_open[b];
            for j in within[b].clone() {
                into[j * words..][..words].copy_from_slice(&held);
                opened[j] = open;
                step(j, &mut held, &mut open);
            }
        }
        // values one read (or one closure) can see are one variable
        let mut same = (0..defs).collect::<Vec<_>>();
        fn root(same: &mut [usize], mut i: usize) -> usize {
            while same[i] != i {
                same[i] = same[same[i]];
                i = same[i];
            }
            i
        }
        let into = &into;
        let held = move |j: usize| (0..defs).filter(move |i| into[j * words + i / 64] >> (i % 64) & 1 != 0);
        for j in 0..spots.len() {
            let shares = number[j].filter(|_| opened[j]);
            if reads[j] || shares.is_some() {
                let mut last = None;
                for i in held(j).chain(shares) {
                    if let Some(last) = last.replace(i) {
                        let (a, b) = (root(&mut same, last), root(&mut same, i));
                        same[a] = b;
                    }
                }
            }
        }
        let roots = (0..defs).map(|i| root(&mut same, i)).collect::<Vec<_>>();
        let of = |j: usize| held(j).next().map(|i| roots[i]);
        let captured = (0..spots.len()).filter(|&j| ns[spots[j]].op == Op::CAPTURE && ns[spots[j]].a == 1 && ns[spots[j]].b == r).filter_map(of).collect::<std::collections::BTreeSet<_>>();
        let read_in = (0..spots.len()).map(|j| if reads[j] { of(j) } else { None }).collect::<Vec<_>>();
        for w in captured {
            if roots.iter().all(|&x| x == w) {
                continue;
            }
            let mut rename = Vec::new();
            let mut copy = Vec::new();
            let fine = (0..spots.len()).all(|j| {
                let k = spots[j];
                // (a register further up would be closed by this too)
                if ns[k].op == Op::CLOSEUPVALS && ns[k].a > r && opened[j] && held(j).any(|i| roots[i] == w) {
                    return false;
                }
                let (used, set) = (read_in[j] == Some(w), number[j].is_some_and(|i| roots[i] == w));
                if !used && !set {
                    return true;
                }
                let list = matches!(reg_run(&ns[k]), Some((s, count)) if s <= r && (count < 0 || (r as i32) < s as i32 + count));
                if set && !used && !reads[j] && list {
                    copy.push(k);
                    return true;
                }
                rename.push(k);
                // (an instruction that has it both as this variable and as another)
                !list && (!reads[j] || used) && (number[j].is_none() || set)
            });
            if fine {
                moves.push((r, rename, copy));
            }
        }
    }
    if moves.is_empty() || p.max_stack as usize + moves.len() > 250 {
        return false;
    }
    let mut copies = Vec::new();
    for (r, rename, copy) in moves {
        let own = p.add_registers(1);
        let mut map = [0u8; 256];
        map.iter_mut().enumerate().for_each(|(i, m)| *m = i as u8);
        map[r as usize] = own;
        // (its name, which starts once its value is there)
        for l in p.locals.iter_mut().filter(|l| l.register == r) {
            let set = ns.partition_point(|n| n.old_pc < l.start_pc).wrapping_sub(1);
            if rename.contains(&set) || copy.contains(&set) {
                l.register = own;
            }
        }
        rename.into_iter().for_each(|k| crate::normalize::remap(&mut ns[k], &map));
        copies.extend(copy.into_iter().map(|k| (k, own, r)));
    }
    copies.sort_unstable();
    for &(k, own, r) in copies.iter().rev() {
        let new = vec![ns[k], N { op: Op::MOVE, a: own, b: r, c: 0, d: 0, aux: 0, target: None, ..ns[k] }];
        splice(ns, k, new, None, &[]);
    }
    true
}

fn own_captures(ns: &mut Vec<N>, p: &mut Proto) -> bool {
    let n = ns.len();
    let captures = |how: u8| ns.iter().filter(move |c| c.op == Op::CAPTURE && c.a == how);
    if captures(0).next().is_none() {
        return false;
    }
    let steps = |n: &N| matches!(n.op, Op::FORNPREP | Op::FORNLOOP | Op::FORGLOOP | Op::FORGPREP | Op::FORGPREP_INEXT | Op::FORGPREP_NEXT);
    let written = ns.iter().map(|n| liveness::writes(&crate::bytecode::Insn::from_parts(n.op, n.a, n.b, n.c, n.aux, 0).besides(p.own))).collect::<Vec<_>>();
    // (nothing to look for in most functions: every register captured by value has one write, or
    // is a parameter with none, and no closure has it by reference)
    let mut shared = [false; 256];
    captures(1).for_each(|c| shared[c.b as usize] = true);
    let mut suspect = [false; 256];
    captures(0).for_each(|c| suspect[c.b as usize] = true);
    for r in 0..=255u8 {
        if suspect[r as usize] {
            let writes = written.iter().filter(|w| w.has(r)).take(2).count() + (r < p.num_params) as usize;
            suspect[r as usize] = shared[r as usize] || writes > 1;
        }
    }
    if !suspect.contains(&true) {
        return false;
    }
    let live = liveness::analyze(&p.insns(), &index(p)).live_in;
    let next = |k: usize| {
        let jump = ns[k].target.filter(|_| !is_fast(ns[k].op));
        jump.into_iter().chain((falls(&ns[k]) || is_fast(ns[k].op)).then_some(k + 1)).filter(|&t| t < n)
    };
    let mut reached = vec![false; n];
    let mut before = vec![Vec::new(); n];
    let mut work = vec![0];
    while let Some(k) = work.pop() {
        if !std::mem::replace(&mut reached[k], true) {
            for s in next(k) {
                before[s].push(k);
                work.push(s);
            }
        }
    }
    // (registers some closure may have by reference on the way into each instruction)
    let mut open = vec![liveness::Regs::default(); n];
    if shared.contains(&true) {
        let mut work = (0..n).filter(|&k| reached[k]).rev().collect::<Vec<_>>();
        while let Some(k) = work.pop() {
            let mut out = open[k];
            match ns[k].op {
                Op::CAPTURE if ns[k].a == 1 => out.add(ns[k].b as usize),
                Op::CLOSEUPVALS => {
                    let mut closed = liveness::Regs::default();
                    closed.add_range(ns[k].a as usize, 256);
                    out = out.without(closed);
                }
                _ => {}
            }
            for s in next(k) {
                let joined = open[s].union(out);
                if joined != open[s] {
                    open[s] = joined;
                    work.push(s);
                }
            }
        }
    }
    let mut effort = 20_000_000usize;
    let mut mixed = |k: usize, end: usize, r: u8| {
        if open[k].has(r) {
            return true;
        }
        // where the value it took is still in the register, and wanted
        let mut same = vec![false; n];
        let mut work = vec![end];
        while let Some(x) = work.pop() {
            if x >= n || same[x] || !live[x].has(r) {
                continue;
            }
            effort = effort.saturating_sub(1);
            same[x] = true;
            if ns[x].op == Op::CAPTURE && ns[x].a == 1 && ns[x].b == r {
                return true;
            }
            if !written[x].has(r) {
                work.extend(next(x));
            }
        }
        // the writes that meet it there
        let mut seen = vec![false; n];
        let mut work = (0..n).filter(|&x| same[x] && x != end).flat_map(|x| before[x].iter().copied()).filter(|&b| !same[b] && !(k..end).contains(&b)).collect::<Vec<_>>();
        // (one that reads it and writes it is where the old value ends)
        work.extend((0..n).filter(|&x| same[x] && written[x].has(r) && !steps(&ns[x])).filter(|&x| next(x).any(|s| same[s])));
        let mut writes = Vec::new();
        while let Some(x) = work.pop() {
            if std::mem::replace(&mut seen[x], true) || (k..end).contains(&x) {
                continue;
            }
            effort = effort.saturating_sub(1);
            if !written[x].has(r) {
                work.extend(before[x].iter().copied());
            } else if !steps(&ns[x]) {
                // (a for loop's step makes its variable anew: that's where this one ends too)
                writes.push(x);
            }
        }
        if writes.is_empty() || effort == 0 {
            return false;
        }
        // are any of them after the closure, with the variable still there? (a loop it's gone at
        // the top of makes a new one each time round)
        let mut after = vec![false; n];
        let mut work = vec![end];
        while let Some(x) = work.pop() {
            if x < n && !std::mem::replace(&mut after[x], true) {
                effort = effort.saturating_sub(1);
                work.extend(next(x).filter(|&s| s > x || live[s].has(r)));
            }
        }
        writes.iter().any(|&w| after[w])
    };
    let mut copies = Vec::new();
    for k in 0..n {
        if !reached[k] || !matches!(ns[k].op, Op::NEWCLOSURE | Op::DUPCLOSURE) {
            continue;
        }
        let end = (k + 1..n).find(|&j| ns[j].op != Op::CAPTURE).unwrap_or(n);
        let mut regs = (k + 1..end).filter(|&j| ns[j].a == 0 && ns[j].b != ns[k].a && suspect[ns[j].b as usize]).map(|j| ns[j].b).collect::<Vec<_>>();
        regs.sort_unstable();
        regs.dedup();
        regs.retain(|&r| mixed(k, end, r));
        if !regs.is_empty() {
            copies.push((k, regs));
        }
    }
    !copies.is_empty() && give_copies(ns, p, copies)
}

fn settle_calls(ns: &mut Vec<N>, p: &mut Proto, doubt: bool, env: bool) -> Result<bool, (usize, &'static str)> {
    let mut changed = false;
    let mut kinds_at = None;
    let (mut scratch, mut spare) = (None, 0..0);
    let mut k = 0;
    while k < ns.len() {
        k += 1;
        let at = k - 1;
        if ns[at].gone || !is_fast(ns[at].op) {
            continue;
        }
        let Some(call) = ns[at].target.filter(|&t| t > at && is_call(ns[t].op)) else { continue };
        let Some(known) = builtin(ns[at].a) else { continue };
        let args = arguments(&ns[at], &ns[call], p);
        let id = ns[at].a;
        // (the VM writes a cross product where the call was, part by part, while it still reads both
        // vectors: into one of them, the later parts come from the earlier ones. Every other builtin
        // is done reading a part before it writes it)
        let torn = id == CROSS && args.as_ref().is_some_and(|args| args.contains(&Arg::Reg(ns[call].a)));
        const TORN: &str = "a cross product written over a vector it still reads";
        let Some(lie) = lie(ns, p, at, call, &known, args.as_deref(), doubt) else {
            if torn {
                return Err((ns[at].old_pc, TORN));
            }
            continue;
        };
        let results = ns[call].c as i32 - 1;
        let given = args.as_ref().map(|a| a.iter().filter(|a| **a != Arg::Rest).count());
        // (worked out from the code as it came: a fast call keeps its pc until it's settled)
        let kinds = &*kinds_at.get_or_insert_with(|| kinds(ns, p));
        let targeted = targets(ns);
        let mut unsure = Vec::new();
        let mut never = given.is_some_and(|n| n < known.needs as usize)
            || if known.gives == UNPACK { results >= 0 } else { results > known.gives as i32 }
            || id == ASSERT && results < 0
            || id == SELECT && results != 1
            || id == 41 && results == 0
            // (these want an exact number)
            || given.is_some_and(|n| id == 62 && n != 1 || id == 52 && n != 2 || known.gives == UNPACK && n == 2);
        if let Some(args) = &args
            && !never
        {
            let state = kinds.get(&ns[at].old_pc).copied().unwrap_or([b'?'; 256]);
            let kind = args.iter().map(|a| match *a {
                Arg::Reg(r) => state[r as usize],
                Arg::Constant(c) => kind_of(p.constants.get(c as usize)),
                Arg::Number(_) => b'n',
                Arg::Rest => b'?',
            });
            let mut kind = kind.collect::<Vec<_>>();
            // (loaded a little before it: nothing can have changed that, a closure's register or not)
            for (kind, arg) in kind.iter_mut().zip(args).filter(|(k, _)| **k == b'?') {
                if let Arg::Reg(r) = *arg {
                    *kind = loaded_kind(ns, p, &targeted, at, r);
                }
            }
            let numbers = args.iter().map(|&a| number(ns, p, &targeted, at, a)).collect::<Vec<_>>();
            // (extract's packed field and width are in range; select's takes "#", or a number
            // where there are that many)
            let checks = match id {
                SELECT if kind[0] == b's' => Vec::new(),
                SELECT => vec![Check::Type(0, b'n'), Check::AtLeast(0, 1.0), Check::Given(0)],
                _ => checks(if id == EXTRACTK { 0 } else { id }, given.unwrap_or(0), results, known.takes),
            };
            for check in checks {
                match holds(check, &kind, &numbers) {
                    Some(true) => {}
                    Some(false) => never = true,
                    None => unsure.push(check),
                }
            }
        }
        // the fast path never runs: only the plain code does
        if never {
            ns[at].gone = true;
            changed = true;
            continue;
        }
        // (with an unsafe environment the VM never takes the fast path: the plain code always
        // runs, so rewriting the hint to source that takes it when the arguments fit is a guess)
        if env {
            return Err((ns[at].old_pc, "a fast call whose builtin differs from its fallback, in code that can change its environment"));
        }
        // (an assert's fast path does nothing at all when what it's given is true, and then
        // neither does another function without effects)
        if id == ASSERT && matches!(lie, Lie::Callee(_)) {
            continue;
        }
        if torn {
            return Err((ns[at].old_pc, TORN));
        }
        if let Lie::Callee(load) = lie
            && (unsure.is_empty() || args.is_none())
        {
            changed |= set_import(p, &mut ns[load], known.paths[0]).is_some();
            continue;
        }
        let Some(args) = args.filter(|_| call + 1 < ns.len()) else { continue };
        if id == ASSERT {
            // true: on past the call it skips to. Anything else: the plain code
            let Arg::Reg(r) = args[0] else { continue };
            let n = &mut ns[at];
            (n.op, n.a, n.b, n.c, n.d, n.aux) = (Op::JUMPIF, r, 0, 0, 0, 0);
            n.target = Some(call + 1);
            changed = true;
            continue;
        }
        let path = loaded(ns, p, at, call).filter(|l| known.paths.contains(&l.as_str())).unwrap_or_else(|| known.paths[0].to_string());
        // (two ways there can only leave one result, not however many)
        if !unsure.is_empty() && results < 0 && !close_results(ns, p, at, call) {
            continue;
        }
        // where it can't be told whether the fast path takes them, the code asks what the VM does
        let Some((mut new, tests)) = tests(&ns[at], p, &args, &unsure, &mut scratch) else { continue };
        // (asked for no results, the fast path still leaves its first where the call was)
        let mut lands = ns[call];
        if results == 0 && known.gives > 0 && read_after(p, &ns[call]) {
            lands.c = 2;
        }
        let Some(made) = plain_call(&ns[at], &lands, p, &args, &path, &mut spare) else { continue };
        let shift = new.len();
        new.extend(made.into_iter().map(|mut n| {
            n.target = n.target.map(|t| t + shift);
            n
        }));
        // (nothing the compiler writes jumps in between; if something does, the old code stays
        // for it, behind a jump)
        let entered = !tests.is_empty() || (at + 1..=call).any(|j| targeted[j]);
        for n in &mut ns[at + 1..=call] {
            n.gone |= !entered;
        }
        splice(ns, at, new, entered.then_some(call + 1), &tests);
        changed = true;
    }
    if changed {
        drop_unread(ns, p);
    }
    Ok(changed)
}

// whether anything reads the register a call was in once the call is done
fn read_after(p: &Proto, call: &N) -> bool {
    let (index, insns) = (index(p), p.insns());
    let after = |pc: usize| index.get(pc).copied().filter(|&i| i != usize::MAX && i < insns.len());
    let Some(from) = after(call.old_pc) else { return false };
    let mut seen = vec![false; insns.len()];
    let mut work = liveness::successors(&insns, &index, from);
    while let Some(i) = work.pop() {
        if i >= insns.len() || std::mem::replace(&mut seen[i], true) {
            continue;
        }
        let insn = &insns[i];
        if liveness::reads(insn).has(call.a) {
            return true;
        }
        // (a fast call may skip what would write it)
        if is_fast(insn.op)
            && let Some(skipped) = after(insn.pc + 1 + insn.c as usize)
        {
            work.extend(liveness::successors(&insns, &index, skipped));
        }
        if !liveness::writes(insn).has(call.a) {
            work.extend(liveness::successors(&insns, &index, i));
        }
    }
    false
}

// A call whose results run to the top, made to give the one result it always has: whatever reads up
// to the top then reads up to that. False when it can give another number, or nothing that reads
// them is found
fn close_results(ns: &mut [N], p: &Proto, k: usize, call: usize) -> bool {
    let one = |path: &str| (1..=134).filter_map(builtin).any(|b| b.gives == 1 && b.paths.contains(&path));
    if !loaded(ns, p, k, call).is_some_and(|path| one(&path)) {
        return false;
    }
    let last = ns[call].a;
    // (what can stand between an open list and what takes it, by the compiler's own rules: see
    // validateVariadic in Luau's BytecodeBuilder.cpp)
    let passes = |op: Op| loads(op) || is_fast(op) || matches!(op, Op::CLOSEUPVALS | Op::NAMECALL | Op::NAMECALLUDATA | Op::GETGLOBAL | Op::GETTABLEKS | Op::COVERAGE);
    let Some(reader) = (call + 1..ns.len()).find(|&j| !ns[j].gone && !passes(ns[j].op)) else { return false };
    let n = &mut ns[reader];
    match n.op {
        op if is_call(op) && n.b == 0 && n.a < last => n.b = last - n.a + 1,
        Op::RETURN if n.b == 0 && n.a <= last => n.b = last - n.a + 2,
        Op::SETLIST if n.c == 0 && n.b <= last => n.c = last - n.b + 2,
        _ => return false,
    }
    ns[call].c = 2;
    true
}

// the import a fast call's own plain call loads
fn loaded(ns: &[N], p: &Proto, k: usize, call: usize) -> Option<String> {
    let load = (k + 1..call).rev().find(|&j| !ns[j].gone && loads(ns[j].op) && ns[j].a == ns[call].a)?;
    (ns[load].op == Op::GETIMPORT).then(|| import_path(p, &ns[load])).flatten()
}

// The checks a fast path makes, as code: a jump out (to be aimed at the plain code) where one
// fails. The jumps' places in it come back with it. `scratch`: the first of three registers the
// checks of a function share, once there are any
fn tests(fast: &N, p: &mut Proto, args: &[Arg], unsure: &[Check], scratch: &mut Option<u8>) -> Option<(Vec<N>, Vec<usize>)> {
    let blank = |op: Op, a: u8, b: u8| N { op, a, b, c: 0, d: 0, aux: 0, target: None, line: fast.line, old_pc: fast.old_pc, gone: false, paired: None };
    let (mut out, mut jumps) = (Vec::new(), Vec::new());
    if unsure.is_empty() {
        return Some((out, jumps));
    }
    let top = match *scratch {
        Some(top) => top,
        None if p.max_stack > 245 => return None,
        None => {
            p.max_stack += 3;
            *scratch.insert(p.max_stack - 3)
        }
    };
    // an argument in a register: its own, or a constant loaded into the one given
    let reg = |out: &mut Vec<N>, i: usize, scratch: u8| -> Option<u8> {
        Some(match args[i] {
            Arg::Reg(r) => r,
            Arg::Constant(c) => {
                let mut n = blank(Op::LOADK, scratch, 0);
                set_d(&mut n, c as i32);
                out.push(n);
                scratch
            }
            Arg::Number(v) => {
                let mut n = blank(Op::LOADN, scratch, 0);
                set_d(&mut n, v);
                out.push(n);
                scratch
            }
            Arg::Rest => return None,
        })
    };
    let number = |out: &mut Vec<N>, v: f64, r: u8| {
        let mut n = blank(Op::LOADN, r, 0);
        set_d(&mut n, v as i32);
        out.push(n);
    };
    let jump = |out: &mut Vec<N>, jumps: &mut Vec<usize>, op: Op, a: u8, aux: u32| {
        let mut n = blank(op, a, 0);
        n.aux = aux;
        jumps.push(out.len());
        out.push(n);
    };
    // calls a function of one argument on a register, into the first scratch one
    let ask = |out: &mut Vec<N>, p: &mut Proto, id: u8, path: &str, r: u8| -> Option<()> {
        if r != top + 1 {
            out.push(blank(Op::MOVE, top + 1, r));
        }
        let mut mark = blank(Op::FASTCALL, id, 0);
        mark.target = Some(out.len() + 2);
        out.push(mark);
        let mut load = blank(Op::GETIMPORT, top, 0);
        set_import(p, &mut load, path)?;
        out.push(load);
        let mut call = blank(Op::CALL, top, 2);
        call.c = 2;
        out.push(call);
        Some(())
    };
    for &check in unsure {
        match check {
            Check::Type(i, want) => {
                let r = reg(&mut out, i, top + 1)?;
                let name: &[u8] = match want {
                    b'n' => b"number",
                    b's' => b"string",
                    b't' => b"table",
                    b'b' => b"buffer",
                    _ => b"vector",
                };
                let name = constant(p, Constant::String(name.to_vec()))?;
                ask(&mut out, p, 40, "type", r)?;
                jump(&mut out, &mut jumps, Op::JUMPXEQKS, top, name as u32 | 1 << 31);
            }
            Check::Bare(i) => {
                let r = reg(&mut out, i, top + 1)?;
                ask(&mut out, p, 60, "getmetatable", r)?;
                jump(&mut out, &mut jumps, Op::JUMPXEQKNIL, top, 1 << 31);
            }
            Check::Given(i) => {
                let mut sign = blank(Op::LOADK, top + 1, 0);
                set_d(&mut sign, i32::try_from(constant(p, Constant::String(b"#".to_vec()))?).ok().filter(|&c| c <= 32767)?);
                out.push(sign);
                out.push(blank(Op::GETVARARGS, top + 2, 0));
                let mut mark = blank(Op::FASTCALL, SELECT, 0);
                mark.target = Some(out.len() + 2);
                out.push(mark);
                let mut load = blank(Op::GETIMPORT, top, 0);
                set_import(p, &mut load, "select")?;
                out.push(load);
                let mut call = blank(Op::CALL, top, 0);
                call.c = 2;
                out.push(call);
                let r = reg(&mut out, i, top + 1)?;
                jump(&mut out, &mut jumps, Op::JUMPIFNOTLE, r, top as u32);
            }
            Check::AtLeast(i, c) => {
                let r = reg(&mut out, i, top)?;
                number(&mut out, c, top + 1);
                jump(&mut out, &mut jumps, Op::JUMPIFNOTLE, top + 1, r as u32);
            }
            Check::Below(i, c) => {
                let r = reg(&mut out, i, top)?;
                number(&mut out, c, top + 1);
                jump(&mut out, &mut jumps, Op::JUMPIFNOTLT, r, top as u32 + 1);
            }
            Check::Within(i, s) => {
                let r = reg(&mut out, i, top)?;
                let s = reg(&mut out, s, top + 1)?;
                out.push(blank(Op::LENGTH, top + 1, s));
                jump(&mut out, &mut jumps, Op::JUMPIFNOTLE, r, top as u32 + 1);
            }
            Check::Ordered(i, j) => {
                let x = reg(&mut out, i, top)?;
                let y = reg(&mut out, j, top + 1)?;
                jump(&mut out, &mut jumps, Op::JUMPIFNOTLE, x, y as u32);
            }
            Check::Apart(i, j, c) | Check::SumTo(i, j, c) => {
                let x = reg(&mut out, i, top)?;
                let y = reg(&mut out, j, top + 1)?;
                let apart = matches!(check, Check::Apart(..));
                let mut n = if apart { blank(Op::SUB, top, y) } else { blank(Op::ADD, top, x) };
                n.c = if apart { x } else { y };
                out.push(n);
                number(&mut out, c, top + 1);
                jump(&mut out, &mut jumps, if apart { Op::JUMPIFNOTEQ } else { Op::JUMPIFNOTLE }, top, top as u32 + 1);
            }
        }
    }
    Some((out, jumps))
}

// the instructions for `results = builtin(args)` where `call` puts its results, as the compiler
// lays a fast call out. `spare`: registers past the function's own that its calls share, once one
// needs them
fn plain_call(fast: &N, call: &N, p: &mut Proto, args: &[Arg], path: &str, spare: &mut std::ops::Range<usize>) -> Option<Vec<N>> {
    let base = call.a;
    let blank = |op: Op, a: u8, b: u8| N { op, a, b, c: 0, d: 0, aux: 0, target: None, line: fast.line, old_pc: fast.old_pc, gone: false, paired: None };
    let place = |i: usize| (base as usize + 1 + i <= 250).then(|| base + 1 + i as u8);
    place(args.len())?;
    let mut out = Vec::new();
    // an argument written over before it's read goes through registers past the function's own
    let clash = args.iter().enumerate().any(|(i, a)| matches!(a, Arg::Reg(r) if (0..i).any(|j| place(j) == Some(*r) && args[j] != Arg::Reg(*r))));
    let mut from = args.to_vec();
    if clash {
        let past = base as usize + 1 + args.len();
        if spare.start < past || spare.len() < args.len() {
            let top = (p.max_stack as usize).max(past);
            if top + args.len() > 250 {
                return None;
            }
            *spare = top..top + args.len();
            p.max_stack = spare.end as u8;
        }
        let top = spare.start;
        for (i, a) in from.iter_mut().enumerate() {
            if let Arg::Reg(r) = *a {
                let t = (top + i) as u8;
                out.push(blank(Op::MOVE, t, r));
                *a = Arg::Reg(t);
            }
        }
    }
    p.max_stack = p.max_stack.max((base as usize + 1 + args.len()) as u8);
    let mut open = false;
    for (i, a) in from.iter().enumerate() {
        let to = place(i)?;
        match *a {
            Arg::Reg(r) if r == to => {}
            Arg::Reg(r) => out.push(blank(Op::MOVE, to, r)),
            Arg::Constant(c) => {
                let mut n = blank(Op::LOADK, to, 0);
                set_d(&mut n, i32::try_from(c).ok().filter(|&c| c <= 32767)?);
                out.push(n);
            }
            Arg::Number(v) => {
                let mut n = blank(Op::LOADN, to, 0);
                set_d(&mut n, v);
                out.push(n);
            }
            Arg::Rest => {
                out.push(blank(Op::GETVARARGS, to, 0));
                open = true;
            }
        }
    }
    // (the marker the lifter knows a builtin's call by)
    let mark = out.len();
    out.push(blank(Op::FASTCALL, fast.a, 0));
    let mut load = blank(Op::GETIMPORT, base, 0);
    set_import(p, &mut load, path)?;
    out.push(load);
    let mut made = blank(Op::CALL, base, if open { 0 } else { args.len() as u8 + 1 });
    made.c = call.c;
    out.push(made);
    // (a target inside the new code: splice counts it from its start)
    out[mark].target = Some(out.len() - 1);
    Some(out)
}

// puts `new` where the instruction at `at` was, and a jump to `on` after it when there is one.
// `out`: which of the new ones jump to what came after the old one
fn splice(ns: &mut Vec<N>, at: usize, mut new: Vec<N>, on: Option<usize>, out: &[usize]) {
    let extra = new.len() + on.is_some() as usize - 1;
    let moved = |t: usize| if t > at { t + extra } else { t };
    for n in new.iter_mut().filter(|n| is_fast(n.op)) {
        n.target = n.target.map(|t| t + at);
    }
    if let Some(on) = on {
        let mut jump = new[0];
        (jump.op, jump.a, jump.b, jump.c, jump.d, jump.aux) = (Op::JUMP, 0, 0, 0, 0, 0);
        jump.target = Some(moved(on));
        new.push(jump);
    }
    for &j in out {
        new[j].target = Some(at + extra + 1);
    }
    for n in ns.iter_mut() {
        n.target = n.target.map(moved);
        n.paired = n.paired.map(moved);
    }
    ns.splice(at..=at, new);
}

// What the skipped code would have read, and nothing reads now: loads of it, which do nothing else
fn drop_unread(ns: &mut [N], p: &Proto) {
    // (a register a closure shares is read where no instruction says so)
    let shared = ns.iter().filter(|n| !n.gone && n.op == Op::CAPTURE && n.a == 1).map(|n| n.b).collect::<Vec<_>>();
    let was = crate::liveness::analyze(&p.insns(), &index(p));
    let old = p.insns();
    loop {
        let mut q = p.clone();
        if encode(ns, &mut q).is_none() {
            return;
        }
        let now = liveness::analyze(&q.insns(), &index(&q));
        let live = (0..ns.len()).filter(|&k| !ns[k].gone).collect::<Vec<_>>();
        let mut any = false;
        for (i, &k) in live.iter().enumerate() {
            let n = ns[k];
            if !loads(n.op) || shared.contains(&n.a) || now.live_after[i].has(n.a) || n.op == Op::GETIMPORT && !safe_import(p, &n) {
                continue;
            }
            // (one that was as unread before stays: the compiler left it, or the source has it)
            let before = old.iter().position(|o| o.pc == n.old_pc && o.op == n.op && o.a == n.a);
            if before.is_some_and(|b| !was.live_after[b].has(n.a)) {
                continue;
            }
            ns[k].gone = true;
            any = true;
        }
        if !any {
            return;
        }
    }
}

fn index(p: &Proto) -> Vec<usize> {
    let mut index_of = vec![usize::MAX; p.code.len() + 1];
    for (k, i) in p.insns().iter().enumerate() {
        index_of[i.pc] = k;
    }
    index_of
}

// `for ... in pairs(t)` and `ipairs(t)`: FORGPREP_NEXT takes the fast path for what pairs returns
// and FORGPREP_INEXT for what ipairs does, and there FORGLOOP's top AUX bit says whether to stop at
// the first nil, as ipairs would. Off the fast path the function the call loaded decides
fn settle_loops(ns: &mut [N], p: &mut Proto, env: bool) -> Result<bool, (usize, &'static str)> {
    let mut changed = false;
    for k in 0..ns.len() {
        let next = match ns[k].op {
            Op::FORGPREP_NEXT => true,
            Op::FORGPREP_INEXT => false,
            _ => continue,
        };
        let Some(end) = ns[k].target.filter(|&t| ns[t].op == Op::FORGLOOP) else { continue };
        let a = ns[k].a;
        let Some(call) = (0..k).rev().find(|&j| !ns[j].gone).filter(|&j| is_call(ns[j].op) && ns[j].a == a) else { continue };
        let Some(load) = (0..call).rev().find(|&j| !ns[j].gone && loads(ns[j].op) && ns[j].a == a).filter(|&j| ns[j].op == Op::GETIMPORT) else { continue };
        let pairs = match import_path(p, &ns[load]).as_deref() {
            Some("pairs") => true,
            Some("ipairs") => false,
            _ => continue,
        };
        let runs = if pairs == next { ns[end].aux >> 31 == 0 } else { pairs };
        if runs != pairs {
            if env {
                return Err((ns[k].old_pc, "a loop whose hint differs from its call, in code that can change its environment"));
            }
            if set_import(p, &mut ns[load], if runs { "pairs" } else { "ipairs" }).is_some() {
                changed = true;
            }
        }
    }
    Ok(changed)
}
