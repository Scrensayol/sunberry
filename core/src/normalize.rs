// Undoes rewrites that keep what a function does but not the shapes Luau's compiler writes
// (Rosetta's hard tier, and obfuscators doing the same): code nothing reaches, no-ops and jumps
// to the next instruction, branches that always go one way, instructions swapped for others that
// do the same, and registers moved away from where the compiler puts them. The lifter replays
// the compiler, so it needs those shapes back. Only used when a script doesn't lift as it is.

use crate::map::{HashMap, HashSet};

use crate::{
    bytecode::{Constant, Insn, Op, Proto},
    simplify::{Level, finish, simplify},
    structure::structure,
};

#[derive(Clone, Copy)]
pub struct N {
    pub op: Op,
    pub a: u8,
    pub b: u8,
    pub c: u8,
    pub d: i32,
    pub aux: u32,
    // the instruction it jumps to, by index
    pub target: Option<usize>,
    pub line: u32,
    pub old_pc: usize,
    pub gone: bool,
    // for a FORNLOOP nothing reaches, kept as where its loop ends: its FORNPREP's index
    pub paired: Option<usize>,
}

// D shares its bits with B and C
pub(crate) fn set_d(n: &mut N, d: i32) {
    n.d = d;
    n.b = d as u16 as u8;
    n.c = (d as u16 >> 8) as u8;
}

fn word_of(n: &N) -> u32 {
    n.op as u32 | (n.a as u32) << 8 | (n.b as u32) << 16 | (n.c as u32) << 24
}

// never falls through to the next instruction
pub(crate) fn ends(n: &N) -> bool {
    matches!(n.op, Op::JUMP | Op::JUMPBACK | Op::JUMPX | Op::RETURN | Op::FORGPREP | Op::FORGPREP_INEXT | Op::FORGPREP_NEXT)
        || n.op == Op::LOADB && n.c != 0
}

// where an instruction's jump sits: D, E (JUMPX) or C (a skip, LOADB and the fast calls)
fn jumps_in_c(op: Op) -> bool {
    matches!(op, Op::LOADB | Op::FASTCALL | Op::FASTCALL1 | Op::FASTCALL2 | Op::FASTCALL2K | Op::FASTCALL3 | Op::FASTPCALL)
}

pub(crate) fn decode(p: &Proto) -> Vec<N> {
    let insns = p.insns();
    let mut index_of = vec![usize::MAX; p.code.len() + 1];
    for (k, i) in insns.iter().enumerate() {
        index_of[i.pc] = k;
    }
    index_of[p.code.len()] = insns.len();
    let target = |i: &Insn| -> Option<usize> {
        let t = if jumps_in_c(i.op) && i.op != Op::LOADB { Some(i.pc + 1 + i.c as usize) } else { i.target() };
        t.and_then(|t| index_of.get(t).copied()).filter(|&k| k != usize::MAX && k < insns.len())
    };
    insns
        .iter()
        .map(|i| N {
            // (CALLFB is a CALL that also counts what it calls: the same thing to everything here)
            op: if i.op == Op::CALLFB { Op::CALL } else { i.op },
            a: i.a,
            b: i.b,
            c: i.c,
            d: i.d(),
            aux: i.aux,
            target: target(i),
            line: p.lines.as_ref().and_then(|l| l.get(i.pc).copied()).unwrap_or(0),
            old_pc: i.pc,
            gone: false,
            paired: None,
        })
        .collect()
}

// the surviving instruction control reaches from k on: k itself, or the next one that isn't gone
#[inline(always)]
pub(crate) fn live_from(ns: &[N], mut k: usize) -> usize {
    while k < ns.len() && ns[k].gone {
        k += 1;
    }
    k
}

// the registers an instruction names: bit offsets in its word and its AUX word, and the run of
// registers it reaches from its first one (first, how many; -1 for "to the top")
struct RegFields {
    main: [u32; 4],
    main_len: usize,
    aux: [u32; 2],
    aux_len: usize,
    range: Option<(u8, i32)>,
}

fn reg_fields(n: &N) -> RegFields {
    use Op::*;
    let (a, b, c) = (8, 16, 24);
    let mut main = [0u32; 4];
    let mut main_len = 0;
    let mut aux = [0u32; 2];
    let mut aux_len = 0;
    let mut push_main = |s: u32| {
        main[main_len] = s;
        main_len += 1;
    };
    let a_is_reg = !matches!(
        n.op,
        NOP | BREAK | JUMP | JUMPBACK | PREPVARARGS | JUMPX | COVERAGE | CAPTURE | FASTCALL | FASTCALL1 | FASTCALL2 | FASTCALL2K | FASTCALL3 | FASTPCALL
    );
    if a_is_reg {
        push_main(a);
    }
    match n.op {
        MOVE | GETTABLE | SETTABLE | GETTABLEKS | SETTABLEKS | GETTABLEN | SETTABLEN | NAMECALL | ADDK | SUBK | MULK | DIVK | MODK | POWK | IDIVK
        | ANDK | ORK | NOT | MINUS | LENGTH | SETLIST => push_main(b),
        ADD | SUB | MUL | DIV | MOD | POW | IDIV | AND | OR | CONCAT => {
            push_main(b);
            push_main(c);
        }
        SUBRK | DIVRK => push_main(c),
        FASTCALL1 | FASTCALL2 | FASTCALL2K | FASTCALL3 => push_main(b),
        CAPTURE if n.a <= 1 => push_main(b),
        _ => {}
    }
    if matches!(n.op, GETTABLE | SETTABLE) {
        push_main(c);
    }
    match n.op {
        JUMPIFEQ | JUMPIFLE | JUMPIFLT | JUMPIFNOTEQ | JUMPIFNOTLE | JUMPIFNOTLT | FASTCALL2 => {
            aux[0] = 0;
            aux_len = 1;
        }
        FASTCALL3 => {
            aux[0] = 0;
            aux[1] = 8;
            aux_len = 2;
        }
        _ => {}
    }
    let range = match n.op {
        CALL => {
            let (b, c) = (n.b as i32, n.c as i32);
            if b == 0 || c == 0 { Some((n.a, -1)) } else { Some((n.a, (b - 1).max(c - 1) + 1)) }
        }
        RETURN | GETVARARGS => Some((n.a, if n.b == 0 { -1 } else { n.b as i32 - 1 })),
        SETLIST => Some((n.b, if n.c == 0 { -1 } else { n.c as i32 - 1 })),
        CONCAT => Some((n.b, n.c as i32 - n.b as i32 + 1)),
        NAMECALL => Some((n.a, 2)),
        FORNPREP | FORNLOOP => Some((n.a, 3)),
        FORGLOOP => Some((n.a, 3 + (n.aux & 0xff) as i32)),
        FORGPREP | FORGPREP_INEXT | FORGPREP_NEXT => Some((n.a, 5)),
        LOADNIL => Some((n.a, 1)),
        _ => None,
    };
    RegFields { main, main_len, aux, aux_len, range }
}

// the run of registers it reaches from its first one, -1 long for "to the top"
pub(crate) fn reg_run(n: &N) -> Option<(u8, i32)> {
    reg_fields(n).range.filter(|&(_, count)| count != 1)
}

pub(crate) fn regs_of(n: &N) -> Vec<u8> {
    let f = reg_fields(n);
    let w = word_of(n);
    let mut out = Vec::with_capacity(f.main_len + f.aux_len + f.range.map_or(0, |(_, k)| k.max(0) as usize));
    out.extend(f.main[..f.main_len].iter().map(|&s| (w >> s) as u8));
    out.extend(f.aux[..f.aux_len].iter().map(|&s| (n.aux >> s) as u8));
    if let Some((s, k)) = f.range
        && k > 0
    {
        out.extend((s as u32..(s as u32 + k as u32).min(256)).map(|r| r as u8));
    }
    out
}

pub(crate) fn remap(n: &mut N, map: &[u8; 256]) {
    let f = reg_fields(n);
    let mut w = word_of(n);
    for &s in &f.main[..f.main_len] {
        let r = (w >> s) as u8;
        w = (w & !(0xff << s)) | (map[r as usize] as u32) << s;
    }
    n.a = (w >> 8) as u8;
    n.b = (w >> 16) as u8;
    n.c = (w >> 24) as u8;
    for &s in &f.aux[..f.aux_len] {
        let r = (n.aux >> s) as u8;
        n.aux = (n.aux & !(0xff << s)) | (map[r as usize] as u32) << s;
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Known {
    Nil,
    Bool(bool),
    Num(f64),
}

impl Known {
    fn truthy(self) -> bool {
        !matches!(self, Known::Nil | Known::Bool(false))
    }
}

// Branches whose operands are constants worked out in the same straight run (a scratch register
// loaded with a boolean and tested, b <= a * a) always go one way: they become a jump, or
// nothing. Returns whether any did.
fn fold_branches(ns: &mut [N], p: &Proto) -> bool {
    let test = |n: &N| matches!(n.op, Op::JUMPIF | Op::JUMPIFNOT | Op::JUMPIFLE | Op::JUMPIFLT | Op::JUMPIFNOTLE | Op::JUMPIFNOTLT);
    let decided = decided_tests(ns, p);
    // (only on registers the code itself never uses: ones nothing reads but tests, and arithmetic
    // for another of them. The compiler's own constant tests, which -O0 leaves, test the code's
    // registers, and stay. What only such a test's other way gets to doesn't count: junk reads
    // anything)
    let mut live = vec![false; ns.len()];
    let mut work = vec![0];
    while let Some(k) = work.pop() {
        if k < ns.len() && !std::mem::replace(&mut live[k], true) {
            if decided[k] != Some(false) {
                work.extend(ns[k].target);
            }
            if decided[k] != Some(true) && falls(&ns[k]) {
                work.push(k + 1);
            }
        }
    }
    let highest = ns.iter().filter(|n| n.op == Op::CALL && n.c == 0 || n.op == Op::GETVARARGS && n.b == 0).map(|n| n.a).max().unwrap_or(0);
    let mut scratch = [true; 256];
    loop {
        let before = scratch;
        for (k, n) in ns.iter().enumerate().filter(|(k, n)| live[*k] && !n.gone && !test(n)) {
            if matches!(n.op, Op::MUL | Op::ADD | Op::SUB) && scratch[n.a as usize] {
                continue;
            }
            let open = matches!(n.op, Op::CALL | Op::RETURN) && n.b == 0 || n.op == Op::SETLIST && n.c == 0;
            for r in reads_at(ns, k).into_iter().chain((n.op == Op::CAPTURE && n.a <= 1).then_some(n.b)) {
                if !open || r <= highest {
                    scratch[r as usize] = false;
                }
            }
        }
        if scratch == before {
            break;
        }
    }
    let mut changed = false;
    for (n, decided) in ns.iter_mut().zip(decided) {
        let two = matches!(n.op, Op::JUMPIFLE | Op::JUMPIFLT | Op::JUMPIFNOTLE | Op::JUMPIFNOTLT);
        let Some(jumps) = decided.filter(|_| scratch[n.a as usize] && (!two || scratch[(n.aux & 0xff) as usize])) else { continue };
        if jumps {
            n.op = Op::JUMP;
            n.a = 0;
        } else {
            n.gone = true;
        }
        changed = true;
    }
    changed
}

// Tests of constants worked out in the same straight run: whether each always jumps, or never does
fn decided_tests(ns: &[N], p: &Proto) -> Vec<Option<bool>> {
    let mut out = vec![None; ns.len()];
    let mut leader = vec![false; ns.len() + 1];
    for n in ns.iter() {
        if let Some(t) = n.target {
            leader[t] = true;
        }
    }
    let mut known: [Option<Known>; 256] = [None; 256];
    for k in 0..ns.len() {
        if leader[k] || (k > 0 && ends(&ns[k - 1])) {
            known = [None; 256];
        }
        let n = ns[k];
        if n.gone {
            continue;
        }
        let num = |r: u8, known: &[Option<Known>; 256]| match known[r as usize] {
            Some(Known::Num(x)) => Some(x),
            _ => None,
        };
        out[k] = match n.op {
            Op::JUMPIF => known[n.a as usize].map(Known::truthy),
            Op::JUMPIFNOT => known[n.a as usize].map(|v| !v.truthy()),
            Op::JUMPIFLE | Op::JUMPIFLT | Op::JUMPIFNOTLE | Op::JUMPIFNOTLT => match (num(n.a, &known), num(n.aux as u8, &known)) {
                (Some(x), Some(y)) => Some(match n.op {
                    Op::JUMPIFLE => x <= y,
                    Op::JUMPIFLT => x < y,
                    Op::JUMPIFNOTLE => !(x <= y),
                    _ => !(x < y),
                }),
                _ => None,
            },
            _ => None,
        };
        if out[k].is_some() {
            known = [None; 256];
            continue;
        }
        // what this instruction leaves in registers
        let value = match n.op {
            Op::LOADNIL => Some(Known::Nil),
            Op::LOADB if n.c == 0 => Some(Known::Bool(n.b != 0)),
            Op::LOADN => Some(Known::Num(n.d as f64)),
            Op::LOADK => match p.constants.get(n.d as u16 as usize) {
                Some(Constant::Nil) => Some(Known::Nil),
                Some(Constant::Boolean(b)) => Some(Known::Bool(*b)),
                Some(Constant::Number(x)) => Some(Known::Num(*x)),
                _ => None,
            },
            Op::MUL | Op::ADD | Op::SUB => match (num(n.b, &known), num(n.c, &known)) {
                (Some(x), Some(y)) => Some(Known::Num(match n.op {
                    Op::MUL => x * y,
                    Op::ADD => x + y,
                    _ => x - y,
                })),
                _ => None,
            },
            _ => None,
        };
        // (anything else may write registers it names, or past them: forget what it touches)
        let regs = regs_of(&n);
        match n.op {
            Op::CALL | Op::GETVARARGS if regs.is_empty() || n.c == 0 || n.b == 0 => known = [None; 256],
            Op::CALL | Op::NAMECALL | Op::FORGLOOP | Op::FORNLOOP | Op::FORNPREP | Op::FORGPREP | Op::FORGPREP_INEXT | Op::FORGPREP_NEXT | Op::CONCAT => {
                for r in n.a as usize..256 {
                    known[r] = None;
                }
            }
            _ => {
                for r in regs {
                    known[r as usize] = None;
                }
            }
        }
        if let Some(v) = value {
            known[n.a as usize] = Some(v);
        }
    }
    out
}

pub(crate) fn falls(n: &N) -> bool {
    !ends(n)
}

// marks everything control never reaches as gone
fn drop_unreachable(ns: &mut [N]) {
    let mut seen = vec![false; ns.len()];
    let mut work = vec![live_from(ns, 0)];
    while let Some(k) = work.pop() {
        if k >= ns.len() || seen[k] {
            continue;
        }
        seen[k] = true;
        if let Some(t) = ns[k].target {
            work.push(live_from(ns, t));
        }
        if falls(&ns[k]) {
            work.push(live_from(ns, k + 1));
        }
    }
    // (but a loop's FORNLOOP, which the compiler leaves after a body that always breaks: it's
    // where the loop ends, and FORNLOOP only ever means that)
    for k in 0..ns.len() {
        if seen[k] && ns[k].op == Op::FORNPREP {
            // (paired by register and the `for` line both carry: the compiler may thread
            // FORNLOOP's jump back through a body that's only a jump)
            let body = live_from(ns, k + 1);
            let pair = |l: usize| ns[l].op == Op::FORNLOOP && ns[l].a == ns[k].a;
            let found = (0..ns.len())
                .find(|&l| pair(l) && ns[l].target.map(|t| live_from(ns, t)) == Some(body))
                .or_else(|| (0..ns.len()).find(|&l| pair(l) && !seen[l] && ns[l].line == ns[k].line));
            if let Some(l) = found
                && !seen[l]
            {
                seen[l] = true;
                ns[l].paired = Some(k);
            }
        }
    }
    // (and a for-in body that's only a `break`, which FORGLOOP's jump back skips once threaded:
    // the jumps from FORGPREP to it are where the loop's body is)
    for k in 0..ns.len() {
        if seen[k] && matches!(ns[k].op, Op::FORGPREP | Op::FORGPREP_INEXT | Op::FORGPREP_NEXT) {
            // (where a jump lands past any jumps it lands on)
            let land = |mut j: usize, chain: &mut Vec<usize>| {
                while j < ns.len() && matches!(ns[j].op, Op::JUMP | Op::JUMPX) && !chain.contains(&j) {
                    chain.push(j);
                    j = ns[j].target.map_or(ns.len(), |t| live_from(ns, t));
                }
                j
            };
            let Some(back) = ns[k].target.map(|t| live_from(ns, t)).and_then(|l| ns.get(l)).and_then(|l| l.target) else { continue };
            let back = land(live_from(ns, back), &mut Vec::new());
            let mut chain = Vec::new();
            let start = live_from(ns, k + 1);
            if start < ns.len() && !seen[start] && back < ns.len() && land(start, &mut chain) == back {
                chain.retain(|&j| !seen[j]);
                for j in chain {
                    seen[j] = true;
                }
            }
        }
    }
    // (and a return right after something reachable that never falls through: the return Luau
    // copied over a then branch's jump past an else, after a loop that leaves on its own, which
    // marks where the branch ends. Junk always has something before its own)
    // (junk may sit between the two: what's right before the return still never falls
    // through, and back past junk is something reachable that doesn't either)
    let junk_op = |n: &N| matches!(n.op, Op::LOADN | Op::LOADK | Op::MOVE | Op::ADD | Op::SUB | Op::MUL | Op::NOT | Op::LOADNIL | Op::JUMPIF | Op::JUMPIFNOT | Op::JUMP | Op::RETURN) || n.op == Op::LOADB && n.c == 0;
    for k in 0..ns.len() {
        if seen[k] || ns[k].op != Op::RETURN {
            continue;
        }
        let Some(prev) = (0..k).rev().find(|&j| !ns[j].gone) else { continue };
        if !ends(&ns[prev]) {
            continue;
        }
        let back = (0..k).rev().find(|&j| !ns[j].gone && (seen[j] || !junk_op(&ns[j])));
        if back.is_some_and(|j| seen[j] && ends(&ns[j])) {
            seen[k] = true;
        }
    }
    // (and the jump past an else right after a then branch's `if ... then return end`: Luau
    // threaded that if's condition through it, so the two go to the same place)
    // (blocks shuffled apart: the return on the jump's line whose condition goes there too)
    let cond = |n: &N| n.target.is_some() && falls(n) && !matches!(n.op, Op::FASTCALL | Op::FASTCALL1 | Op::FASTCALL2 | Op::FASTCALL2K | Op::FASTCALL3 | Op::FASTPCALL | Op::FORNPREP | Op::FORNLOOP | Op::FORGLOOP | Op::LOADB);
    // (where a jump lands past any jumps it lands on)
    let land = |t: usize| {
        let mut j = live_from(ns, t);
        for _ in 0..16 {
            match ns.get(j) {
                Some(n) if matches!(n.op, Op::JUMP | Op::JUMPX) && n.target.is_some() => j = live_from(ns, n.target.unwrap()),
                _ => break,
            }
        }
        j
    };
    // (the return a condition falls into, through straight code and jumps)
    let falls_to = |c: usize| {
        let mut j = live_from(ns, c + 1);
        for _ in 0..256 {
            let n = ns.get(j)?;
            match n.op {
                Op::RETURN => return Some(j),
                Op::JUMP | Op::JUMPX => j = live_from(ns, n.target?),
                _ if ends(n) || n.target.is_some() && !matches!(n.op, Op::FASTCALL | Op::FASTCALL1 | Op::FASTCALL2 | Op::FASTCALL2K | Op::FASTCALL3 | Op::FASTPCALL) => return None,
                _ => j = live_from(ns, j + 1),
            }
        }
        None
    };
    // (each reachable condition's return and where its jump lands, worked out once)
    let conds = (0..ns.len())
        .filter(|&c| seen[c] && !ns[c].gone && cond(&ns[c]))
        .filter_map(|c| Some((falls_to(c)?, land(ns[c].target.unwrap()))))
        .collect::<Vec<_>>();
    let goes_like = |r: usize, k: usize| {
        let to = land(ns[k].target.unwrap());
        conds.iter().any(|&(cr, ct)| cr == r && ct == to)
    };
    // (and the jump past an else right after a loop that ends a then branch, junk between the
    // two: on the JUMPBACK's line, going where the loop's own condition leaves to)
    for k in 0..ns.len() {
        if seen[k] || !matches!(ns[k].op, Op::JUMP | Op::JUMPX) || ns[k].target.is_none() {
            continue;
        }
        let Some(prev) = (0..k).rev().find(|&j| !ns[j].gone) else { continue };
        let back = (0..k).rev().find(|&j| !ns[j].gone && (seen[j] || !junk_op(&ns[j])));
        let Some(back) = back.filter(|&j| seen[j] && ns[j].op == Op::JUMPBACK && ns[j].line == ns[k].line && ends(&ns[prev])) else { continue };
        let to = land(ns[k].target.unwrap());
        let head = ns[back].target.map_or(back, |t| live_from(ns, t));
        if to > back && (head..back).any(|c| seen[c] && !ns[c].gone && cond(&ns[c]) && land(ns[c].target.unwrap()) == to) {
            seen[k] = true;
        }
    }
    let mut pairs = Vec::new();
    for k in 0..ns.len() {
        if seen[k] || !matches!(ns[k].op, Op::JUMP | Op::JUMPX) || ns[k].target.is_none() {
            continue;
        }
        let Some(prev) = (0..k).rev().find(|&j| !ns[j].gone) else { continue };
        if !ends(&ns[prev]) {
            continue;
        }
        let r = if seen[prev] && ns[prev].op == Op::RETURN && ns[prev].line == ns[k].line && goes_like(prev, k) {
            Some(prev)
        } else {
            (0..ns.len()).find(|&r| seen[r] && !ns[r].gone && ns[r].op == Op::RETURN && ns[r].line == ns[k].line && goes_like(r, k))
        };
        if let Some(r) = r {
            pairs.push((k, r));
        }
    }
    for (k, r) in pairs {
        seen[k] = true;
        ns[k].paired = Some(r);
    }
    for (k, n) in ns.iter_mut().enumerate() {
        if !seen[k] {
            n.gone = true;
        }
    }
}


// the registers an instruction reads (a rough superset is fine: it only keeps code)
fn reads(n: &N) -> Vec<u8> {
    let mut out = regs_of(n);
    // (open arguments, a return list or a SETLIST read everything from their first register up,
    // see reads_at; a call's open results, and GETVARARGS's, are only written)
    match n.op {
        Op::CALL => {
            out = vec![n.a];
            if n.b == 0 {
                out.extend(n.a..=255);
            } else {
                out.extend((n.a as u32..n.a as u32 + n.b as u32).map(|r| r as u8));
            }
        }
        // (only these: where the result goes, and self, are written)
        Op::CONCAT => return (n.b..=n.c.max(n.b)).collect(),
        Op::NAMECALL => return vec![n.b],
        Op::RETURN | Op::SETLIST => {
            if let Some((s, -1)) = reg_fields(n).range {
                out.extend(s..=255);
            }
        }
        _ => {}
    }
    let writes_only = matches!(n.op, Op::LOADNIL | Op::LOADB | Op::LOADN | Op::LOADK | Op::LOADKX | Op::GETGLOBAL | Op::GETUPVAL | Op::GETIMPORT | Op::NEWTABLE | Op::DUPTABLE | Op::NEWCLOSURE | Op::DUPCLOSURE | Op::GETVARARGS);
    if writes_only {
        out.clear();
    } else if matches!(n.op, Op::MOVE | Op::GETTABLE | Op::GETTABLEKS | Op::GETTABLEN | Op::ADD | Op::SUB | Op::MUL | Op::DIV | Op::MOD | Op::POW | Op::IDIV | Op::ADDK | Op::SUBK | Op::MULK | Op::DIVK | Op::MODK | Op::POWK | Op::IDIVK | Op::AND | Op::OR | Op::ANDK | Op::ORK | Op::NOT | Op::MINUS | Op::LENGTH | Op::SUBRK | Op::DIVRK)
        && !out.iter().skip(1).any(|&r| r == n.a)
    {
        out.remove(0);
    }
    out
}

// Loads nothing ever reads: the scratch registers an always-one-way branch tested, once the
// branch is folded. A register qualifies when everything writing it is a constant load or
// arithmetic on numbers, and everything reading it is that arithmetic for another such register.
// what instruction k reads: a run to the top only up to where the open results it takes start,
// which the instruction just before it (a call or GETVARARGS) wrote itself
pub(crate) fn reads_at(ns: &[N], k: usize) -> Vec<u8> {
    let n = &ns[k];
    if let Some((s, -1)) = reg_fields(n).range
        && matches!(n.op, Op::CALL | Op::RETURN | Op::SETLIST)
        && let Some(prev) = (0..k).rev().find(|&j| !ns[j].gone)
        && let producer = ns[prev]
        && (producer.op == Op::CALL && producer.c == 0 || producer.op == Op::GETVARARGS && producer.b == 0)
        && producer.a >= s
    {
        let mut out = reads(n).into_iter().filter(|&r| r < s).collect::<Vec<_>>();
        out.extend(s..producer.a);
        return out;
    }
    reads(n)
}

pub(crate) fn drop_dead_loads(ns: &mut [N], p: &Proto) {
    use crate::liveness::Regs;
    let numeric_load = |n: &N| n.op == Op::LOADN || (n.op == Op::LOADK && matches!(p.constants.get(n.d as u16 as usize), Some(Constant::Number(_))));
    let mut leader = vec![false; ns.len() + 1];
    for n in ns.iter().filter(|n| !n.gone) {
        if let Some(t) = n.target {
            leader[live_from(ns, t)] = true;
        }
    }
    // whether register r holds a number when instruction k reads it: the last write to it in
    // the same straight run is a numeric load or arithmetic that itself read numbers
    fn numeric_at(ns: &[N], leader: &[bool], k: usize, r: u8, numeric_load: &dyn Fn(&N) -> bool, depth: u32) -> bool {
        let mut j = k;
        while j > 0 && !leader[j] {
            j -= 1;
            let m = &ns[j];
            if m.gone {
                continue;
            }
            if m.a == r && !matches!(m.op, Op::JUMP | Op::JUMPX | Op::NOP) {
                return numeric_load(m)
                    || (depth < 8 && matches!(m.op, Op::MUL | Op::ADD | Op::SUB) && numeric_at(ns, leader, j, m.b, numeric_load, depth + 1) && numeric_at(ns, leader, j, m.c, numeric_load, depth + 1));
            }
            if ends(m) {
                return false;
            }
        }
        false
    }
    loop {
        // what's read later, along every path from each instruction
        let n = ns.len();
        let succ = |k: usize| {
            let mut v = Vec::new();
            if let Some(t) = ns[k].target {
                v.push(live_from(ns, t));
            }
            if falls(&ns[k]) {
                v.push(live_from(ns, k + 1));
            }
            v
        };
        let succs = (0..n).map(|k| if ns[k].gone { Vec::new() } else { succ(k).into_iter().filter(|&s| s < n).collect::<Vec<_>>() }).collect::<Vec<_>>();
        let live = crate::simplify::live_after(ns);
        // registers a closure captured by reference and nothing has closed yet, on some path to
        // each instruction: the closure reads them through its upvalue, which no read here shows
        let mut open_in = vec![Regs::default(); n + 1];
        let mut work = (0..n).rev().filter(|&k| ns[k].op == Op::CAPTURE && ns[k].a == 1 && !ns[k].gone).collect::<Vec<_>>();
        while let Some(k) = work.pop() {
            let m = &ns[k];
            let mut open = open_in[k];
            if m.op == Op::CAPTURE && m.a == 1 {
                open.add(m.b as usize);
            }
            if m.op == Op::CLOSEUPVALS {
                let mut closed = Regs::default();
                closed.add_range(m.a as usize, 256);
                open = open.without(closed);
            }
            for &s in &succs[k] {
                let joined = open_in[s].union(open);
                if joined != open_in[s] {
                    open_in[s] = joined;
                    work.push(s);
                }
            }
        }
        let mut drop = Vec::new();
        for k in 0..n {
            let m = ns[k];
            if m.gone {
                continue;
            }
            let pure = match m.op {
                Op::LOADN | Op::LOADNIL | Op::LOADK => true,
                Op::LOADB => m.c == 0,
                // (arithmetic can call a metamethod or fail: only on numbers)
                Op::MUL | Op::ADD | Op::SUB => numeric_at(ns, &leader, k, m.b, &numeric_load, 0) && numeric_at(ns, &leader, k, m.c, &numeric_load, 0),
                _ => false,
            };
            let out = live[k];
            // (`local f; f = function() ... f ... end` declares f before the closure captures it)
            let declares = || {
                let mut j = k + 1;
                while j < n && (ns[j].gone || !ends(&ns[j])) && !(j > k + 1 && leader[j]) {
                    if !ns[j].gone && ns[j].op == Op::CAPTURE && ns[j].a == 1 && ns[j].b == m.a {
                        return true;
                    }
                    j += 1;
                }
                false
            };
            if pure && !out.has(m.a) && !declares() && !open_in[k].has(m.a) {
                drop.push(k);
            }
        }
        if drop.is_empty() {
            break;
        }
        for k in drop {
            ns[k].gone = true;
        }
    }
}

// Instructions swapped for others that do the same, put back the way the compiler writes them
fn unsubstitute(ns: &mut [N], p: &Proto) {
    // a constant loaded into a scratch register just for arithmetic with it: the K form
    // (worked out once: folding a pair only drops a load and the one read of it)
    let mut live: Option<Vec<crate::liveness::Regs>> = None;
    // how many ways lead to each instruction (the loop only drops loads something falls into, so
    // this holds throughout; scanning every instruction per candidate was quadratic)
    let into = crate::simplify::ways_into(ns);
    for k in 0..ns.len() {
        if ns[k].gone || !matches!(ns[k].op, Op::LOADK | Op::LOADN) {
            continue;
        }
        let s = ns[k].a;
        // (a LOADN this already made of the LOADK: the constant it loaded is still there)
        let kidx = if ns[k].op == Op::LOADN {
            let v = ns[k].d as f64;
            match p.constants.iter().position(|c| matches!(c, Constant::Number(x) if *x == v && !(*x == 0.0 && x.is_sign_negative()))) {
                Some(i) => i,
                None => continue,
            }
        } else {
            ns[k].d as u16 as usize
        };
        if !matches!(p.constants.get(kidx), Some(Constant::Number(_))) || kidx > 255 {
            continue;
        }
        // (the instruction control gets to next, a jump or not on the way, and only from here)
        let Some(j) = (k + 1..ns.len()).find(|&j| !ns[j].gone).map(|j| crate::simplify::go(ns, j)) else { continue };
        let u = ns[j];
        let (op, b, c) = match u.op {
            Op::ADD | Op::SUB | Op::MUL | Op::DIV | Op::MOD if u.c == s && u.b != s => (Op::from_byte(u.op as u8 + 6).unwrap(), u.b, kidx as u8),
            Op::IDIV if u.c == s && u.b != s => (Op::IDIVK, u.b, kidx as u8),
            Op::SUB if u.b == s && u.c != s => (Op::SUBRK, kidx as u8, u.c),
            Op::DIV if u.b == s && u.c != s => (Op::DIVRK, kidx as u8, u.c),
            _ => continue,
        };
        // (the scratch register isn't read again before it's loaded anew, and nothing jumps
        // between the two)
        let live = live.get_or_insert_with(|| crate::simplify::live_after(ns));
        if (u.a != s && live[j].has(s)) || into[j] != 1 {
            continue;
        }
        ns[j].op = op;
        ns[j].b = b;
        ns[j].c = c;
        ns[k].gone = true;
    }
    for k in 0..ns.len() {
        if ns[k].gone {
            continue;
        }
        let n = ns[k];
        match n.op {
            // AND or OR of a register with itself is a copy
            Op::AND | Op::OR if n.b == n.c => {
                ns[k].op = Op::MOVE;
                ns[k].c = 0;
            }
            Op::LOADK => match p.constants.get(n.d as u16 as usize) {
                Some(Constant::Nil) => {
                    ns[k].op = Op::LOADNIL;
                    set_d(&mut ns[k], 0);
                }
                Some(Constant::Boolean(b)) => {
                    ns[k].op = Op::LOADB;
                    ns[k].b = *b as u8;
                    ns[k].c = 0;
                    ns[k].target = None;
                }
                Some(Constant::Number(x)) if x.fract() == 0.0 && (-32768.0..=32767.0).contains(x) && !(*x == 0.0 && x.is_sign_negative()) => {
                    ns[k].op = Op::LOADN;
                    set_d(&mut ns[k], *x as i32);
                }
                _ => {}
            },
            _ => {}
        }
    }

}

// `f = x.name; f(x, ...)` with x put in place first is a method call, which looks the method up right
// before the call
fn join_methods(ns: &mut [N]) {
    let into = crate::simplify::ways_into(ns);
    let next = |ns: &[N], k: usize| (k + 1..ns.len()).find(|&j| !ns[j].gone).map(|j| crate::simplify::go(ns, j)).filter(|&j| into[j] == 1);
    for k in 0..ns.len() {
        if ns[k].gone || ns[k].op != Op::MOVE || into[k] == 0 {
            continue;
        }
        let Some(get) = next(ns, k) else { continue };
        let Some(call) = next(ns, get) else { continue };
        let (m, g, c) = (ns[k], ns[get], ns[call]);
        let looked = g.op == Op::GETTABLEKS && m.a as u32 == g.a as u32 + 1 && (g.b == m.a || g.b == m.b);
        if looked && c.op == Op::CALL && c.a == g.a && c.b != 1 {
            ns[get].op = Op::NAMECALL;
            ns[get].b = m.b;
            ns[k].gone = true;
        }
    }
}

// Several jumps back to where a loop starts are one that goes round, from its end, and `continue`s
// to that
fn join_rounds(ns: &mut [N]) {
    let mut last = crate::map::HashMap::default();
    let back = |ns: &[N], k: usize| (!ns[k].gone && matches!(ns[k].op, Op::JUMP | Op::JUMPX | Op::JUMPBACK)).then(|| ns[k].target.map(|t| live_from(ns, t)).filter(|&t| t <= k)).flatten();
    for k in 0..ns.len() {
        if let Some(t) = back(ns, k) {
            last.insert(t, k);
        }
    }
    for k in 0..ns.len() {
        if let Some(&end) = back(ns, k).and_then(|t| last.get(&t)).filter(|&&end| end != k) {
            ns[k].op = Op::JUMP;
            ns[k].target = Some(end);
        }
    }
}

// Renumbers registers past the parameters so they sit where the compiler puts them: in the
// order the code first writes them, from right after the parameters. What has to stay together
// does: a run of registers an instruction reaches moves as one, nothing moves across the first
// register of a call or CLOSEUPVALS, and from where a list runs to the top, nothing moves.
fn renumber(ns: &mut [N], p: &mut Proto, sort: bool) {
    let np = p.num_params as usize;
    let live = ns.iter().filter(|n| !n.gone).copied().collect::<Vec<_>>();
    let mut used = [false; 256];
    let mut cuts = vec![np, 256];
    let mut runs = Vec::new();
    let mut fixed_from = 256;
    for n in &live {
        for r in regs_of(n) {
            used[r as usize] = true;
        }
        if matches!(n.op, Op::CLOSEUPVALS | Op::CALL | Op::FORGLOOP | Op::FORGPREP | Op::FORGPREP_INEXT | Op::FORGPREP_NEXT) {
            cuts.push(n.a as usize);
        }
        if n.op == Op::CONCAT {
            cuts.push(n.b as usize);
        }
        if let Some((s, count)) = reg_fields(n).range {
            if count < 0 {
                fixed_from = fixed_from.min(s as usize);
            } else if count > 1 {
                runs.push((s as usize, (s as usize + count as usize).min(256)));
            }
        }
    }
    // (a run that reaches past where nothing moves alone is part of that)
    while let Some(&(s, _)) = runs.iter().find(|&&(s, e)| s < fixed_from && e > fixed_from) {
        fixed_from = s;
    }
    // (a run among the parameters can't move, and neither can one across a cut)
    if !sort || runs.iter().any(|&(s, e)| s < np && e > np) || runs.iter().any(|&(s, e)| cuts.iter().any(|&c| c > s && c < e)) {
        // only close the gap past the parameters: shift everything down as one
        let first = (np..256).find(|&r| used[r]).unwrap_or(np);
        if first > np && first <= fixed_from {
            let mut map = [0u8; 256];
            for (r, m) in map.iter_mut().enumerate() {
                *m = if r < np { r as u8 } else { r.saturating_sub(first - np) as u8 };
            }
            apply(ns, p, &map);
        }
        return;
    }
    // (the bases of calls and loops aren't boundaries here: a shuffle moves the register they
    // name along with the rest. Ordered by first write, what a call or loop overwrites comes
    // after what lives across it, which is what those bases need)
    cuts = vec![np, fixed_from, 256];
    cuts.retain(|&c| c >= np && c <= 256);
    cuts.sort_unstable();
    cuts.dedup();
    let mut first_write = [usize::MAX; 256];
    for (k, n) in live.iter().enumerate() {
        for r in regs_of(n) {
            first_write[r as usize] = first_write[r as usize].min(k);
        }
    }
    let mut map = [0u8; 256];
    for (r, m) in map.iter_mut().enumerate() {
        *m = r as u8;
    }
    let mut next = np;
    for w in cuts.windows(2) {
        let (lo, hi) = (w[0], w[1]);
        if lo >= fixed_from {
            // from where a list runs to the top, everything moves as one: open results fill
            // registers no instruction names
            let base = next;
            for r in lo..256 {
                map[r] = (base + (r - lo)).min(255) as u8;
            }
            break;
        }
        let mut spans = runs.iter().copied().filter(|&(s, _)| s >= lo && s < hi).collect::<Vec<_>>();
        spans.sort_unstable();
        let mut merged: Vec<(usize, usize)> = Vec::new();
        for (s, e) in spans {
            match merged.last_mut() {
                Some(last) if s < last.1 => last.1 = last.1.max(e),
                _ => merged.push((s, e)),
            }
        }
        let mut units: Vec<Vec<usize>> = Vec::new();
        let mut r = lo;
        let mut m = merged.iter().peekable();
        while r < hi {
            match m.peek() {
                Some(&&(s, e)) if s == r => {
                    units.push((s..e.min(hi)).collect());
                    r = e.min(hi);
                    m.next();
                }
                _ => {
                    if used[r] {
                        units.push(vec![r]);
                    }
                    r += 1;
                }
            }
        }
        units.sort_by_key(|u| u.iter().map(|&r| first_write[r]).min().unwrap_or(usize::MAX));
        for u in &units {
            for &r in u {
                map[r] = next.min(255) as u8;
                next += 1;
            }
        }
    }
    // (CLOSEUPVALS closes every register from its own up: once they've moved apart, from the
    // lowest of the ones it did close. Where one it left open would come after that, they stay)
    let shared = live.iter().filter(|n| n.op == Op::CAPTURE && n.a == 1).map(|n| n.b).collect::<std::collections::BTreeSet<_>>();
    let mut closing = Vec::new();
    for (k, n) in ns.iter().enumerate().filter(|(_, n)| !n.gone && n.op == Op::CLOSEUPVALS) {
        let Some(lowest) = shared.range(n.a..).map(|&r| map[r as usize]).min() else { continue };
        if shared.range(..n.a).any(|&r| map[r as usize] >= lowest) {
            return renumber(ns, p, false);
        }
        closing.push((k, lowest));
    }
    apply(ns, p, &map);
    for (k, a) in closing {
        ns[k].a = a;
    }
}

fn apply(ns: &mut [N], p: &mut Proto, map: &[u8; 256]) {
    // (only where it's still used: the rest of the map means nothing)
    let mut own = crate::liveness::Regs::default();
    ns.iter().filter(|n| !n.gone).flat_map(regs_of).filter(|&r| p.own.has(r)).for_each(|r| own.add(map[r as usize] as usize));
    p.own = own;
    for n in ns.iter_mut() {
        remap(n, map);
    }
    for l in &mut p.locals {
        l.register = map[l.register as usize];
    }
    let top = ns.iter().filter(|n| !n.gone).flat_map(regs_of).max().map_or(0, |r| r as usize + 1);
    p.max_stack = p.max_stack.min(255).max(top as u8);
}

// Lays the surviving instructions back out as code, with jumps' offsets worked out again.
// Returns None when a jump no longer fits its field.
pub(crate) fn encode(ns: &[N], p: &mut Proto) -> Option<()> {
    let order = (0..ns.len()).filter(|&k| !ns[k].gone).collect::<Vec<_>>();
    let mut pc_of = vec![0usize; ns.len() + 1];
    let mut pc = 0;
    for &k in &order {
        pc_of[k] = pc;
        pc += if ns[k].op.has_aux() { 2 } else { 1 };
    }
    let end = pc;
    // a jump to something gone lands where control goes on from it
    let land = |t: usize| {
        let t = live_from(ns, t);
        if t >= ns.len() { end } else { pc_of[t] }
    };
    let mut code = Vec::with_capacity(end);
    let mut lines = Vec::with_capacity(end);
    for &k in &order {
        let mut n = ns[k];
        let at = pc_of[k];
        let word = if let Some(t) = n.target {
            let off = land(t) as i64 - (at as i64 + 1);
            if jumps_in_c(n.op) {
                if !(0..=255).contains(&off) {
                    return None;
                }
                n.c = off as u8;
                word_of(&n)
            } else if matches!(n.op, Op::JUMP | Op::JUMPBACK | Op::JUMPX) {
                if (-32768..=32767).contains(&off) {
                    n.op = if off < 0 { Op::JUMPBACK } else { Op::JUMP };
                    n.op as u32 | (off as i16 as u16 as u32) << 16
                } else {
                    Op::JUMPX as u32 | ((off as i32 as u32) & 0xff_ffff) << 8
                }
            } else {
                if !(-32768..=32767).contains(&off) {
                    return None;
                }
                n.op as u32 | (n.a as u32) << 8 | (off as i16 as u16 as u32) << 16
            }
        } else {
            word_of(&n)
        };
        code.push(word);
        lines.push(n.line);
        if n.op.has_aux() {
            code.push(n.aux);
            lines.push(n.line);
        }
    }
    // debug ranges follow their instructions; one at something gone moves to what comes next
    let mut new_pc = vec![end; p.code.len() + 1];
    let mut next = end;
    for k in (0..ns.len()).rev() {
        if !ns[k].gone {
            next = pc_of[k];
        }
        new_pc[ns[k].old_pc] = next;
    }
    for l in &mut p.locals {
        l.start_pc = new_pc.get(l.start_pc).copied().unwrap_or(end);
        l.end_pc = new_pc.get(l.end_pc).copied().unwrap_or(end);
    }
    p.locals.retain(|l| l.start_pc < l.end_pc);
    if p.lines.is_some() {
        p.lines = Some(lines);
    }
    p.code = code;
    Some(())
}

// the same test with the opposite outcome, for the conditional jumps that have one
pub(crate) fn invert(n: &mut N) -> bool {
    use Op::*;
    n.op = match n.op {
        JUMPIF => JUMPIFNOT,
        JUMPIFNOT => JUMPIF,
        JUMPIFEQ => JUMPIFNOTEQ,
        JUMPIFNOTEQ => JUMPIFEQ,
        JUMPIFLE => JUMPIFNOTLE,
        JUMPIFNOTLE => JUMPIFLE,
        JUMPIFLT => JUMPIFNOTLT,
        JUMPIFNOTLT => JUMPIFLT,
        JUMPXEQKNIL | JUMPXEQKB | JUMPXEQKN | JUMPXEQKS => {
            n.aux ^= 1 << 31;
            n.op
        }
        _ => return false,
    };
    true
}

// Lays the blocks out the way the compiler emits them, when they've been shuffled and glued
// with jumps: a depth-first order over the control flow where a block comes after every block
// that leads into it (but through a loop's back edge), successors from later source lines
// placed after earlier ones, and a loop's own instructions kept with the blocks they fall into.
// Conditions flip where that lets one side fall through; anything else that can't is a jump.
// Forward-edge reachability as bitsets over strongly connected components, for the
// merges-first tie-break below. Querying one block can otherwise walk the whole graph for
// every branch, which is quadratic on a large rewritten function.
struct ForwardReach {
    comp: Vec<usize>,
    bits: Vec<u64>,
    words: usize,
}

impl ForwardReach {
    fn new(fwd: &[Vec<usize>]) -> Self {
        let n = fwd.len();
        let mut rev = vec![Vec::new(); n];
        for (x, ys) in fwd.iter().enumerate() {
            for &y in ys {
                rev[y].push(x);
            }
        }
        let mut visited = vec![false; n];
        let mut order = Vec::with_capacity(n);
        let mut stack = Vec::new();
        for root in 0..n {
            if visited[root] {
                continue;
            }
            visited[root] = true;
            stack.push((root, 0usize));
            while let Some((x, i)) = stack.last_mut() {
                if *i < fwd[*x].len() {
                    let y = fwd[*x][*i];
                    *i += 1;
                    if !visited[y] {
                        visited[y] = true;
                        stack.push((y, 0));
                    }
                } else {
                    order.push(*x);
                    stack.pop();
                }
            }
        }
        let mut stack2 = Vec::new();
        let mut comp = vec![usize::MAX; n];
        let mut nc = 0usize;
        for &root in order.iter().rev() {
            if comp[root] != usize::MAX {
                continue;
            }
            comp[root] = nc;
            stack2.push(root);
            while let Some(x) = stack2.pop() {
                for &y in &rev[x] {
                    if comp[y] == usize::MAX {
                        comp[y] = nc;
                        stack2.push(y);
                    }
                }
            }
            nc += 1;
        }
        let mut cadj = vec![Vec::new(); nc];
        for x in 0..n {
            for &y in &fwd[x] {
                if comp[x] != comp[y] {
                    cadj[comp[x]].push(comp[y]);
                }
            }
        }
        for e in &mut cadj {
            e.sort_unstable();
            e.dedup();
        }
        let mut indeg = vec![0usize; nc];
        for e in &cadj {
            for &y in e {
                indeg[y] += 1;
            }
        }
        let mut topo = Vec::with_capacity(nc);
        for c in 0..nc {
            if indeg[c] == 0 {
                topo.push(c);
            }
        }
        let mut at = 0;
        while at < topo.len() {
            let c = topo[at];
            at += 1;
            for &y in &cadj[c] {
                indeg[y] -= 1;
                if indeg[y] == 0 {
                    topo.push(y);
                }
            }
        }
        let words = nc.div_ceil(64);
        let mut bits = vec![0u64; nc * words];
        for &c in topo.iter().rev() {
            bits[c * words + (c >> 6)] |= 1u64 << (c & 63);
            for &y in &cadj[c] {
                let (cb, yb) = (c * words, y * words);
                for w in 0..words {
                    let v = bits[yb + w];
                    bits[cb + w] |= v;
                }
            }
        }
        ForwardReach { comp, bits, words }
    }

    fn can(&self, from: usize, to: usize) -> bool {
        let c = self.comp[from];
        let d = self.comp[to];
        self.bits[c * self.words + (d >> 6)] & (1u64 << (d & 63)) != 0
    }
}

fn relayout(ns: &[N], keep_chains: bool, merges_first: bool) -> Option<Vec<N>> {
    let live = (0..ns.len()).filter(|&k| !ns[k].gone).collect::<Vec<_>>();
    if live.is_empty() {
        return bail(1);
    }
    let mut pos = vec![usize::MAX; ns.len() + 1];
    for (i, &k) in live.iter().enumerate() {
        pos[k] = i;
    }
    let at = |t: usize| pos[live_from(ns, t).min(ns.len())];
    let n_live = live.len();
    // leaders: where a jump lands (fast calls skip inside a block), and after anything that
    // jumps or ends
    let mut leader = vec![false; n_live + 1];
    leader[0] = true;
    for (i, &k) in live.iter().enumerate() {
        let n = &ns[k];
        if let Some(t) = n.target
            && !matches!(n.op, Op::FASTCALL | Op::FASTCALL1 | Op::FASTCALL2 | Op::FASTCALL2K | Op::FASTCALL3 | Op::FASTPCALL)
        {
            let ti = at(t);
            if ti == usize::MAX {
                return bail(2);
            }
            leader[ti] = true;
            leader[i + 1] = true;
        }
        if ends(n) {
            leader[i + 1] = true;
        }
    }
    let starts = (0..n_live).filter(|&i| leader[i]).collect::<Vec<_>>();
    let mut block_of = vec![0usize; n_live + 1];
    for (b, &s) in starts.iter().enumerate() {
        let e = starts.get(b + 1).copied().unwrap_or(n_live);
        for i in s..e {
            block_of[i] = b;
        }
    }
    block_of[n_live] = usize::MAX;
    let nb = starts.len();
    let end_of = |b: usize| starts.get(b + 1).copied().unwrap_or(n_live);
    let last = |b: usize| ns[live[end_of(b) - 1]];
    // a block that's only a jump goes where it jumps (followed to the end of such chains)
    // (`keep_chains`: none are skipped, for the compiler's own jumps to jumps)
    let resolve = |mut b: usize| {
        if keep_chains {
            return b;
        }
        for _ in 0..nb {
            let l = last(b);
            if end_of(b) - starts[b] == 1 && matches!(l.op, Op::JUMP | Op::JUMPX) {
                let t = block_of[at(l.target.unwrap())];
                if t == usize::MAX || t == b {
                    return b;
                }
                b = t;
            } else {
                return b;
            }
        }
        b
    };
    // each block's successors: (where it falls, where it jumps)
    let mut fall = vec![None; nb];
    let mut jump = vec![None; nb];
    for b in 0..nb {
        let l = last(b);
        // (a loop's body stays its own block even when it's only a jump: `for ... do break end`)
        let body_fall = l.op == Op::FORNPREP;
        let body_jump = matches!(l.op, Op::FORNLOOP | Op::FORGLOOP);
        if !ends(&l) {
            let f = block_of[end_of(b)];
            // (a FORNLOOP nothing reaches may be last; where it falls is worked out below)
            if f == usize::MAX && l.op != Op::FORNLOOP {
                return bail(3);
            }
            if f != usize::MAX {
                // (an empty body is only a jump to the FORNLOOP: that one does go. Where a loop
                // instruction falls, a jump stays too: the then branch's jump over an else)
                let r = resolve(f);
                let keep = body_fall && last(r).op != Op::FORNLOOP || matches!(l.op, Op::FORNLOOP | Op::FORGLOOP);
                fall[b] = Some(if keep { f } else { r });
            }
        }
        if let Some(t) = l.target
            && !matches!(l.op, Op::FASTCALL | Op::FASTCALL1 | Op::FASTCALL2 | Op::FASTCALL2K | Op::FASTCALL3 | Op::FASTPCALL)
        {
            let j = block_of[at(t)];
            jump[b] = Some(if body_jump { j } else { resolve(j) });
        }
    }
    // a FORNLOOP nothing reaches falls where its own FORNPREP jumps (the loop's exit), not
    // into whatever the shuffle put after it: it never runs, so that only says where it goes
    for l in 0..nb {
        if let Some(prep) = last(l).paired.filter(|_| last(l).op == Op::FORNLOOP) {
            let pb = block_of[pos[prep]];
            fall[l] = if pb == usize::MAX { None } else { jump[pb] };
        }
    }
    // blocks a loop instruction has to sit right before: FORNPREP's body, FORNLOOP's and
    // FORGLOOP's exit, the body FORGPREP's loop runs (where FORGLOOP jumps back to)
    let mut glued = vec![None; nb];
    for b in 0..nb {
        let l = last(b);
        match l.op {
            Op::FORNPREP | Op::FORNLOOP | Op::FORGLOOP => glued[b] = fall[b],
            Op::FORGPREP | Op::FORGPREP_INEXT | Op::FORGPREP_NEXT => {
                let g = jump[b].or_else(|| bail(6))?;
                glued[b] = jump[g].filter(|_| matches!(last(g).op, Op::FORGLOOP));
                // (or the jump right after it, where the body is only that `break`, which
                // FORGLOOP's jump back skips once threaded)
                let lone = |x: usize| end_of(x) - starts[x] == 1 && matches!(last(x).op, Op::JUMP | Op::JUMPX);
                if b + 1 < nb && lone(b + 1) && fall[g].is_some_and(|e| resolve(e) == resolve(b + 1)) && glued[b].is_some_and(|body| resolve(b + 1) == resolve(body)) {
                    glued[b] = Some(b + 1);
                }
            }
            _ => {}
        }
    }
    // a loop's back edge comes from the block that ends it (the one jumping to a block that
    // dominates it): that block goes after everything else in the loop, whatever its line
    // (for order, FORGPREP leads into the body it jumps around: the compiler writes the body
    // between it and FORGLOOP, which it enters at the bottom)
    let forgprep = |b: usize| matches!(last(b).op, Op::FORGPREP | Op::FORGPREP_INEXT | Op::FORGPREP_NEXT);
    let edges = |b: usize| if forgprep(b) { glued[b].into_iter().collect() } else { fall[b].into_iter().chain(jump[b]).collect::<Vec<_>>() };
    let idom = dominators(nb, &edges);
    // (a block dominates what's under it in that tree: numbered on the way in and out, so asking
    // doesn't climb it)
    let mut under = vec![Vec::new(); nb];
    let mut work = Vec::new();
    for b in 0..nb {
        match idom[b] {
            Some(d) if d != b => under[d].push(b),
            _ => work.push((b, false)),
        }
    }
    let (mut into, mut out) = (vec![0usize; nb], vec![0usize; nb]);
    let mut clock = 0;
    while let Some((b, done)) = work.pop() {
        clock += 1;
        if done {
            out[b] = clock;
        } else {
            into[b] = clock;
            work.push((b, true));
            work.extend(under[b].iter().map(|&x| (x, false)));
        }
    }
    let dominates = |a: usize, b: usize| into[a] <= into[b] && out[b] <= out[a];
    let latch = (0..nb).map(|b| edges(b).iter().any(|&s| dominates(s, b))).collect::<Vec<_>>();
    let line = |b: usize| ns[live[starts[b]]].line;
    // each loop's blocks (its header, and what reaches a back edge into it without passing the
    // header): a successor outside a loop its block is in is that loop's exit
    let mut preds = vec![Vec::new(); nb];
    for b in 0..nb {
        for s in edges(b) {
            preds[s].push(b);
        }
    }
    let mut loops: Vec<Vec<bool>> = Vec::new();
    // (each loop's closing block and what follows it; and the closing blocks of loops that test
    // before the body, as `while` does and `repeat` doesn't)
    let mut closers: Vec<(usize, Vec<usize>)> = Vec::new();
    let mut top_test = vec![false; nb];
    for b in 0..nb {
        for h in edges(b) {
            if !dominates(h, b) {
                continue;
            }
            let mut inside = vec![false; nb];
            inside[h] = true;
            let mut work = vec![b];
            while let Some(x) = work.pop() {
                if !inside[x] {
                    inside[x] = true;
                    work.extend(preds[x].iter().copied());
                }
            }
            // What follows the loop is where its header or the block closing it goes out to.
            // Other ways out (a break, a return in the loop) are the body's own: the compiler
            // writes them inside it, so they count as in it
            let exits_of = |inside: &Vec<bool>, x: usize| edges(x).into_iter().filter(|&s| !inside[s]).collect::<Vec<_>>();
            // (a for loop's is where FORNLOOP or FORGLOOP falls: its header is just the body's
            // first block, which may break out)
            let for_loop = matches!(last(b).op, Op::FORNLOOP | Op::FORGLOOP);
            // (past a header that jumps on, to the test it leads to)
            let mut test = h;
            for _ in 0..16 {
                match edges(test)[..] {
                    [s] if test != b && inside[s] && matches!(last(test).op, Op::JUMP | Op::JUMPX) => test = s,
                    _ => break,
                }
            }
            if for_loop || edges(test).iter().any(|&s| !inside[s]) {
                top_test[b] = true;
            }
            let mut follow = if for_loop { Vec::new() } else { exits_of(&inside, test) };
            follow.extend(exits_of(&inside, b));
            // (and where the blocks leading into the closing one go out: a repeat's until test
            // before a JUMPBACK of its own)
            let lone_jump = end_of(b) - starts[b] == 1 && matches!(last(b).op, Op::JUMP | Op::JUMPX | Op::JUMPBACK);
            let mut until = Vec::new();
            for &x in &preds[b] {
                if lone_jump && inside[x] && x != h {
                    until.extend(exits_of(&inside, x));
                }
            }
            // (a repeat: its header is the body's first block, which may return or break, so
            // only the until test's way out follows it)
            if !until.is_empty() {
                follow = until;
            }
            if follow.is_empty() {
                // (`while true` left only by breaks: what the breaks go to)
                let first = (0..nb).filter(|&x| inside[x]).flat_map(|x| exits_of(&inside, x)).collect::<Vec<_>>();
                follow = first.iter().flat_map(|&e| edges(e)).filter(|s| first.contains(s) || !inside[*s]).collect();
                if follow.is_empty() {
                    follow = first;
                }
            }
            let mut work = (0..nb).filter(|&x| inside[x]).flat_map(|x| exits_of(&inside, x)).collect::<Vec<_>>();
            while let Some(x) = work.pop() {
                if inside[x] || follow.contains(&x) || !dominates(h, x) {
                    continue;
                }
                inside[x] = true;
                work.extend(edges(x));
            }
            closers.push((b, follow.clone()));
            loops.push(inside);
        }
    }
    let leaves = |b: usize, s: usize| loops.iter().any(|l| l[b] && !l[s]);
    // depth first from the entry: successors from later lines first, so they're placed later;
    // on a tie the one it falls into last, so it can still fall into it
    // (whether `from` gets to `to` along forward edges, not through `not`)
    // Most pair queries are answered by the SCC bitsets; a path through `not` falls back to
    // one shared scratch traversal, without allocating per query.
    let fast_reach = merges_first.then(|| {
        let fwd = (0..nb).map(|x| edges(x).into_iter().filter(|&y| !dominates(y, x)).collect::<Vec<_>>()).collect::<Vec<_>>();
        ForwardReach::new(&fwd)
    });
    let mut reach_seen = vec![0u32; nb];
    let mut reach_gen = 0u32;
    let mut reach_work = Vec::new();
    let mut reaches = |from: usize, to: usize, not: usize| {
        if let Some(fast) = &fast_reach {
            if !fast.can(from, to) {
                return false;
            }
            if !fast.can(from, not) {
                return true;
            }
        }
        reach_gen = reach_gen.wrapping_add(1);
        if reach_gen == 0 {
            reach_seen.fill(0);
            reach_gen = 1;
        }
        let stamp = reach_gen;
        reach_work.clear();
        reach_work.push(from);
        while let Some(x) = reach_work.pop() {
            if x == to {
                return true;
            }
            if x == not || reach_seen[x] == stamp {
                continue;
            }
            reach_seen[x] = stamp;
            if forgprep(x) {
                if let Some(y) = glued[x]
                    && !dominates(y, x)
                {
                    reach_work.push(y);
                }
            } else {
                if let Some(y) = fall[x]
                    && !dominates(y, x)
                {
                    reach_work.push(y);
                }
                if let Some(y) = jump[x]
                    && !dominates(y, x)
                {
                    reach_work.push(y);
                }
            }
        }
        false
    };
    let mut tie = vec![None; nb];
    let mut post = Vec::with_capacity(nb);
    let mut seen = vec![false; nb];
    let mut stack = vec![(0usize, 0usize)];
    seen[0] = true;
    let mut succs = |b: usize| {
        if forgprep(b) {
            // (and its FORGLOOP where nothing else gets there, the body always leaving: first,
            // so it's placed after the body)
            let dead = jump[b].filter(|&l| preds[l].iter().all(|&x| x == b) && fall[l] != glued[b]);
            return dead.into_iter().chain(glued[b]).collect::<Vec<_>>();
        }
        // (rank: a loop's exit first, so it's placed after the loop; then the block that closes
        // the loop, so it's placed after the rest of it, or for a repeat after the other blocks,
        // so it's placed after its condition and before the exit; then later lines first; the
        // glued one last, so it ends up right after)
        let rank = |s: usize, kind: u8| -> (u8, std::cmp::Reverse<u32>, u8) {
            if glued[b] == Some(s) {
                (4, std::cmp::Reverse(0), 0)
            } else if leaves(b, s) {
                (0, std::cmp::Reverse(line(s)), kind)
            } else if latch[s] && top_test[s] {
                (1, std::cmp::Reverse(line(s)), kind)
            } else if !latch[s] {
                (2, std::cmp::Reverse(line(s)), kind)
            } else {
                (3, std::cmp::Reverse(line(s)), kind)
            }
        };
        let mut v = Vec::new();
        // (a for loop's jump back isn't followed where its PREP gets to the body: a dead
        // FORGLOOP visited first would otherwise pull the body in after it)
        if let Some(j) = jump[b].filter(|&j| fall[b] == Some(j) || !matches!(last(b).op, Op::FORGLOOP | Op::FORNLOOP) || !(0..nb).any(|p| p != b && glued[p] == Some(j))) {
            v.push((rank(j, 0), j));
        }
        if let Some(f) = fall[b]
            && Some(f) != jump[b]
        {
            v.push((rank(f, 1), f));
        }
        v.sort_by_key(|x| x.0);
        // (on the last try, where the other one gets to it too going forward, the other first:
        // it's where a short circuit's branches meet, placed through them, before an else only
        // one reaches)
        if let [(r0, s0), (r1, s1)] = v[..]
            && merges_first
            && r0.0 == 2
            && r1.0 == 2
            && *tie[b].get_or_insert_with(|| reaches(s1, s0, b))
        {
            v.swap(0, 1);
        }
        v.into_iter().map(|x| x.1).collect::<Vec<_>>()
    };
    while let Some(&mut (b, ref mut i)) = stack.last_mut() {
        let next = succs(b);
        if *i < next.len() {
            let s = next[*i];
            *i += 1;
            if !seen[s] {
                seen[s] = true;
                stack.push((s, 0));
            }
        } else {
            post.push(b);
            stack.pop();
        }
    }
    let mut order = post.into_iter().rev().collect::<Vec<_>>();
    // a FORNLOOP nothing reaches goes right before the exit it falls into; or right after a
    // body that's one block ending in a return, as the compiler writes it, the jump to its
    // exit after it then (left unseen, so its exit isn't glued on)
    // (also where depth first already placed it; the body's own lone jumps lead to the return.
    // Only on the last tries: elsewhere it loses about as many as it wins)
    for b in 0..nb {
        let ret = |mut g: usize| {
            for _ in 0..16 {
                match jump[g] {
                    Some(t) if fall[g].is_none() && end_of(g) - starts[g] == 1 && matches!(last(g).op, Op::JUMP | Op::JUMPX) => g = t,
                    _ => break,
                }
            }
            g
        };
        if merges_first
            && last(b).op == Op::FORNLOOP
            && let Some(prep) = last(b)
                .paired
                .map(|k| block_of[pos[k]])
                .filter(|&p| p < nb)
                .or_else(|| (0..nb).find(|&p| last(p).op == Op::FORNPREP && last(p).a == last(b).a && glued[p].is_some_and(|g| jump[b].is_some_and(|j| ret(g) == ret(j)))))
            && let Some(body) = glued[prep].map(ret).filter(|&g| seen[g] && last(g).op == Op::RETURN && jump[b].map(ret) == Some(g))
            && order.contains(&body)
        {
            order.retain(|&x| x != b);
            let at = order.iter().position(|&x| x == body).unwrap();
            order.insert(at + 1, b);
            seen[b] = false;
            continue;
        }
        if !seen[b]
            && last(b).op == Op::FORNLOOP
            && let Some(exit) = fall[b]
            && let Some(at) = order.iter().position(|&x| x == exit)
        {
            order.insert(at, b);
            seen[b] = true;
        }
    }
    // (and a dead jump kept after a return: right after it, still)
    for b in 0..nb {
        let Some(after) = last(b).paired.filter(|_| matches!(last(b).op, Op::JUMP | Op::JUMPX)).and_then(|r| block_of.get(pos[r]).copied()) else { continue };
        if !seen[b]
            && after < nb
            && seen[after]
            && last(after).op == Op::RETURN
            && end_of(b) - starts[b] == 1
            && jump[b].is_none_or(|t| seen[t])
            && let Some(at) = order.iter().position(|&x| x == after)
        {
            order.insert(at + 1, b);
            seen[b] = true;
        }
    }
    // a for loop's own break or return block goes before its FORGLOOP or FORNLOOP: depth first
    // may have put it later, from a later line
    // (whether x is f or a block f's lone jumps go through)
    let on_chain = |mut f: usize, x: usize| {
        for _ in 0..16 {
            if f == x {
                return true;
            }
            match edges(f)[..] {
                [s] if end_of(f) - starts[f] == 1 && matches!(last(f).op, Op::JUMP | Op::JUMPX) => f = s,
                _ => break,
            }
        }
        f == x
    };
    for (li, (b, follow)) in closers.iter().enumerate() {
        let b = *b;
        let Some(bi) = order.iter().position(|&x| x == b).filter(|_| matches!(last(b).op, Op::FORGLOOP | Op::FORNLOOP)) else { continue };
        let before = &order[..bi];
        let late = order[bi + 1..]
            .iter()
            .copied()
            .filter(|&x| loops[li][x] && !glued.contains(&Some(x)) && !follow.iter().any(|&f| on_chain(f, x)) && edges(x).iter().all(|&s| !loops[li][s] || follow.iter().any(|&f| on_chain(f, s))) && preds[x].iter().any(|p| loops[li][*p] && before.contains(p)))
            .collect::<Vec<_>>();
        if late.is_empty() {
            continue;
        }
        order.retain(|x| !late.contains(x));
        order.splice(bi..bi, late);
    }
    // a glued block goes right after its loop instruction even where depth first put it elsewhere
    for b in 0..nb {
        if let Some(g) = glued[b]
            && seen[b]
        {
            let gi = order.iter().position(|&x| x == g).or_else(|| bail(7))?;
            let bi = order.iter().position(|&x| x == b).or_else(|| bail(8))?;
            if gi != bi + 1 {
                order.remove(gi);
                let bi = order.iter().position(|&x| x == b).or_else(|| bail(9))?;
                order.insert(bi + 1, g);
            }
        }
    }
    // a loop's lone JUMPBACK (or FORNLOOP) comes right after the body's last line: a `continue` jumps to it
    // from earlier on (depth first may have put the continue's block last). What moves is the
    // block that jumps to it from the latest line, with the straight run of blocks leading in
    for li in 0..order.len() {
        let l = order[li];
        if !(latch[l] && end_of(l) - starts[l] == 1 && matches!(last(l).op, Op::JUMPBACK | Op::FORNLOOP)) || li == 0 {
            continue;
        }
        let before = order[li - 1];
        let Some(p) = preds[l].iter().copied().filter(|&p| p != before && edges(p) == [l] && line(p) > line(before)).max_by_key(|&p| line(p)) else { continue };
        if !edges(before).contains(&l) || preds[l].iter().any(|&x| x != p && line(x) > line(p)) {
            continue;
        }
        let Some(pi) = order.iter().position(|&x| x == p).filter(|&pi| pi < li) else { continue };
        let mut from = pi;
        while from > 0 && preds[order[from]] == [order[from - 1]] && edges(order[from - 1]) == [order[from]] {
            from -= 1;
        }
        // (only where that puts the lines in better order: fewer places a line goes back)
        let w0 = from.saturating_sub(1);
        let descents = |o: &[usize]| o.windows(2).filter(|w| line(w[1]) < line(w[0])).count();
        let mut moved = order[w0..=li].to_vec();
        if (0..nb).any(|x| glued[x] == Some(order[from])) {
            continue;
        }
        let run = moved.drain(from - w0..=pi - w0).collect::<Vec<_>>();
        let at = moved.len() - 1;
        moved.splice(at..at, run);
        if descents(&moved) < descents(&order[w0..=li]) {
            order.splice(w0..=li, moved);
        }
    }
    if std::env::var_os("SUNBERRY_TRACE_LAYOUT").is_some() {
        for b in 0..nb {
            eprintln!("  block {b} at {} line {} last {:?} fall {:?} jump {:?} glued {:?} succs {:?}", ns[live[starts[b]]].old_pc, line(b), last(b).op, fall[b], jump[b], glued[b], succs(b));
        }
        eprintln!("  closers {closers:?}");
        eprintln!("  order {order:?}");
    }
    // lay it out: each block's instructions, then a jump where what it falls into isn't next
    let mut out: Vec<N> = Vec::with_capacity(n_live + nb);
    let mut start_of = vec![usize::MAX; nb];
    // (targets are block numbers until every block has a place)
    let mut fix: Vec<(usize, usize)> = Vec::new();
    for (oi, &b) in order.iter().enumerate() {
        start_of[b] = out.len();
        let next = order.get(oi + 1).copied();
        for i in starts[b]..end_of(b) {
            let mut n = ns[live[i]];
            n.target = None;
            let k = live[i];
            let is_last = i + 1 == end_of(b);
            if let Some(t) = ns[k].target {
                if matches!(n.op, Op::FASTCALL | Op::FASTCALL1 | Op::FASTCALL2 | Op::FASTCALL2K | Op::FASTCALL3 | Op::FASTPCALL) {
                    // (a skip within the block, or to the block that has to follow)
                    let ti = at(t);
                    if block_of[ti] != b && glued_after(&order, oi, block_of[ti]) {
                        fix.push((out.len(), block_of[ti]));
                    } else if block_of[ti] == b {
                        n.target = Some(usize::MAX - (ti - starts[b]));
                    } else {
                        return bail(4);
                    }
                } else if is_last && n.op == Op::LOADB {
                    // (a LOADB that skips is a load and a jump: fused again below where it
                    // skips just one instruction, as the compiler writes it)
                    n.c = 0;
                    out.push(n);
                    let mut glue = n;
                    glue.op = Op::JUMP;
                    glue.a = 0;
                    glue.b = 0;
                    glue.aux = 0;
                    fix.push((out.len(), jump[b].unwrap()));
                    out.push(glue);
                    continue;
                } else if is_last {
                    fix.push((out.len(), jump[b].unwrap()));
                }
            }
            if is_last && n.target.is_none() && !fix.last().is_some_and(|f| f.0 == out.len()) && ns[k].target.is_some() {
                // (handled above)
            }
            out.push(n);
        }
        let l = last(b);
        let (f, j) = (fall[b], jump[b]);
        // after a loop's closing jump where what follows the loop is only a return and isn't
        // next, the compiler leaves a copy of that return (a then branch's jump past an else,
        // threaded to the return): dead, but it's where the branch ends
        if f.is_none()
            && matches!(l.op, Op::JUMP | Op::JUMPX | Op::JUMPBACK)
            && let Some(li) = closers.iter().position(|(c, _)| *c == b)
            && let (_, follow) = &closers[li]
            && let [fo] = follow[..]
            && next != Some(fo)
        {
            if end_of(fo) - starts[fo] == 1 && last(fo).op == Op::RETURN {
                out.push(last(fo));
            } else if order[oi + 1..].contains(&fo)
                && next.is_some_and(|x| !loops[li][x]) && preds[fo].iter().any(|&x| loops[li][x]) && preds[fo].iter().any(|&x| !loops[li][x] && !dominates(fo, x)) {
                // (or the jump itself, to what follows, where it's an else after it that gets
                // there too)
                let mut dead = l;
                dead.op = Op::JUMP;
                dead.a = 0;
                dead.b = 0;
                dead.aux = 0;
                fix.push((out.len(), fo));
                out.push(dead);
            }
        }
        if let Some(f) = f {
            let cond = l.target.is_some() && !matches!(l.op, Op::FASTCALL | Op::FASTCALL1 | Op::FASTCALL2 | Op::FASTCALL2K | Op::FASTCALL3 | Op::FASTPCALL);
            if next == Some(f) {
            } else if cond && next == j && invert(out.last_mut().unwrap()) {
                // flip it: it now jumps where it fell, and falls where it jumped
                let lastk = out.len() - 1;
                for x in fix.iter_mut().rev() {
                    if x.0 == lastk {
                        x.1 = f;
                        break;
                    }
                }
            } else {
                let mut glue = l;
                glue.op = Op::JUMP;
                glue.a = 0;
                glue.aux = 0;
                glue.gone = false;
                fix.push((out.len(), f));
                out.push(glue);
            }
        }
    }
    for (k, b) in fix {
        let s = start_of[b];
        if s == usize::MAX {
            if std::env::var_os("SUNBERRY_TRACE_LAYOUT").is_some() { eprintln!("unplaced {b} from out {k} op {:?} line {}", out[k].op, out[k].line); }
            return bail(5);
        }
        out[k].target = Some(s);
    }
    // in-block fast call skips, by offset from the block's start
    for k in 0..out.len() {
        if let Some(t) = out[k].target
            && t > out.len()
        {
            let off = usize::MAX - t;
            let bstart = (0..=k).rev().find(|&s| start_of.contains(&s)).unwrap();
            out[k].target = Some(bstart + off);
        }
    }
    Some(out)
}

// each block's immediate dominator (None where unreachable; the entry is its own), Cooper,
// Harvey and Kennedy's iteration over a reverse postorder
pub(crate) fn dominators(nb: usize, edges: &dyn Fn(usize) -> Vec<usize>) -> Vec<Option<usize>> {
    let mut post = Vec::with_capacity(nb);
    let mut seen = vec![false; nb];
    let mut stack = vec![(0usize, 0usize)];
    seen[0] = true;
    while let Some(&mut (b, ref mut i)) = stack.last_mut() {
        let next = edges(b);
        if *i < next.len() {
            let s = next[*i];
            *i += 1;
            if !seen[s] {
                seen[s] = true;
                stack.push((s, 0));
            }
        } else {
            post.push(b);
            stack.pop();
        }
    }
    let mut rank = vec![usize::MAX; nb];
    for (i, &b) in post.iter().enumerate() {
        rank[b] = i;
    }
    let mut preds = vec![Vec::new(); nb];
    for b in 0..nb {
        if seen[b] {
            for s in edges(b) {
                preds[s].push(b);
            }
        }
    }
    let mut idom: Vec<Option<usize>> = vec![None; nb];
    idom[0] = Some(0);
    let rpo = post.iter().rev().copied().collect::<Vec<_>>();
    let mut changed = true;
    while changed {
        changed = false;
        for &b in rpo.iter().skip(1) {
            let mut new: Option<usize> = None;
            for &p in &preds[b] {
                if idom[p].is_none() {
                    continue;
                }
                new = Some(match new {
                    None => p,
                    Some(mut x) => {
                        let mut y = p;
                        while x != y {
                            while rank[x] < rank[y] {
                                x = idom[x].unwrap();
                            }
                            while rank[y] < rank[x] {
                                y = idom[y].unwrap();
                            }
                        }
                        x
                    }
                });
            }
            if new.is_some() && idom[b] != new {
                idom[b] = new;
                changed = true;
            }
        }
    }
    idom
}

// for diagnostics: where relayout gave up
fn bail<T>(at: u32) -> Option<T> {
    if std::env::var_os("SUNBERRY_TRACE_LAYOUT").is_some() {
        eprintln!("relayout gave up at {at}");
    }
    None
}

// whether block t comes right after position oi in order
fn glued_after(order: &[usize], oi: usize, t: usize) -> bool {
    order.get(oi + 1) == Some(&t)
}

// `LOADB r v; JUMP past the next instruction` is the compiler's `LOADB r v +1` (a comparison
// made a value: false skipping over true)
fn fuse_loadb_skips(ns: &mut [N]) {
    for k in 0..ns.len() {
        if ns[k].gone || ns[k].op != Op::LOADB || ns[k].c != 0 {
            continue;
        }
        let j = live_from(ns, k + 1);
        let Some(over) = (j < ns.len()).then(|| live_from(ns, j + 1)) else { continue };
        if over < ns.len()
            && matches!(ns[j].op, Op::JUMP | Op::JUMPX)
            && ns[j].target.map(|t| live_from(ns, t)) == Some(live_from(ns, over + 1))
            && ns[over].op == Op::LOADB
            && ns[over].a == ns[k].a
            && !ns.iter().any(|n| !n.gone && n.target.is_some_and(|t| live_from(ns, t) == j))
        {
            ns[k].target = ns[j].target;
            ns[j].gone = true;
        }
    }
}

// a jump to where control goes anyway
fn drop_jumps_to_next(ns: &mut [N]) {
    for k in (0..ns.len()).rev() {
        if !ns[k].gone
            && matches!(ns[k].op, Op::JUMP | Op::JUMPX)
            && let Some(t) = ns[k].target
            && live_from(ns, t) == live_from(ns, k + 1)
        {
            ns[k].gone = true;
        }
    }
}

// The compiler reads a global, and a field of one by name, as an import (GETIMPORT); spelled
// out as GETGLOBAL and GETTABLEKS into the same register, it's that import again. With
// Rosetta's settings the compiler never writes GETGLOBAL itself.
fn restore_imports(ns: &mut [N], p: &mut Proto) {
    let targets = ns.iter().filter(|n| !n.gone).filter_map(|n| n.target).map(|t| live_from(ns, t)).collect::<HashSet<_>>();
    let mut known = HashMap::default();
    for (i, c) in p.constants.iter().enumerate() {
        if let Constant::Import(path) = c {
            known.entry(path.clone()).or_insert(i);
        }
    }
    for k in 0..ns.len() {
        if ns[k].gone || ns[k].op != Op::GETGLOBAL {
            continue;
        }
        let r = ns[k].a;
        let mut names = vec![ns[k].aux];
        let mut chain = vec![k];
        let mut j = k + 1;
        while names.len() < 3 {
            j = live_from(ns, j);
            if j >= ns.len() || ns[j].op != Op::GETTABLEKS || ns[j].a != r || ns[j].b != r || targets.contains(&j) {
                break;
            }
            names.push(ns[j].aux);
            chain.push(j);
            j += 1;
        }
        if names.iter().any(|&n| n >= 1024 || !matches!(p.constants.get(n as usize), Some(Constant::String(_)))) {
            continue;
        }
        let path = names.clone();
        let index = match known.get(&path) {
            Some(&i) => i,
            None => {
                known.insert(path.clone(), p.constants.len());
                p.constants.push(Constant::Import(path));
                p.constants.len() - 1
            }
        };
        if index > 32767 {
            continue;
        }
        let id = (names.len() as u32) << 30 | names.iter().enumerate().map(|(i, &n)| n << (20 - 10 * i)).fold(0, |a, b| a | b);
        ns[k].op = Op::GETIMPORT;
        set_d(&mut ns[k], index as i32);
        ns[k].aux = id;
        for &c in &chain[1..] {
            ns[c].gone = true;
        }
    }
}

// How to put code back into the compiler's shape (see normalize)
#[derive(Clone, Copy)]
pub struct Shape {
    pub sort_registers: bool,
    pub keep_chains: bool,
    pub merges_first: bool,
    // `true` and a jump over `false` is one LOADB that skips, as a comparison's value has it
    pub fuse_skips: bool,
    // blocks laid out by what contains what rather than by where they came from (see structure)
    pub nested: bool,
    pub undo: Level,
}

// Rewrites p's code the way the compiler would have written it; false if it couldn't, and p is
// left as it was
// `sort_registers`: also put registers in the order the code first writes them (undoing a
// shuffle), not only close the gap past the parameters
// `keep_chains`: lay blocks that are only a jump out as they are rather than going straight to
// where they jump (see relayout)
// `undo`: how much of a rewritten control flow to undo first (see simplify)
pub fn normalize(p: &mut Proto, shape: Shape) -> bool {
    let ns = clean(p);
    lay_out(p, ns, shape)
}

// The code with what does nothing taken out, the same for every shape it's then laid out in
pub fn clean(p: &Proto) -> Vec<N> {
    let mut ns = decode(p);
    fold_branches(&mut ns, p);
    for n in ns.iter_mut() {
        if n.op == Op::NOP || n.op == Op::COVERAGE {
            n.gone = true;
        }
    }
    drop_unreachable(&mut ns);
    unsubstitute(&mut ns, p);
    drop_dead_loads(&mut ns, p);
    // (what's undone shows more that can be, and the other way round)
    for _ in 0..8 {
        if !simplify(&mut ns) {
            break;
        }
        unsubstitute(&mut ns, p);
        drop_dead_loads(&mut ns, p);
    }
    join_methods(&mut ns);
    ns
}

// The same without tests of things that are known by then; None if there are none
pub fn clean_further(p: &Proto, ns: &[N]) -> Option<Vec<N>> {
    let mut ns = ns.to_vec();
    if !crate::known::settle(&mut ns, p, &[], false) {
        return None;
    }
    simplify(&mut ns);
    drop_dead_loads(&mut ns, p);
    Some(ns)
}

// Code as the compiler wrote it that has tests of things known, without those: None if it has none
pub fn untangle(p: &Proto, up: &[Option<crate::known::Val>], optimized: bool) -> Option<Vec<N>> {
    let mut ns = decode(p);
    crate::known::settle(&mut ns, p, up, optimized).then_some(ns)
}

pub fn lay_out(p: &mut Proto, mut ns: Vec<N>, Shape { sort_registers, keep_chains, merges_first, fuse_skips, nested, undo }: Shape) -> bool {
    let before = p.clone();
    finish(&mut ns, undo);
    drop_jumps_to_next(&mut ns);
    if sort_registers {
        let top = p.max_stack;
        let out = if nested { structure(&ns, &mut p.max_stack) } else { relayout(&ns, keep_chains, merges_first) };
        match out {
            Some(out) => {
                ns = out;
                if p.max_stack > top {
                    p.own.add_range(top as usize, p.max_stack as usize);
                }
            }
            None => {
                *p = before;
                return false;
            }
        }
        unsubstitute(&mut ns, p);
        drop_jumps_to_next(&mut ns);
        if fuse_skips {
            fuse_loadb_skips(&mut ns);
        }
        restore_imports(&mut ns, p);
        join_rounds(&mut ns);
    }
    renumber(&mut ns, p, sort_registers);
    if encode(&ns, p).is_none() {
        *p = before;
        return false;
    }
    true
}
