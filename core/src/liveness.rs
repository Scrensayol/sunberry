// Which registers an instruction reads and writes, and which registers are read again
// later along some path. Runs over the control flow graph until nothing changes, so loops
// work the same as branches.

use crate::bytecode::{Insn, Op};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Regs([u64; 4]);

impl Regs {
    #[inline(always)]
    pub fn add(&mut self, r: usize) {
        if r < 256 {
            self.0[r / 64] |= 1 << (r % 64);
        }
    }

    pub fn add_range(&mut self, from: usize, to: usize) {
        let to = to.min(256);
        let mut r = from;
        while r < to {
            let word = r / 64;
            let start = r % 64;
            let end = (to - word * 64).min(64);
            let width = end - start;
            let bits = if width >= 64 { u64::MAX } else { ((1u64 << width) - 1) << start };
            self.0[word] |= bits;
            r = (word + 1) * 64;
        }
    }

    #[inline(always)]
    pub fn one(r: u8) -> Regs {
        let bit = 1u64 << (r & 63);
        let mut out = [0u64; 4];
        match r >> 6 {
            0 => out[0] = bit,
            1 => out[1] = bit,
            2 => out[2] = bit,
            _ => out[3] = bit,
        }
        Regs(out)
    }

    #[inline(always)]
    pub fn has(&self, r: u8) -> bool {
        self.0[r as usize / 64] & (1 << (r % 64)) != 0
    }

    #[inline(always)]
    pub fn iter(&self) -> RegsIter {
        RegsIter { bits: *self, at: 0 }
    }

    #[inline(always)]
    pub fn without(self, other: Regs) -> Regs {
        Regs([self.0[0] & !other.0[0], self.0[1] & !other.0[1], self.0[2] & !other.0[2], self.0[3] & !other.0[3]])
    }

    #[inline(always)]
    pub fn union(self, other: Regs) -> Regs {
        Regs([self.0[0] | other.0[0], self.0[1] | other.0[1], self.0[2] | other.0[2], self.0[3] | other.0[3]])
    }

    #[inline(always)]
    pub fn intersect(self, other: Regs) -> Regs {
        Regs([self.0[0] & other.0[0], self.0[1] & other.0[1], self.0[2] & other.0[2], self.0[3] & other.0[3]])
    }
}

pub struct RegsIter {
    bits: Regs,
    at: usize,
}

impl Iterator for RegsIter {
    type Item = u8;
    fn next(&mut self) -> Option<u8> {
        while self.at < 256 {
            let word = self.at >> 6;
            let bits = self.bits.0[word] >> (self.at & 63);
            if bits != 0 {
                let r = self.at + bits.trailing_zeros() as usize;
                self.at = r + 1;
                return Some(r as u8);
            }
            self.at = (word + 1) << 6;
        }
        None
    }
}

// an open list of values: from a register up to the top, past the registers that can't be part of it
fn open(i: &Insn, from: usize) -> Regs {
    let mut r = Regs::default();
    r.add_range(from, 256);
    r.without(i.own)
}

// a GETPRIVATEFIELD that is a method call: it leaves the object after the function
pub fn private_call(i: &Insn) -> bool {
    i.op == Op::GETPRIVATEFIELD && i.aux >> 9 & 1 != 0
}

pub fn reads(i: &Insn) -> Regs {
    use Op::*;
    let (a, b, c) = (i.a as usize, i.b as usize, i.c as usize);
    match i.op {
        MOVE | GETTABLEKS | GETTABLEN | GETUDATAKS | NAMECALL | NAMECALLUDATA | NOT | MINUS | LENGTH | ADDK | SUBK
        | MULK | DIVK | MODK | POWK | IDIVK | ANDK | ORK | CONSTRUCT | GETPRIVATEFIELD => return Regs::one(i.b),
        NEWCLASS if b != 255 => return Regs::one(i.b),
        SUBRK | DIVRK => return Regs::one(i.c),
        SETGLOBAL | SETUPVAL | JUMPIF | JUMPIFNOT | JUMPXEQKNIL | JUMPXEQKB | JUMPXEQKN | JUMPXEQKS | CMPPROTO => return Regs::one(i.a),
        _ => {}
    }
    let mut r = Regs::default();
    match i.op {
        NEWCLASSMEMBER => {
            r.add(a);
            r.add(c);
        }
        GETTABLE | ADD | SUB | MUL | DIV | MOD | POW | IDIV | AND | OR => {
            r.add(b);
            r.add(c);
        }
        SETTABLE => {
            r.add(a);
            r.add(b);
            r.add(c);
        }
        SETTABLEKS | SETTABLEN | SETUDATAKS | SETPRIVATEFIELD => {
            r.add(a);
            r.add(b);
        }
        JUMPIFEQ | JUMPIFLE | JUMPIFLT | JUMPIFNOTEQ | JUMPIFNOTLE | JUMPIFNOTLT => {
            r.add(a);
            r.add(i.aux as usize & 0xff);
        }
        CONCAT => r.add_range(b, c + 1),
        // an open count reads up to the top, which only ever holds the values being passed
        CALL | CALLFB if b == 0 => r = open(i, a),
        CALL | CALLFB => r.add_range(a, a + b),
        RETURN if b == 0 => r = open(i, a),
        RETURN => r.add_range(a, a + b - 1),
        SETLIST => {
            if c == 0 {
                r = open(i, b);
            } else {
                r.add_range(b, b + c - 1);
            }
            r.add(a);
        }
        FORNPREP | FORNLOOP | FORGLOOP | FORGPREP | FORGPREP_INEXT | FORGPREP_NEXT => r.add_range(a, a + 3),
        CAPTURE if a != 2 => r.add(b),
        // FASTCALL's arguments are read again by the CALL it guards, which is where they count
        _ => {}
    }
    r
}

pub fn writes(i: &Insn) -> Regs {
    use Op::*;
    let (a, b, c) = (i.a as usize, i.b as usize, i.c as usize);
    match i.op {
        LOADNIL | LOADB | LOADN | LOADK | LOADKX | MOVE | GETGLOBAL | GETUPVAL | GETIMPORT | GETTABLE | GETTABLEKS
        | GETTABLEN | GETUDATAKS | NEWCLOSURE | DUPCLOSURE | NEWTABLE | DUPTABLE | ADD | SUB | MUL | DIV | MOD | POW
        | IDIV | ADDK | SUBK | MULK | DIVK | MODK | POWK | IDIVK | SUBRK | DIVRK | AND | OR | ANDK | ORK | CONCAT
        | NOT | MINUS | LENGTH | NEWCLASS | CONSTRUCT => return Regs::one(i.a),
        _ => {}
    }
    let mut r = Regs::default();
    match i.op {
        GETPRIVATEFIELD => r.add_range(a, a + 1 + private_call(i) as usize),
        NAMECALL | NAMECALLUDATA => r.add_range(a, a + 2),
        // an open result list replaces everything from its base up
        CALL | CALLFB if c == 0 => r = open(i, a),
        CALL | CALLFB => r.add_range(a, a + c - 1),
        GETVARARGS if b == 0 => r = open(i, a),
        GETVARARGS => r.add_range(a, a + b - 1),
        // the index, and for a generic loop its variables
        FORNLOOP => r.add(a + 2),
        FORGLOOP => r.add_range(a + 2, a + 3 + (i.aux as usize & 0xff)),
        _ => {}
    }
    r
}

// where control can go after insns[index] (into `out`, returns how many)
pub fn successors_into(insns: &[Insn], index_of: &[usize], index: usize, out: &mut [usize; 3]) -> usize {
    use Op::*;
    let insn = &insns[index];
    let next = (index + 1 < insns.len()).then_some(index + 1);
    let target = insn.target().and_then(|t| index_of.get(t).copied()).filter(|&t| t != usize::MAX);
    let mut n = 0;
    match insn.op {
        RETURN => {}
        JUMP | JUMPBACK | JUMPX | FORGPREP | FORGPREP_INEXT | FORGPREP_NEXT => {
            if let Some(t) = target {
                out[n] = t;
                n += 1;
            }
        }
        LOADB if insn.c != 0 => {
            if let Some(t) = target {
                out[n] = t;
                n += 1;
            }
        }
        _ => {
            if let Some(t) = next {
                out[n] = t;
                n += 1;
            }
            if let Some(t) = target {
                out[n] = t;
                n += 1;
            }
        }
    }
    n
}

// where control can go after insns[index]
pub fn successors(insns: &[Insn], index_of: &[usize], index: usize) -> Vec<usize> {
    let mut out = [0; 3];
    let n = successors_into(insns, index_of, index, &mut out);
    out[..n].to_vec()
}

pub struct Liveness {
    // registers read along some path from here before being written
    pub live_in: Vec<Regs>,
    // the same, from just after the instruction
    pub live_after: Vec<Regs>,
    // each instruction's (reads, writes)
    pub effects: Vec<(Regs, Regs)>,
}

pub fn analyze(insns: &[Insn], index_of: &[usize]) -> Liveness {
    // (at most a fall through, a jump target, and the code after an unreachable one)
    let mut succs: Vec<([usize; 3], u8)> = Vec::with_capacity(insns.len());
    let mut has_back = false;
    for i in 0..insns.len() {
        let mut a = [0usize; 3];
        let n = successors_into(insns, index_of, i, &mut a) as u8;
        if a[..n as usize].iter().any(|&t| t <= i) {
            has_back = true;
        }
        succs.push((a, n));
    }
    // code nothing reaches (the body of `while x and false do`) is still printed where it
    // stands, so what it reads has to be there: it counts as following the code before it
    let mut reached = vec![false; insns.len()];
    for (s, n) in &succs {
        for &t in &s[..*n as usize] {
            reached[t] = true;
        }
    }
    for i in 1..insns.len() {
        if !reached[i] {
            let (a, n) = &mut succs[i - 1];
            if (*n as usize) < 3 {
                a[*n as usize] = i;
                *n += 1;
            }
        }
    }
    let effects = insns.iter().map(|i| (reads(i), writes(i))).collect::<Vec<_>>();
    let mut live_in = vec![Regs::default(); insns.len()];
    let mut live_after = vec![Regs::default(); insns.len()];
    loop {
        let mut changed = false;
        for i in (0..insns.len()).rev() {
            let (a, n) = &succs[i];
            let mut out = Regs::default();
            for &s in &a[..*n as usize] {
                out = out.union(live_in[s]);
            }
            live_after[i] = out;
            let (reads, writes) = effects[i];
            let inn = reads.union(out.without(writes));
            if inn != live_in[i] {
                live_in[i] = inn;
                changed = true;
            }
        }
        if !changed || !has_back {
            break;
        }
    }
    Liveness { live_in, live_after, effects }
}
