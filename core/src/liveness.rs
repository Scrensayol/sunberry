// Which registers an instruction reads and writes, and which registers are read again
// later along some path. Runs over the control flow graph until nothing changes, so loops
// work the same as branches.

use crate::bytecode::{Insn, Op};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Regs([u64; 4]);

impl Regs {
    #[inline]
    pub fn add(&mut self, r: usize) {
        if r < 256 {
            self.0[r / 64] |= 1 << (r % 64);
        }
    }

    pub fn add_range(&mut self, from: usize, to: usize) {
        for r in from..to.min(256) {
            self.add(r);
        }
    }

    #[inline]
    pub fn has(&self, r: u8) -> bool {
        self.0[r as usize / 64] & (1 << (r % 64)) != 0
    }

    pub fn iter(&self) -> impl Iterator<Item = u8> + '_ {
        self.0.iter().enumerate().flat_map(|(word, &bits)| {
            let mut left = bits;
            std::iter::from_fn(move || {
                let bit = (left != 0).then(|| left.trailing_zeros())?;
                left &= left - 1;
                Some((word * 64) as u8 + bit as u8)
            })
        })
    }

    #[inline]
    pub fn without(self, other: Regs) -> Regs {
        Regs([0, 1, 2, 3].map(|i| self.0[i] & !other.0[i]))
    }

    #[inline]
    pub fn union(self, other: Regs) -> Regs {
        Regs([0, 1, 2, 3].map(|i| self.0[i] | other.0[i]))
    }

    #[inline]
    pub fn intersect(self, other: Regs) -> Regs {
        Regs([0, 1, 2, 3].map(|i| self.0[i] & other.0[i]))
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
    let mut r = Regs::default();
    match i.op {
        MOVE | GETTABLEKS | GETTABLEN | GETUDATAKS | NAMECALL | NAMECALLUDATA | NOT | MINUS | LENGTH | ADDK | SUBK
        | MULK | DIVK | MODK | POWK | IDIVK | ANDK | ORK | CONSTRUCT | GETPRIVATEFIELD => r.add(b),
        NEWCLASS if b != 255 => r.add(b),
        NEWCLASSMEMBER => {
            r.add(a);
            r.add(c);
        }
        SUBRK | DIVRK => r.add(c),
        SETGLOBAL | SETUPVAL | JUMPIF | JUMPIFNOT | JUMPXEQKNIL | JUMPXEQKB | JUMPXEQKN | JUMPXEQKS | CMPPROTO => r.add(a),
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
    let mut r = Regs::default();
    match i.op {
        LOADNIL | LOADB | LOADN | LOADK | LOADKX | MOVE | GETGLOBAL | GETUPVAL | GETIMPORT | GETTABLE | GETTABLEKS
        | GETTABLEN | GETUDATAKS | NEWCLOSURE | DUPCLOSURE | NEWTABLE | DUPTABLE | ADD | SUB | MUL | DIV | MOD | POW
        | IDIV | ADDK | SUBK | MULK | DIVK | MODK | POWK | IDIVK | SUBRK | DIVRK | AND | OR | ANDK | ORK | CONCAT
        | NOT | MINUS | LENGTH | NEWCLASS | CONSTRUCT => r.add(a),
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

// where control can go after insns[index]
pub fn successors(insns: &[Insn], index_of: &[usize], index: usize) -> Vec<usize> {
    use Op::*;
    let insn = &insns[index];
    let next = (index + 1 < insns.len()).then_some(index + 1);
    let target = insn.target().and_then(|t| index_of.get(t).copied()).filter(|&t| t != usize::MAX);
    match insn.op {
        RETURN => Vec::new(),
        JUMP | JUMPBACK | JUMPX | FORGPREP | FORGPREP_INEXT | FORGPREP_NEXT => target.into_iter().collect(),
        LOADB if insn.c != 0 => target.into_iter().collect(),
        _ => next.into_iter().chain(target).collect(),
    }
}

pub struct Liveness {
    // registers read along some path from here before being written
    pub live_in: Vec<Regs>,
    // the same, from just after the instruction
    pub live_after: Vec<Regs>,
}

pub fn analyze(insns: &[Insn], index_of: &[usize]) -> Liveness {
    let mut successors = (0..insns.len()).map(|i| successors(insns, index_of, i)).collect::<Vec<_>>();
    // code nothing reaches (the body of `while x and false do`) is still printed where it
    // stands, so what it reads has to be there: it counts as following the code before it
    let mut reached = vec![false; insns.len()];
    for s in successors.iter().flatten() {
        reached[*s] = true;
    }
    for i in 1..insns.len() {
        if !reached[i] {
            successors[i - 1].push(i);
        }
    }
    let effects = insns.iter().map(|i| (reads(i), writes(i))).collect::<Vec<_>>();
    let mut live_in = vec![Regs::default(); insns.len()];
    loop {
        let mut changed = false;
        for i in (0..insns.len()).rev() {
            let out = successors[i].iter().fold(Regs::default(), |acc, &s| acc.union(live_in[s]));
            let (reads, writes) = effects[i];
            let inn = reads.union(out.without(writes));
            if inn != live_in[i] {
                live_in[i] = inn;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let live_after = successors.iter().map(|s| s.iter().fold(Regs::default(), |acc, &s| acc.union(live_in[s]))).collect();
    Liveness { live_in, live_after }
}
