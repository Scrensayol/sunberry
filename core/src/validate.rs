// Refuses bytecode Luau couldn't run, instead of making source up for it. The rules are the ones
// the compiler holds its own output to (validateInstructions and validateVariadic in
// Bytecode/src/BytecodeBuilder.cpp) and what loading relies on (VM/src/lvmload.cpp).
//
// Only what a function can reach counts: rewritten code may keep anything in the places it jumps
// over, and still runs.

use crate::{
    Error,
    bytecode::{Chunk, Constant, Insn, Op, Proto},
};

pub fn validate(chunk: &Chunk) -> Result<(), Error> {
    let rewritten = crate::rewritten(chunk);
    for id in 0..chunk.protos.len() {
        proto(chunk, id, rewritten)?;
    }
    if chunk.protos[chunk.main].num_upvalues != 0 {
        return Err(Error::Invalid { proto: chunk.main, pc: 0, what: "the main function has upvalues".into() });
    }
    if chunk.protos[chunk.main].num_params != 0 {
        return Err(Error::Invalid { proto: chunk.main, pc: 0, what: "the main function has parameters".into() });
    }
    Ok(())
}

fn proto(chunk: &Chunk, id: usize, rewritten: bool) -> Result<(), Error> {
    let p = &chunk.protos[id];
    let fail = |pc: usize, what: &str| Err(Error::Invalid { proto: id, pc, what: what.into() });
    if p.num_params > p.max_stack {
        return fail(0, "more parameters than registers");
    }
    // (loading a function looks up the ones it makes, so they come first)
    if p.children.iter().any(|&c| c >= id) {
        return fail(0, "a function that makes one loaded after it");
    }
    for (k, constant) in p.constants.iter().enumerate() {
        let string = |i: u32| matches!(p.constants.get(i as usize), Some(Constant::String(_)));
        let ok = match constant {
            Constant::Import(path) => !path.is_empty() && path.iter().all(|&i| string(i)),
            Constant::Table(fields) => fields.iter().all(|&(key, value)| (key as usize) < k && value.is_none_or(|v| (v as usize) < k)),
            Constant::Closure(f) => (*f as usize) < id,
            _ => true,
        };
        if !ok {
            return fail(0, "a constant made of others that aren't there");
        }
    }

    let insns = p.insns();
    let mut index = vec![usize::MAX; p.code.len()];
    for (i, insn) in insns.iter().enumerate() {
        index[insn.pc] = i;
    }
    // (instruction, whether an open value list may be waiting there)
    let mut seen = vec![[false; 2]; insns.len()];
    let mut work = Vec::new();
    let go = |work: &mut Vec<(usize, bool)>, from: usize, to: usize, open: bool| match index.get(to) {
        Some(&i) if i != usize::MAX => {
            work.push((i, open));
            Ok(())
        }
        Some(_) => fail(from, "a jump into the middle of an instruction"),
        None => fail(from, "code that runs past the function's end"),
    };
    go(&mut work, 0, 0, false)?;
    while let Some((i, open)) = work.pop() {
        if std::mem::replace(&mut seen[i][open as usize], true) {
            continue;
        }
        let insn = &insns[i];
        if !seen[i][!open as usize]
            && let Err(what) = instruction(chunk, p, &insns, i)
        {
            return fail(insn.pc, what);
        }
        let open = match insn.op {
            Op::CALL | Op::CALLFB => insn.c == 0,
            Op::GETVARARGS if insn.b == 0 => true,
            Op::SETLIST if insn.c == 0 => false,
            _ => open,
        };
        if let Some(target) = insn.target() {
            go(&mut work, insn.pc, target, open)?;
        }
        let ends = matches!(insn.op, Op::RETURN | Op::JUMP | Op::JUMPBACK | Op::JUMPX) || insn.op == Op::LOADB && insn.c != 0;
        if !ends {
            go(&mut work, insn.pc, insn.pc + insn.len(), open)?;
        }
    }
    // Taking an open value list where none can be waiting. Rewritten code has branches that look
    // like they can do that and never run, so there it only counts where the function never makes
    // a list at all, or on the way every call goes: up to the first branch
    let reached = |i: usize| seen[i][0] || seen[i][1];
    let takes = |insn: &Insn| matches!(insn.op, Op::CALL | Op::CALLFB | Op::RETURN) && insn.b == 0 || insn.op == Op::SETLIST && insn.c == 0;
    let makes = |insn: &Insn| matches!(insn.op, Op::CALL | Op::CALLFB) && insn.c == 0 || insn.op == Op::GETVARARGS && insn.b == 0;
    let never_made = !insns.iter().enumerate().any(|(i, insn)| reached(i) && makes(insn));
    let mut always = vec![false; insns.len()];
    let mut at = Some(0);
    while let Some(i) = at.filter(|&i| !std::mem::replace(&mut always[i], true)) {
        let insn = &insns[i];
        let next = match insn.target() {
            Some(_) if !matches!(insn.op, Op::JUMP | Op::JUMPBACK | Op::JUMPX | Op::LOADB) => None,
            Some(target) => Some(target),
            None if insn.op == Op::RETURN => None,
            None => Some(insn.pc + insn.len()),
        };
        at = next.and_then(|pc| index.get(pc).copied().filter(|&i| i != usize::MAX));
    }
    // (with the branches that always go one way worked out)
    let kept = std::cell::OnceCell::<Option<std::collections::HashSet<usize>>>::new();
    let runs = |pc: usize| {
        let kept = kept.get_or_init(|| {
            std::panic::catch_unwind(|| {
                let ns = crate::normalize::clean(p);
                let ns = crate::normalize::clean_further(p, &ns).unwrap_or(ns);
                ns.iter().filter(|n| !n.gone).map(|n| n.old_pc).collect()
            })
            .ok()
        });
        kept.as_ref().is_none_or(|k| k.contains(&pc))
    };
    for (i, insn) in insns.iter().enumerate() {
        if takes(insn) && seen[i][0] && !seen[i][1] && (!rewritten || always[i] || never_made && runs(insn.pc)) {
            return fail(insn.pc, "takes an open value list, and nothing makes one");
        }
    }
    Ok(())
}

fn instruction(chunk: &Chunk, p: &Proto, insns: &[Insn], i: usize) -> Result<(), &'static str> {
    use Op::*;
    let insn = &insns[i];
    let (a, b, c) = (insn.a as usize, insn.b as usize, insn.c as usize);
    let need = |ok: bool, what: &'static str| if ok { Ok(()) } else { Err(what) };
    let stack = p.max_stack as usize;
    let regs = |list: &[usize]| need(list.iter().all(|&r| r < stack), "a register past the function's own");
    // `count` is one more than how many there are, 0 for an open list
    let range = |from: usize, count: usize| need(from + count.saturating_sub(1) <= stack, "values past the function's registers");
    let constant = |k: u32| p.constants.get(k as usize).ok_or("a constant that isn't there");
    let string = |k: u32| need(matches!(constant(k)?, Constant::String(_)), "a name that isn't a string");
    let number = |k: u32| need(matches!(constant(k)?, Constant::Number(_)), "arithmetic with a constant that isn't a number");
    let upvalue = |u: usize| need(u < p.num_upvalues as usize, "an upvalue the function doesn't have");
    let calls = |k: usize| need(insns.get(k).is_some_and(|n| matches!(n.op, CALL | CALLFB)), "a method or fast call without its call");
    let captures = |f: usize, kinds: std::ops::RangeInclusive<u8>| {
        (1..=chunk.protos[f].num_upvalues as usize).try_for_each(|k| {
            need(insns.get(i + k).is_some_and(|n| n.op == CAPTURE && kinds.contains(&n.a)), "a closure without the captures it needs")
        })
    };
    match insn.op {
        LOADNIL | LOADN | CLOSEUPVALS | JUMPIF | JUMPIFNOT | JUMPXEQKNIL | JUMPXEQKB | NEWTABLE | CMPPROTO => regs(&[a]),
        LOADB => {
            regs(&[a])?;
            need(b <= 1, "a boolean that is neither true nor false")
        }
        LOADK => {
            regs(&[a])?;
            constant(insn.d() as u32).map(|_| ())
        }
        LOADKX => {
            regs(&[a])?;
            constant(insn.aux).map(|_| ())
        }
        MOVE | NOT | MINUS | LENGTH | GETTABLEN | SETTABLEN => regs(&[a, b]),
        GETGLOBAL | SETGLOBAL => {
            regs(&[a])?;
            string(insn.aux)
        }
        GETUPVAL | SETUPVAL => {
            regs(&[a])?;
            upvalue(b)
        }
        GETIMPORT => {
            regs(&[a])?;
            need(matches!(constant(insn.d() as u32)?, Constant::Import(_)), "an import that isn't one")?;
            let len = insn.aux >> 30;
            need(len != 0, "an import of nothing")?;
            (0..len).try_for_each(|j| string((insn.aux >> (20 - 10 * j)) & 1023))
        }
        GETTABLE | SETTABLE | ADD | SUB | MUL | DIV | IDIV | MOD | POW | AND | OR => regs(&[a, b, c]),
        GETTABLEKS | SETTABLEKS => {
            regs(&[a, b])?;
            string(insn.aux)
        }
        GETUDATAKS | SETUDATAKS => {
            regs(&[a, b])?;
            string(insn.aux & 0xffff)
        }
        NAMECALL | NAMECALLUDATA => {
            regs(&[a + 1, b])?;
            string(if insn.op == NAMECALL { insn.aux } else { insn.aux & 0xffff })?;
            calls(i + 1)
        }
        NEWCLOSURE => {
            regs(&[a])?;
            let f = *p.children.get(insn.d() as usize).ok_or("a function that isn't there")?;
            captures(f, 0..=2)
        }
        DUPCLOSURE => {
            regs(&[a])?;
            let Constant::Closure(f) = constant(insn.d() as u32)? else { return Err("a function that isn't one") };
            // (it can be shared, so it can't hold a variable of this call)
            let f = *f as usize;
            captures(f, 0..=2)?;
            need((1..=chunk.protos[f].num_upvalues as usize).all(|k| insns[i + k].a != 1), "a shared closure that captures a variable")
        }
        CAPTURE => {
            let closure = (0..i).rev().find(|&k| insns[k].op != CAPTURE);
            let made = closure.and_then(|k| match insns[k].op {
                NEWCLOSURE => p.children.get(insns[k].d() as usize).copied().zip(Some(k)),
                DUPCLOSURE => match p.constants.get(insns[k].d() as usize) {
                    Some(Constant::Closure(f)) => Some((*f as usize, k)),
                    _ => None,
                },
                _ => None,
            });
            need(made.is_some_and(|(f, k)| i - k <= chunk.protos[f].num_upvalues as usize), "a capture without a closure")?;
            match insn.a {
                0 | 1 => regs(&[b]),
                2 => upvalue(b),
                _ => Err("a capture of an unknown kind"),
            }
        }
        CALL | CALLFB => {
            regs(&[a])?;
            range(a + 1, insn.b as usize)?;
            range(a, insn.c as usize)
        }
        RETURN | GETVARARGS => range(a, b),
        JUMPIFEQ | JUMPIFLE | JUMPIFLT | JUMPIFNOTEQ | JUMPIFNOTLE | JUMPIFNOTLT => regs(&[a, insn.aux as usize]),
        JUMPXEQKN => {
            regs(&[a])?;
            number(insn.aux & 0xff_ffff)
        }
        JUMPXEQKS => {
            regs(&[a])?;
            string(insn.aux & 0xff_ffff)
        }
        ADDK | SUBK | MULK | DIVK | IDIVK | MODK | POWK => {
            regs(&[a, b])?;
            number(insn.c as u32)
        }
        SUBRK | DIVRK => {
            regs(&[a, c])?;
            number(insn.b as u32)
        }
        ANDK | ORK => {
            regs(&[a, b])?;
            constant(insn.c as u32).map(|_| ())
        }
        CONCAT => {
            regs(&[a, b, c])?;
            need(b <= c, "a concatenation of nothing")
        }
        DUPTABLE => {
            regs(&[a])?;
            need(matches!(constant(insn.d() as u32)?, Constant::Table(_)), "a table template that isn't one")
        }
        SETLIST => {
            regs(&[a])?;
            range(b, c)
        }
        FORNPREP | FORNLOOP => regs(&[a + 2]),
        FORGPREP => regs(&[a + 3]),
        FORGPREP_INEXT | FORGPREP_NEXT => regs(&[a + 4]),
        FORGLOOP => {
            let vars = (insn.aux & 0xff) as usize;
            need(vars >= 1, "a loop without variables")?;
            regs(&[a + 2 + vars])
        }
        PREPVARARGS => need(p.is_vararg && insn.a == p.num_params, "varargs the function doesn't take"),
        FASTCALL | FASTCALL1 | FASTCALL2 | FASTCALL2K | FASTCALL3 | FASTPCALL => {
            let call = insns.binary_search_by_key(&(insn.pc + 1 + c), |n| n.pc);
            calls(call.map_err(|_| "a method or fast call without its call")?)?;
            match insn.op {
                FASTCALL | FASTPCALL => Ok(()),
                FASTCALL2 => regs(&[b, insn.aux as usize]),
                FASTCALL2K => {
                    regs(&[b])?;
                    constant(insn.aux).map(|_| ())
                }
                FASTCALL3 => regs(&[b, (insn.aux & 0xff) as usize, (insn.aux >> 8 & 0xff) as usize]),
                _ => regs(&[b]),
            }
        }
        NOP | BREAK | NATIVECALL | COVERAGE | JUMP | JUMPBACK | JUMPX | FINCONSTRUCT => Ok(()),
        NEWCLASS => {
            regs(&[a])?;
            need(b == 255 || b < stack, "a register past the function's own")?;
            let Constant::ClassShape(shape) = constant(insn.aux)? else { return Err("a class that isn't one") };
            string(shape.name)?;
            shape.fields.iter().chain(&shape.methods).try_for_each(|&k| string(k))
        }
        NEWCLASSMEMBER => {
            regs(&[a, c])?;
            if b & 1 == 0 { string(insn.aux) } else { Ok(()) }
        }
        CONSTRUCT => {
            regs(&[a, b])?;
            let template = p.templates.get(insn.aux as usize).copied().flatten().ok_or("a table template that isn't there")?;
            need(matches!(constant(template)?, Constant::Table(_)), "a table template that isn't one")
        }
        GETPRIVATEFIELD | SETPRIVATEFIELD => {
            regs(&[a, b])?;
            upvalue(c)
        }
    }
}
