// Turns one function's bytecode into statements by replaying Luau's register stack.
//
// A value written to a free register is pending: not yet placed anywhere in the output.
// Luau evaluates an expression's operands into consecutive temporaries and consumes them
// last-in-first-out, so when an instruction reads exactly the most recent pending values,
// in the order they were created, they fold into its expression. Anything else (a value
// read out of order, or still pending when a statement runs) is turned into a `local`
// first, oldest first. Either way every value is evaluated in the order the bytecode
// computed it, which is what keeps the output's side effects in the original order.

use crate::map::{HashMap, HashSet};
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

use crate::{
    Error,
    ast::{At, After, BinOp, Capture, ClassShape, Closure, Expr, Field, Function, Member, Place, Put, Stmt, UnOp, Values},
    bytecode::{Chunk, Constant, Insn, Op, Proto, TypeInfo},
    class,
    inline::{self, Bind, Ctx, Sub, Upvalues},
    liveness::{self, Regs},
    print::is_identifier,
    types, unroll,
};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Slot {
    Free,
    Local(u32),
    Pending(u64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Span {
    One,
    // a fixed number of results from one call or `...`
    Many(u8),
    // every result, up to the top of the stack
    All,
}

// Shared so a speculative lift's snapshot clones an expression tree in O(1) instead of
// copying however long it has grown (a chain of one-line operations can be thousands deep).
#[derive(Debug)]
struct SharedExpr(Rc<Expr>);

impl Clone for SharedExpr {
    fn clone(&self) -> Self {
        SharedExpr(self.0.clone())
    }
}

impl Deref for SharedExpr {
    type Target = Expr;
    fn deref(&self) -> &Expr {
        &self.0
    }
}

impl DerefMut for SharedExpr {
    fn deref_mut(&mut self) -> &mut Expr {
        Rc::make_mut(&mut self.0)
    }
}

impl From<Expr> for SharedExpr {
    fn from(e: Expr) -> Self {
        SharedExpr(Rc::new(e))
    }
}

impl PartialEq<Expr> for SharedExpr {
    fn eq(&self, other: &Expr) -> bool {
        &*self.0 == other
    }
}

impl SharedExpr {
    fn into_inner(self) -> Expr {
        Rc::unwrap_or_clone(self.0)
    }
}

#[derive(Clone, Debug)]
enum Value {
    Expr(SharedExpr),
    // fields in the order their stores ran (Luau flushes positional values before each keyed
    // one, so that is the source order), how many positional values there are so far, and where the
    // last field a store made ends: the rest are constants from a DUPTABLE's template.
    // Shared so closing a snapshot doesn't copy a table being built field by field; a real
    // store copies it with make_mut only if a snapshot still sees the old fields.
    Table(Rc<Vec<Field>>, u32, usize),
    // NAMECALL's method and self, waiting for their CALL
    Method(SharedExpr, Vec<u8>),
}

#[derive(Clone, Debug)]
struct Pending {
    id: u64,
    reg: u8,
    span: Span,
    value: Value,
    put: Put,
    // the instructions that worked it out
    from: usize,
    to: usize,
    // a table's last entry its constructor stored, where that can be told
    complete: usize,
}

enum Operand {
    Expr(Expr),
    Method(Expr, Vec<u8>),
}

#[derive(Clone)]
struct Fastcall {
    call_pc: usize,
    // pending values created before the FASTCALL keep their order; the fallback code after
    // it only loads locals, constants and the callee, so those can come in any order
    first_after: u64,
    // FASTCALL1/2/2K/3 read local arguments in place; plain FASTCALL copies its arguments
    special: bool,
}

struct Lifter<'a> {
    proto_id: usize,
    proto: &'a Proto,
    chunk: &'a Chunk,
    // the lines of the functions this one isn't in, when lines are wanted: code of this one that's
    // on them was pasted in from there
    others: Vec<(u32, u32)>,
    // where the `if` being finished starts
    if_at: At,
    slots: Vec<Slot>,
    slot_len: usize,
    // the locals declared in the blocks that are still open, in order, with their registers
    in_sight: Vec<(u8, u32)>,
    // locals whose index got assigned its own binary value (`t.n = t.n + 1`): shape can fold
    // the declaration into a compound assignment, so a later write must not keep it alive
    compound: Vec<bool>,
    // the end of each block being lifted, innermost last (see `block`)
    block_ends: Vec<usize>,
    pending: Vec<Pending>,
    next_id: u64,
    // next_id when the last statement was emitted: pending values from before it were made
    // before that statement, not just before what comes next
    emitted_id: u64,
    body: Vec<Stmt>,
    // statements taken off the end of `body` by an inlined call's optimization (see
    // `call_inlined`), with the position they were at: only of the body being lifted now
    popped: Vec<(usize, Stmt)>,
    names: Vec<Option<Vec<u8>>>,
    regs: Vec<(u8, Put)>,
    // the compiler's type info, and what it says about each local
    info: TypeInfo,
    types: Vec<u8>,
    // a local a closure captured by value is never assigned again in the source, so a later
    // write to its register is a new local
    by_value: Vec<bool>,
    // a local a closure captured by reference: every later write is an assignment it sees
    // (until CLOSEUPVALS closes it)
    by_ref: Vec<bool>,
    // captured by reference at any point: some closure may assign it
    ever_by_ref: Vec<bool>,
    fastcall: Option<Fastcall>,
    // set while a CALL that copies its arguments in order takes them (see take_ignoring)
    args_in_order: bool,
    // a local whose register a NAMECALL borrowed for the method: the CALL's result is
    // assigned to it again
    namecall_local: Option<(u8, u32)>,
    // the NAMECALL waiting for its CALL: base register and method name
    namecall: Option<(u8, Vec<u8>)>,
    pc: usize,
    at: usize,
    // registers read again after each instruction, and on entry to it
    live: Vec<Regs>,
    live_in: Vec<Regs>,
    effects: Vec<(Regs, Regs)>,
    insns: Vec<Insn>,
    // for each instruction, the backward jumps (JUMPBACK, JUMP, JUMPX) that land on it, in order:
    // looking for a loop's back-edge by scanning the region was quadratic in a long function
    jumps_back_to: Vec<(usize, Vec<usize>)>,
    // pc -> instruction index (usize::MAX on AUX words); code.len() maps to insns.len()
    index_of: Vec<usize>,
    // registers each enclosing branch writes that are read after it joins: writes to them
    // assign the variable declared before the `if`
    joins: Vec<Join>,
    // registers each enclosing loop's body captures (by value or by reference): a write to one in
    // the loop is a new local, not an assignment to a variable from before the capture, since a
    // closure made later in the body would see the next iteration's write. (One carried around
    // the loop is a join instead, and one still captured by reference is assigned)
    loop_captures: Vec<Vec<u8>>,
    loops: Vec<LoopCtx>,
    // how many value regions deep lifting is, and the literals pinned inside them so far:
    // their locals are declared ahead of the outermost region, which stays an expression
    regions: usize,
    hoisted: Vec<(u32, Expr)>,
    // each DUPTABLE's keys in the template's order, by the constructor's pending id
    templates: Vec<(u64, Vec<Expr>)>,
    trace: bool,
    // de-inlining (see inline.rs): what the first lift of every function found, whether it's
    // switched off (while checking a candidate), and closures created so far with the local
    // each went into
    inline: Option<&'a Ctx>,
    inlining_off: bool,
    // how many candidate regions deep this is: a region can hold copies of other functions
    // (inlined into the function that was inlined here), made back into calls one level down
    nested: u8,
    // nested sandboxes this function may still try (see try_inline)
    nested_budget: usize,
    // in one of those: only the copies found before (see `Ctx::known`), without looking for more
    known_only: bool,
    // where it makes closures, and of what
    closures: Vec<(usize, usize)>,
    // the copies made calls so far (some may be from an attempt that was dropped)
    found: Vec<inline::Found>,
    // the first local made inside the inlined copy being tried (see sandbox)
    sandbox_from: usize,
    // output past Luau's limits is being lifted again (see `lift`)
    rescue: Option<Rescue>,
    // only look for inlined calls that end within their block
    bounded: bool,
    // whether a value the source had in a local stays one (see `was_local`), and whether there
    // was one. Never in a copy of an inlined function: it's held against the function's own body
    keep: bool,
    kept: bool,
    // when keeping them: the inlined calls the first lift found, the only ones worth trying again
    first_found: Option<&'a [inline::Found]>,
    // the first instruction of what the current one reads
    from: usize,
    // the values regions gave (by pending id, and as written), with how their code says it
    exact: Vec<(u64, Expr, Exact)>,
    // each local's register, and the instructions that worked its value out
    declared: Vec<(u32, u8, usize, usize)>,
    region_form: Option<Exact>,
    // taking the arguments of a copy that is a call again: its last instruction isn't their reader
    taking_arguments: bool,
    // locals declared without a value of their own: what their register gets next is theirs
    bare: Vec<u32>,
    // ifs that turned out to have an else after all (by the then branch's first instruction):
    // trying each again in every attempt at the ifs around it would take forever
    with_else: Vec<usize>,
    // the highest line up to each instruction
    lines_up_to: Vec<u32>,
    // the last test that turned out to be an `if` assigning a variable (see value_region)
    assigned_at: usize,
    // the pcs of loops Luau unrolled
    unrolled: Vec<(usize, usize)>,
    // every jump's target and index, by target
    jumps: Vec<(usize, usize)>,
    // where the code jumps, where it jumps back, and where it returns
    jumps_from: Vec<usize>,
    jumps_back: Vec<usize>,
    returns: Vec<usize>,
    // the debug info's locals: where each register's start and end, and the starts and ends by pc
    locals_of: Vec<Vec<(usize, usize, usize)>>,
    // the compiler's type info locals, by register
    type_locals_of: Vec<Vec<(u8, usize, usize)>>,
    starts_at: Vec<(usize, u8)>,
    ends_at: Vec<(usize, usize, u8)>,
    // the candidates whose sandboxes this is inside: (where, callee)
    trying: Vec<(usize, usize)>,
    // lifting a candidate region as a function body (see `sandbox`): the pcs that mean its
    // end, where a jump is an early `return`, and the result registers that return gives
    ret: Option<RetMode>,
    made: Vec<(usize, u32, Vec<Capture>)>,
    // functions this one calls through upvalues it doesn't have yet (numbered after its own).
    // Never rolled back: value paths keep expressions lifted before a restore, and an upvalue
    // nothing reads is harmless
    extra: Vec<usize>,
    // instructions entered so far, and where to give up (statements instead of a huge value
    // get a budget); the value region that was too big, and whether big ones are allowed now
    work: usize,
    work_limit: usize,
    too_big: Option<usize>,
    allow_big: bool,
    // the most any one path's value may weigh in the outermost value region being lifted: no
    // path is bigger than the whole, and an if-chain that keeps copying a value into every arm
    // (broken jumps make one out of statements) grows exponentially long before the end
    region_cap: usize,
}

// a region lifted as a function body (see `Lifter::sandbox`)
struct RetMode {
    // the pcs that mean its end
    ends: Vec<usize>,
    // the result registers
    targets: Vec<u8>,
    // the RETURN at its end, when it ends in one: Luau copies a RETURN over a jump to it
    at_end: Option<Insn>,
    // whether a value region may end at its end: `return a and b` is one, but so is
    // `if c then return a end; return b` copied inline
    values_to_end: bool,
    // where a trailing LOADNIL of the results starts (see `nil_tail`): a jump there is a
    // `return` with no values
    nil_at: Option<usize>,
}

// where a loop's far exits land, the pcs jumping there, and the flag (see `far_exits`)
type Far = Option<(Vec<usize>, usize, u32)>;

// a far exit's landing when it's the enclosing loop's far exit too: the inner loop sets the
// enclosing loop's flag and breaks, and the enclosing loop breaks right after it
const PROPAGATE: usize = usize::MAX;

// the loop being lifted: where a `break` and a `continue` jump to
// the registers a branch or a loop writes that are read once it's over, and which insns it is
struct Join {
    regs: Vec<u8>,
    from: usize,
    to: usize,
}

struct LoopCtx {
    breaks: Vec<usize>,
    cont: usize,
    continued: bool,
    // jumps past the loop and the code right after it (an inlined function's `return`
    // inside a loop): their targets, and the flag that says the loop left that way
    far: Vec<usize>,
    flag: Option<u32>,
}

// jump targets standing for `break` and `continue` once normalized
const BREAK: usize = usize::MAX - 1;
const CONTINUE: usize = usize::MAX - 2;
const FAR: usize = usize::MAX - 3;

// everything a speculative path can change, to put back if it doesn't work out
// nested sandboxes a function may try (see try_inline): each one tries every copy inside it at
// every length, so a few dozen take seconds on a big function; on the corpus 8 finds every
// nested copy an unlimited budget finds
const NESTED_BUDGET: usize = 8;

// a few pending indices, without allocating for the common case
struct Used {
    small: [usize; 16],
    len: usize,
    big: Vec<usize>,
}

impl Used {
    fn new() -> Used {
        Used { small: [0; 16], len: 0, big: Vec::new() }
    }
    fn len(&self) -> usize {
        self.len
    }
    fn get(&self, i: usize) -> usize {
        if self.len <= 16 { self.small[i] } else { self.big[i] }
    }
    fn contains(&self, x: usize) -> bool {
        (0..self.len).any(|i| self.get(i) == x)
    }
    fn push(&mut self, x: usize) {
        if self.len < 16 {
            self.small[self.len] = x;
        } else {
            if self.big.is_empty() {
                self.big.extend_from_slice(&self.small);
            }
            self.big.push(x);
        }
        self.len += 1;
    }
    fn as_slice(&self) -> &[usize] {
        if self.len <= 16 { &self.small[..self.len] } else { &self.big }
    }
    fn sort_dedup(&mut self) {
        if self.len <= 16 {
            let s = &mut self.small[..self.len];
            s.sort_unstable();
            let mut w = 0;
            for i in 0..s.len() {
                if w == 0 || s[w - 1] != s[i] {
                    s[w] = s[i];
                    w += 1;
                }
            }
            self.len = w;
        } else {
            self.big.sort_unstable();
            self.big.dedup();
            self.len = self.big.len();
        }
    }
}

struct Snapshot {
    slots: Vec<Slot>,
    in_sight: Vec<(u8, u32)>,
    pending: Vec<Pending>,
    next_id: u64,
    emitted_id: u64,
    body: usize,
    names: usize,
    by_value: Vec<bool>,
    by_ref: Vec<bool>,
    ever_by_ref: Vec<bool>,
    fastcall: Option<Fastcall>,
    namecall: Option<(u8, Vec<u8>)>,
    made: usize,
    hoisted: usize,
    // where lifting was: liveness questions are asked about the current instruction
    pc: usize,
    at: usize,
    // statements taken off the end of `body`, with where they were: a snapshot can put
    // back the last one when an inlined call that used it is taken back
    popped: usize,
}

// the lines of every function that isn't around this one
fn others(chunk: &Chunk, id: usize) -> Vec<(u32, u32)> {
    let ranges = chunk.ranges.get_or_init(|| unroll::ranges(chunk));
    let own = ranges[id];
    let around = |(from, to): (u32, u32)| own.is_some_and(|(f, t)| from <= f && t <= to);
    ranges.iter().enumerate().filter(|&(other, _)| other != id).filter_map(|(_, r)| r.filter(|&r| !around(r))).collect()
}

struct Test {
    pred: Expr,
    // whether the jump is taken when `pred` is truthy (else when it is falsy)
    jump_when: bool,
    // the pending value a JUMPIF/JUMPIFNOT tested in the region's result register: on the
    // jump path that register still holds it (`x and y`, `x or y`)
    subject: Option<u64>,
}

enum Tree {
    // a value, where the code that works it out starts, and whether it was there before the test
    Value(Expr, usize, bool, Option<Box<Exact>>),
    // (compared: what follows the test is a `false` that skips a `true`)
    Test { pred: Expr, jump_when: bool, subject: Option<u64>, compared: bool, start: usize, fall: Box<Tree>, jump: Box<Tree> },
}

#[derive(Clone, Copy, PartialEq)]
enum Succ {
    Node(usize),
    Then,
    Else,
}

struct CondNode {
    // statements that run before `pred` is looked at (an inlined body's, say)
    pre: Vec<Stmt>,
    pred: Expr,
    // where control goes when `pred` is truthy / falsy
    t: Succ,
    f: Succ,
}

#[inline(always)]
fn is_jump(op: Op) -> bool {
    matches!(op, Op::JUMP | Op::JUMPX)
}

#[inline(always)]
fn is_test(op: Op) -> bool {
    use Op::*;
    matches!(
        op,
        JUMPIF | JUMPIFNOT | JUMPIFEQ | JUMPIFLE | JUMPIFLT | JUMPIFNOTEQ | JUMPIFNOTLE | JUMPIFNOTLT | JUMPXEQKNIL
            | JUMPXEQKB | JUMPXEQKN | JUMPXEQKS
    )
}

// instructions that only ever compute values into registers
#[inline(always)]
fn is_expression(insn: &Insn) -> bool {
    use Op::*;
    match insn.op {
        CALL | CALLFB => insn.c != 1,
        LOADB => insn.c == 0,
        LOADNIL | LOADN | LOADK | LOADKX | MOVE | GETGLOBAL | GETUPVAL | GETIMPORT | GETTABLE | GETTABLEKS | GETTABLEN
        | GETUDATAKS | NEWCLOSURE | DUPCLOSURE | CAPTURE | NAMECALL | NAMECALLUDATA | ADD | SUB | MUL | DIV | MOD | POW
        | IDIV | ADDK | SUBK | MULK | DIVK | MODK | POWK | IDIVK | SUBRK | DIVRK | AND | OR | ANDK | ORK | CONCAT | NOT
        | MINUS | LENGTH | NEWTABLE | DUPTABLE | SETLIST | SETTABLE | SETTABLEKS | SETTABLEN | SETUDATAKS | GETVARARGS
        | FASTCALL | FASTCALL1 | FASTCALL2 | FASTCALL2K | FASTCALL3 | FASTPCALL | NOP | COVERAGE | CONSTRUCT | FINCONSTRUCT
        | GETPRIVATEFIELD | SETPRIVATEFIELD => true,
        _ => false,
    }
}

pub struct Lifted {
    pub function: Function,
    // the body before the output-only passes, for comparing inlined copies against
    pub raw: Vec<Stmt>,
    // functions called through new upvalues (see `Lifter::extra`)
    pub extra: Vec<usize>,
    // the inlined copies it made calls again
    pub found: Vec<inline::Found>,
    // whether the source had locals the body folds away, or kept
    kept: bool,
    // how many instructions were lifted on the way, counting every attempt
    work: usize,
    how: Way,
}

// A function with every value where it's read. That's what inlined copies are held against; what
// is printed is what `keep` makes of it
pub fn lift(chunk: &Chunk, proto_id: usize, inline: Option<&Ctx>) -> Result<Lifted, Error> {
    let (lifted, how) = first_way(chunk, proto_id, inline)?;
    Ok(Lifted { how, ..lifted })
}

// The same function with the source's locals kept, if it had any `lift` folded away. `inline` is
// what it was lifted with
pub fn keep(chunk: &Chunk, proto_id: usize, inline: Option<&Ctx>, folded: &Lifted) -> Option<Function> {
    // (code that takes this many attempts is no compiler's)
    if !folded.kept || folded.work > 50 * chunk.protos[proto_id].code.len() + 1000 {
        return None;
    }
    let kept = lift_with(chunk, proto_id, inline, folded.how, Some(folded)).ok()?;
    (kept.extra == folded.extra && !too_big(chunk, proto_id, &kept)).then_some(kept.function)
}

#[derive(Clone, Copy, Default)]
struct Way {
    // code that can't do anything (see `drop_idle_code`) only goes when it is in the way:
    // dropping it everywhere changes shapes the rest relies on
    drop_idle: bool,
    // (inlined calls no cut of the code keeps whole stay written out)
    bounded: bool,
    rescue: Option<Rescue>,
}

// whether a function needs more registers than Luau has
fn too_big(chunk: &Chunk, proto_id: usize, lifted: &Lifted) -> bool {
    most_registers(&lifted.function.body, chunk.protos[proto_id].num_params as usize) > MOST_REGISTERS
}

// the first way of lifting a function that works
fn first_way(chunk: &Chunk, proto_id: usize, inline: Option<&Ctx>) -> Result<(Lifted, Way), Error> {
    let try_way = |way: Way| lift_with(chunk, proto_id, inline, way, None).map(|l| (l, way));
    let attempt = |bounded: bool, rescue: Option<Rescue>| {
        try_way(Way { drop_idle: false, bounded, rescue }).or_else(|e| try_way(Way { drop_idle: true, bounded, rescue }).map_err(|_| e))
    };
    let either = |rescue: Option<Rescue>| attempt(false, rescue).or_else(|e| if inline.is_some() { attempt(true, rescue).map_err(|_| e) } else { Err(e) });
    let first = either(None);
    // source past Luau's own limits doesn't compile
    let past_limits = match &first {
        Ok((lifted, _)) => too_big(chunk, proto_id, lifted),
        Err(Error::Unsupported { what, .. }) => what == TOO_MANY_LOCALS,
        Err(_) => false,
    };
    let rescue = if first.is_err() { Rescue::Reuse } else { Rescue::Split };
    if past_limits { either(Some(rescue)).or(first) } else { first }
}

// how to bring a function back under Luau's limits
#[derive(Clone, Copy, PartialEq)]
enum Rescue {
    // too many locals: a register written again is its variable assigned again
    Reuse,
    // too many registers: deep expressions are split into locals
    Split,
}

const TOO_MANY_LOCALS: &str = "more than 200 locals in scope at once";
// (Luau has 255)
const MOST_REGISTERS: usize = 250;
// how many registers an expression may take before Rescue::Split splits it
const SPLIT_REGISTERS: usize = 40;

// about how many registers the compiler needs to work `e` out
fn registers(e: &Expr) -> usize {
    match e {
        Expr::Local(_) => 0,
        Expr::Unary(_, a) => 1 + registers(a),
        Expr::Binary(BinOp::And | BinOp::Or, a, b) => registers(a).max(registers(b)).max(1),
        Expr::Binary(_, a, b) | Expr::Index(a, b) => 1 + registers(a).max(match registers(b) {
            n @ 0..=1 => n,
            n => n + 1,
        }),
        Expr::IfElse(a, b, c) => registers(a).max(registers(b)).max(registers(c)).max(1),
        Expr::Call { func, args, .. } => 1 + args.iter().enumerate().map(|(i, a)| i + registers(a).max(1)).max().unwrap_or(0).max(registers(func)),
        Expr::MethodCall { object, args, .. } => 2 + args.iter().enumerate().map(|(i, a)| i + registers(a).max(1)).max().unwrap_or(0).max(registers(object)),
        Expr::Table(fields) => {
            1 + fields
                .iter()
                .enumerate()
                .map(|(i, f)| match f {
                    Field::Positional(v) => i % 16 + registers(v).max(1),
                    Field::Keyed(k, v) => registers(k).max(1 + registers(v)),
                })
                .max()
                .unwrap_or(0)
        }
        _ => 1,
    }
}

// the most registers `body` needs at once, its locals included
fn most_registers(body: &[Stmt], outer: usize) -> usize {
    let mut running = outer;
    let mut most = outer;
    for stmt in body {
        stmt_exprs(stmt, &mut |e| most = most.max(running + registers(e)));
        let held = match stmt {
            Stmt::NumericFor { .. } => 4,
            Stmt::GenericFor { vars, .. } => 3 + vars.len(),
            _ => 0,
        };
        for nested in stmt.bodies() {
            most = most.max(most_registers(nested, running + held));
        }
        running += declares(stmt).len();
    }
    most.max(running)
}

fn lift_with(chunk: &Chunk, proto_id: usize, inline: Option<&Ctx>, Way { drop_idle, bounded, rescue }: Way, folded: Option<&Lifted>) -> Result<Lifted, Error> {
    let proto = &chunk.protos[proto_id];
    let info = proto.types(chunk.types_version);
    let regs = proto
        .locals
        .iter()
        .map(|l| l.register as usize + 1)
        .chain(info.locals.iter().map(|&(_, r, _, _)| r as usize + 1))
        .max()
        .unwrap_or(0)
        .max(proto.max_stack as usize)
        .min(256);
    let mut locals_of = vec![Vec::new(); regs];
    let mut starts_at = Vec::new();
    let mut ends_at = Vec::new();
    for (index, l) in proto.locals.iter().enumerate() {
        locals_of[l.register as usize].push((l.start_pc, l.end_pc, index));
        starts_at.push((l.start_pc, l.register));
        ends_at.push((l.end_pc, l.start_pc, l.register));
    }
    let mut type_locals_of = vec![Vec::new(); regs];
    for &(tag, reg, start, end) in &info.locals {
        if let Some(list) = type_locals_of.get_mut(reg as usize) {
            list.push((tag, start, end));
        }
    }
    starts_at.sort_unstable();
    ends_at.sort_unstable();
    let mut lifter = Lifter {
        proto_id,
        proto,
        chunk,
        others: if chunk.want_lines { others(chunk, proto_id) } else { Vec::new() },
        if_at: At(0),
        slots: vec![Slot::Free; 256],
        slot_len: regs.clamp(1, 256),
        in_sight: Vec::new(),
        compound: Vec::new(),
        block_ends: Vec::new(),
        pending: Vec::new(),
        next_id: 0,
        emitted_id: 0,
        body: Vec::new(),
        popped: Vec::new(),
        names: Vec::new(),
        regs: Vec::new(),
        info,
        types: Vec::new(),
        by_value: Vec::new(),
        by_ref: Vec::new(),
        ever_by_ref: Vec::new(),
        fastcall: None,
        args_in_order: false,
        namecall_local: None,
        namecall: None,
        pc: 0,
        at: 0,
        live: Vec::new(),
        live_in: Vec::new(),
        effects: Vec::new(),
        insns: Vec::new(),
        jumps_back_to: Vec::new(),
        index_of: Vec::new(),
        joins: Vec::new(),
        loop_captures: Vec::new(),
        loops: Vec::new(),
        regions: 0,
        hoisted: Vec::new(),
        templates: Vec::new(),
        trace: std::env::var_os("SUNBERRY_TRACE").is_some(),
        inline,
        inlining_off: false,
        nested: 0,
        nested_budget: NESTED_BUDGET,
        known_only: false,
        first_found: folded.map(|l| &l.found[..]),
        closures: Vec::new(),
        found: Vec::new(),
        sandbox_from: 0,
        trying: Vec::new(),
        ret: None,
        made: Vec::new(),
        extra: Vec::new(),
        work: 0,
        work_limit: usize::MAX,
        too_big: None,
        allow_big: false,
        region_cap: usize::MAX,
        rescue,
        bounded,
        keep: folded.is_some(),
        kept: false,
        from: 0,
        bare: Vec::new(),
        with_else: Vec::new(),
        taking_arguments: false,
        exact: Vec::new(),
        declared: Vec::new(),
        region_form: None,
        lines_up_to: Vec::new(),
        assigned_at: usize::MAX,
        // (without line info it could as well be what it says)
        unrolled: if proto.lines.is_some() { unroll::runs(chunk, proto_id, chunk.ranges.get_or_init(|| unroll::ranges(chunk))).iter().map(|r| (r.from, r.to)).collect() } else { Vec::new() },
        jumps: Vec::new(),
        jumps_from: Vec::new(),
        jumps_back: Vec::new(),
        returns: Vec::new(),
        locals_of,
        type_locals_of,
        starts_at,
        ends_at,
    };
    let params = (0..proto.num_params)
        .map(|reg| {
            let local = lifter.new_local(reg, 0);
            lifter.declare_local(local);
            lifter.slots[reg as usize] = Slot::Local(local);
            local
        })
        .collect();

    let mut insns = proto.insns();
    let mut index_of = vec![usize::MAX; proto.code.len() + 1];
    for (i, insn) in insns.iter().enumerate() {
        index_of[insn.pc] = i;
    }
    // broken bytecode (a dump cut short, bits flipped) is refused here rather than trusted
    // further in: jumps that leave the function or land inside an instruction, upvalues the
    // function doesn't have
    for insn in &insns {
        let bad = if insn.target().is_some_and(|t| index_of.get(t).is_none_or(|&i| i == usize::MAX)) {
            Some("a jump out of the function or into an instruction")
        } else if matches!(insn.op, Op::GETUPVAL | Op::SETUPVAL) && insn.b >= proto.num_upvalues
            || insn.op == Op::CAPTURE && insn.a == 2 && insn.b >= proto.num_upvalues
        {
            Some("an upvalue the function doesn't have")
        } else {
            None
        };
        if let Some(what) = bad {
            return Err(Error::Unsupported { proto: proto_id, pc: insn.pc, what: what.into() });
        }
    }
    index_of[proto.code.len()] = insns.len();
    drop_junk(&mut insns, &index_of);
    thread_long_jumps(&mut insns, &index_of);
    // (nothing to drop: the retry would only fail the same way)
    if drop_idle && !drop_idle_code(&mut insns, &index_of) {
        return Err(Error::Unsupported { proto: proto_id, pc: 0, what: "no idle code".into() });
    }
    let liveness = liveness::analyze(&insns, &index_of);
    lifter.live = liveness.live_after;
    lifter.live_in = liveness.live_in;
    lifter.effects = liveness.effects;
    let mut jumps_back_to: Vec<(usize, Vec<usize>)> = Vec::new();
    for (b, i) in insns.iter().enumerate() {
        if matches!(i.op, Op::JUMPBACK | Op::JUMP | Op::JUMPX)
            && let Some(t) = i.target()
            && i.pc >= t
            && let Some(&h) = index_of.get(t)
            && h < insns.len()
        {
            match jumps_back_to.iter_mut().find(|(head, _)| *head == h) {
                Some((_, list)) => list.push(b),
                None => jumps_back_to.push((h, vec![b])),
            }
        }
    }
    lifter.jumps_back_to = jumps_back_to;
    lifter.jumps = insns.iter().enumerate().filter_map(|(k, i)| i.target().map(|t| (t, k))).collect();
    lifter.jumps.sort_unstable();
    lifter.jumps_from = (0..insns.len()).filter(|&k| insns[k].target().is_some()).collect();
    lifter.jumps_back = lifter.jumps_from.iter().copied().filter(|&k| insns[k].target().is_some_and(|t| t <= insns[k].pc)).collect();
    if let Some(lines) = &proto.lines {
        let mut most = 0;
        lifter.lines_up_to = insns.iter().map(|i| {
            most = most.max(lines.get(i.pc).copied().unwrap_or(0));
            most
        }).collect();
    }
    lifter.returns = (0..insns.len()).filter(|&k| insns[k].op == Op::RETURN).collect();
    lifter.insns = insns;
    if inline.is_some() {
        lifter.closures = lifter.insns.iter().enumerate().filter_map(|(k, i)| Some((k, closure_of(proto, i)?))).collect();
    }
    lifter.index_of = index_of;
    // (retries that multiply with each nested `if` can take minutes on junk the compiler never
    // writes; five times the most the cases and generated programs take is enough)
    lifter.work_limit = match folded {
        // (not worth much more than that again)
        Some(l) => l.work + 1000,
        None => (1_000_000 + 200 * lifter.insns.len()) / if chunk.retry { 8 } else { 1 },
    };
    lifter.block(0, lifter.insns.len(), &[proto.code.len()])?;
    lifter.flush()?;
    let beside = lifter.declared_together();
    lifter.kept |= !beside.is_empty();
    let by_value = (0..lifter.names.len()).filter(|&l| lifter.by_value.get(l) == Some(&true) && lifter.ever_by_ref.get(l) != Some(&true)).map(|l| l as u32).collect();
    let raw = if folded.is_some() { Vec::new() } else { lifter.body.clone() };
    let too_many = lifter.unsupported(TOO_MANY_LOCALS);
    let body = pin_constants(lifter.body, &lifter.ever_by_ref, chunk.has_powers());
    let body = limit_locals(body, proto.num_params as usize, &[]);
    // what scoping can't bring under the limit (locals that each outlive their block, in rewritten
    // code) would come out as source that doesn't compile
    if most_locals(&body, proto.num_params as usize) > 200 {
        return Err(too_many);
    }
    Ok(Lifted { function: Function { params, is_vararg: proto.is_vararg, body, names: lifter.names, regs: if chunk.retry { Vec::new() } else { lifter.regs }, types: lifter.types, upvalue_types: lifter.info.upvalues, beside, by_value }, raw, extra: lifter.extra, found: lifter.found, kept: lifter.kept, work: lifter.work, how: Way::default() })
}

// From O1 up, Luau folds a local that is never assigned and starts as a constant into every
// use, and folds what it can at compile time, where `x ^ 3` is pow() instead of the VM's
// x*x*x. A local the bytecode keeps in a register and reads wasn't folded, so the source
// assigned it somewhere (or was O0, where nothing folds). The output must not be more
// foldable than that: such a local is declared bare and then assigned.
// `anywhere`: whether the script has any `^` at all
fn pin_constants(body: Vec<Stmt>, by_ref: &[bool], anywhere: bool) -> Vec<Stmt> {
    // Folding only changes a result through `^` (pow() at compile time, POWK's x*x, sqrt
    // or x*x*x at runtime), so a local needs pinning only if it could fold to a number and
    // reaches a `^`, directly or through a closure that captures it.
    fn mark(body: &[Stmt], assigned: &mut [bool], powered: &mut [bool]) {
        for stmt in body {
            if let Stmt::Assign { targets, .. } = stmt {
                for target in targets {
                    if let Expr::Local(l) = target {
                        assigned[*l as usize] = true;
                    }
                }
            }
            stmt_exprs(stmt, &mut |e| powers(e, false, powered));
            for nested in stmt.bodies() {
                mark(nested, assigned, powered);
            }
        }
    }
    fn powers(e: &Expr, inside: bool, powered: &mut [bool]) {
        match e {
            Expr::Local(l) if inside => powered[*l as usize] = true,
            Expr::Binary(op, a, b) => {
                let inside = inside || *op == BinOp::Pow;
                powers(a, inside, powered);
                powers(b, inside, powered);
            }
            Expr::Unary(_, a) => powers(a, inside, powered),
            Expr::Index(a, b) => {
                powers(a, inside, powered);
                powers(b, inside, powered);
            }
            Expr::IfElse(a, b, c) => {
                powers(a, inside, powered);
                powers(b, inside, powered);
                powers(c, inside, powered);
            }
            Expr::Call { func, args, .. } => {
                powers(func, inside, powered);
                // a local function's body may use them in `^` once it is inlined again
                let inlinable = matches!(func.as_ref(), Expr::Local(_) | Expr::Upvalue(_));
                args.iter().for_each(|a| powers(a, inside || inlinable, powered));
            }
            Expr::MethodCall { object, args, .. } => {
                powers(object, inside, powered);
                args.iter().for_each(|a| powers(a, inside, powered));
            }
            Expr::Table(fields) => fields.iter().for_each(|f| match f {
                Field::Positional(v) => powers(v, inside, powered),
                Field::Keyed(k, v) => {
                    powers(k, inside, powered);
                    powers(v, inside, powered);
                }
            }),
            // a closure may do anything with what it captures
            Expr::Closure(c) => {
                for cap in &c.captures {
                    if let Capture::Local(l) = cap {
                        powered[*l as usize] = true;
                    }
                }
            }
            _ => {}
        }
    }
    let mut assigned = vec![false; by_ref.len()];
    let mut powered = vec![false; by_ref.len()];
    mark(&body, &mut assigned, &mut powered);
    let mut constant = vec![false; by_ref.len()];
    pin(body, &assigned, by_ref, &powered, anywhere, &mut constant)
}

// The libraries whose fields and functions Luau's compiler knows: the constants of `math`, calls it
// works out itself, and what a host can add for its vectors. Nothing else read from a global is
// ever a constant, so `local Door = workspace.Door` can stay as it is
const KNOWN_LIBRARIES: [&str; 5] = ["math", "bit32", "string", "vector", "Vector3"];
// and the global functions whose calls it works out
const KNOWN_FUNCTIONS: [&str; 2] = ["type", "typeof"];

// whether Luau's compiler may turn this into a constant, or its calls when it's a function
pub(crate) fn may_fold(expr: &Expr) -> bool {
    foldable_with(expr, &[])
}

// One of the compiler's known functions, by its name. That only folds once it's called, so with no
// `^` for the result to go into it's no different from any other function
fn is_function(e: &Expr) -> bool {
    match e {
        Expr::Global(_) => true,
        Expr::Index(t, k) => match (t.as_ref(), k.as_ref()) {
            (Expr::Global(t), Expr::String(k)) if t == b"math" => !["pi", "huge", "nan", "e", "phi", "sqrt2", "tau"].iter().any(|c| c.as_bytes() == k),
            (Expr::Global(t), Expr::String(k)) => t == b"bit32" || t == b"string" || k == b"new" || k == b"create",
            _ => false,
        },
        _ => false,
    }
}

// `foldable`, only for what the compiler knows, and counting locals that may fold too (a constant
// made of other constants folds)
fn foldable_with(expr: &Expr, constant: &[bool]) -> bool {
    let known = |e: &Expr, list: &[&str]| matches!(e, Expr::Global(name) if list.iter().any(|k| k.as_bytes() == name));
    match expr {
        Expr::Local(l) => constant.get(*l as usize).is_some_and(|c| *c),
        // (a library only matters for what's read from it, the same as a function)
        Expr::Global(_) => known(expr, &KNOWN_FUNCTIONS) || known(expr, &KNOWN_LIBRARIES),
        Expr::Unary(_, e) => foldable_with(e, constant),
        Expr::Binary(_, a, b) => foldable_with(a, constant) && foldable_with(b, constant),
        Expr::Index(t, k) => known(t, &KNOWN_LIBRARIES) && foldable_with(k, constant),
        Expr::Call { func, args, .. } => foldable_with(func, constant) && args.iter().all(|a| foldable_with(a, constant)),
        e => foldable(e),
    }
}

// every expression a statement holds directly (not inside nested statements)
pub(crate) fn stmt_exprs(stmt: &Stmt, f: &mut dyn FnMut(&Expr)) {
    match stmt {
        Stmt::Local { values, .. } | Stmt::Return(values) | Stmt::Class { values, .. } => values.iter().for_each(&mut *f),
        Stmt::Assign { targets, values } => targets.iter().chain(values).for_each(&mut *f),
        Stmt::Call(e) => f(e),
        Stmt::LocalFunction { closure, .. } => f(&Expr::Closure(Box::new(closure.clone()))),
        Stmt::If { cond, .. } | Stmt::While { cond, .. } | Stmt::Repeat { cond, .. } => f(cond),
        Stmt::NumericFor { from, to, step, .. } => {
            f(from);
            f(to);
            step.iter().for_each(&mut *f);
        }
        Stmt::GenericFor { values, .. } => values.iter().for_each(&mut *f),
        Stmt::Break | Stmt::Continue | Stmt::Do(_) => {}
    }
}

// could constant folding turn this into a number
fn may_be_number(e: &Expr) -> bool {
    match e {
        Expr::Number(_) | Expr::Vector(_) => true,
        Expr::Nil | Expr::Bool(_) | Expr::String(_) => false,
        Expr::Binary(BinOp::Concat | BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge, ..) => false,
        Expr::Binary(BinOp::And | BinOp::Or, a, b) => may_be_number(a) || may_be_number(b),
        Expr::Unary(UnOp::Not, _) => false,
        Expr::IfElse(_, a, b) => may_be_number(a) || may_be_number(b),
        _ => true,
    }
}

fn pin(body: Vec<Stmt>, assigned: &[bool], by_ref: &[bool], powered: &[bool], anywhere: bool, constant: &mut [bool]) -> Vec<Stmt> {
    let mut out = Vec::with_capacity(body.len());
    for stmt in body {
        match stmt {
            mut stmt @ (Stmt::If { .. } | Stmt::While { .. } | Stmt::Repeat { .. } | Stmt::NumericFor { .. } | Stmt::GenericFor { .. } | Stmt::Do(_)) => {
                for nested in stmt.bodies_mut() {
                    *nested = pin(std::mem::take(nested), assigned, by_ref, powered, anywhere, constant);
                }
                out.push(stmt);
            }
            Stmt::Local { locals, values }
                if locals.len() == 1
                    && values.len() == 1
                    && !assigned[locals[0] as usize]
                    && !by_ref[locals[0] as usize]
                    && foldable_with(&values[0], constant) =>
            {
                let local = locals[0];
                // a pinned local is a variable from then on: nothing folds through it
                if powered[local as usize] && may_be_number(&values[0]) && (anywhere || !is_function(&values[0])) {
                    out.push(Stmt::Local { locals, values: Vec::new().into() });
                    out.push(Stmt::Assign { targets: vec![Expr::Local(local)], values });
                } else {
                    constant[local as usize] = true;
                    out.push(Stmt::Local { locals, values });
                }
            }
            stmt => out.push(stmt),
        }
    }
    out
}

// Luau's long jumps: a conditional jump that can't reach its target (32767 instructions away at
// most) goes to a JUMPX the compiler put next to it instead, behind a JUMP over it, and the JUMPX
// goes the rest of the way. A jump landing on a JUMPX goes where that goes; then a JUMPX nothing
// reaches any more, and the JUMP over it, are nothing. (Only through a JUMPX: the compiler writes
// one for nothing else, so this never touches other code)
fn thread_long_jumps(insns: &mut [Insn], index_of: &[usize]) {
    if !insns.iter().any(|i| i.op == Op::JUMPX) {
        return;
    }
    let n = insns.len();
    let at = |pc: usize| index_of.get(pc).copied().filter(|&i| i < n);
    for k in 0..insns.len() {
        let threadable = matches!(
            insns[k].op,
            Op::JUMP | Op::JUMPBACK | Op::JUMPIF | Op::JUMPIFNOT | Op::JUMPIFEQ | Op::JUMPIFLE | Op::JUMPIFLT | Op::JUMPIFNOTEQ | Op::JUMPIFNOTLE | Op::JUMPIFNOTLT | Op::JUMPXEQKNIL | Op::JUMPXEQKB | Op::JUMPXEQKN | Op::JUMPXEQKS
        );
        let Some(mut target) = insns[k].target().filter(|_| threadable) else { continue };
        let mut moved = false;
        for _ in 0..4 {
            match at(target).map(|j| insns[j]) {
                Some(j) if j.op == Op::JUMPX && j.target().is_some_and(|t| t != target) => {
                    target = j.target().unwrap();
                    moved = true;
                }
                _ => break,
            }
        }
        if moved {
            insns[k].jump = target;
        }
    }
    let mut reached = vec![false; insns.len()];
    for i in insns.iter() {
        if let Some(j) = i.target().and_then(at) {
            reached[j] = true;
        }
    }
    for k in 0..insns.len().saturating_sub(1) {
        if insns[k].op == Op::JUMP && insns[k + 1].op == Op::JUMPX && !reached[k + 1] && insns[k].target().and_then(at) == Some(k + 2) {
            insns[k].op = Op::NOP;
            insns[k + 1].op = Op::NOP;
        }
    }
}

// Luau allows 200 locals in scope at once. The source kept that by scoping them in blocks,
// which only show in the bytecode as registers being reused; a block declaring many locals
// is cut where everything declared since the last cut is never mentioned again (closures
// mention what they capture), and each run goes in `do ... end`.
const LOCALS_BEFORE_SCOPING: usize = 150;

// `outer`: locals already in scope from the enclosing blocks (registers are per function);
// `after`: locals read past the block's end while still in its scope (a repeat's `until`)
fn limit_locals(body: Vec<Stmt>, outer: usize, after: &[u32]) -> Vec<Stmt> {
    let declared = body.iter().map(|s| declares(s).len()).sum::<usize>();
    let mut body = if outer + declared <= LOCALS_BEFORE_SCOPING { body } else { scope_runs(body, after) };
    let mut running = outer;
    for stmt in &mut body {
        // a for loop's own registers: three hidden ones and its variables
        let held = match stmt {
            Stmt::NumericFor { .. } => 4,
            Stmt::GenericFor { vars, .. } => 3 + vars.len(),
            _ => 0,
        };
        let mut until = Vec::new();
        if let Stmt::Repeat { cond, .. } = stmt {
            expr_refs(cond, &mut until);
        }
        for nested in stmt.bodies_mut() {
            *nested = limit_locals(std::mem::take(nested), running + held, &until);
        }
        running += declares(stmt).len();
    }
    body
}

// the most locals in scope at once in `body`, counting a for loop's own registers the way
// limit_locals does
pub(crate) fn most_locals(body: &[Stmt], outer: usize) -> usize {
    let mut running = outer;
    let mut most = outer;
    for stmt in body {
        let held = match stmt {
            Stmt::NumericFor { .. } => 4,
            Stmt::GenericFor { vars, .. } => 3 + vars.len(),
            _ => 0,
        };
        for nested in stmt.bodies() {
            most = most.max(most_locals(nested, running + held));
        }
        running += declares(stmt).len();
        most = most.max(running);
    }
    most
}

// wraps runs of statements whose locals are done with by the run's end in `do ... end`
fn scope_runs(body: Vec<Stmt>, after: &[u32]) -> Vec<Stmt> {
    // the last statement mentioning each local
    let mut last = HashMap::default();
    for (i, stmt) in body.iter().enumerate() {
        let mut refs = Vec::new();
        stmt_refs(stmt, &mut refs);
        for l in refs {
            last.insert(l, i);
        }
    }
    // how far each statement's own locals reach (what's read after the block reaches its end)
    let n = body.len();
    for &l in after {
        last.insert(l, n.saturating_sub(1));
    }
    let reach = body
        .iter()
        .enumerate()
        .map(|(i, s)| declares(s).iter().map(|l| last.get(l).copied().unwrap_or(i)).max().unwrap_or(i))
        .collect::<Vec<_>>();
    let mut items = body.into_iter().map(Some).collect::<Vec<_>>();
    let mut out = Vec::new();
    let mut i = 0;
    while i < n {
        // the shortest run from here that everything declared in it is done with by its end;
        // locals living to the end of the block stay outside
        // a later `local` in the run that outlives it doesn't stretch it: its declaration moves
        // in front of the `do` and the statement becomes an assignment
        let mut end = reach[i];
        let mut k = i + 1;
        while k <= end {
            if !matches!(items[k], Some(Stmt::Local { .. })) {
                end = end.max(reach[k]);
            }
            k += 1;
        }
        let declaring = !declares(items[i].as_ref().unwrap()).is_empty();
        if declaring && end + 1 < n {
            let mut run = Vec::new();
            for k in i..=end {
                match items[k].take().unwrap() {
                    Stmt::Local { locals, values } if k > i && reach[k] > end => {
                        out.push(Stmt::Local { locals: locals.clone(), values: Vec::new().into() });
                        if !values.is_empty() {
                            run.push(Stmt::Assign { targets: locals.into_iter().map(Expr::Local).collect(), values });
                        }
                    }
                    stmt => run.push(stmt),
                }
            }
            out.push(Stmt::Do(run));
            i = end + 1;
        } else {
            out.push(items[i].take().unwrap());
            i += 1;
        }
    }
    out
}

fn declares(stmt: &Stmt) -> Vec<u32> {
    match stmt {
        Stmt::Local { locals, .. } => locals.clone(),
        Stmt::LocalFunction { local, .. } | Stmt::Class { local, .. } => vec![*local],
        _ => Vec::new(),
    }
}

pub(crate) fn stmt_refs(stmt: &Stmt, out: &mut Vec<u32>) {
    match stmt {
        Stmt::Local { values, .. } | Stmt::Return(values) | Stmt::Class { values, .. } => values.iter().for_each(|v| expr_refs(v, out)),
        Stmt::LocalFunction { local, closure } => {
            out.push(*local);
            closure_refs(closure, out);
        }
        Stmt::Assign { targets, values } => targets.iter().chain(values).for_each(|v| expr_refs(v, out)),
        Stmt::Call(e) | Stmt::If { cond: e, .. } | Stmt::While { cond: e, .. } | Stmt::Repeat { cond: e, .. } => expr_refs(e, out),
        Stmt::NumericFor { from, to, step, .. } => [Some(from), Some(to), step.as_ref()].into_iter().flatten().for_each(|v| expr_refs(v, out)),
        Stmt::GenericFor { values, .. } => values.iter().for_each(|v| expr_refs(v, out)),
        Stmt::Break | Stmt::Continue | Stmt::Do(_) => {}
    }
    for nested in stmt.bodies() {
        for s in nested {
            stmt_refs(s, out);
        }
    }
}

fn closure_refs(closure: &Closure, out: &mut Vec<u32>) {
    for capture in &closure.captures {
        if let Capture::Local(l) = capture {
            out.push(*l);
        }
    }
}

pub(crate) fn expr_refs(e: &Expr, out: &mut Vec<u32>) {
    match e {
        Expr::Local(l) => out.push(*l),
        Expr::Closure(c) => closure_refs(c, out),
        Expr::Index(a, b) | Expr::Binary(_, a, b) => {
            expr_refs(a, out);
            expr_refs(b, out);
        }
        Expr::Unary(_, a) => expr_refs(a, out),
        Expr::IfElse(a, b, c) => {
            expr_refs(a, out);
            expr_refs(b, out);
            expr_refs(c, out);
        }
        Expr::Call { func, args, .. } => {
            expr_refs(func, out);
            args.iter().for_each(|a| expr_refs(a, out));
        }
        Expr::MethodCall { object, args, .. } => {
            expr_refs(object, out);
            args.iter().for_each(|a| expr_refs(a, out));
        }
        Expr::Table(fields) => fields.iter().for_each(|f| match f {
            Field::Positional(v) => expr_refs(v, out),
            Field::Keyed(k, v) => {
                expr_refs(k, out);
                expr_refs(v, out);
            }
        }),
        _ => {}
    }
}

// what Luau's constant folding might turn into a constant (an overestimate is only uglier):
// literals, operators on them, and library members and builtin calls of them
// evaluating it can't call a closure of the program's: no call, no table index. A global read
// could only do it through a metatable on the environment that calls back into this very
// closure, which is ignored here (unlike `inert`, where evaluating a global twice matters)
fn calls_nothing(expr: &Expr) -> bool {
    matches!(
        expr,
        Expr::Nil | Expr::Bool(_) | Expr::Number(_) | Expr::String(_) | Expr::Vector(_) | Expr::Local(_) | Expr::Upvalue(_) | Expr::Global(_) | Expr::Closure(_)
    )
}

pub(crate) fn foldable(expr: &Expr) -> bool {
    match expr {
        Expr::Nil | Expr::Bool(_) | Expr::Number(_) | Expr::String(_) | Expr::Vector(_) | Expr::Global(_) => true,
        Expr::Unary(_, e) => foldable(e),
        Expr::Binary(_, a, b) => foldable(a) && foldable(b),
        Expr::Index(t, k) => matches!(t.as_ref(), Expr::Global(_)) && foldable(k),
        Expr::Call { func, args, .. } => foldable(func) && args.iter().all(foldable),
        _ => false,
    }
}

// the ones of a sorted list from one on, up to another
#[inline(always)]
fn between(sorted: &[usize], from: usize, to: usize) -> &[usize] {
    let start = sorted.partition_point(|&k| k < from);
    &sorted[start..start.max(sorted.partition_point(|&k| k < to))]
}

impl Lifter<'_> {
    fn unsupported(&self, what: impl Into<String>) -> Error {
        Error::Unsupported { proto: self.proto_id, pc: self.pc, what: what.into() }
    }

    fn new_local(&mut self, reg: u8, pc: usize) -> u32 {
        let name = self
            .locals_of
            .get(reg as usize)
            .and_then(|list| list.iter().filter(|&&(start, end, _)| start <= pc + 1 && pc < end.max(start + 1)).max_by_key(|&&(start, _, _)| start))
            .map(|&(_, _, index)| self.proto.locals[index].name.clone());
        self.names.push(name);
        self.regs.push((reg, Put::Computed));
        // (the stretch starts where the register is set aside, before the value is worked out)
        let tag = match self.info.params.get(self.types.len()) {
            Some(&t) if pc == 0 && reg as usize == self.types.len() => t,
            _ if self.chunk.retry => types::ANY,
            _ => self.type_locals_of.get(reg as usize).and_then(|list| list.iter().filter(|&&(_, start, end)| start <= pc && pc < end).max_by_key(|l| l.1)).map_or(types::ANY, |l| l.0),
        };
        self.types.push(tag);
        self.by_value.push(false);
        self.by_ref.push(false);
        self.ever_by_ref.push(false);
        self.compound.push(false);
        (self.names.len() - 1) as u32
    }

    // `local` is declared in the innermost open block from here on
    fn declare_local(&mut self, local: u32) {
        self.in_sight.push((self.regs[local as usize].0, local));
    }

    fn in_scope(&self, local: u32) -> bool {
        self.in_sight.iter().any(|d| d.1 == local)
    }

    // the last local declared for a register that's still in scope
    fn scoped_at(&self, reg: u8) -> Option<u32> {
        self.in_sight.iter().rev().find(|d| d.0 == reg).map(|d| d.1)
    }

    // the source line of insns[k], when the bytecode has line info
    fn line_at(&self, k: usize) -> Option<u32> {
        self.proto.lines.as_ref()?.get(self.insns.get(k)?.pc).copied()
    }

    // Whether the current block has another write to `reg` after this instruction, or a
    // closure instruction taking it. A constant here means a new variable whose later write
    // makes it change, rather than an assignment to the one already in the register.
    fn written_later(&self, reg: u8) -> bool {
        let end = self.block_ends.last().copied().unwrap_or(self.insns.len());
        (self.at + 1..end.min(self.insns.len())).any(|k| {
            let i = &self.insns[k];
            liveness::writes(i).has(reg) || i.op == Op::CAPTURE && i.a != 2 && i.b == reg
        })
    }

    // debug info (level 2) says exactly where locals live: a local starting here means what
    // its register holds is declared now, and one ending frees its register
    fn scope_changes(&mut self) -> Result<(), Error> {
        if self.starts_at.is_empty() && self.ends_at.is_empty() {
            return Ok(());
        }
        let pc = self.pc;
        let first = self.starts_at.partition_point(|l| l.0 < pc);
        let starting = self.starts_at[first..]
            .iter()
            .take_while(|l| l.0 == pc)
            .filter_map(|&(_, reg)| match self.slots[reg as usize] {
                Slot::Pending(id) => Some((self.index_of(id), reg)),
                _ => None,
            })
            .max();
        if let Some((index, reg)) = starting {
            // an inlined call's parameters are declared where its body starts: if it turns back
            // into a call, they're its arguments, not locals
            let candidate = self.inline.is_some_and(|c| c.callees[self.proto_id].contains_key(&self.at)) && !self.inlining_off;
            if !candidate {
                self.flush_keeping(index + 1, &[reg])?;
            }
        }
        // `local b = a` can share a's register when neither is assigned again (an alias),
        // so a local ending only frees its register if no other one still holds it
        let first = self.ends_at.partition_point(|l| l.0 < pc);
        for k in first..self.ends_at.len() {
            let (end, start, reg) = self.ends_at[k];
            if end != pc {
                break;
            }
            let still_held = self.named_at(reg, pc);
            // the value can outlive the name: Luau 0.746+ leaves an inlined call's result in its
            // parameter's register (`a, b = f(b), f(a)` keeps the first result there while the
            // second call runs), so a register read again later stays taken
            let read_later = self.live_in.get(self.at).is_some_and(|live| live.has(reg));
            // (nor one a branch or loop joins: that's the variable from before it, which the
            // name ending here only shared the register with)
            let joined = self.joins.iter().any(|j| j.regs.contains(&reg));
            if start < pc && !still_held && !read_later && !joined && matches!(self.slots[reg as usize], Slot::Local(_)) {
                self.slots[reg as usize] = Slot::Free;
            }
        }
        Ok(())
    }

    // does the debug info have a local in `reg` at `pc`
    fn named_at(&self, reg: u8, pc: usize) -> bool {
        self.locals_of.get(reg as usize).is_some_and(|list| list.iter().any(|&(start, end, _)| start <= pc && pc < end))
    }

    // an instruction that is a statement whatever surrounds it: a call whose results nobody
    // takes, a global or upvalue store. Not in a copy of an inlined function, which may turn
    // back into a call that's a value
    fn statement_at(&self, i: usize) -> bool {
        let insn = &self.insns[i];
        (matches!(insn.op, Op::CALL) && insn.c == 1 || matches!(insn.op, Op::SETGLOBAL | Op::SETUPVAL))
            && !(self.inline.is_some_and(|c| c.run_at(self.proto_id, i).is_some()) && !self.inlining_off)
    }

    fn starts_local(&self, reg: u8) -> bool {
        let pc = self.pc;
        // Luau 0.746+ can put an inlined call's argument straight into the variable its result
        // is assigned to: the callee's parameter starts there while the variable goes on, and
        // the write is an assignment to the variable
        let continues = self.locals_of.get(reg as usize).is_some_and(|list| list.iter().any(|&(start, end, _)| start <= pc && pc + 1 < end));
        let inlined_next = self.inline.is_some_and(|c| c.run_at(self.proto_id, self.at + 1).is_some()) && !self.inlining_off;
        self.locals_of.get(reg as usize).is_some_and(|list| list.iter().any(|&(start, _, _)| start == pc + 1)) && !(continues && inlined_next)
    }

    // Whether a write to `reg` is an assignment to the local it holds. In straight-line code
    // a new local is always equivalent unless a closure captured the old one by reference
    // and would see the assignment; debug info says which one the source had.
    fn assigns(&self, reg: u8) -> Option<u32> {
        let Slot::Local(l) = self.slots[reg as usize] else { return None };
        // read after the branch it's in joins: the variable from before the `if`
        if self.joins.iter().any(|j| j.regs.contains(&reg)) {
            return Some(l);
        }
        if self.by_value[l as usize] || self.starts_local(reg) {
            return None;
        }
        if !self.by_ref[l as usize] && self.loop_captures.iter().any(|v| v.contains(&reg)) {
            return None;
        }
        // a local a closure captured by reference, since closed: the closure keeps its own copy,
        // so the source can't assign this variable again (the closure would see it), whatever
        // the debug info says
        if self.ever_by_ref[l as usize] && !self.by_ref[l as usize] {
            return None;
        }
        let continues = self.named_at(reg, self.pc) || self.bare.contains(&l);
        (self.by_ref[l as usize] || continues || self.rescue == Some(Rescue::Reuse)).then_some(l)
    }

    // Whether a write of `expr` to `reg` is certainly an assignment to the variable already in
    // it, when `assigns` couldn't say from debug names or joins. The variable has to be declared
    // in a block that is still open, and it must be the one the register holds.
    fn certain_assignment(&self, reg: u8, expr: &Expr) -> Option<u32> {
        if self.nested > 0 || self.regions > 0 || self.chunk.laid_out || !self.proto.locals.is_empty() || self.rescue == Some(Rescue::Reuse) {
            return None;
        }
        // (the slot may have been released by a try that gave it up, so go by the scopes)
        let l = self.scoped_at(reg)?;
        if let Slot::Local(slot) = self.slots[reg as usize]
            && slot != l
            && self.in_scope(slot)
        {
            return None;
        }
        // (this only writes assignments nothing reads afterwards: a value read later is
        // either another variable's to come or an expression's operand)
        if self.live.get(self.at).is_some_and(|live| live.has(reg)) {
            return None;
        }
        // (the same reasons `assigns` gives for a new local)
        if self.by_value[l as usize]
            || self.starts_local(reg)
            || !self.by_ref[l as usize] && self.loop_captures.iter().any(|v| v.contains(&reg))
            || self.ever_by_ref[l as usize] && !self.by_ref[l as usize]
            || self.compound.get(l as usize) == Some(&true)
        {
            return None;
        }
        let insn = self.insns.get(self.at)?;
        // (without line info a run of declarations can look the same)
        let line = self.line_at(self.at)?;
        let writes = |k: usize| liveness::writes(&self.insns[k]).iter().next().is_some();
        // A constant loaded straight into the variable's register. A new variable whose
        // value is only ever a constant is left out by the compiler, so this can't be one;
        // and one that changes later is written again in this block. A write right beside it
        // on the same line is another variable of one declaration (`local a, b = 1, 2`).
        if pure_constant(expr) {
            let beside = [self.at.checked_sub(1), Some(self.at + 1)].into_iter().flatten().any(|k| k < self.insns.len() && self.line_at(k) == Some(line) && writes(k));
            return (!beside && liveness::writes(insn).has(reg) && !self.written_later(reg)).then_some(l);
        }
        // A MOVE into the variable's register from a temporary above it. A new variable is
        // worked out directly in its own register (or copied from an existing local, which
        // holds a local, not a temporary): only assigning to the variable already there
        // works the value out above it and copies it down. A write to another register right
        // after it on the same line is another variable of one declaration.
        if insn.op == Op::MOVE && insn.a == reg && insn.b > reg && !matches!(expr, Expr::Local(_)) && self.slots.get(insn.b as usize) == Some(&Slot::Free) {
            let later = self.at + 1 < self.insns.len() && self.line_at(self.at + 1) == Some(line) && writes(self.at + 1);
            return (!later && !self.written_later(reg)).then_some(l);
        }
        None
    }

    // A register written on the way to a join is one variable around it, declared before: the
    // local it holds where that can be assigned, else a new one. When the register is read
    // before it's written again, the new one starts as what it holds (only rewritten code gets
    // there: the compiler never reuses a captured local's register while it's still read)
    fn join_variable(&mut self, r: u8, live: bool, old_live: bool) -> Result<(), Error> {
        // (a value list, or one older that flushing would take along, can't become a local)
        if live
            && let Slot::Pending(id) = self.slots[r as usize]
            && self.pending[..=self.index_of(id)].iter().all(|p| p.span == Span::One)
        {
            let index = self.index_of(id);
            self.flush_oldest(index + 1)?;
        }
        // (a copy being matched is lifted on its own: a dead local from before it doesn't take
        // the writes inside it, so a new variable is declared as the callee's body declares one)
        if let Slot::Local(l) = self.slots[r as usize] {
            let keep = if self.nested == 0 {
                !self.by_value[l as usize]
            } else {
                self.by_ref[l as usize]
                    || (!self.by_value[l as usize]
                        && (l as usize >= self.sandbox_from
                            || l < self.proto.num_params as u32
                            || self.named_at(r, self.pc)
                            || old_live))
            };
            if keep {
                return Ok(());
            }
        }
        let current = match self.slots[r as usize] {
            Slot::Local(l) if live => Some(Expr::Local(l)),
            // (a variable without its value would be wrong without a word)
            Slot::Free if live => return Err(self.unsupported(format!("R{r} is read on a way that never set it"))),
            _ => None,
        };
        let local = self.new_local(r, self.pc);
        self.declare_local(local);
        self.body.push(Stmt::Local { locals: vec![local], values: current.into_iter().collect() });
        self.slots[r as usize] = Slot::Local(local);
        Ok(())
    }

    // a register about to take a new value: a pending value still in it is never read, but
    // still has to be evaluated, so it becomes a local (with everything older) first
    fn clear(&mut self, reg: u8) -> Result<(), Error> {
        if let Slot::Pending(id) = self.slots[reg as usize] {
            let index = self.index_of(id);
            // a constant nobody reads has nothing to evaluate
            if self.pending[index].span == Span::One
                && matches!(&self.pending[index].value, Value::Expr(e) if pure_constant(e))
            {
                // (it's what a variable was declared with, before this)
                if self.may_be_bare(&self.pending[index].value) && self.nested == 0 && self.regions == 0 && !self.chunk.laid_out && self.proto.locals.is_empty() && self.pending[..index].iter().all(|p| p.span == Span::One) && self.is_next_for_variable(reg, self.at) {
                    self.kept = true;
                    if self.keep {
                        self.flush_keeping(index + 1, &[reg])?;
                        if let Slot::Local(l) = self.slots[reg as usize] {
                            self.bare.push(l);
                        }
                        return Ok(());
                    }
                }
                self.pending.remove(index);
                self.slots[reg as usize] = Slot::Free;
                return Ok(());
            }
            self.flush_keeping(index + 1, &[reg])?;
        }
        self.release(reg);
        Ok(())
    }

    // a register about to take a new value: free unless the write assigns a local
    fn release(&mut self, reg: u8) {
        if let Slot::Local(_) = self.slots[reg as usize]
            && self.assigns(reg).is_none()
        {
            self.slots[reg as usize] = Slot::Free;
        }
    }

    // the locals from `from` up go out of scope: no closure shares them any more
    fn close_upvalues(&mut self, from: u8) {
        for slot in &self.slots[from as usize..] {
            if let Slot::Local(l) = *slot {
                self.by_ref[l as usize] = false;
            }
        }
    }

    fn push(&mut self, reg: u8, span: Span, value: Value) -> Result<(), Error> {
        let width = match span {
            Span::One => 1,
            Span::Many(n) => n as usize,
            Span::All => 1,
        };
        for r in reg as usize..reg as usize + width {
            self.clear(r as u8)?;
            if self.slots[r] != Slot::Free {
                return Err(self.unsupported(format!("R{r} is still in use")));
            }
        }
        let id = self.next_id;
        self.next_id += 1;
        for r in reg as usize..reg as usize + width {
            self.slots[r] = Slot::Pending(id);
        }
        if let Value::Method(..) = value {
            self.slots[reg as usize + 1] = Slot::Pending(id);
        }
        let put = match self.insns.get(self.at).map(|i| i.op) {
            Some(Op::CALL | Op::CALLFB) => Put::Called,
            Some(Op::MOVE) => Put::Copied,
            _ => Put::Computed,
        };
        self.pending.push(Pending { id, reg, span, value, put, from: self.from.min(self.at), to: self.at, complete: usize::MAX });
        Ok(())
    }

    #[inline(always)]
    fn index_of(&self, id: u64) -> usize {
        self.pending.iter().position(|p| p.id == id).expect("slots only name live pending values")
    }

    // every pending value becomes a local, oldest first
    #[track_caller]
    fn flush(&mut self) -> Result<(), Error> {
        self.flush_oldest(self.pending.len())
    }

    // the `count` oldest pending values become locals; evaluating old values earlier never
    // reorders anything, so whatever stays pending can still fold later
    #[track_caller]
    fn flush_oldest(&mut self, count: usize) -> Result<(), Error> {
        self.flush_keeping(count, &[])
    }

    // before a statement: a table under construction that only holds constants can still
    // wait, as nothing can reach it yet and the statement can't change a constant
    // (a nil or NaN key is an error where the table is made: that one can't wait)
    #[track_caller]
    fn flush_for_statement(&mut self) -> Result<(), Error> {
        let constant = |f: &Field| {
            let c = |e: &Expr| matches!(e, Expr::Nil | Expr::Bool(_) | Expr::Number(_) | Expr::String(_) | Expr::Vector(_));
            match f {
                Field::Positional(v) => c(v),
                Field::Keyed(k, v) => safe_key(k) && c(v),
            }
        };
        let keep = self
            .pending
            .iter()
            .filter(|p| matches!(&p.value, Value::Table(fields, ..) if fields.iter().all(constant)))
            .filter(|p| !self.keep || !self.is_complete(p))
            .map(|p| p.id)
            .collect::<Vec<_>>();
        self.kept |= self.pending.iter().any(|p| keep.contains(&p.id) && self.is_complete(p));
        self.flush_except(self.pending.len(), &keep)
    }

    // Making a table has no effects of its own (given keys it can't fail on, see `safe_key`),
    // so when values have to become locals only to keep their order, a table under
    // construction whose fields so far are pure can wait and stay a constructor (unless it
    // is one of `reading`, the registers being read now).
    #[track_caller]
    fn flush_keeping(&mut self, count: usize, reading: &[u8]) -> Result<(), Error> {
        let keep = if reading.is_empty() {
            Vec::new()
        } else {
            self.pending[..count]
                .iter()
                .filter(|p| !reading.contains(&p.reg))
                .filter(|p| matches!(&p.value, Value::Table(fields, ..) if fields.iter().all(|f| self.pure_field(f))))
                .filter(|p| !self.keep || !self.is_complete(p))
                .map(|p| p.id)
                .collect()
        };
        self.kept |= self.pending.iter().any(|p| keep.contains(&p.id) && self.is_complete(p));
        self.flush_except(count, &keep)
    }

    #[track_caller]
    fn flush_except(&mut self, count: usize, keep: &[u64]) -> Result<(), Error> {
        if self.trace && count > keep.len() {
            eprintln!("       flush {count} keeping {} from line {}", keep.len(), std::panic::Location::caller().line());
        }
        let rest = self.pending.split_off(count);
        let mut kept = Vec::new();
        for pending in std::mem::replace(&mut self.pending, rest) {
            if keep.contains(&pending.id) {
                kept.push(pending);
                continue;
            }
            let width = match pending.span {
                Span::One => 1,
                Span::Many(n) => n,
                Span::All => return Err(self.unsupported("a value list can't become a local")),
            };
            let value = match pending.value {
                Value::Expr(e) => e.into_inner(),
                Value::Table(fields, ..) => table(Rc::unwrap_or_clone(fields)),
                // the object becomes a local; CALL still knows the method from `namecall`
                Value::Method(object, _) => {
                    self.slots[pending.reg as usize + 1] = Slot::Free;
                    object.into_inner()
                }
            };
            let locals = (0..width)
                .map(|i| {
                    let reg = pending.reg + i;
                    let local = self.new_local(reg, self.pc);
                    self.declare_local(local);
                    self.regs[local as usize].1 = pending.put;
                    self.slots[reg as usize] = Slot::Local(local);
                    local
                })
                .collect::<Vec<_>>();
            // (a variable nothing reads before its next value)
            if self.keep
                && self.nested == 0
                && let [local] = locals[..]
                && self.may_be_bare(&Value::Expr(value.clone().into()))
                && !self.live_in.get(self.at).is_some_and(|live| live.has(pending.reg))
                && self.is_next_for_variable(pending.reg, self.at)
            {
                self.bare.push(local);
            }
            if let (Expr::Closure(c), [local]) = (&value, &locals[..]) {
                self.made.push((c.proto, *local, c.captures.clone()));
            } else if let [local] = locals[..] {
                self.declared.push((local, pending.reg, pending.from, pending.to));
            }
            let mut values = Values::from(vec![value]);
            values.at = self.line(pending.from, pending.to);
            self.body.push(Stmt::Local { locals, values });
        }
        if !kept.is_empty() {
            kept.append(&mut self.pending);
            self.pending = kept;
        }
        Ok(())
    }

    // The metadata of flushing pending values into locals, without materializing them into
    // statements. A sandbox restores its caller's snapshot after every candidate, so the
    // flushed statements it would put in the outer body are thrown away; skipping their
    // owned expressions avoids copying a long pending expression or a large table that a
    // snapshot still shares.
    #[track_caller]
    fn flush_names(&mut self) -> Result<(), Error> {
        if self.trace && !self.pending.is_empty() {
            eprintln!("       flush names {}", self.pending.len());
        }
        for pending in std::mem::take(&mut self.pending) {
            let width = match pending.span {
                Span::One => 1,
                Span::Many(n) => n,
                Span::All => return Err(self.unsupported("a value list can't become a local")),
            };
            if matches!(pending.value, Value::Method(..)) {
                self.slots[pending.reg as usize + 1] = Slot::Free;
            }
            let maybe = match &pending.value {
                Value::Expr(e) => self.may_be_bare(&Value::Expr(e.clone())),
                Value::Method(object, _) => self.may_be_bare(&Value::Expr(object.clone())),
                Value::Table(..) => false,
            };
            let closure = match &pending.value {
                Value::Expr(e) => match &**e {
                    Expr::Closure(c) => Some((c.proto, c.captures.clone())),
                    _ => None,
                },
                Value::Method(object, _) => match &**object {
                    Expr::Closure(c) => Some((c.proto, c.captures.clone())),
                    _ => None,
                },
                Value::Table(..) => None,
            };
            let locals = (0..width)
                .map(|i| {
                    let reg = pending.reg + i;
                    let local = self.new_local(reg, self.pc);
                    self.regs[local as usize].1 = pending.put;
                    self.slots[reg as usize] = Slot::Local(local);
                    local
                })
                .collect::<Vec<_>>();
            if self.keep
                && self.nested == 0
                && let [local] = locals[..]
                && maybe
                && !self.live_in.get(self.at).is_some_and(|live| live.has(pending.reg))
                && self.is_next_for_variable(pending.reg, self.at)
            {
                self.bare.push(local);
            }
            if let (Some((proto, captures)), [local]) = (closure, &locals[..]) {
                self.made.push((proto, *local, captures));
            } else if let [local] = locals[..] {
                self.declared.push((local, pending.reg, pending.from, pending.to));
            }
        }
        Ok(())
    }

    // The locals declared in one statement with the one before them. All its registers are set
    // aside before the first value is worked out, which then has to work above them; where no
    // value takes any, they're on one line
    fn declared_together(&self) -> Vec<u32> {
        if self.chunk.laid_out || !self.proto.locals.is_empty() {
            return Vec::new();
        }
        let line = |k: usize| self.insns.get(k).and_then(|i| self.proto.lines.as_ref()?.get(i.pc)).copied();
        let on = |from: usize, to: usize| line(from).filter(|l| (from..=to).all(|k| line(k) == Some(*l)));
        // (a try that was taken back leaves its own behind, and its numbers are given again)
        let mut all = self.declared.iter().rev().fold(Vec::<(u32, u8, usize, usize)>::new(), |mut seen, d| {
            if !seen.iter().rev().take(64).any(|s| s.0 == d.0) {
                seen.push(*d);
            }
            seen
        });
        all.retain(|d| (d.0 as usize) < self.regs.len() && self.regs[d.0 as usize].0 == d.1 && d.2 <= d.3);
        all.sort_unstable_by_key(|d| (d.2, d.3));
        let mut out = Vec::new();
        // (what comes after the statement is on another line, unless it's a script on one line)
        let mut from = 0;
        while from < all.len() {
            let mut to = from;
            while let Some(next) = all.get(to + 1)
                && next.1 == all[to].1 + 1
                && next.2 > all[to].3
                && self.insns[all[to].3 + 1..next.2].iter().all(|i| matches!(i.op, Op::FASTCALL | Op::FASTCALL1 | Op::FASTCALL2 | Op::FASTCALL2K | Op::FASTCALL3))
            {
                to += 1;
            }
            let run = &all[from..=to];
            for (k, pair) in run.windows(2).enumerate() {
                let (a, b) = (pair[0], pair[1]);
                let above = (a.2..=a.3).flat_map(|k| self.effects[k].1.iter().find(|&w| w > a.1)).min();
                let together = match above {
                    Some(w) => w > b.1,
                    None => {
                        let (first, last) = (a.2, b.3);
                        on(first, last).is_some_and(|l| {
                            let before = first.checked_sub(1).and_then(line).is_some_and(|x| x == l) && !(k > 0 && out.contains(&a.0));
                            let after = line(last + 1) == Some(l) && !run.get(k + 2).is_some_and(|c| on(c.2, c.3) == Some(l));
                            !before && !after
                        })
                    }
                };
                if together {
                    out.push(b.0);
                }
            }
            from = to + 1;
        }
        out
    }

    fn pure_field(&self, field: &Field) -> bool {
        let pure = |e: &Expr| match e {
            Expr::Nil | Expr::Bool(_) | Expr::Number(_) | Expr::String(_) | Expr::Vector(_) => true,
            Expr::Local(l) => !self.by_ref[*l as usize],
            _ => false,
        };
        match field {
            Field::Positional(v) => pure(v),
            Field::Keyed(k, v) => safe_key(k) && pure(v),
        }
    }

    // the line of the first of these instructions that's this function's own code
    fn line(&self, from: usize, to: usize) -> At {
        let Some(lines) = self.proto.lines.as_ref().filter(|_| self.chunk.want_lines) else { return At(0) };
        let own = |i: &&Insn| {
            let Some(&line) = lines.get(i.pc) else { return false };
            // (a function is made on the line it starts on)
            matches!(i.op, Op::NEWCLOSURE | Op::DUPCLOSURE) || !self.others.iter().any(|&(f, t)| f <= line && line <= t)
        };
        self.insns.get(from..=to).into_iter().flatten().find(own).map_or(At(0), |i| At(lines[i.pc]))
    }

    fn emit(&mut self, mut stmt: Stmt) -> Result<(), Error> {
        // (`t.n = t.n + 1`: the declaration may become part of this assignment later)
        if let Stmt::Assign { targets, values } = &stmt
            && let ([Expr::Index(table, _)], [Expr::Binary(_, left, _)]) = (&targets[..], &values[..])
            && **left == targets[0]
            && let Expr::Local(l) = &**table
        {
            if let Some(compound) = self.compound.get_mut(*l as usize) {
                *compound = true;
            }
        }
        if self.chunk.want_lines {
            let line = self.line(self.from.min(self.at), self.at);
            match &mut stmt {
                Stmt::Local { values, .. } | Stmt::Assign { values, .. } | Stmt::Return(values) => values.at = line,
                Stmt::Call(Expr::Call { at, .. } | Expr::MethodCall { at, .. }) => *at = line,
                _ => {}
            }
        }
        // nothing may follow a return, break or continue in its block
        if stmt.terminates() {
            self.flush()?;
        } else {
            self.flush_for_statement()?;
        }
        self.body.push(stmt);
        self.emitted_id = self.next_id;
        Ok(())
    }

    // which pending values `regs` read, if they are the newest ones in creation order
    fn foldable_used(&self, regs: &[u8]) -> Option<Vec<usize>> {
        let (used, _) = self.foldable_scan(regs)?;
        Some(used.as_slice().to_vec())
    }

    fn foldable(&self, regs: &[u8]) -> bool {
        self.foldable_scan(regs).is_some()
    }

    fn foldable_scan(&self, regs: &[u8]) -> Option<(Used, usize)> {
        let mut used = Used::new();
        let mut skip_to = 0usize;
        for &reg in regs {
            if (reg as usize) < skip_to {
                continue;
            }
            if let Slot::Pending(id) = self.slots[reg as usize] {
                let index = self.index_of(id);
                let p = &self.pending[index];
                // (a variable or a constant read twice, `a == a`, is the same value both times)
                if used.contains(index) && p.span == Span::One && matches!(&p.value, Value::Expr(e) if duplicable(e)) {
                    continue;
                }
                if p.reg != reg || matches!(p.span, Span::Many(_)) || used.contains(index) {
                    return None;
                }
                if let Value::Method(..) = p.value {
                    skip_to = reg as usize + 2;
                }
                used.push(index);
            }
        }
        let first = self.pending.len() - used.len();
        let mut sorted = [0usize; 16];
        let sorted = if used.len() <= 16 {
            for i in 0..used.len() {
                sorted[i] = used.get(i);
            }
            &mut sorted[..used.len()]
        } else {
            let mut v = used.as_slice().to_vec();
            v.sort_unstable();
            return self.finish_foldable(used, first, v);
        };
        sorted.sort_unstable();
        if sorted.iter().enumerate().any(|(i, &index)| index != first + i) {
            return None;
        }
        let in_order = match &self.fastcall {
            Some(f) if f.call_pc == self.pc => {
                let mut last = None;
                let mut ok = true;
                for i in 0..used.len() {
                    let index = used.get(i);
                    if self.pending[index].id < f.first_after {
                        if let Some(l) = last && !(l < index) {
                            ok = false;
                            break;
                        }
                        last = Some(index);
                    }
                }
                ok
            }
            _ => (1..used.len()).all(|i| used.get(i - 1) < used.get(i)),
        };
        in_order.then_some((used, first))
    }

    fn finish_foldable(&self, used: Used, first: usize, sorted: Vec<usize>) -> Option<(Used, usize)> {
        if sorted.iter().enumerate().any(|(i, &index)| index != first + i) {
            return None;
        }
        let in_order = match &self.fastcall {
            Some(f) if f.call_pc == self.pc => {
                let early = (0..used.len()).map(|i| used.get(i)).filter(|&i| self.pending[i].id < f.first_after).collect::<Vec<_>>();
                early.windows(2).all(|w| w[0] < w[1])
            }
            _ => (1..used.len()).all(|i| used.get(i - 1) < used.get(i)),
        };
        in_order.then_some((used, first))
    }

    // whether the function in `reg` could be one Luau compiles as a FASTCALL builtin
    fn maybe_builtin(&self, reg: u8) -> bool {
        const GLOBALS: &[&[u8]] = &[
            b"assert", b"type", b"typeof", b"rawset", b"rawget", b"rawequal", b"rawlen", b"unpack", b"select",
            b"getmetatable", b"setmetatable", b"tonumber", b"tostring",
        ];
        const LIBRARIES: &[&[u8]] = &[b"math", b"bit32", b"string", b"table", b"vector", b"buffer", b"Vector3"];
        let value = match self.slots[reg as usize] {
            Slot::Pending(id) => &self.pending[self.index_of(id)].value,
            // `local max = math.max` is a builtin too, as long as nothing assigns it
            _ => return true,
        };
        match value {
            Value::Expr(e) => match &**e {
                Expr::Global(g) => GLOBALS.contains(&&g[..]),
                Expr::Index(t, _) => matches!(t.as_ref(), Expr::Global(g) if LIBRARIES.contains(&&g[..])),
                Expr::Local(_) | Expr::Upvalue(_) => true,
                _ => false,
            },
            _ => true,
        }
    }

    // The newest of the pending values `regs` hold that the source had in a local. An expression
    // sets its target aside before it works out its operands, so an operand below the target was
    // there before; and one worked out on lines before the instruction's own was a statement
    // before it (what an instruction reads last is worked out right before it, on its line or below)
    fn was_local(&self, regs: &[u8]) -> Option<usize> {
        use Op::*;
        if self.chunk.laid_out || !self.proto.locals.is_empty() {
            return None;
        }
        let i = &self.insns[self.at];
        let pending = |r: u8| match self.slots[r as usize] {
            Slot::Pending(id) => Some(self.index_of(id)).filter(|&i| self.pending[i].span == Span::One),
            _ => None,
        };
        let target = match i.op {
            MOVE | GETTABLE | GETTABLEKS | GETUDATAKS | GETTABLEN | ADD | SUB | MUL | DIV | MOD | POW | IDIV | ADDK | SUBK | MULK | DIVK | MODK | POWK | IDIVK
            | SUBRK | DIVRK | AND | OR | ANDK | ORK | NOT | MINUS | LENGTH => Some(i.a),
            _ => None,
        };
        let below = regs.iter().filter(|&&r| target.is_some_and(|t| r < t)).filter_map(|&r| pending(r)).max();
        let newest = regs.iter().filter_map(|&r| pending(r)).max()?;
        let last = regs.iter().filter(|&&r| !matches!(i.op, CALL | CALLFB) || r != i.a).filter_map(|&r| pending(r)).max();
        let before = last.filter(|&k| k == newest && !matches!(i.op, GETTABLE | GETTABLEKS | GETUDATAKS | GETTABLEN | MOVE | NAMECALL | NAMECALLUDATA | SETLIST) && self.lines_before(k));
        let place = match i.op {
            JUMPIF | JUMPIFNOT | JUMPIFEQ | JUMPIFNOTEQ | JUMPIFLT | JUMPIFNOTLT | JUMPIFLE | JUMPIFNOTLE | JUMPXEQKNIL | JUMPXEQKB | JUMPXEQKN | JUMPXEQKS | SETTABLE
            | SETTABLEKS | SETTABLEN | SETUDATAKS | SETUPVAL | SETGLOBAL => true,
            _ => target.is_some_and(|t| matches!(self.slots[t as usize], Slot::Local(_))),
        };
        let taken = regs.iter().filter(|_| place).filter_map(|&r| pending(r).filter(|&k| Some(k) > below.max(before) && self.still_taken(r))).max();
        below.max(before).max(taken).filter(|&index| !self.inside_an_expression(index))
    }

    // Whether what comes after the current instruction leaves `r` alone and works above it: the
    // compiler takes the lowest free register, so something is still in it
    fn still_taken(&self, r: u8) -> bool {
        use Op::*;
        if self.effects[self.at].1.has(r) {
            return false;
        }
        let mut above = false;
        let line = |i: &Insn| self.proto.lines.as_ref().and_then(|l| l.get(i.pc)).copied().unwrap_or(0);
        let here = line(&self.insns[self.at]);
        for i in self.insns[self.at + 1..].iter().take(200) {
            // (an inlined function's statements can be in the middle of one)
            if line(i) < here {
                return false;
            }
            for w in liveness::writes(i).iter() {
                if w == r || w < r && !matches!(self.slots[w as usize], Slot::Local(_)) {
                    return false;
                }
                above |= w > r;
                if w > r {
                    break;
                }
            }
            // (every register a statement sets aside has been written by its end)
            let ends = match i.op {
                SETUPVAL | SETGLOBAL | RETURN | FORNPREP | FORGPREP | FORGPREP_INEXT | FORGPREP_NEXT => true,
                CALL | CALLFB => i.c == 1,
                SETTABLE | SETTABLEKS | SETTABLEN => i.b < r && matches!(self.slots[i.b as usize], Slot::Local(_)),
                FORNLOOP | FORGLOOP | JUMPBACK => return false,
                _ => false,
            };
            if ends && above {
                return true;
            }
        }
        false
    }

    // whether a constant nothing reads says there's a variable that is assigned later. From version
    // 14 on, one whose uses were all folded can leave its register to the next variable
    fn may_be_bare(&self, value: &Value) -> bool {
        matches!(value, Value::Expr(e) if pure_constant(e) && (self.chunk.version < 14 || *e == Expr::Nil))
    }

    // Whether the next value register `r` gets, at `from` or after, is an assignment to the
    // variable that's in it. Once a variable's scope is over its register holds whatever comes
    // next, and an expression's temporaries show by what reads them: a call has its function and
    // arguments in its own frame, a loop its limits, and an operand is above where its result goes
    fn is_next_for_variable(&self, r: u8, from: usize) -> bool {
        use Op::*;
        let Some(set) = (from..self.insns.len()).take(400).find(|&k| self.effects[k].1.has(r)) else { return false };
        // (written by its call, or as part of a list: more than this one)
        if self.effects[set].1.iter().count() != 1 {
            return false;
        }
        self.insns.get(set + 1..).and_then(|rest| rest.iter().take(400).find(|i| liveness::reads(i).has(r))).is_some_and(|read| match read.op {
            FORNPREP | FORGPREP | FORGPREP_INEXT | FORGPREP_NEXT | FORNLOOP | FORGLOOP => false,
            NAMECALL | NAMECALLUDATA => read.a != r,
            MOVE | GETTABLE | GETTABLEKS | GETUDATAKS | GETTABLEN | ADD | SUB | MUL | DIV | MOD | POW | IDIV | ADDK | SUBK | MULK | DIVK | MODK | POWK | IDIVK | SUBRK
            | DIVRK | AND | OR | ANDK | ORK | NOT | MINUS | LENGTH => read.a > r,
            _ => !Self::has_in_frame(read, r),
        })
    }

    // whether the instruction takes `r` as part of a run of registers, which only temporaries are in
    fn has_in_frame(i: &Insn, r: u8) -> bool {
        matches!(i.op, Op::CALL | Op::CALLFB | Op::CONCAT) || i.op == Op::SETLIST && i.a != r
    }

    // Whether the current instruction is in the middle of an expression that has pending values
    // from before the one at `index`: what's a variable there is an inlined function's
    fn inside_an_expression(&self, index: usize) -> bool {
        self.pending[..index].iter().any(|p| {
            let read = self.insns[self.at + 1..].iter().take(400).find(|i| liveness::reads(i).has(p.reg) || liveness::writes(i).has(p.reg));
            read.is_some_and(|i| liveness::reads(i).has(p.reg) && Self::has_in_frame(i, p.reg))
        })
    }

    // whether the pending value was worked out on lines before the current instruction's
    fn lines_before(&self, index: usize) -> bool {
        let Some(lines) = &self.proto.lines else { return false };
        let line = |k: usize| self.insns.get(k).and_then(|i| lines.get(i.pc)).copied().unwrap_or(0);
        let p = &self.pending[index];
        let most = (p.from..=p.to).map(line).max().unwrap_or(u32::MAX);
        // (an inlined function's body has lines of its own)
        most < line(self.at) && (p.from == 0 || line(p.from) >= self.lines_up_to[p.from - 1])
    }

    // the values `regs` hold, in order; a NAMECALL pair counts as one operand
    fn take(&mut self, regs: &[u8]) -> Result<Vec<Operand>, Error> {
        self.take_ignoring(regs, &[])
    }

    // `ignore`: registers whose later reads the caller accounts for itself
    fn prepare_operands(&mut self, regs: &[u8], ignore: &[u8]) -> Result<(), Error> {
        // a value read again later can't be folded into this reader: it becomes a local
        // (a register this instruction overwrites is read later only as its new value)
        let live = self.live[self.at];
        let overwritten = self.effects[self.at].1;
        if self.nested == 0
            && !self.taking_arguments
            && let Some(index) = self.was_local(regs)
        {
            self.kept = true;
            if self.keep {
                self.flush_keeping(index + 1, regs)?;
            }
        }
        let reused = regs
            .iter()
            .filter(|&&r| live.has(r) && !overwritten.has(r) && !ignore.contains(&r))
            .filter_map(|&r| match self.slots[r as usize] {
                Slot::Pending(id) => Some(self.index_of(id)),
                _ => None,
            })
            .max();
        if let Some(index) = reused {
            self.flush_keeping(index + 1, regs)?;
        }
        // Luau reads a local operand where the operation runs, not where it appears, so a copy
        // of a local some closure can assign (captured by reference) can't fold past
        // anything evaluated after it: that might call the closure. It stays a snapshot.
        // A call's arguments are the exception: each is copied into its register in order.
        // A FASTCALL reads a local operand in place at the call, unless the bytecode copied it
        // into a register first, and that copy still has to survive the other operands.
        let called = self.insns.get(self.at).filter(|i| matches!(i.op, Op::CALL | Op::CALLFB));
        let fast = self.fastcall.as_ref().is_some_and(|f| {
            f.call_pc == self.pc && (f.special || called.is_some_and(|i| i.b != 0))
        });
        // the call's function operand is looked up only on the slow path, not with the arguments
        let func = fast.then(|| self.insns.get(self.at).map(|i| i.a)).flatten();
        loop {
            if self.args_in_order && !fast {
                break;
            }
            let is_func = |i: usize| func.is_some_and(|f| self.pending[i].reg == f);
            let mut used = Used::new();
            for &r in regs {
                if let Slot::Pending(id) = self.slots[r as usize] {
                    used.push(self.index_of(id));
                }
            }
            used.sort_dedup();
            let newest = (used.len() > 0).then(|| used.get(used.len() - 1));
            // (only something that can run code can call the closure: a constant, a local, a
            // global or a new closure evaluated after the copy can't change it)
            let runs_code = |j: usize| !matches!(&self.pending[j].value, Value::Expr(e) if calls_nothing(e));
            let mut volatile = None;
            for k in 0..used.len() {
                let i = used.get(k);
                if Some(i) == newest || is_func(i) {
                    continue;
                }
                if matches!(&self.pending[i].value, Value::Expr(e) if matches!(&**e, Expr::Local(l) if self.by_ref[*l as usize])) {
                    for m in k + 1..used.len() {
                        let j = used.get(m);
                        if j > i && !is_func(j) && runs_code(j) {
                            volatile = Some(i);
                            break;
                        }
                    }
                }
            }
            match volatile {
                Some(index) => {
                    let before = self.pending.len();
                    self.flush_keeping(index + 1, regs)?;
                    if self.pending.len() == before {
                        break;
                    }
                }
                None => break,
            }
        }
        if self.rescue == Some(Rescue::Split) {
            let deep = regs
                .iter()
                .filter_map(|&r| match self.slots[r as usize] {
                    Slot::Pending(id) => Some(self.index_of(id)),
                    _ => None,
                })
                .filter(|&i| matches!(&self.pending[i], Pending { span: Span::One, value: Value::Expr(e), .. } if registers(e) > SPLIT_REGISTERS))
                .max();
            if let Some(index) = deep {
                self.flush_keeping(index + 1, regs)?;
            }
        }
        while !self.foldable(regs) {
            let mut oldest = None;
            for &r in regs {
                if let Slot::Pending(id) = self.slots[r as usize] {
                    let index = self.index_of(id);
                    if oldest.is_none_or(|o| index < o) {
                        oldest = Some(index);
                    }
                }
            }
            // the oldest operand read out of order becomes a local with everything older;
            // what stays pending keeps its creation order, so it still evaluates in place
            let Some(oldest) = oldest else {
                return Err(self.unsupported("operands can't be folded"));
            };
            let before = self.pending.len();
            self.flush_keeping(oldest + 1, regs)?;
            if self.pending.len() == before {
                return Err(self.unsupported("operands can't be folded"));
            }
        }
        Ok(())
    }

    // `ignore`: registers whose later reads the caller accounts for itself
    fn take_ignoring(&mut self, regs: &[u8], ignore: &[u8]) -> Result<Vec<Operand>, Error> {
        self.prepare_operands(regs, ignore)?;
        let mut out = Vec::new();
        let mut skip_to = 0usize;
        // (what each register read so far gave: one read twice gives the same again)
        let mut taken: Vec<(u8, Expr)> = Vec::new();
        for &reg in regs {
            if (reg as usize) < skip_to {
                continue;
            }
            if let Some((_, e)) = taken.iter().find(|(r, _)| *r == reg) {
                out.push(Operand::Expr(e.clone()));
                continue;
            }
            match self.slots[reg as usize] {
                Slot::Local(l) => out.push(Operand::Expr(Expr::Local(l))),
                Slot::Free => return Err(self.unsupported(format!("R{reg} is read before it is written"))),
                Slot::Pending(id) => {
                    let index = self.index_of(id);
                    let pending = self.pending.remove(index);
                    self.from = self.from.min(pending.from);
                    self.slots[reg as usize] = Slot::Free;
                    if let Value::Expr(e) = &pending.value
                        && duplicable(e)
                    {
                        taken.push((reg, (**e).clone()));
                    }
                    out.push(match pending.value {
                        Value::Expr(e) => Operand::Expr(e.into_inner()),
                        Value::Table(fields, ..) => Operand::Expr(table(Rc::unwrap_or_clone(fields))),
                        Value::Method(object, method) => {
                            self.slots[reg as usize + 1] = Slot::Free;
                            skip_to = reg as usize + 2;
                            Operand::Method(object.into_inner(), method)
                        }
                    });
                }
            }
        }
        Ok(out)
    }

    fn take_exprs(&mut self, regs: &[u8]) -> Result<Vec<Expr>, Error> {
        self.prepare_operands(regs, &[])?;
        let mut out = Vec::new();
        let mut taken: Vec<(u8, Expr)> = Vec::new();
        for &reg in regs {
            if let Some((_, e)) = taken.iter().find(|(r, _)| *r == reg) {
                out.push(e.clone());
                continue;
            }
            match self.slots[reg as usize] {
                Slot::Local(l) => out.push(Expr::Local(l)),
                Slot::Free => return Err(self.unsupported(format!("R{reg} is read before it is written"))),
                Slot::Pending(id) => {
                    let index = self.index_of(id);
                    let pending = self.pending.remove(index);
                    self.from = self.from.min(pending.from);
                    self.slots[reg as usize] = Slot::Free;
                    if let Value::Expr(e) = &pending.value
                        && duplicable(e)
                    {
                        taken.push((reg, (**e).clone()));
                    }
                    match pending.value {
                        Value::Expr(e) => out.push(e.into_inner()),
                        Value::Table(fields, ..) => out.push(table(Rc::unwrap_or_clone(fields))),
                        Value::Method(_, _) => {
                            self.slots[reg as usize + 1] = Slot::Free;
                            return Err(self.unsupported("NAMECALL result read as a value"));
                        }
                    }
                }
            }
        }
        Ok(out)
    }

    fn take1(&mut self, reg: u8) -> Result<Expr, Error> {
        self.prepare_operands(&[reg], &[])?;
        match self.slots[reg as usize] {
            Slot::Local(l) => Ok(Expr::Local(l)),
            Slot::Free => Err(self.unsupported(format!("R{reg} is read before it is written"))),
            Slot::Pending(id) => {
                let index = self.index_of(id);
                let pending = self.pending.remove(index);
                self.from = self.from.min(pending.from);
                self.slots[reg as usize] = Slot::Free;
                match pending.value {
                    Value::Expr(e) => Ok(e.into_inner()),
                    Value::Table(fields, ..) => Ok(table(Rc::unwrap_or_clone(fields))),
                    Value::Method(_, _) => {
                        self.slots[reg as usize + 1] = Slot::Free;
                        Err(self.unsupported("NAMECALL result read as a value"))
                    }
                }
            }
        }
    }

    // (only a CALL reads a method)
    fn plain(&self, o: Operand) -> Result<Expr, Error> {
        match o {
            Operand::Expr(e) => Ok(e),
            Operand::Method(..) => Err(self.unsupported("NAMECALL result read as a value")),
        }
    }

    // the registers from `from` up to the start of the open value list on top
    fn to_top(&self, from: u8) -> Result<Vec<u8>, Error> {
        // after a FASTCALL the callee is loaded below the list, so it needn't be the newest
        match self.pending.iter().rev().find(|p| p.span == Span::All) {
            Some(p) if p.reg >= from => Ok((from..=p.reg).collect()),
            _ => Err(self.unsupported("expected an open value list")),
        }
    }

    fn write(&mut self, reg: u8, expr: Expr) -> Result<(), Error> {
        if let Slot::Pending(_) = self.slots[reg as usize] {
            self.clear(reg)?;
        }
        // (a register whose variable is read to work out what it gets next is that variable's: a new
        // one wouldn't be put there yet)
        if let Slot::Local(l) = self.slots[reg as usize]
            && self.nested == 0
            && !self.chunk.laid_out
            && self.proto.locals.is_empty()
            && mentions(&expr, l)
        {
            self.kept |= self.assigns(reg).is_none();
            if self.keep {
                self.bare.push(l);
            }
        }
        match self.assigns(reg).or_else(|| self.certain_assignment(reg, &expr)) {
            Some(l) => {
                // (in a branch, the other one's first value is its first too)
                if !self.joins.iter().any(|j| j.regs.contains(&reg)) {
                    self.bare.retain(|&b| b != l);
                }
                self.slots[reg as usize] = Slot::Local(l);
                self.emit(Stmt::Assign { targets: vec![Expr::Local(l)], values: vec![expr].into() })
            }
            None => {
                self.slots[reg as usize] = Slot::Free;
                self.push(reg, Span::One, Value::Expr(expr.into()))
            }
        }
    }

    fn constant(&self, index: u32) -> Result<Expr, Error> {
        match self.proto.constants.get(index as usize) {
            Some(Constant::Nil) => Ok(Expr::Nil),
            Some(Constant::Boolean(b)) => Ok(Expr::Bool(*b)),
            Some(Constant::Number(n)) if n.is_nan() && !matches!(n.to_bits(), 0xfff8_0000_0000_0000 | 0x7ff8_0000_0000_0000) => {
                Err(self.unsupported(format!("NaN constant with payload {:#x}", n.to_bits())))
            }
            Some(Constant::Number(n)) => Ok(Expr::Number(*n)),
            Some(Constant::String(s)) => Ok(Expr::String(s.clone())),
            Some(Constant::Vector(v)) => Ok(Expr::Vector(*v)),
            other => Err(self.unsupported(format!("constant {other:?}"))),
        }
    }

    fn name(&self, index: u32) -> Result<Vec<u8>, Error> {
        match self.proto.string(index) {
            Some(s) if is_identifier(s) => Ok(s.to_vec()),
            Some(s) => Err(self.unsupported(format!("name {:?} is not an identifier", String::from_utf8_lossy(s)))),
            None => Err(self.unsupported(format!("constant {index} is not a string"))),
        }
    }

    // whether something can write a register after insns[from] and before the join
    fn written_from(&self, from: usize, reg: u8, join: &Join) -> bool {
        self.finds(vec![from], join, |i| if liveness::writes(i).has(reg) { Some(true) } else { None }).0
    }

    // the same, once closures stop sharing it
    fn written_once_closed(&self, from: usize, reg: u8, join: &Join) -> bool {
        let closes = |i: &Insn| (i.op == Op::CLOSEUPVALS && i.a <= reg).then_some(false);
        let (_, closed) = self.finds(vec![from], join, closes);
        !closed.is_empty() && self.finds(closed, join, |i| liveness::writes(i).has(reg).then_some(true)).0
    }

    // follows the code from these places on: whether it comes by something that's Some(true), and
    // what comes after each Some(false), where it stops
    fn finds(&self, mut work: Vec<usize>, join: &Join, is: impl Fn(&Insn) -> Option<bool>) -> (bool, Vec<usize>) {
        let mut seen = vec![false; self.insns.len()];
        let mut stopped = Vec::new();
        while let Some(k) = work.pop() {
            let Some(i) = self.insns.get(k).filter(|_| (join.from..join.to).contains(&k)) else { continue };
            if std::mem::replace(&mut seen[k], true) {
                continue;
            }
            match is(i) {
                Some(true) => return (true, stopped),
                Some(false) => {
                    stopped.push(k + 1);
                    continue;
                }
                None => {}
            }
            work.extend(i.target().and_then(|t| self.idx(t).ok()));
            if !matches!(i.op, Op::RETURN | Op::JUMP | Op::JUMPBACK | Op::JUMPX) && !(i.op == Op::LOADB && i.c != 0) {
                work.push(k + 1);
            }
        }
        (false, stopped)
    }

    // whether what's stored here was stored by a loop that started after the table was made
    fn looped_store(&self, table_reg: u8) -> bool {
        let Some(&(from, _)) = self.unrolled.iter().find(|&&(from, to)| from <= self.pc && self.pc < to) else { return false };
        self.filled_by(table_reg, from)
    }

    // whether the table in `reg` was made on its own before a loop at pc `from`, which then fills
    // it: the entries of a constructor can look the same, several to a line
    fn filled_by(&self, reg: u8, from: usize) -> bool {
        let Some(&(_, to)) = self.unrolled.iter().find(|r| r.0 == from) else { return false };
        let Some(lines) = &self.proto.lines else { return false };
        let stores = |i: &Insn| matches!(i.op, Op::SETTABLE | Op::SETTABLEN | Op::SETTABLEKS) && i.b == reg;
        let (Ok(start) | Err(start)) = self.insns.binary_search_by_key(&from, |i| i.pc);
        let (Ok(end) | Err(end)) = self.insns.binary_search_by_key(&to, |i| i.pc);
        let Some(made) = self.insns[..start].iter().rposition(|i| matches!(i.op, Op::NEWTABLE | Op::DUPTABLE | Op::CONSTRUCT) && i.a == reg) else { return false };
        // (a constructor asks for the room its own entries take)
        if self.insns[made].op == Op::NEWTABLE && self.insns[made].b != 0 {
            return false;
        }
        let line = |k: usize| lines.get(self.insns[k].pc);
        let after = self.insns[end..].iter().find(|i| !matches!(i.op, Op::LOADN | Op::LOADK | Op::LOADKX | Op::LOADB | Op::LOADNIL));
        self.insns[start..end].iter().any(stores)
            && !self.insns[made..start].iter().any(stores)
            && !after.is_some_and(stores)
            && (start..end).all(|k| line(k) != line(made))
    }

    // whether the pending value is a table that had all its constructor's entries before the
    // current instruction
    fn is_complete(&self, p: &Pending) -> bool {
        self.nested == 0 && self.at > p.complete && matches!(p.value, Value::Table(..))
    }

    fn note_constructor(&mut self, at: usize) {
        if self.chunk.laid_out || self.nested > 0 {
            return;
        }
        if let Slot::Pending(id) = self.slots[self.insns[at].a as usize]
            && let Some(last) = self.constructed(at)
        {
            let index = self.index_of(id);
            self.pending[index].complete = last;
        }
    }

    // The last store the constructor of the table made at `at` does, `at` itself for `{}`. A
    // template has the keys of its constructor, and any other table asks for the room the
    // constructor's entries take: what is stored after that is a statement
    fn constructed(&self, at: usize) -> Option<usize> {
        use Op::*;
        const MOST_IN_TEMPLATE: usize = 32;
        let made = self.insns[at];
        let table = made.a;
        // (key: None for one the constructor writes in brackets)
        enum Store {
            Entry(Option<u32>),
            Index,
            List(usize),
        }
        let mut stores = Vec::new();
        let mut used = None;
        for (k, i) in self.insns.iter().enumerate().skip(at + 1) {
            match i.op {
                SETTABLEKS if i.b == table && i.a != table => {
                    let name = made.op != NEWTABLE || self.proto.string(i.aux).is_some_and(is_identifier);
                    stores.push((k, Store::Entry(Some(i.aux).filter(|_| name))))
                }
                SETTABLE if i.b == table && i.a != table && i.c != table => stores.push((k, Store::Entry(None))),
                SETTABLEN if i.b == table && i.a != table => stores.push((k, Store::Index)),
                SETLIST if i.a == table => stores.push((k, Store::List(if i.c == 0 { usize::MAX } else { i.c as usize - 1 }))),
                SETTABLE | SETTABLEKS | SETTABLEN if i.b < table && !liveness::reads(i).has(table) => break,
                SETUPVAL | SETGLOBAL | RETURN | FORNPREP | FORGPREP | FORGPREP_INEXT | FORGPREP_NEXT | FORNLOOP | FORGLOOP | JUMPBACK => break,
                // (it's made in its place among a call's arguments or a list's items, so nothing but
                // its constructor comes before that)
                CALL | CALLFB if i.a < table && liveness::reads(i).has(table) => return None,
                SETLIST if liveness::reads(i).has(table) => return None,
                CALL | CALLFB if i.c == 1 => break,
                _ if liveness::reads(i).has(table) => {
                    used = Some(k);
                    break;
                }
                _ if liveness::writes(i).has(table) => break,
                _ => {}
            }
        }
        let after = |count: usize| if count == 0 { at } else { stores[count - 1].0 };
        if made.op != NEWTABLE {
            let Some(Constant::Table(keys)) = self.proto.constants.get(made.d() as usize) else { return None };
            let mut left = keys.iter().filter(|(_, value)| value.is_none()).map(|(key, _)| *key).collect::<Vec<_>>();
            let mut count = 0;
            while !left.is_empty() {
                let Some((_, Store::Entry(Some(key)))) = stores.get(count) else { return None };
                left.remove(left.iter().position(|k| k == key)?);
                count += 1;
            }
            return Some(after(count));
        }
        // (how many keyed entries the size asked for says there are)
        let (hash, array) = (made.b as usize, made.aux as usize);
        let (least, most) = match hash {
            0 => (0, 0),
            1 => (1, 1),
            _ => ((1 << (hash - 2)) + 1, 1 << (hash - 1)),
        };
        let lists = stores.iter().filter(|(_, s)| matches!(s, Store::List(_))).count();
        if lists == 0 {
            let strings = stores.iter().filter(|(_, s)| matches!(s, Store::Entry(Some(_)))).count();
            if array > 0 {
                // (numbered entries take room of their own only if they count up from 1, and there's
                // nothing else in brackets)
                let numbered = stores.iter().filter(|(_, s)| matches!(s, Store::Index)).count();
                let others = stores.len() - numbered - strings;
                return (numbered != array || others > 0).then_some(at);
            }
            // (`{["a"] = 1}` asks for the same room as `{}` with `t.a = 1` after it. Statements have
            // lines of their own, and leave the register to the variable)
            let line = |k: usize| self.proto.lines.as_ref().and_then(|l| l.get(self.insns[k].pc)).copied().unwrap_or(0);
            let one_line = stores.last().is_some_and(|&(k, _)| line(k) == line(at));
            let free = used.is_some_and(|k| match self.insns.get(k + 1) {
                _ if self.insns[k].op == RETURN => line(k) == line(k - 1),
                // (an entry's store is on the line its value starts on)
                _ if stores.last().is_some_and(|&(s, _)| line(k) < line(s)) => true,
                Some(next) => liveness::writes(next).iter().next().is_some_and(|w| w <= table),
                None => false,
            });
            if (one_line || free) && stores.len() >= least {
                return None;
            }
            // (nothing but names would be a template, and it's what `{}` asks for them)
            let asked = strings.checked_sub(1).map_or(0, |n| usize::BITS as usize - n.leading_zeros() as usize + 1);
            if hash == 0 || stores.len() < least || strings == stores.len() && strings <= MOST_IN_TEMPLATE || strings < stores.len() && asked == hash {
                return Some(at);
            }
            return Some(after(stores.len().min(most)));
        }
        let (mut listed, mut keyed, mut count) = (0usize, 0, 0);
        for (_, store) in &stores {
            match store {
                Store::List(n) if listed < array || *n == usize::MAX => listed = listed.saturating_add(*n),
                Store::List(_) => break,
                _ if keyed == most => break,
                _ => keyed += 1,
            }
            count += 1;
        }
        (keyed >= least).then(|| after(count))
    }

    // a store to a table under construction becomes one of its fields
    fn store(&mut self, table_reg: u8, key: Option<u8>, key_const: Option<Expr>, value_reg: u8) -> Result<(), Error> {
        if let Slot::Pending(id) = self.slots[table_reg as usize]
            && self.is_complete(&self.pending[self.index_of(id)])
        {
            self.kept = true;
            if self.keep {
                self.flush_keeping(self.index_of(id) + 1, &[table_reg])?;
            }
        }
        if let Slot::Pending(table_id) = self.slots[table_reg as usize]
            && !self.looped_store(table_reg)
        {
            let operands = key.into_iter().chain([value_reg]).collect::<Vec<_>>();
            // a field value computed before the table was made (`local goal = ...` folded into
            // its one reader) was a local in the source: it becomes one again, with everything
            // older, and the constructor carries on
            if matches!(self.pending[self.index_of(table_id)].value, Value::Table(..)) {
                let table_index = self.index_of(table_id);
                let older = operands
                    .iter()
                    .filter_map(|&r| match self.slots[r as usize] {
                        Slot::Pending(id) => Some(self.index_of(id)),
                        _ => None,
                    })
                    .filter(|&i| i < table_index)
                    .max();
                if let Some(index) = older {
                    self.flush_keeping(index + 1, &operands)?;
                }
            }
            let Slot::Pending(table_id) = self.slots[table_reg as usize] else {
                return self.store_plain(table_reg, key, key_const, value_reg);
            };
            let table_index = self.index_of(table_id);
            if matches!(self.pending[table_index].value, Value::Table(..))
                && let Some(used) = self.foldable_used(&operands)
                && table_index < self.pending.len() - used.len()
            {
                // values evaluated before this field but not stored yet (older compilers kept
                // positional values until the end) become locals so their order holds
                let between_end = self.pending.len() - used.len();
                if table_index + 1 < between_end {
                    self.flush_keeping(between_end, &operands)?;
                }
                let mut values = self.take(&operands)?.into_iter();
                let key = match key {
                    Some(_) => self.plain(values.next().unwrap())?,
                    None => key_const.unwrap(),
                };
                let value = self.plain(values.next().unwrap())?;
                // taking the operands can turn older values into locals, the table included
                if self.slots[table_reg as usize] == Slot::Pending(table_id)
                    && self.index_of(table_id) + 1 == self.pending.len()
                {
                    let table_index = self.index_of(table_id);
                    // (a key the template holds goes where the template has it: the order the
                    // keys go into the table is the order `next` visits them in)
                    // (the newest one: a try that was taken back leaves its own behind, under the same id)
                    let order = self.templates.iter().rev().find(|(id, _)| *id == table_id).map(|(_, o)| o);
                    let rank = |k: &Expr| order.and_then(|o| o.iter().position(|x| x == k));
                    self.pending[table_index].to = self.at;
                    if let Value::Table(fields, _, stored) = &mut self.pending[table_index].value {
                        let fields = Rc::make_mut(fields);
                        // (never before another store: `{b = f(), a = g(), b = h()}` has b in its place already)
                        let at = rank(&key).and_then(|r| fields.iter().position(|f| matches!(f, Field::Keyed(k, _) if rank(k).is_some_and(|r2| r2 > r))));
                        let at = at.unwrap_or(fields.len()).max(*stored);
                        fields.insert(at, Field::Keyed(key, value));
                        *stored = at + 1;
                    }
                    return Ok(());
                }
                let table = self.take1(table_reg)?;
                return self.emit(Stmt::Assign { targets: vec![Expr::Index(Box::new(table), Box::new(key))], values: vec![value].into() });
            }
        }
        self.store_plain(table_reg, key, key_const, value_reg)
    }

    fn store_plain(&mut self, table_reg: u8, key: Option<u8>, key_const: Option<Expr>, value_reg: u8) -> Result<(), Error> {
        let regs = [Some(table_reg), key, Some(value_reg)].into_iter().flatten().collect::<Vec<_>>();
        let mut values = self.take_exprs(&regs)?.into_iter();
        let table = values.next().unwrap();
        let key = match key {
            Some(_) => values.next().unwrap(),
            None => key_const.unwrap(),
        };
        let value = values.next().unwrap();
        let value = self.plainly(value, self.at);
        self.emit(Stmt::Assign { targets: vec![Expr::Index(Box::new(table), Box::new(key))], values: vec![value].into() })
    }

    // The value the store at `at` stores, marked if it isn't a compound assignment's: that one
    // works in the register it read the old value into
    fn plainly(&mut self, value: Expr, at: usize) -> Expr {
        use Op::*;
        let done = at.checked_sub(1).map(|k| self.insns[k]);
        let apart = done.is_some_and(|i| i.a == self.insns[at].a && i.b != i.a && matches!(i.op, ADD | SUB | MUL | DIV | IDIV | MOD | POW | ADDK | SUBK | MULK | DIVK | IDIVK | MODK | POWK));
        if self.nested > 0 || self.chunk.laid_out || !apart || !matches!(value, Expr::Binary(..)) {
            return value;
        }
        self.kept = true;
        if self.keep { Expr::Unary(UnOp::Plain, Box::new(value)) } else { value }
    }

    // A value copied into the variable it's assigned to. `if c then "a" else b` would have been put
    // there right away; only `c and "a" or b` is worked out somewhere else first, and leaves
    // nothing of the `and` when what's behind it can't be false
    fn worked_out_apart(&mut self, value: Expr) -> Expr {
        if self.nested > 0 || self.chunk.laid_out {
            return value;
        }
        match value {
            Expr::IfElse(c, t, f) if matches!(*t, Expr::String(_) | Expr::Number(_) | Expr::Bool(true)) => {
                self.kept = true;
                if self.keep {
                    Expr::Binary(BinOp::Or, Box::new(Expr::Binary(BinOp::And, c, t)), f)
                } else {
                    Expr::IfElse(c, t, f)
                }
            }
            value => value,
        }
    }

    // `a, b = f()`: how many of the instructions after the call at `at` only assign its `count`
    // results, from `reg` up, to variables and fields from before it, and to what
    fn spread(&mut self, at: usize, reg: u8, count: u8) -> Option<Vec<Expr>> {
        use Op::*;
        if self.nested > 0 || self.chunk.laid_out || !self.proto.locals.is_empty() {
            return None;
        }
        let line = |k: usize| self.proto.lines.as_ref().and_then(|l| l.get(self.insns[k].pc)).copied().unwrap_or(0);
        let most = (self.from.min(at)..=at).map(line).max()?;
        let end = at + 1 + count as usize;
        if end > self.insns.len() || !between(&self.jumps_from, at + 1, end).is_empty() || (at + 1..end).any(|k| line(k) > most) {
            return None;
        }
        let live = self.live[end - 1];
        let (first, last) = (self.insns[at + 1].pc, self.insns[end - 1].pc);
        let entered = self.jumps.get(self.jumps.partition_point(|&(t, _)| t < first)).is_some_and(|&(t, _)| t <= last);
        if entered || (reg..reg + count).any(|r| live.has(r)) {
            return None;
        }
        let mut targets = Vec::new();
        for (k, result) in (at + 1..end).zip(reg..) {
            let i = self.insns[k];
            let local = |r: u8| match self.slots[r as usize] {
                Slot::Local(l) if r < reg => Some(Expr::Local(l)),
                _ => None,
            };
            let target = match i.op {
                MOVE if i.b == result && i.a < reg => match self.slots[i.a as usize] {
                    // (see `assigns`)
                    Slot::Local(l)
                        if !self.by_value[l as usize]
                            && (self.by_ref[l as usize] || !self.ever_by_ref[l as usize] && !self.loop_captures.iter().any(|v| v.contains(&i.a))) =>
                    {
                        Expr::Local(l)
                    }
                    _ => return None,
                },
                SETUPVAL if i.a == result => Expr::Upvalue(i.b),
                SETTABLEKS if i.a == result => Expr::Index(Box::new(local(i.b)?), Box::new(Expr::String(self.proto.string(i.aux)?.to_vec()))),
                SETTABLEN if i.a == result => Expr::Index(Box::new(local(i.b)?), Box::new(Expr::Number(i.c as f64 + 1.0))),
                SETTABLE if i.a == result => Expr::Index(Box::new(local(i.b)?), Box::new(local(i.c)?)),
                _ => return None,
            };
            if targets.contains(&target) {
                return None;
            }
            targets.push(target);
        }
        // (what one target assigns another could read)
        let read = |l: &Expr| targets.iter().any(|t| matches!(t, Expr::Index(a, b) if **a == *l || **b == *l));
        if targets.iter().any(|t| matches!(t, Expr::Local(_)) && read(t)) {
            return None;
        }
        self.kept = true;
        self.keep.then_some(targets)
    }

    // variables declared without a value, whose registers the instructions after a call at `at`
    // assign: they were there before its arguments
    fn declare_targets(&mut self, at: usize, reg: u8, count: u8) -> Result<(), Error> {
        if self.nested > 0 || self.chunk.laid_out || !self.proto.locals.is_empty() {
            return Ok(());
        }
        let nil = |s: &Self, r: u8| match s.slots[r as usize] {
            Slot::Pending(id) => Some(s.index_of(id)).filter(|&k| matches!(&s.pending[k], Pending { span: Span::One, value: Value::Expr(e), .. } if pure_constant(e))),
            _ => None,
        };
        let targets = self.insns[(at + 1).min(self.insns.len())..].iter().take(count as usize).zip(reg..).filter(|(i, r)| i.op == Op::MOVE && i.b == *r && i.a < reg).map(|(i, _)| i.a).collect::<Vec<_>>();
        let Some(last) = targets.iter().filter_map(|&r| nil(self, r)).max() else { return Ok(()) };
        self.kept = true;
        if !self.keep {
            return Ok(());
        }
        if self.pending[..=last].iter().any(|p| p.span != Span::One) {
            return Ok(());
        }
        let declared = targets.iter().copied().filter(|&r| nil(self, r).is_some()).collect::<Vec<_>>();
        self.flush_oldest(last + 1)?;
        for r in declared {
            if let Slot::Local(l) = self.slots[r as usize] {
                self.bare.push(l);
            }
        }
        Ok(())
    }

    fn closure(&mut self, at: usize, target: u8, proto: usize) -> Result<usize, Error> {
        let captures = self.insns[at + 1..].iter().take_while(|i| i.op == Op::CAPTURE).copied().collect::<Vec<_>>();
        // (the register is set to the closure before its captures are, so one that takes its own
        // register by value takes itself, whatever was there: a dead local's register used again)
        let own = captures.iter().any(|c| c.a == 0 && c.b == target);
        // (into a variable from outside: a function of its own first, then that)
        let into = own && matches!(self.slots[target as usize], Slot::Local(_)) && self.assigns(target).is_some();
        if own && !into {
            self.clear(target)?;
            self.slots[target as usize] = Slot::Free;
        }
        let self_capture = captures.iter().any(|c| c.a != 2 && c.b == target) && self.slots[target as usize] == Slot::Free;
        // captured registers have to hold locals: their values (and everything older) become
        // locals, the rest can stay pending
        // (the target too when it holds something: `local f; f = function() f() end` declares
        // f first, and the function is assigned to it)
        let captured = captures
            .iter()
            .filter(|c| c.a != 2 && (c.b != target || matches!(self.slots[target as usize], Slot::Pending(_))))
            .map(|c| c.b)
            .collect::<Vec<_>>();
        let newest = captured
            .iter()
            .filter_map(|&r| match self.slots[r as usize] {
                Slot::Pending(id) => Some(self.index_of(id)),
                _ => None,
            })
            .max();
        if let Some(index) = newest {
            self.flush_keeping(index + 1, &captured)?;
        }
        let local = if into {
            self.flush_for_statement()?;
            let local = self.new_local(u8::MAX, self.pc);
            self.declare_local(local);
            Some(local)
        } else if self_capture {
            self.flush_for_statement()?;
            let local = self.new_local(target, self.pc);
            self.declare_local(local);
            self.slots[target as usize] = Slot::Local(local);
            Some(local)
        } else {
            None
        };
        let mut list = Vec::new();
        for c in &captures {
            list.push(match c.a {
                0 if into && c.b == target => Capture::Local(local.unwrap()),
                // (a variable the branch gives its value for after the `if`: the function keeps what
                // it holds now)
                0 if c.b != target && matches!(self.slots[c.b as usize], Slot::Local(_)) && self.joins.iter().any(|j| j.regs.contains(&c.b) && self.written_from(at + 1, c.b, j)) => {
                    let Slot::Local(l) = self.slots[c.b as usize] else { unreachable!() };
                    let copy = self.new_local(u8::MAX, self.pc);
                    self.declare_local(copy);
                    self.by_value[copy as usize] = true;
                    self.body.push(Stmt::Local { locals: vec![copy], values: vec![Expr::Local(l)].into() });
                    Capture::Local(copy)
                }
                // (one the closure shares until it's closed, after which the branch gives the variable
                // another value: the closure would see that)
                1 if self.joins.iter().any(|j| j.regs.contains(&c.b) && self.written_once_closed(at + 1, c.b, j)) => {
                    return Err(self.unsupported(format!("R{} is shared with a closure and then something else", c.b)));
                }
                0 | 1 => match self.slots[c.b as usize] {
                    Slot::Local(l) => {
                        if c.a == 0 {
                            self.by_value[l as usize] = true;
                        } else {
                            self.by_ref[l as usize] = true;
                            self.ever_by_ref[l as usize] = true;
                        }
                        Capture::Local(l)
                    }
                    _ => return Err(self.unsupported(format!("capture of R{} that holds no local", c.b))),
                },
                2 => Capture::Upvalue(c.b),
                t => return Err(self.unsupported(format!("capture type {t}"))),
            });
        }
        let child = &self.chunk.protos[proto];
        if list.len() != child.num_upvalues as usize {
            return Err(self.unsupported("capture count differs from the function's upvalues"));
        }
        let closure = Closure { proto, captures: list };
        match local {
            Some(local) => {
                self.made.push((proto, local, closure.captures.clone()));
                self.emit(Stmt::LocalFunction { local, closure })?;
                if into {
                    self.write(target, Expr::Local(local))?
                }
            }
            None => self.write(target, Expr::Closure(Box::new(closure)))?,
        }
        Ok(1 + captures.len())
    }

    // handles insns[at]; returns how many instructions it used
    // Whether something reads the register after an instruction before anything writes it. (`live_in`
    // also counts code that's never reached.) Not a copy of the instruction: rewritten code has
    // those in branches it never takes
    fn read_after(&self, at: usize, r: u8) -> bool {
        let (mut seen, this) = (HashSet::default(), self.insns[at]);
        let mut work = vec![at + 1];
        while let Some(k) = work.pop() {
            let Some(insn) = self.insns.get(k).filter(|_| seen.insert(k)) else { continue };
            if (insn.op, insn.a, insn.b, insn.c) == (this.op, this.a, this.b, this.c) {
                continue;
            }
            if liveness::reads(insn).has(r) {
                return true;
            }
            if !liveness::writes(insn).has(r) {
                let mut next = [0; 3];
            let n = liveness::successors_into(&self.insns, &self.index_of, k, &mut next);
            work.extend_from_slice(&next[..n]);
            }
        }
        false
    }

    fn step(&mut self, at: usize) -> Result<usize, Error> {
        use Op::*;
        let i = self.insns[at];
        let (a, b, c) = (i.a, i.b, i.c);
        let binary = |op| match op {
            ADD | ADDK | SUBRK => BinOp::Add,
            SUB | SUBK => BinOp::Sub,
            MUL | MULK => BinOp::Mul,
            DIV | DIVK | DIVRK => BinOp::Div,
            IDIV | IDIVK => BinOp::IDiv,
            MOD | MODK => BinOp::Mod,
            POW | POWK => BinOp::Pow,
            AND | ANDK => BinOp::And,
            _ => BinOp::Or,
        };
        match i.op {
            NOP | COVERAGE | PREPVARARGS => {}
            LOADNIL => self.write(a, Expr::Nil)?,
            LOADB if c == 0 => self.write(a, Expr::Bool(b != 0))?,
            LOADN => self.write(a, Expr::Number(i.d() as f64))?,
            LOADK => self.write(a, self.constant(i.d() as u32)?)?,
            LOADKX => self.write(a, self.constant(i.aux)?)?,
            MOVE => {
                let into = matches!(self.slots[a as usize], Slot::Local(_)) && a < b;
                let value = self.take1(b)?;
                let value = if into { self.worked_out_apart(value) } else { value };
                // (what a new variable starts as is worked out in its own register: copied there,
                // it's assigned to one that already was)
                let assigned = match self.slots[a as usize] {
                    // (from version 14 on, a new one can take the register of one that's done)
                    Slot::Local(l) if into && self.nested == 0 && !self.chunk.laid_out && !matches!(value, Expr::Local(_)) && self.chunk.version < 14 => {
                        self.kept |= self.assigns(a).is_none();
                        self.keep
                    }
                    .then_some(l),
                    _ => None,
                };
                self.bare.extend(assigned);
                self.write(a, value)?;
            }
            GETGLOBAL => self.write(a, Expr::Global(self.name(i.aux)?))?,
            SETGLOBAL => {
                let name = self.name(i.aux)?;
                let value = self.take1(a)?;
                self.emit(Stmt::Assign { targets: vec![Expr::Global(name)], values: vec![value].into() })?
            }
            GETUPVAL => self.write(a, Expr::Upvalue(b))?,
            SETUPVAL => {
                let value = self.take1(a)?;
                let value = self.plainly(value, at);
                self.emit(Stmt::Assign { targets: vec![Expr::Upvalue(b)], values: vec![value].into() })?
            }
            // closures stop sharing the locals from here up; the registers keep their values
            // (a following `return` still reads them), but a later write no longer reaches a
            // closure, so it needn't be an assignment
            CLOSEUPVALS => self.close_upvalues(a),
            GETIMPORT => {
                let Some(Constant::Import(path)) = self.proto.constants.get(i.d() as usize) else {
                    return Err(self.unsupported("GETIMPORT of a non-import constant"));
                };
                let Some(&root) = path.first() else {
                    return Err(self.unsupported("an empty import path"));
                };
                let mut expr = Expr::Global(self.name(root)?);
                for &part in &path[1..] {
                    expr = Expr::Index(Box::new(expr), Box::new(Expr::String(self.name(part)?)));
                }
                self.write(a, expr)?
            }
            GETTABLE => {
                let mut v = self.take_exprs(&[b, c])?.into_iter();
                let (t, k) = (v.next().unwrap(), v.next().unwrap());
                let k = match k {
                    Expr::String(key) => runtime_key(&t, key),
                    k => k,
                };
                self.write(a, Expr::Index(Box::new(t), Box::new(k)))?
            }
            GETTABLEKS | GETUDATAKS => {
                let key = self.proto.string(if i.op == GETUDATAKS { i.aux & 0xffff } else { i.aux }).ok_or_else(|| self.unsupported("key is not a string"))?.to_vec();
                let t = self.take1(b)?;
                let key = runtime_key(&t, key);
                self.write(a, Expr::Index(Box::new(t), Box::new(key)))?
            }
            GETTABLEN => {
                let t = self.take1(b)?;
                self.write(a, Expr::Index(Box::new(t), Box::new(Expr::Number(c as f64 + 1.0))))?
            }
            SETTABLE => self.store(b, Some(c), None, a)?,
            SETTABLEKS | SETUDATAKS => {
                let key = self.proto.string(if i.op == SETUDATAKS { i.aux & 0xffff } else { i.aux }).ok_or_else(|| self.unsupported("key is not a string"))?.to_vec();
                self.store(b, None, Some(Expr::String(key)), a)?
            }
            SETPRIVATEFIELD => self.store_plain(b, None, Some(Expr::String(class::private_key(c, false, i.aux as u8))), a)?,
            GETPRIVATEFIELD if !liveness::private_call(&i) => {
                let object = self.take1(b)?;
                self.write(a, Expr::Index(Box::new(object), Box::new(Expr::String(class::private_key(c, i.aux >> 8 & 1 != 0, i.aux as u8)))))?
            }
            NEWCLASS => {
                let Some(Constant::ClassShape(names)) = self.proto.constants.get(i.aux as usize).cloned() else {
                    return Err(self.unsupported("a class without its names"));
                };
                let mut parent = if b == 255 { None } else { Some(self.take1(b)?) };
                self.flush_for_statement()?;
                // (`extends` takes a name or a path, nothing else)
                if let Some(e) = parent.take_if(|e| !class::is_path(e)) {
                    let local = self.new_local(u8::MAX, self.pc);
                    self.declare_local(local);
                    self.emit(Stmt::Local { locals: vec![local], values: vec![e].into() })?;
                    parent = Some(Expr::Local(local));
                }
                self.clear(a)?;
                let name = self.name(names.name)?;
                let member = |private: bool| move |name: Vec<u8>| Member { name, private };
                let fields = names.fields.iter().map(|&k| self.name(k).map(member(false))).collect::<Result<Vec<_>, _>>()?;
                let fields = fields.into_iter().chain((0..names.private_fields).map(|k| Member { name: format!("_field{}", k + 1).into_bytes(), private: true })).collect();
                let (local, place) = match self.slots[a as usize] {
                    Slot::Local(l) => (l, Place::Assigned),
                    _ => {
                        let local = self.new_local(a, self.pc);
                        self.declare_local(local);
                        (local, Place::New)
                    }
                };
                self.names[local as usize].get_or_insert_with(|| name.clone());
                self.slots[a as usize] = Slot::Local(local);
                let shape = ClassShape { name, place, open: c & 1 != 0, extends: parent.is_some(), fields, methods: Vec::new() };
                self.emit(Stmt::Class { local, shape: Box::new(shape), values: parent.into_iter().collect() })?
            }
            NEWCLASSMEMBER => {
                let method = self.take1(c)?;
                let (Slot::Local(class), Expr::Closure(closure)) = (self.slots[a as usize], &method) else {
                    return Err(self.unsupported("a class member that isn't a function"));
                };
                let private = b & 1 != 0;
                let name = if private {
                    let own = self.chunk.protos[closure.proto].debug_name.clone().filter(|n| n.starts_with(b"_") && crate::print::is_identifier(n));
                    own.unwrap_or_else(|| format!("_method{}", (i.aux & 0xff) + 1).into_bytes())
                } else {
                    self.name(i.aux)?
                };
                // (a constant a method captures gets its own local, between the class and its member)
                let Some(at) = self.body.iter().rposition(|s| matches!(s, Stmt::Class { local, .. } if *local == class)) else {
                    return Err(self.unsupported("a class member away from its class"));
                };
                let mut stmt = self.body.remove(at);
                let Stmt::Class { shape, values, .. } = &mut stmt else { unreachable!() };
                shape.methods.push(Member { name, private });
                values.push(method);
                self.emit(stmt)?
            }
            // `f{a = 1}`: a table like any other, unless f turns out to be a class at run time
            FINCONSTRUCT => {}
            SETTABLEN => self.store(b, None, Some(Expr::Number(c as f64 + 1.0)), a)?,
            NEWCLOSURE => {
                let child = *self.proto.children.get(i.d() as usize).ok_or_else(|| self.unsupported("child out of range"))?;
                return self.closure(at, a, child);
            }
            DUPCLOSURE => {
                let Some(Constant::Closure(child)) = self.proto.constants.get(i.d() as usize) else {
                    return Err(self.unsupported("DUPCLOSURE of a non-closure constant"));
                };
                return self.closure(at, a, *child as usize);
            }
            // Luau evaluates the object into the call's base register, then the arguments,
            // and only then looks the method up: the object's pending value turns into the
            // method in place, below the arguments, ready for CALL to fold them together
            NAMECALL | NAMECALLUDATA | GETPRIVATEFIELD => {
                let method = if i.op == GETPRIVATEFIELD { class::private_key(c, i.aux >> 8 & 1 != 0, i.aux as u8) } else { self.name(if i.op == NAMECALLUDATA { i.aux & 0xffff } else { i.aux })? };
                self.namecall = Some((a, method.clone()));
                self.namecall_local = None;
                self.clear(a + 1)?;
                if b != a {
                    self.clear(a)?;
                }
                if self.slots[a as usize + 1] != Slot::Free {
                    return Err(self.unsupported("NAMECALL's self register is in use"));
                }
                // an object anywhere but the base is a local; a pending one becomes one first
                if b != a
                    && let Slot::Pending(id) = self.slots[b as usize]
                {
                    let index = self.index_of(id);
                    self.flush_keeping(index + 1, &[b])?;
                }
                // the base still holds a local the call's result will be assigned to (a value
                // an `or` chain builds up): the method borrows the register until the CALL
                if b != a
                    && let Slot::Local(m) = self.slots[a as usize]
                    && matches!(self.slots[b as usize], Slot::Local(l) if l != m)
                {
                    self.namecall_local = Some((a, m));
                    self.slots[a as usize] = Slot::Free;
                }
                // so does one in the base itself that the branch's result is joined in (`v = "x";
                // v = v:rep(2)` in each branch of an `if`): the result still goes to the variable
                if b == a
                    && let Slot::Local(m) = self.slots[a as usize]
                    && self.joins.iter().any(|j| j.regs.contains(&a))
                {
                    self.namecall_local = Some((a, m));
                }
                match self.slots[b as usize] {
                    Slot::Pending(id) if b == a => {
                        let index = self.index_of(id);
                        let pending = &mut self.pending[index];
                        let Value::Expr(object) = std::mem::replace(&mut pending.value, Value::Expr(Expr::Nil.into())) else {
                            return Err(self.unsupported("NAMECALL on a value that isn't an expression"));
                        };
                        if pending.span != Span::One {
                            return Err(self.unsupported("NAMECALL on a value list"));
                        }
                        pending.value = Value::Method(object, method);
                        pending.to = at;
                        self.slots[a as usize + 1] = Slot::Pending(id);
                    }
                    // a local already sitting in the base register gets overwritten by the method
                    Slot::Local(l) if self.slots[a as usize] == Slot::Free || (b == a && !self.by_ref[l as usize]) => {
                        // just below this call's own arguments (the CALL always comes next)
                        let call = self.insns.get(at + 1).copied().filter(|c| matches!(c.op, CALL | CALLFB));
                        let Some(call) = call else { return Err(self.unsupported("NAMECALL not followed by CALL")) };
                        let last_arg = if call.b == 0 { 255 } else { a as usize + call.b as usize - 1 };
                        let index = self
                            .pending
                            .iter()
                            .position(|p| p.reg as usize >= a as usize + 2 && p.reg as usize <= last_arg)
                            .unwrap_or(self.pending.len());
                        let id = self.next_id;
                        self.next_id += 1;
                        self.slots[a as usize] = Slot::Pending(id);
                        self.slots[a as usize + 1] = Slot::Pending(id);
                        self.pending.insert(index, Pending { id, reg: a, span: Span::One, value: Value::Method(Expr::Local(l).into(), method), put: Put::Computed, from: at, to: at, complete: usize::MAX });
                    }
                    _ => return Err(self.unsupported("NAMECALL on an object that is neither a local nor in its base")),
                }
            }
            CALL | CALLFB => {
                let method = self.namecall.take().filter(|(reg, _)| *reg == a).map(|(_, m)| m);
                let all = if b == 0 { self.to_top(a)? } else { (a..a + b).collect() };
                // a method's self register belongs to the method, not the arguments
                let regs = all.iter().copied().filter(|&r| method.is_none() || r != a + 1).collect::<Vec<_>>();
                // a builtin the compiler can FASTCALL reads local arguments in place, after the
                // others are evaluated; any other call copies them in order
                let fast = self.fastcall.as_ref().is_some_and(|f| f.call_pc == self.pc);
                // (from version 14 on it copies those a closure shares, which are all it matters for)
                self.args_in_order = !fast && (method.is_some() || !self.maybe_builtin(a)) || fast && self.chunk.version >= 14 && !self.chunk.laid_out && self.nested == 0;
                let operands = self.take(&regs);
                self.args_in_order = false;
                let mut operands = operands?.into_iter();
                if let Some((reg, local)) = self.namecall_local.take()
                    && reg == a
                {
                    self.slots[a as usize] = Slot::Local(local);
                }
                let func = operands.next().unwrap();
                let args = operands.map(|o| self.plain(o)).collect::<Result<Vec<_>, _>>()?;
                if c > 2 {
                    self.declare_targets(at, a, c - 1)?;
                }
                let multret = c == 0 || c > 2;
                let call = match (func, method) {
                    (Operand::Method(object, name), _) => Expr::MethodCall { object: Box::new(object), method: name, args, multret, at: At(0) },
                    (Operand::Expr(object), Some(name)) => {
                        self.slots[a as usize + 1] = Slot::Free;
                        Expr::MethodCall { object: Box::new(object), method: name, args, multret, at: At(0) }
                    }
                    (Operand::Expr(func), None) => Expr::Call { func: Box::new(func), args, multret, at: At(0) },
                };
                match c {
                    1 => self.emit(Stmt::Call(call))?,
                    2 => self.write(a, call)?,
                    0 => self.push(a, Span::All, Value::Expr(call.into()))?,
                    n => match self.spread(at, a, n - 1) {
                        Some(targets) => {
                            self.bare.retain(|&l| !targets.contains(&Expr::Local(l)));
                            self.emit(Stmt::Assign { targets, values: vec![call].into() })?;
                            return Ok(n as usize);
                        }
                        None => self.results(a, n - 1, call)?,
                    },
                }
            }
            RETURN => {
                let values = match b {
                    0 => {
                        let regs = self.to_top(a)?;
                        self.take_exprs(&regs)?
                    }
                    n => self.take_exprs(&(a..a + n - 1).collect::<Vec<_>>())?,
                };
                self.emit(Stmt::Return(values.into()))?
            }
            ADD | SUB | MUL | DIV | MOD | POW | IDIV | AND | OR => {
                // `x and y` as one instruction has worked y out already, whatever x is: y is a
                // variable (the compiler jumps over anything else), and written into the
                // expression it would only run when x lets it
                if matches!(i.op, AND | OR)
                    && let Slot::Pending(id) = self.slots[c as usize]
                {
                    let index = self.index_of(id);
                    if !matches!(&self.pending[index].value, Value::Expr(e) if calls_nothing(e)) {
                        self.flush_keeping(index + 1, &[b, c])?;
                    }
                }
                let mut v = self.take_exprs(&[b, c])?.into_iter();
                let (mut l, mut r) = (v.next().unwrap(), v.next().unwrap());
                // a runtime `x ^ y` is pow(); with y a constant 2, 0.5 or 3 the recompiled code
                // would use POWK's x*x, sqrt or x*x*x instead, so y stays in a variable
                if i.op == POW && power_special(&r) {
                    l = self.pin(l)?;
                    r = self.pin(r)?;
                }
                self.write(a, Expr::Binary(binary(i.op), Box::new(l), Box::new(r)))?
            }
            ADDK | SUBK | MULK | DIVK | MODK | POWK | IDIVK | ANDK | ORK => {
                let mut l = self.take1(b)?;
                let r = self.constant(c as u32)?;
                // POWK special-cases ^2, ^0.5 and ^3 at runtime, but a constant base would let
                // Luau fold the whole thing with pow() (sqrt(-0) is -0, pow(-0, 0.5) is 0)
                if i.op == POWK && power_special(&r) && numeric_constant(&l) {
                    l = self.pin(l)?;
                }
                self.write(a, Expr::Binary(binary(i.op), Box::new(l), Box::new(r)))?
            }
            SUBRK | DIVRK => {
                let l = self.constant(b as u32)?;
                let r = self.take1(c)?;
                let op = if i.op == SUBRK { BinOp::Sub } else { BinOp::Div };
                self.write(a, Expr::Binary(op, Box::new(l), Box::new(r)))?
            }
            CONCAT => {
                if c < b {
                    return Err(self.unsupported("a CONCAT over no registers"));
                }
                let values = self.take_exprs(&(b..=c).collect::<Vec<_>>())?;
                let expr = values.into_iter().rev().reduce(|right, left| Expr::Binary(BinOp::Concat, Box::new(left), Box::new(right))).unwrap();
                self.write(a, expr)?;
                // It works in its operands' registers: the first is left with the result, and the
                // numbers among the others are strings now. Nothing a compiler writes reads them
                // again, but rewritten code can
                let after = self.live_in.get(at + 1).copied().unwrap_or_default();
                let left = (b..=c).filter(|&r| r != a && after.has(r) && self.read_after(at, r)).collect::<Vec<_>>();
                if !left.is_empty() {
                    self.flush()?;
                }
                for r in left {
                    let value = self.take1(if r == b { a } else { r })?;
                    let value = if r == b { value } else { Expr::Binary(BinOp::Concat, Box::new(value), Box::new(Expr::String(Vec::new()))) };
                    self.write(r, value)?;
                }
            }
            NOT | MINUS | LENGTH => {
                let operand = self.take1(b)?;
                let op = match i.op {
                    NOT => UnOp::Not,
                    MINUS => UnOp::Neg,
                    _ => UnOp::Len,
                };
                self.write(a, Expr::Unary(op, Box::new(operand)))?
            }
            NEWTABLE => {
                self.new_table(a, Vec::new())?;
                self.note_constructor(at);
            }
            DUPTABLE | CONSTRUCT => {
                let template = if i.op == DUPTABLE { Some(i.d() as u32) } else { self.proto.templates.get(i.aux as usize).copied().flatten() };
                let Some(Constant::Table(keys)) = template.and_then(|t| self.proto.constants.get(t as usize)) else {
                    return Err(self.unsupported("DUPTABLE of a non-table constant"));
                };
                // constants the template already holds come first: they are string keys, so
                // no positional value can land on them
                let mut fields = Vec::new();
                let mut order = Vec::new();
                for (key, value) in keys.clone() {
                    order.push(self.constant(key)?);
                    if let Some(value) = value {
                        fields.push(Field::Keyed(self.constant(key)?, self.constant(value)?));
                    }
                }
                self.new_table(a, fields)?;
                if let Slot::Pending(id) = self.slots[a as usize] {
                    self.templates.push((id, order));
                }
                self.note_constructor(at);
            }
            SETLIST => self.set_list(a, b, c, i.aux)?,
            GETVARARGS => match b {
                0 => self.push(a, Span::All, Value::Expr(Expr::VarArg { multret: true }.into()))?,
                2 => self.write(a, Expr::VarArg { multret: false })?,
                n => self.results(a, n - 1, Expr::VarArg { multret: true })?,
            },
            FASTCALL | FASTCALL1 | FASTCALL2 | FASTCALL2K | FASTCALL3 | FASTPCALL => {
                self.fastcall = Some(Fastcall {
                    call_pc: i.pc + 1 + c as usize,
                    first_after: self.next_id,
                    special: !matches!(i.op, FASTCALL | FASTPCALL),
                });
            }
            op => return Err(self.unsupported(format!("{} (loops come in M3)", op.name()))),
        }
        Ok(1)
    }

    // a value Luau can't fold: a local assigned after its declaration
    fn pin(&mut self, expr: Expr) -> Result<Expr, Error> {
        if matches!(expr, Expr::Local(_)) || !numeric_constant(&expr) {
            return Ok(expr);
        }
        let local = self.new_local(u8::MAX, self.pc);
        // literals and operators on them read nothing, so they can go ahead of whatever is
        // still pending, and even ahead of the value region they're in; anything else waits
        // its turn
        if literal(&expr) && self.regions > 0 {
            self.hoisted.push((local, expr));
            return Ok(Expr::Local(local));
        }
        if !literal(&expr) {
            self.flush_for_statement()?;
        }
        self.declare_local(local);
        self.body.push(Stmt::Local { locals: vec![local], values: Vec::new().into() });
        self.body.push(Stmt::Assign { targets: vec![Expr::Local(local)], values: vec![expr].into() });
        Ok(Expr::Local(local))
    }

    fn results(&mut self, reg: u8, count: u8, expr: Expr) -> Result<(), Error> {
        let regs = reg..reg + count;
        for r in regs.clone() {
            self.clear(r)?;
        }
        if regs.clone().all(|r| self.slots[r as usize] == Slot::Free) {
            return self.push(reg, Span::Many(count), Value::Expr(expr.into()));
        }
        if regs.clone().any(|r| matches!(self.slots[r as usize], Slot::Pending(_))) {
            self.flush()?;
        }
        let targets = regs
            .map(|r| match self.slots[r as usize] {
                Slot::Local(l) if !self.by_value[l as usize] => Ok(Expr::Local(l)),
                _ => Err(self.unsupported("results land on a mix of new and existing locals")),
            })
            .collect::<Result<Vec<_>, _>>()?;
        self.emit(Stmt::Assign { targets, values: vec![expr].into() })
    }

    fn new_table(&mut self, reg: u8, fields: Vec<Field>) -> Result<(), Error> {
        self.clear(reg)?;
        match self.slots[reg as usize] {
            Slot::Free => self.push(reg, Span::One, Value::Table(Rc::new(fields), 0, 0))?,
            _ => self.write(reg, table(fields))?,
        }
        // (ids come back when a try is taken back: what an earlier table left under this one isn't
        // about this table)
        if let Slot::Pending(id) = self.slots[reg as usize]
            && self.templates.iter().any(|(t, _)| *t == id)
        {
            self.templates.push((id, Vec::new()));
        }
        Ok(())
    }

    fn set_list(&mut self, table_reg: u8, from: u8, count: u8, start: u32) -> Result<(), Error> {
        let regs = if count == 0 { self.to_top(from)? } else { (from..from + count - 1).collect() };
        let constructing = match self.slots[table_reg as usize] {
            Slot::Pending(id) => match &self.pending[self.index_of(id)].value {
                Value::Table(_, positional, _) if positional + 1 == start => Some(id),
                _ => None,
            },
            _ => None,
        };
        if let Some(table_id) = constructing {
            // a constructor copies its items into their registers in order, like call arguments
            self.args_in_order = true;
            let values = self.take_exprs(&regs);
            self.args_in_order = false;
            let values = values?;
            // anything else above the table (an inlined body's own locals, say) was evaluated
            // before these values were stored, so it becomes locals first
            if self.slots[table_reg as usize] == Slot::Pending(table_id) && self.index_of(table_id) + 1 < self.pending.len() {
                let all = self.pending.len();
                self.flush_keeping(all, &regs)?;
            }
            if self.slots[table_reg as usize] == Slot::Pending(table_id) && self.index_of(table_id) + 1 == self.pending.len() {
                let index = self.index_of(table_id);
                self.pending[index].to = self.at;
                let Value::Table(fields, positional, stored) = &mut self.pending[index].value else { unreachable!() };
                let fields = Rc::make_mut(fields);
                for value in values {
                    *positional += 1;
                    fields.push(Field::Positional(value));
                }
                *stored = fields.len();
                return Ok(());
            }
            if count == 0 {
                if start != 1 || !self.untouched_table(table_reg) {
                    return Err(self.unsupported("open SETLIST into a constructor that had to become a local"));
                }
                return self.fill_table(table_reg, values);
            }
            let table = self.take1(table_reg)?;
            return self.store_list(table, values, start);
        }
        if count == 0 {
            if start != 1 || !self.untouched_table(table_reg) {
                return Err(self.unsupported("open SETLIST outside a constructor"));
            }
            let values = self.take_exprs(&regs)?;
            return self.fill_table(table_reg, values);
        }
        let table = self.take1(table_reg)?;
        let values = self.take_exprs(&regs)?;
        self.store_list(table, values, start)
    }

    // The table in a register is as empty as when it was made, and nothing has seen it: an inlined
    // body's statements among a constructor's items made it a local before it had any
    fn untouched_table(&self, reg: u8) -> bool {
        for insn in self.insns[..self.at].iter().rev() {
            if insn.op == Op::NEWTABLE && insn.a == reg {
                return true;
            }
            if liveness::reads(insn).has(reg) || liveness::writes(insn).has(reg) {
                return false;
            }
        }
        false
    }

    // so it can be made again with all of them, the last one open
    fn fill_table(&mut self, reg: u8, values: Vec<Expr>) -> Result<(), Error> {
        let table = self.take1(reg)?;
        if !matches!(table, Expr::Local(_)) {
            return Err(self.unsupported("SETLIST into a table that is not a local"));
        }
        let fields = values.into_iter().map(Field::Positional).collect();
        self.emit(Stmt::Assign { targets: vec![table], values: vec![Expr::Table(fields)].into() })
    }

    fn store_list(&mut self, table: Expr, values: Vec<Expr>, start: u32) -> Result<(), Error> {
        if !matches!(table, Expr::Local(_)) {
            return Err(self.unsupported("SETLIST into a table that is not a local"));
        }
        for (i, value) in values.into_iter().enumerate() {
            let key = Expr::Number((start as usize + i) as f64);
            self.emit(Stmt::Assign { targets: vec![Expr::Index(Box::new(table.clone()), Box::new(key))], values: vec![value].into() })?;
        }
        Ok(())
    }
}

// Control flow. Luau lays every construct out as a contiguous range of code in source
// order, so structure is recovered by recursive descent over instruction ranges. From O1 up
// Luau threads jumps through unconditional JUMPs, so a region's "end" is a set of pcs: where
// it continues, and the targets of the JUMPs chained from there (`exits`).
impl Lifter<'_> {
    #[inline(always)]
    fn idx(&self, pc: usize) -> Result<usize, Error> {
        match self.index_of.get(pc) {
            Some(&i) if i != usize::MAX => Ok(i),
            _ => Err(self.unsupported(format!("jump into the middle of an instruction at {pc}"))),
        }
    }

    // A jump target as this region sees it: the region's end for anything that leads there,
    // and for a RETURN elsewhere the last identical RETURN in the region (Luau copies a
    // RETURN over a jump to it, so the original can sit outside); returning from either
    // returns the same registers.
    fn normalize(&self, target: usize, first: usize, end: usize, exits: &[usize]) -> usize {
        // (in a region lifted as a function body, its end is wherever it returns to)
        if exits.contains(&target) || self.returns_to(target) && self.returns_to(exits[0]) {
            return exits[0];
        }
        if let Some(lp) = self.loops.last() {
            if lp.breaks.contains(&target) {
                return BREAK;
            }
            if target == lp.cont {
                return CONTINUE;
            }
            if lp.far.contains(&target) {
                return FAR;
            }
        }
        // a RETURN like the one the region ends at is its end; otherwise the last copy inside
        if target > exits[0]
            && let Some(&i) = self.index_of.get(target)
            && let Some(insn) = self.insns.get(i)
            && insn.op == Op::RETURN
            && let Some(&e) = self.index_of.get(exits[0])
            && let Some(at_end) = self.insns.get(e)
            && at_end.op == Op::RETURN
            && at_end.a == insn.a
            && at_end.b == insn.b
            && e >= end
        {
            return exits[0];
        }
        if target > exits[0]
            && let Some(&i) = self.index_of.get(target)
            && let Some(insn) = self.insns.get(i)
            && insn.op == Op::RETURN
            && let Some(copy) = between(&self.returns, first + 1, end).iter().rev().copied().find(|&j| self.insns[j].a == insn.a && self.insns[j].b == insn.b)
        {
            return self.insns[copy].pc;
        }
        target
    }

    // whether insns[i..end) is only RETURNs that nothing but insns[start..i) jumps to: those
    // jumps lifted already, so each went to an identical RETURN copy there (`normalize`)
    fn returns_reached_from(&self, start: usize, i: usize, end: usize) -> bool {
        let (lo, hi) = (self.pc_at(i), self.pc_at(end));
        (i..end).all(|k| self.insns[k].op == Op::RETURN)
            && self.insns.iter().enumerate().all(|(k, ins)| !ins.target().is_some_and(|t| t >= lo && t < hi) || (start..i).contains(&k))
    }

    // whether code outside insns[from..to) jumps into it (if not, it's dead)
    fn entered(&self, from: usize, to: usize) -> bool {
        let (lo, hi) = (self.pc_at(from), self.pc_at(to));
        self.jumped_into(from, to, lo, hi)
    }

    // does anything outside insns[from..to) jump to a pc in lo..hi
    fn jumped_into(&self, from: usize, to: usize, lo: usize, hi: usize) -> bool {
        let first = self.jumps.partition_point(|&(t, _)| t < lo);
        self.jumps[first..].iter().take_while(|&&(t, _)| t < hi).any(|&(_, k)| k < from || k >= to)
    }

    #[inline(always)]
    fn pc_at(&self, index: usize) -> usize {
        self.insns.get(index).map_or(self.proto.code.len(), |i| i.pc)
    }

    fn exits_from(&self, index: usize) -> Vec<usize> {
        let mut pc = self.pc_at(index);
        let mut out = vec![pc];
        while let Some(&i) = self.index_of.get(pc)
            && let Some(insn) = self.insns.get(i)
            && matches!(insn.op, Op::JUMP | Op::JUMPX)
            && let Some(t) = insn.target()
            && t > pc
        {
            out.push(t);
            pc = t;
        }
        out
    }

    // lifts into a fresh statement list, which it returns; the current one is put back
    // whatever happens, so a failed attempt can be retried another way
    fn sub_body(&mut self, f: impl FnOnce(&mut Self) -> Result<(), Error>) -> Result<Vec<Stmt>, Error> {
        let (outer, popped) = (std::mem::take(&mut self.body), self.popped.len());
        let declared = self.in_sight.len();
        let result = f(self);
        self.in_sight.truncate(declared);
        let inner = std::mem::replace(&mut self.body, outer);
        // (what was taken off this body goes with it: the outer one never had it)
        self.popped.truncate(popped);
        result.map(|_| inner)
    }

    fn enter(&mut self, i: usize) -> Result<(), Error> {
        self.pc = self.insns[i].pc;
        self.at = i;
        self.from = i;
        self.work += 1;
        if self.work > self.work_limit {
            return Err(self.unsupported("too much work"));
        }
        if self.trace {
            let stack = self.pending.iter().map(|p| format!("R{}{:?}", p.reg, p.span)).collect::<Vec<_>>();
            eprintln!("f{} {:>4} {:<12} pending [{}]", self.proto_id, self.pc, self.insns[i].op.name(), stack.join(" "));
        }
        // a table that a loop fills was there before it
        if self.regions == 0
            && let Some(&(from, _)) = self.unrolled.iter().find(|r| r.0 == self.pc)
        {
            let table = self.pending.iter().rposition(|p| matches!(p.value, Value::Table(..)) && self.filled_by(p.reg, from));
            if let Some(index) = table
                && self.pending[..=index].iter().all(|p| p.span == Span::One)
            {
                self.flush_except(index + 1, &[])?;
            }
        }
        self.scope_changes()
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            slots: self.slots.clone(),
            in_sight: self.in_sight.clone(),
            pending: self.pending.clone(),
            next_id: self.next_id,
            emitted_id: self.emitted_id,
            body: self.body.len(),
            names: self.names.len(),
            by_value: self.by_value.clone(),
            by_ref: self.by_ref.clone(),
            ever_by_ref: self.ever_by_ref.clone(),
            fastcall: self.fastcall.clone(),
            namecall: self.namecall.clone(),
            made: self.made.len(),
            hoisted: self.hoisted.len(),
            pc: self.pc,
            at: self.at,
            popped: self.popped.len(),
        }
    }

    fn restore(&mut self, s: &Snapshot) {
        self.slots.clone_from(&s.slots);
        self.in_sight.clone_from(&s.in_sight);
        self.compound.truncate(s.names);
        self.pending.clone_from(&s.pending);
        self.next_id = s.next_id;
        self.emitted_id = s.emitted_id;
        // (only what was there back then: something emitted since can have been taken off again)
        let mut end = s.body;
        let mut taken = Vec::new();
        for (index, stmt) in self.popped.drain(s.popped.min(self.popped.len())..) {
            if index < end {
                end = index;
                taken.push(stmt);
            }
        }
        self.body.truncate(end);
        self.body.extend(taken.into_iter().rev());
        self.body.truncate(s.body);
        self.names.truncate(s.names);
        self.regs.truncate(s.names);
        self.types.truncate(s.names);
        self.by_value.clone_from(&s.by_value);
        self.by_ref.clone_from(&s.by_ref);
        self.ever_by_ref.clone_from(&s.ever_by_ref);
        self.fastcall.clone_from(&s.fastcall);
        self.namecall.clone_from(&s.namecall);
        self.made.truncate(s.made);
        self.hoisted.truncate(s.hoisted);
        self.pc = s.pc;
        self.at = s.at;
    }

    // restore, but keep the literals pinned since (see pin): the value the paths built names
    // their locals, which are the only locals a clean value path makes
    fn rewind(&mut self, s: &Snapshot) -> Result<(), Error> {
        let kept = self.hoisted.split_off(s.hoisted.min(self.hoisted.len()));
        let names = self.names.split_off(s.names.min(self.names.len()));
        if names.len() != kept.len() {
            return Err(self.unsupported("locals made inside a value path"));
        }
        self.restore(s);
        for name in names {
            self.names.push(name);
            self.regs.push((u8::MAX, Put::Computed));
            self.types.push(types::ANY);
            self.by_value.push(false);
            self.by_ref.push(false);
            self.ever_by_ref.push(false);
            self.compound.push(false);
        }
        self.hoisted.extend(kept);
        Ok(())
    }

    // which locals closures have captured so far
    fn captured(&self) -> [Vec<bool>; 3] {
        [self.by_ref.clone(), self.by_value.clone(), self.ever_by_ref.clone()]
    }

    // the same after a way through that was taken back (see `rewind`): it's part of the value,
    // and so are the closures made on it
    fn add_captured(&mut self, seen: &[Vec<bool>; 3]) {
        for (now, seen) in [&mut self.by_ref, &mut self.by_value, &mut self.ever_by_ref].into_iter().zip(seen) {
            for (n, s) in now.iter_mut().zip(seen) {
                *n |= s;
            }
        }
    }

    // `c and nil or k`: folded, c is still worked out, but its test goes to the next instruction
    // either way, and that loads k. Returns how many instructions it used
    fn dropped_test(&mut self, i: usize) -> Result<Option<usize>, Error> {
        let Some(next) = self.insns.get(i + 1).copied() else { return Ok(None) };
        let loads = matches!(next.op, Op::LOADK | Op::LOADKX | Op::LOADN | Op::LOADNIL) || next.op == Op::LOADB && next.c == 0;
        if self.insns[i].target() != Some(next.pc) || !loads {
            return Ok(None);
        }
        let test = self.test(i, None)?;
        self.enter(i + 1)?;
        let used = self.step(i + 1)?;
        if let Some(Pending { reg, span: Span::One, value: Value::Expr(k), .. }) = self.pending.last_mut()
            && *reg == next.a
        {
            let dropped = Expr::Binary(BinOp::And, Box::new(test.pred), Box::new(Expr::Nil));
            *k = SharedExpr::from(Expr::Binary(BinOp::Or, Box::new(dropped), Box::new((**k).clone())));
            return Ok(Some(1 + used));
        }
        Err(self.unsupported("a dropped test before a constant that isn't a value of its own"))
    }

    // lifts insns[start..end); `exits` are the pcs meaning "the end of this region"
    fn block(&mut self, start: usize, end: usize, exits: &[usize]) -> Result<(), Error> {
        let depth = self.block_ends.len();
        self.block_ends.push(end);
        let result = self.block_inner(start, end, exits);
        self.block_ends.truncate(depth);
        result
    }

    fn block_inner(&mut self, start: usize, end: usize, exits: &[usize]) -> Result<(), Error> {
        let mut i = start;
        while i < end {
            // after a return nothing in the region runs (Luau leaves threaded RETURN copies
            // there), unless something jumps in
            if self.body.last().is_some_and(Stmt::terminates) {
                if self.entered(i, end) && !self.returns_reached_from(start, i, end) {
                    return Err(self.unsupported("code after a return that something jumps to"));
                }
                return Ok(());
            }
            self.enter(i)?;
            if let Some(n) = self.try_inline(i, end)? {
                i += n;
                continue;
            }
            let insn = self.insns[i];
            if self.return_copy(&insn) {
                let targets = self.ret.as_ref().unwrap().targets.clone();
                self.ret_from(&targets)?;
                i += 1;
                continue;
            }
            match insn.op {
                Op::FORNPREP => {
                    i = self.numeric_for(i, end, exits)?;
                    continue;
                }
                Op::FORGPREP | Op::FORGPREP_INEXT | Op::FORGPREP_NEXT => {
                    i = self.generic_for(i, end, exits)?;
                    continue;
                }
                _ => {}
            }
            if let Some(back) = self.back_edge(i, end) {
                i = self.jumpback_loop(i, back, end, exits)?;
                continue;
            }
            if is_test(insn.op) {
                self.too_big = None;
                // (in the middle of an expression: the next operand)
                if i + 1 < end
                    && self.insns[i].target() == Some(self.pc_at(i + 1))
                    && self.pending.last().is_some_and(|p| p.span == Span::One && !matches!(p.value, Value::Table(..)) && p.reg + 1 == self.insns[i + 1].a)
                {
                    let start = self.snapshot();
                    match self.dropped_test(i) {
                        Ok(Some(n)) if self.body.len() == start.body => {
                            i += n;
                            continue;
                        }
                        _ => self.restore(&start),
                    }
                }
                if let Some(next) = self.value_region(i, end)? {
                    i = next;
                    continue;
                }
                // a value too big to print well: statements, if they come out in reasonable
                // time, else the value after all
                if self.too_big == Some(i) {
                    let start = self.snapshot();
                    let limit = self.work_limit;
                    self.work_limit = limit.min(self.work + 200_000);
                    let attempt = self.statement_if(i, end, exits);
                    self.work_limit = limit;
                    match attempt {
                        Ok(next) => {
                            i = next;
                            continue;
                        }
                        Err(_) => {
                            self.restore(&start);
                            self.allow_big = true;
                            let value = self.value_region(i, end);
                            self.allow_big = false;
                            match value? {
                                Some(next) => {
                                    i = next;
                                    continue;
                                }
                                None => return Err(self.unsupported("a value region that went away")),
                            }
                        }
                    }
                }
                // a test going to the same place either way (folding leaves these) still has
                // to compare: an empty `if` does exactly that
                let target = insn.target().unwrap();
                if target == self.pc_at(i + 1) || (i + 1 == end && exits.contains(&target)) {
                    let test = self.test(i, None)?;
                    self.emit(Stmt::If { cond: test.pred, then_body: Vec::new(), else_body: Vec::new(), after: After::Unknown, at: At(0) })?;
                    i += 1;
                    continue;
                }
                i = self.statement_if(i, end, exits)?;
                continue;
            }
            match insn.op {
                Op::JUMP | Op::JUMPX => {
                    let target = insn.target().unwrap();
                    if let Some(r) = &self.ret
                        && r.ends.contains(&target)
                    {
                        if r.nil_at == Some(target) {
                            // (nil for each result: `return` with nothing would also match a
                            // callee whose values the caller dropped)
                            let nils = vec![Expr::Nil; r.targets.len()];
                            self.emit(Stmt::Return(nils.into()))?;
                        } else {
                            let targets = r.targets.clone();
                            self.ret_from(&targets)?;
                        }
                        i += 1;
                        continue;
                    }
                    let loop_target = self.loops.last().map(|l| (l.breaks.contains(&target), l.cont == target));
                    let far = self.loops.last().is_some_and(|l| l.far.contains(&target));
                    if target == insn.pc + 1 || (i + 1 == end && exits.contains(&target)) {
                        i += 1;
                    } else if far {
                        for stmt in self.far_exit_stmts()? {
                            self.emit(stmt)?;
                        }
                        i += 1;
                    } else if let Some((true, _)) = loop_target {
                        self.emit(Stmt::Break)?;
                        i += 1;
                    } else if let Some((_, true)) = loop_target {
                        self.loops.last_mut().unwrap().continued = true;
                        self.emit(Stmt::Continue)?;
                        i += 1;
                    } else if exits.contains(&target) && !self.entered(i + 1, end) {
                        // leaving the region early: what follows is dead (constant folding
                        // leaves this behind)
                        return Ok(());
                    } else if target > insn.pc
                        && let Ok(t) = self.idx(target)
                        && t <= end
                        && !self.entered(i + 1, t)
                    {
                        // jumping over code nothing else reaches
                        i = t;
                    } else if target <= insn.pc {
                        return Err(self.unsupported("loops come in M3"));
                    } else {
                        return Err(self.unsupported("a jump out of its region"));
                    }
                }
                _ => i += self.step(i)?,
            }
        }
        Ok(())
    }

    fn test(&mut self, i: usize, result: Option<u8>) -> Result<Test, Error> {
        use Op::*;
        let insn = self.insns[i];
        let (a, aux) = (insn.a, insn.aux);
        Ok(match insn.op {
            JUMPIF | JUMPIFNOT => {
                let pending = match self.slots[a as usize] {
                    Slot::Pending(id) if result == Some(a) => Some(id),
                    _ => None,
                };
                let ignore = pending.map(|_| a).into_iter().collect::<Vec<_>>();
                let pred = self.take_ignoring(&[a], &ignore)?.pop().unwrap();
                let pred = self.plain(pred)?;
                let subject = pending.filter(|_| self.slots[a as usize] == Slot::Free);
                Test { pred, jump_when: insn.op == JUMPIF, subject }
            }
            JUMPIFEQ | JUMPIFLE | JUMPIFLT | JUMPIFNOTEQ | JUMPIFNOTLE | JUMPIFNOTLT => {
                let b = (aux & 0xff) as u8;
                let (op, jump_when) = match insn.op {
                    JUMPIFEQ => (BinOp::Eq, true),
                    JUMPIFNOTEQ => (BinOp::Eq, false),
                    JUMPIFLT => (BinOp::Lt, true),
                    JUMPIFNOTLT => (BinOp::Lt, false),
                    JUMPIFLE => (BinOp::Le, true),
                    _ => (BinOp::Le, false),
                };
                // `x > y` compiles to y < x with the operands still evaluated x first; keep
                // that order by printing it the way round it was evaluated
                let swapped = !self.foldable(&[a, b]) && self.foldable(&[b, a]);
                let pred = if swapped {
                    let mut v = self.take_exprs(&[b, a])?.into_iter();
                    let (rb, ra) = (v.next().unwrap(), v.next().unwrap());
                    let flipped = match op {
                        BinOp::Lt => BinOp::Gt,
                        BinOp::Le => BinOp::Ge,
                        other => other,
                    };
                    Expr::Binary(flipped, Box::new(rb), Box::new(ra))
                } else {
                    let mut v = self.take_exprs(&[a, b])?.into_iter();
                    let (ra, rb) = (v.next().unwrap(), v.next().unwrap());
                    Expr::Binary(op, Box::new(ra), Box::new(rb))
                };
                // never `not (x < y)` turned into `x >= y`: NaN makes them differ
                Test { pred, jump_when, subject: None }
            }
            JUMPXEQKNIL | JUMPXEQKB | JUMPXEQKN | JUMPXEQKS => {
                let constant = match insn.op {
                    JUMPXEQKNIL => Expr::Nil,
                    JUMPXEQKB => Expr::Bool(aux & 1 != 0),
                    _ => self.constant(aux & 0xff_ffff)?,
                };
                let value = self.take1(a)?;
                Test { pred: Expr::Binary(BinOp::Eq, Box::new(value), Box::new(constant)), jump_when: aux >> 31 == 0, subject: None }
            }
            op => return Err(self.unsupported(format!("{} is not a test", op.name()))),
        })
    }

    // ---- statement `if` ----

    fn statement_if(&mut self, first: usize, end: usize, exits: &[usize]) -> Result<usize, Error> {
        let start = self.pending.iter().filter(|p| self.effects[first].0.has(p.reg)).map(|p| p.from).min().unwrap_or(first);
        // (what became a local on the way was a statement before this one)
        let (line, own_line, before) = (self.line(start.min(first), first), self.line(first, first), self.body.len());
        // the tests that could make up the condition, and the unconditional jumps a constant
        // part of one folds to, across a run of expression code; which of them really are the
        // condition's is checked per candidate
        let mut tests = vec![first];
        // a loop in the middle (an inlined body's) is one piece of a part's code: its own tests
        // aren't the condition's. Keyed by where it starts, its PREP included, to its back edge
        let mut loops: Vec<(usize, usize)> = Vec::new();
        for &back in between(&self.jumps_back, first + 1, end) {
            if let Some(target) = self.insns[back].target()
                && let Some(&head) = self.index_of.get(target).filter(|&&h| h != usize::MAX && h > first + 1)
            {
                let prep = matches!(self.insns[head - 1].op, Op::FORNPREP | Op::FORGPREP | Op::FORGPREP_INEXT | Op::FORGPREP_NEXT);
                let start = if prep { head - 1 } else { head };
                match loops.iter_mut().find(|(s, _)| *s == start) {
                    Some((_, b)) => *b = (*b).max(back),
                    None => loops.push((start, back)),
                }
            }
        }
        // a condition's tests jump to its then branch, its else, or the start of a later part:
        // past the farthest target, in a part that doesn't start there, is after the condition
        // (whatever follows the `if`)
        let mut reach = self.insns[first].target().unwrap_or(0);
        let mut j = first + 1;
        while j < end {
            if let Some(&(_, back)) = loops.iter().find(|(s, _)| *s == j) {
                j = back + 1;
                continue;
            }
            let insn = self.insns[j];
            let part = self.pc_at(tests.last().unwrap() + 1);
            if insn.pc >= reach && part != reach {
                break;
            }
            // (not one that is an inlined body's early `return`: that is the then branch's
            // statement, `if c then return end`, as the callee says it)
            let forward_jump = matches!(insn.op, Op::JUMP | Op::JUMPX) && insn.target().is_some_and(|t| t > insn.pc && !(self.returns_to(t) && self.ret.as_ref().is_some_and(|r| r.nil_at == Some(t))));
            // (statements too: an inlined body's can sit between a condition's tests)
            let statement = matches!(insn.op, Op::CALL | Op::CALLFB | Op::SETGLOBAL | Op::SETUPVAL | Op::CLOSEUPVALS);
            if is_test(insn.op) || forward_jump {
                tests.push(j);
                reach = reach.max(insn.target().unwrap_or(0));
            } else if !is_expression(&insn) && insn.op != Op::LOADB && !statement {
                break;
            }
            j += 1;
        }
        let start = self.snapshot();
        let end_pc = exits[0];
        let mut normalized = tests
            .iter()
            .filter_map(|&t| self.insns[t].target())
            .map(|t| (t, self.normalize(t, first, end, exits)))
            .collect::<Vec<_>>();
        normalized.sort_unstable_by_key(|&(t, _)| t);
        let normalize = move |t: usize| normalized.binary_search_by_key(&t, |&(a, _)| a).map_or(t, |i| normalized[i].1);
        // the longest condition that works: a nested `if` with the same exits is the same code.
        // One whose parts need no statements reads as the source did; parts with statements
        // (through a flag) are the fallback.
        let mut last = None;
        // (the first statement among the parts: without statements, no condition reaches past it;
        // see `condition`)
        let first_statement = (first + 1..end).find(|&i| self.statement_at(i)).unwrap_or(usize::MAX);
        // (and without the parts inside an inlined copy: once the copy is a call again, it is
        // the code before a later part, `a and not f(b)`, and its own tests are gone)
        let mut outside_list: Option<Vec<usize>> = None;
        if let Some(ctx) = self.inline
            && !self.inlining_off
        {
            // (a part in a copy that jumps within it; the caller's own test of the call's
            // result keeps the callee's line too, but jumps out)
            let inside = |t: usize| {
                ctx.run_at(self.proto_id, t).is_some_and(|r| {
                    let (lo, hi) = (self.insns[r.start].pc, self.pc_at(r.end));
                    self.insns[t].target().is_some_and(|x| x > lo && x < hi)
                })
            };
            let outside = tests.iter().copied().filter(|&t| !inside(t)).collect::<Vec<_>>();
            if !outside.is_empty() && outside.len() < tests.len() && outside[0] == tests[0] {
                outside_list = Some(outside);
            }
        }
        let lists: Vec<&[usize]> = match &outside_list {
            Some(outside) => vec![&tests[..], &outside[..]],
            None => vec![&tests[..]],
        };
        let single = lists.iter().map(|list| self.single_else(list, end_pc, &normalize)).collect::<Vec<_>>();
        let order = |list: usize, len: usize| [false, true].into_iter().flat_map(move |s| (1..=len).rev().map(move |n| (list, s, n)));
        for (which, statements, n) in lists.iter().enumerate().flat_map(|(k, list)| order(k, list.len())) {
            let list = &lists[which];
            if !statements && list[n - 1] > first_statement {
                continue;
            }
            // (long runs of tests are what makes hopeless code slow, so each candidate counts as
            // much as it has tests)
            self.work += n;
            if self.work > self.work_limit {
                return Err(self.unsupported("too much work"));
            }
            if !single[which][n - 1] {
                continue;
            }
            let then_index = list[n - 1] + 1;
            let then_pc = self.pc_at(then_index);
            let Some(nodes) = self.condition_nodes(&list[..n], then_pc, &normalize) else {
                if self.trace {
                    eprintln!("       condition {:?} then {then_pc}: a test jumps into the middle (targets {:?})", list[..n].iter().map(|&t| self.insns[t].pc).collect::<Vec<_>>(), list[..n].iter().map(|&t| normalize(self.insns[t].target().unwrap())).collect::<Vec<_>>());
                }
                continue;
            };
            let mut else_pc = None;
            let mut valid = true;
            for &t in &nodes {
                let target = normalize(self.insns[t].target().unwrap());
                if target <= then_pc {
                    continue;
                }
                if (target <= end_pc || target >= FAR) && else_pc.is_none_or(|e| e == target) {
                    else_pc = Some(target);
                } else {
                    valid = false;
                }
            }
            let Some(else_pc) = else_pc.filter(|_| valid) else {
                if self.trace {
                    eprintln!("       condition {:?} then {then_pc}: no single else (region ends {end_pc}, exits {exits:?})", nodes.iter().map(|&n| self.insns[n].pc).collect::<Vec<_>>());
                }
                continue;
            };
            // a condition that reads as one can still give branches that don't fit together
            // (a test in the then branch jumping into the else): then a shorter one is tried
            let attempt = self.condition(&nodes, then_pc, else_pc, &normalize, statements).and_then(|cond| {
                self.if_at = if self.body.len() > before { own_line } else { line };
                self.finish_if(cond, then_index, else_pc, end, exits)
            });
            match attempt {
                Ok(next) => return Ok(next),
                Err(e) => {
                    if self.trace {
                        eprintln!("       condition {:?} then {then_pc} else {else_pc} failed: {e}", nodes.iter().map(|&n| self.insns[n].pc).collect::<Vec<_>>());
                    }
                    last = Some(e);
                    self.restore(&start)
                }
            }
        }
        Err(last.unwrap_or_else(|| self.unsupported("a condition that isn't an expression")))
    }

    // For each candidate condition (the first test, the first two, and so on), whether the tests
    // that are its own (see `condition_nodes`) go to its then branch and one other place, `end_pc`
    // at the latest. In a long run of tests few do, and this finds them in one pass.
    fn single_else(&self, tests: &[usize], end_pc: usize, normalize: &dyn Fn(usize) -> usize) -> Vec<bool> {
        let first_pc = self.insns[tests[0]].pc;
        // A test that goes into the middle of a part is an expression's, and stays one in every
        // longer candidate. Then its own next part is the middle of one too, so what goes there
        // follows it
        let mut dropped = vec![false; tests.len()];
        let mut into = vec![Vec::new(); tests.len()];
        // the tests that go past the then branch, by where
        let mut ahead: Vec<(usize, Vec<usize>)> = Vec::new();
        let mut single = Vec::with_capacity(tests.len());
        for (n, &t) in tests.iter().enumerate() {
            let then_pc = self.pc_at(t + 1);
            let target = normalize(self.insns[t].target().unwrap());
            let mut drop = Vec::new();
            if target >= then_pc {
                match ahead.binary_search_by_key(&target, |(k, _)| *k) {
                    Ok(i) => ahead[i].1.push(n),
                    Err(i) => ahead.insert(i, (target, vec![n])),
                }
            } else if target > first_pc {
                let mut lo = 0;
                let mut hi = n;
                let mut found = None;
                while lo < hi {
                    let mid = (lo + hi) / 2;
                    let pc = self.pc_at(tests[mid] + 1);
                    if pc < target {
                        lo = mid + 1;
                    } else if pc > target {
                        hi = mid;
                    } else {
                        found = Some(mid);
                        break;
                    }
                }
                match found {
                    Some(part) if !dropped[part] => into[part].push(n),
                    _ => drop.push(n),
                }
            }
            while !ahead.is_empty() && ahead[0].0 <= then_pc {
                let (key, removed) = ahead.remove(0);
                if key == then_pc && !dropped[n] && !drop.contains(&n) {
                    into[n].extend(removed);
                } else {
                    drop.extend(removed);
                }
            }
            while let Some(k) = drop.pop() {
                if !std::mem::replace(&mut dropped[k], true) {
                    drop.append(&mut into[k]);
                }
            }
            let to = ahead.first().map(|(to, _)| *to).filter(|&to| ahead.len() == 1 && (to <= end_pc || to >= FAR));
            single.push(!dropped[0] && !dropped[n] && to.is_some());
        }
        single
    }

    // Which tests are the condition's own and which belong to a value inside one of its parts
    // (`x == (a and b)`): a condition test goes to the then branch, the else branch, or the
    // start of another condition test; anything else is part of an expression.
    fn condition_nodes(&self, tests: &[usize], then_pc: usize, normalize: &dyn Fn(usize) -> usize) -> Option<Vec<usize>> {
        let mut nodes = tests.to_vec();
        loop {
            let first_pc = self.insns[nodes[0]].pc;
            let inner = nodes.iter().copied().find(|&t| {
                let target = normalize(self.insns[t].target().unwrap());
                if target <= first_pc || target >= then_pc {
                    return false;
                }
                let mut lo = 0;
                let mut hi = nodes.len();
                while lo < hi {
                    let mid = (lo + hi) / 2;
                    let start = if mid == 0 { first_pc } else { self.pc_at(nodes[mid - 1] + 1) };
                    if start < target {
                        lo = mid + 1;
                    } else if start > target {
                        hi = mid;
                    } else {
                        return false;
                    }
                }
                true
            });
            match inner {
                // the last test decides the then branch; the first starts the condition
                Some(t) if t == *nodes.last().unwrap() || t == nodes[0] => return None,
                Some(t) => nodes.retain(|&n| n != t),
                None => return Some(nodes),
            }
        }
    }

    fn condition(
        &mut self,
        tests: &[usize],
        then_pc: usize,
        else_pc: usize,
        normalize: &dyn Fn(usize) -> usize,
        statements: bool,
    ) -> Result<(Vec<Stmt>, Expr), Error> {
        let mut nodes = Vec::new();
        for (n, &k) in tests.iter().enumerate() {
            let constant = Test { pred: Expr::Bool(true), jump_when: true, subject: None };
            let (pre, test) = if n == 0 {
                let test = if is_test(self.insns[k].op) { self.test(k, None)? } else { constant };
                // what was still pending runs before the `if`
                self.flush()?;
                (Vec::new(), test)
            } else {
                // a later test's own code only runs when the condition gets that far; any
                // statements it needs (an inlined body's) stay with it
                let mut test = None;
                // a value the part computes that is read after the condition (an inlined
                // `a and b or c`'s result) is a variable declared before it; assigning it
                // from inside the flag's `if` is fine
                let mut written = Regs::default();
                for i in tests[n - 1] + 1..k {
                    written = written.union(self.effects[i].1);
                }
                // (later parts of the condition count too: an inlined body's `local kind = ...`
                // that the next tests compare against)
                let after = [then_pc, else_pc]
                    .into_iter()
                    .chain((n + 1..tests.len()).map(|j| if j == 0 { self.insns[tests[0]].pc } else { self.pc_at(tests[j - 1] + 1) }))
                    .filter_map(|pc| self.index_of.get(pc).filter(|&&i| i != usize::MAX))
                    .fold(Regs::default(), |acc, &i| acc.union(self.live_in.get(i).copied().unwrap_or_default()));
                let out = written.intersect(after).iter().collect::<Vec<_>>();
                if !out.is_empty() && !statements {
                    return Err(self.unsupported("condition code with statements"));
                }
                // (known without lifting it: a call whose results nobody takes, or a global or
                // upvalue store, is a statement. Lifting first can cost the whole branch, nested
                // `if`s and all, when the candidate's last part is the jump over an else)
                if !statements && (tests[n - 1] + 1..k).any(|i| self.statement_at(i)) {
                    return Err(self.unsupported("condition code with statements"));
                }
                for &r in &out {
                    let live = self.live_in.get(tests[n - 1] + 1).is_some_and(|l| l.has(r));
                    let old_live = self.live_in.get(tests[0]).is_some_and(|l| l.has(r)) || live;
                    self.join_variable(r, live, old_live)?;
                }
                self.joins.push(Join { regs: out, from: tests[n - 1] + 1, to: k + 1 });
                // a part that ends in a plain JUMP only runs on the way to where that jump goes
                // (`if c then break end` with a capture in the loop is CLOSEUPVALS; JUMP), so
                // the variables it closes stay shared for the code after the condition
                let by_ref_before = (!is_test(self.insns[k].op)).then(|| self.by_ref.clone());
                let pre = self.sub_body(|l| {
                    let exits = [l.insns[k].pc];
                    l.block(tests[n - 1] + 1, k, &exits)?;
                    l.enter(k)?;
                    test = Some(if is_test(l.insns[k].op) { l.test(k, None)? } else { constant });
                    // what it computed and left over still runs in it
                    l.flush()
                });
                self.joins.pop();
                let pre = pre?;
                if let Some(before) = by_ref_before {
                    for (now, was) in self.by_ref.iter_mut().zip(before) {
                        *now |= was;
                    }
                }
                if !pre.is_empty() {
                    if !statements {
                        return Err(self.unsupported("condition code with statements"));
                    }
                    if pre.iter().any(Stmt::terminates) {
                        return Err(self.unsupported("a condition part that leaves"));
                    }
                    // its statements end up inside the flag's `if`: its own locals are out of
                    // scope from here
                    let mut declared = Vec::new();
                    for stmt in &pre {
                        declared_deep(stmt, &mut declared);
                    }
                    for slot in &mut self.slots[..self.slot_len] {
                        if let Slot::Local(l) = slot
                            && declared.contains(l)
                        {
                            *slot = Slot::Free;
                        }
                    }
                }
                (pre, test.unwrap())
            };
            let succ = |pc: usize| -> Result<Succ, Error> {
                let pc = normalize(pc);
                if pc == then_pc {
                    Ok(Succ::Then)
                } else if pc == else_pc {
                    Ok(Succ::Else)
                } else {
                    match (0..tests.len()).find(|&j| if j == 0 { self.insns[tests[0]].pc } else { self.pc_at(tests[j - 1] + 1) } == pc) {
                        Some(m) if m > n => Ok(Succ::Node(m)),
                        _ => Err(self.unsupported("a condition jump to the middle of a test")),
                    }
                }
            };
            let fall = if n + 1 < tests.len() { Succ::Node(n + 1) } else { Succ::Then };
            let jump = succ(self.insns[k].target().unwrap())?;
            if !is_test(self.insns[k].op) {
                // `x and false` folds to JUMPIFNOT x / JUMP else, and prints back the same way
                // the side it never takes still points on, so the chain stays connected
                // (`x and 1 or y` jumps on to a later part: a truth that goes there)
                let node = match jump {
                    Succ::Then => CondNode { pre, pred: Expr::Bool(true), t: Succ::Then, f: fall },
                    Succ::Else => CondNode { pre, pred: Expr::Bool(false), t: fall, f: Succ::Else },
                    Succ::Node(m) => CondNode { pre, pred: Expr::Bool(true), t: Succ::Node(m), f: fall },
                };
                nodes.push(Some(node));
                continue;
            }
            let (t, f) = if test.jump_when { (jump, fall) } else { (fall, jump) };
            nodes.push(Some(CondNode { pre, pred: test.pred, t, f }));
        }
        self.reduce_condition(nodes).ok_or_else(|| self.unsupported("a condition with no and/or shape"))
    }

    fn finish_if(&mut self, (pre, cond): (Vec<Stmt>, Expr), then_index: usize, else_pc: usize, end: usize, exits: &[usize]) -> Result<usize, Error> {
        let start = self.snapshot();
        let jump_before = self.loop_jump_before(else_pc);
        // (the jump over an else is on the line of whatever came before it, a `continue` or `break`
        // that was written is on its own)
        if self.nested == 0 && jump_before && self.idx(else_pc).is_ok_and(|k| k > then_index + 1 && self.on_a_line_of_its_own(k - 1)) {
            self.kept = true;
            if self.keep && !self.with_else.contains(&then_index) {
                match self.finish_if_with((pre.clone(), cond.clone()), then_index, else_pc, end, exits, true) {
                    Ok(next) => return Ok(next),
                    Err(_) => {
                        self.with_else.push(then_index);
                        self.restore(&start);
                    }
                }
            }
        }
        if !jump_before {
            return self.finish_if_with((pre, cond), then_index, else_pc, end, exits, false);
        }
        match self.finish_if_with((pre.clone(), cond.clone()), then_index, else_pc, end, exits, false) {
            // the then branch's last jump can be a `continue` or `break` rather than the jump
            // over an else: then what follows is no else, just the code after the `if`
            Err(e) => {
                self.restore(&start);
                self.finish_if_with((pre, cond), then_index, else_pc, end, exits, true).map_err(|_| e)
            }
            other => other,
        }
    }

    // whether two lines or more lie between two instructions
    fn has_lines_between(&self, a: usize, b: usize) -> bool {
        let line = |k: usize| self.proto.lines.as_ref().and_then(|l| l.get(self.insns.get(k)?.pc)).copied();
        !self.chunk.laid_out && line(a).is_some_and(|a| line(b).is_some_and(|b| b > a + 2))
    }

    fn on_a_line_of_its_own(&self, k: usize) -> bool {
        let line = |k: usize| self.proto.lines.as_ref().and_then(|l| l.get(self.insns[k].pc));
        !self.chunk.laid_out && line(k - 1).is_some_and(|before| line(k).is_some_and(|l| l > before))
    }

    // whether the instruction before else_pc jumps to the current loop's continue or break
    fn loop_jump_before(&self, else_pc: usize) -> bool {
        let Ok(else_index) = self.idx(else_pc) else { return false };
        let Some(last) = else_index.checked_sub(1).map(|k| self.insns[k]) else { return false };
        matches!(last.op, Op::JUMP | Op::JUMPX)
            && last.target().is_some_and(|t| self.loops.last().is_some_and(|l| l.cont == t || l.breaks.contains(&t)))
    }

    #[allow(clippy::too_many_arguments)]
    fn finish_if_with(
        &mut self,
        (pre, cond): (Vec<Stmt>, Expr),
        then_index: usize,
        else_pc: usize,
        end: usize,
        exits: &[usize],
        no_else: bool,
    ) -> Result<usize, Error> {
        let pre_empty = pre.is_empty();
        let at = self.if_at;
        self.body.extend(pre);
        // `if c then break end` compiles to one jump to the loop's end when c holds
        if else_pc >= FAR {
            let stmts = match else_pc {
                BREAK => vec![Stmt::Break],
                CONTINUE => {
                    self.loops.last_mut().unwrap().continued = true;
                    vec![Stmt::Continue]
                }
                _ => self.far_exit_stmts()?,
            };
            self.body.push(Stmt::If { cond: tidy_condition(negate(cond)), then_body: stmts, else_body: Vec::new(), after: After::Unknown, at });
            return Ok(then_index);
        }
        let end_pc = exits[0];
        // (`if c then continue end` and `if not c then` around the rest of the loop are one jump,
        // but the lines of the former leave room for it)
        if self.nested == 0
            && !no_else
            && pre_empty
            && else_pc == end_pc
            && self.loops.last().is_some_and(|l| l.cont == end_pc)
            && self.has_lines_between(then_index - 1, then_index)
        {
            self.kept = true;
            if self.keep {
                self.loops.last_mut().unwrap().continued = true;
                self.body.push(Stmt::If { cond: tidy_condition(negate(cond)), then_body: vec![Stmt::Continue], else_body: Vec::new(), after: After::Unknown, at });
                return Ok(then_index);
            }
        }
        let first = then_index.saturating_sub(1);
        let normalize = |t: usize| self.normalize(t, first, end, exits);
        // then [then_index, then_end), else [else_range), and where they meet
        let (then_end, else_range, join) = if else_pc == end_pc {
            (end, None, end)
        } else if no_else {
            let else_index = self.idx(else_pc)?;
            (else_index, None, else_index)
        } else {
            let else_index = self.idx(else_pc)?;
            let last = self.insns[else_index - 1];
            match (last.op, last.target()) {
                // an inlined body's early `return` (see `sandbox`): the then branch returns
                (Op::JUMP | Op::JUMPX, Some(t)) if else_index - 1 >= then_index && self.returns_to(t) => {
                    (else_index, None, else_index)
                }
                // (a `break` or `continue` ending the then branch is no jump over an else)
                (Op::JUMP | Op::JUMPX, Some(t)) if else_index - 1 >= then_index && t > else_pc && normalize(t) < FAR => {
                    let joined = normalize(t);
                    if joined > end_pc {
                        return Err(self.unsupported("an else branch past its region"));
                    }
                    let join = if joined == end_pc { end } else { self.idx(joined)? };
                    (else_index - 1, Some((else_index, join)), join)
                }
                // no jump over an else: a then branch that returns, or no else at all
                _ => (else_index, None, else_index),
            }
        };

        // registers a branch writes and something after the join reads are one variable on
        // both paths, declared before the `if`
        let mut written = Regs::default();
        for i in then_index..then_end {
            written = written.union(self.effects[i].1);
        }
        if let Some((s, e)) = else_range {
            for i in s..e {
                written = written.union(self.effects[i].1);
            }
        }
        let live = self.live_in.get(join).copied().unwrap_or_default();
        let joined = written.intersect(live).iter().collect::<Vec<_>>();
        for &r in &joined {
            let live = self.live_in.get(then_index).is_some_and(|l| l.has(r)) || else_range.is_some_and(|(s, _)| self.live_in.get(s).is_some_and(|l| l.has(r)));
            // (without an else, what it held before is still read when the test fails)
            self.join_variable(r, live, live || else_range.is_none())?;
        }
        let to = else_range.map_or(then_end, |(_, e)| e);
        self.joins.push(Join { regs: joined, from: then_index, to });
        let before = self.slots.clone();
        // which locals closures share is per path too: a branch that returns closes them
        // (CLOSEUPVALS) on its way out, which says nothing about the code after the `if`
        let by_ref_before = self.by_ref.clone();
        // (and so is which ones a closure copied)
        let by_value_before = self.by_value.clone();
        let then_exits = if then_end == end { exits.to_vec() } else { self.exits_from(then_end) };
        let then_body = self.sub_body(|l| {
            l.block(then_index, then_end, &then_exits)?;
            l.flush_branch()
        });
        let then_body = match then_body {
            Ok(b) => b,
            Err(e) => {
                self.joins.pop();
                return Err(e);
            }
        };
        let then_slots = std::mem::replace(&mut self.slots, before);
        let ref_len = by_ref_before.len();
        let value_len = by_value_before.len();
        let mut then_by_ref = std::mem::take(&mut self.by_ref);
        let mut then_by_value = std::mem::take(&mut self.by_value);
        let mut restored_ref = by_ref_before;
        if then_by_ref.len() > ref_len {
            restored_ref.extend_from_slice(&then_by_ref[ref_len..]);
        }
        let mut restored_value = by_value_before;
        if then_by_value.len() > value_len {
            restored_value.extend_from_slice(&then_by_value[value_len..]);
        }
        self.by_ref = restored_ref;
        self.by_value = restored_value;
        then_by_ref.truncate(ref_len);
        then_by_value.truncate(value_len);
        let mut else_body = Vec::new();
        if let Some((s, e)) = else_range {
            let else_exits = if e == end { exits.to_vec() } else { self.exits_from(e) };
            match self.sub_body(|l| {
                l.block(s, e, &else_exits)?;
                l.flush_branch()
            }) {
                Ok(b) => else_body = b,
                Err(e) => {
                    self.joins.pop();
                    return Err(e);
                }
            }
        }
        let (then_returns, else_returns) = (then_body.last().is_some_and(Stmt::terminates), else_body.last().is_some_and(Stmt::terminates));
        for l in 0..value_len {
            self.by_value[l] |= then_by_value[l];
        }
        for l in 0..ref_len {
            let (then_ref, else_ref) = (then_by_ref[l], self.by_ref[l]);
            self.by_ref[l] = if then_returns {
                else_ref
            } else if else_returns {
                then_ref
            } else {
                then_ref || else_ref
            };
        }
        for r in 0..self.slot_len {
            let then = then_slots[r];
            let other = self.slots[r];
            self.slots[r] = if then_returns {
                other
            } else if else_returns || then == other {
                then
            } else {
                Slot::Free
            };
        }
        let joined = self.joins.pop().map(|j| j.regs).unwrap_or_default();
        for r in joined {
            if let Slot::Local(l) = self.slots[r as usize] {
                self.bare.retain(|&b| b != l);
            }
        }
        let after = if else_range.is_none() && then_returns { self.after(then_index, then_end) } else { After::Unknown };
        self.body.push(Stmt::If { cond: tidy_condition(cond), then_body, else_body, after, at });
        Ok(join)
    }

    // How the source went on after an `if` whose then branch, insns[from..to), leaves. From O1 up
    // the jump over an `else` that ends the function is a RETURN, on the line of whatever came
    // before it, while a `return` in the source has its own. And between a branch and an
    // `elseif` there is no line for an `end`.
    fn after(&self, from: usize, to: usize) -> After {
        let Some(next) = self.insns.get(to) else { return After::Unknown };
        let last = self.insns[to.saturating_sub(1)];
        // (the branch's own last instruction; closing the locals it shares belongs to leaving it)
        let before = (from..to.saturating_sub(1)).rev().find(|&k| self.insns[k].op != Op::CLOSEUPVALS);
        // (what it returns was a variable already, which the other way still needs: worked out for
        // it, it'd be a `return` of its own)
        let live = self.live_in.get(to).copied().unwrap_or_default();
        let bare = before.filter(|_| last.op == Op::RETURN && last.b != 0 && liveness::reads(&last).iter().all(|r| live.has(r)));
        let Some(lines) = &self.proto.lines else {
            // (at O0 a jump to a RETURN stays one, so a RETURN was written out. From O1 up, one of
            // values that the function also ends in is such a jump 80% of the time in scripts
            // with line info)
            let threaded = || !self.jumps.iter().any(|&(t, k)| is_jump(self.insns[k].op) && self.idx(t).is_ok_and(|t| self.insns.get(t).is_some_and(|i| i.op == Op::RETURN)));
            return if bare.is_some() && threaded() { After::Else } else { After::Guess };
        };
        let line = |k: usize| lines.get(self.insns[k].pc).copied().unwrap_or(0);
        if from == 0 || to <= from || line(to - 1) <= line(from - 1) {
            return After::Unknown;
        }
        let close = lines.get(next.pc) == Some(&(line(to - 1) + 1));
        if bare.is_some_and(|k| line(k) == line(to - 1)) {
            if close && last.b > 1 { After::SharedElseif } else { After::Else }
        } else if close {
            After::Elseif
        } else {
            After::Unknown
        }
    }

    // the end of a branch: what it left pending runs inside it
    fn flush_branch(&mut self) -> Result<(), Error> {
        let constants = self
            .pending
            .iter()
            .filter(|p| p.span == Span::One && matches!(&p.value, Value::Expr(e) if pure_constant(e)))
            .map(|p| (p.id, p.reg))
            .collect::<Vec<_>>();
        for (id, reg) in constants {
            self.pending.retain(|p| p.id != id);
            self.slots[reg as usize] = Slot::Free;
        }
        self.flush()
    }

    // ---- value regions: `x and y`, `x or y`, `if c then a else b`, `a < b` as a value ----

    // A test whose paths all meet again with one temporary register holding the result, and
    // no statements on the way, is an expression. Each path is lifted in a fork of the state;
    // anything that doesn't fit puts everything back and the caller makes an `if` of it.
    fn value_region(&mut self, first: usize, end: usize) -> Result<Option<usize>, Error> {
        let from = self.from.min(first);
        let insn = self.insns[first];
        let Some(mut join) = insn.target() else { return Ok(None) };
        if let Some(at) = self.returned_choice(first, join) {
            join = at;
        }
        let mut k = first + 1;
        while k < self.insns.len() && self.insns[k].pc < join {
            let i = self.insns[k];
            let target = match i.op {
                Op::JUMP | Op::JUMPX => i.target(),
                Op::LOADB if i.c != 0 => i.target(),
                op if is_test(op) => i.target(),
                _ if is_expression(&i) => None,
                // a copy of the RETURN at the join (checked below), which Luau put in place of
                // a jump to it
                Op::RETURN if i.b != 0 => None,
                // a call that may turn out to be an inlined function's body
                _ if self.inline.is_some_and(|c| c.callees[self.proto_id].contains_key(&k)) && !self.inlining_off => None,
                _ => return Ok(None),
            };
            if let Some(t) = target {
                if t <= i.pc {
                    return Ok(None);
                }
                join = join.max(t);
            }
            k += 1;
        }
        let Some(&join_index) = self.index_of.get(join).filter(|&&j| j != usize::MAX && j <= end) else {
            if self.trace {
                eprintln!("       no value region at {}: join {join} past the region", insn.pc);
            }
            return Ok(None);
        };
        if (first + 1..join_index).any(|k| self.insns[k].op == Op::RETURN && !self.join_return(&self.insns[k], join)) {
            return Ok(None);
        }
        if self.ret.as_ref().is_some_and(|r| !r.values_to_end && r.ends.contains(&join)) {
            return Ok(None);
        }
        let mut written = Regs::default();
        for i in first..join_index {
            written = written.union(self.effects[i].1);
        }
        // (`x and y` tests the temporary it leaves its result in, and writes y there too)
        let live = self.live_in.get(join_index).copied().unwrap_or_default();
        let mut results = written.intersect(live).iter().collect::<Vec<_>>();
        // a value nothing reads still has to be computed: the register the last instruction
        // before the join writes
        if results.is_empty() && join_index > first + 1 {
            results = self.effects[join_index - 1].1.iter().collect();
        }
        let [result] = results[..] else {
            if self.trace {
                eprintln!("       no value region at {}: results {results:?}", insn.pc);
            }
            return Ok(None);
        };
        // A register that has its value and gets another one only on some ways through is a
        // variable an `if` assigns (`n = 0; if c then n += 1 end`), not a conditional value:
        // the compiler gives each side of those its own write. Written as one, it would copy what
        // the variable held into each side, and work it out after the test instead of before.
        // Two values do start like that: `x and y` tests its own result, and a comparison's
        // `false` is there first
        let preset = |k: usize| match (first..k).rev().find(|&j| liveness::writes(&self.insns[j]).has(result)) {
            Some(j) => self.insns[j].op == Op::LOADB,
            None => matches!(self.slots[result as usize], Slot::Pending(id) if matches!(&self.pending[self.index_of(id)].value, Value::Expr(e) if matches!(**e, Expr::Bool(_)))),
        };
        let own = |i: &Insn| matches!(i.op, Op::JUMPIF | Op::JUMPIFNOT) && i.a == result;
        // (whether what the register holds before each instruction can still be there at the join)
        // (and whether it can be replaced on the way there)
        let mut stays = vec![false; join_index - first + 1];
        let mut replaced = stays.clone();
        stays[join_index - first] = true;
        for k in (first..join_index).rev() {
            let i = &self.insns[k];
            let on = !matches!(i.op, Op::JUMP | Op::JUMPX) && !(i.op == Op::LOADB && i.c != 0) && stays[k + 1 - first];
            let away = i.target().and_then(|t| self.index_of.get(t)).is_some_and(|&t| t > k && t <= join_index && stays[t - first]);
            let writes = liveness::writes(i).has(result);
            stays[k - first] = i.op == Op::RETURN || !writes && (on || away);
            let falls = !matches!(i.op, Op::JUMP | Op::JUMPX | Op::RETURN) && !(i.op == Op::LOADB && i.c != 0);
            let ahead = |s: &[bool]| falls && s[k + 1 - first] || i.target().and_then(|t| self.index_of.get(t)).is_some_and(|&t| t > k && t <= join_index && s[t - first]);
            replaced[k - first] = writes || ahead(&replaced);
        }
        if (first..join_index).any(|k| is_test(self.insns[k].op) && !own(&self.insns[k]) && stays[k - first] && replaced[k - first] && self.live_in[k].has(result) && !preset(k)) {
            if self.trace {
                eprintln!("       no value region at {}: R{result} is a variable", insn.pc);
            }
            self.assigned_at = first;
            return Ok(None);
        }
        // a value that's tested in the result's own register, but never is the result, was in a
        // variable: `x and y` would leave it there, and anything else is worked out above it
        if own(&insn)
            && !stays[0]
            && self.nested == 0
            && !self.chunk.laid_out
            && let Slot::Pending(id) = self.slots[result as usize]
            && self.pending[..=self.index_of(id)].iter().all(|p| p.span == Span::One)
        {
            self.kept = true;
            if self.keep {
                self.flush_oldest(self.index_of(id) + 1)?;
            }
        }
        // a value still pending in the result register that the region never reads is
        // settled before it starts (it still has to be evaluated, just not in here), and before
        // the target is chosen: settling a pending assignment leaves the local in the register
        if let Slot::Pending(_) = self.slots[result as usize]
            && !self.live_in[first].has(result)
        {
            self.clear(result)?;
        }
        // A region can compute a local's new value (`x = x and y`). While it runs, a pending
        // copy of the local's current value stands in the register; its value is assigned
        // after. Not for a local some closure can assign mid-region.
        let mut target = None;
        if let Slot::Local(l) = self.slots[result as usize]
            && self.nested == 0
            // (`x = x or y` works on a copy of x)
            && (self.bare.contains(&l) || self.is_else_apart(first, join_index) || own(&insn) && !self.chunk.laid_out && insn.target() == Some(join))
        {
            self.kept = true;
            if self.keep {
                self.assigned_at = first;
                return Ok(None);
            }
        }
        if let Slot::Local(l) = self.slots[result as usize] {
            // an open capture would see a write the region makes before running more code; a
            // write that is each path's last step (`x = a < b`) it can't tell apart
            let last_steps = (first..join_index).all(|k| {
                let i = self.insns[k];
                !liveness::writes(&i).has(result)
                    || (i.op == Op::LOADB && i.c != 0 && i.target() == Some(join))
                    || self.pc_at(k + 1) == join
                    || matches!(self.insns.get(k + 1), Some(n) if matches!(n.op, Op::JUMP | Op::JUMPX) && n.target() == Some(join))
            });
            if self.by_ref[l as usize] && !last_steps {
                if self.trace {
                    eprintln!("       no value region at {}: result R{result} is captured", insn.pc);
                }
                return Ok(None);
            }
            if self.assigns(result).is_none() && !self.live_in[first].has(result) {
                self.release(result);
            } else {
                target = Some(l);
            }
        }
        // and so is one in any other register the region overwrites without reading (a dead
        // local's initializer whose register a branch reuses for a temporary)
        for r in written.iter() {
            if r != result && matches!(self.slots[r as usize], Slot::Pending(_)) && !self.live_in[first].has(r) {
                self.clear(r)?;
            }
        }
        // the same goes for a value worked out before the region that a way through reads from the
        // result's own register (`n = a + b; if c then n += 1 else n += 2 end`)
        if !liveness::reads(&insn).has(result)
            && let Slot::Pending(id) = self.slots[result as usize]
            && !matches!(&self.pending[self.index_of(id)].value, Value::Expr(e) if duplicable(e))
            && [Some(first + 1), insn.target().and_then(|t| self.index_of.get(t).copied())].into_iter().flatten().any(|k| self.live_in.get(k).is_some_and(|l| l.has(result)))
        {
            self.assigned_at = first;
            return Ok(None);
        }
        // older values the region reads (besides what the first test consumes) are locals by
        // then: they were evaluated before it, and reading them out of order inside it would
        // take a statement
        let mut written_before = Regs::default();
        let mut from_outside = Regs::default();
        for i in first + 1..join_index {
            from_outside = from_outside.union(liveness::reads(&self.insns[i]).without(written_before));
            written_before = written_before.union(liveness::writes(&self.insns[i]));
        }
        let newest = from_outside
            .iter()
            .filter(|&r| r != result)
            .filter_map(|r| match self.slots[r as usize] {
                Slot::Pending(id) => Some(self.index_of(id)),
                _ => None,
            })
            .max();
        if let Some(index) = newest {
            self.flush_oldest(index + 1)?;
        }
        // so is the closure of a function inlined in it: a call made back reads it, and it
        // can't become a local from inside an expression
        if let Some(ctx) = self.inline
            && !self.inlining_off
        {
            let callees = (first..join_index).filter_map(|k| ctx.callees[self.proto_id].get(&k)).flatten().copied().collect::<Vec<_>>();
            let closure = self.pending.iter().rposition(|p| p.span == Span::One && matches!(&p.value, Value::Expr(e) if matches!(&**e, Expr::Closure(c) if callees.contains(&c.proto))));
            if let Some(index) = closure {
                self.flush_oldest(index + 1)?;
            }
        }

        let start = self.snapshot();
        if let Some(l) = target {
            self.slots[result as usize] = Slot::Free;
            if self.live_in[first].has(result) {
                self.push(result, Span::One, Value::Expr(Expr::Local(l).into()))?;
            }
        }
        // paths that join again get copied into every branch of the expression: past a few
        // times the size of the code, statements say it better (and linearly)
        // (only the outermost region is judged: one inside another is part of its value)
        let allow_big = self.allow_big;
        let cap = self.region_cap;
        if self.regions == 0 {
            // (a value allowed to be big still gets a bound, just a generous one)
            let len = join_index - first;
            self.region_cap = if allow_big { 64 * len + 100_000 } else { 8 * len + 200 };
        }
        self.allow_big = true;
        self.regions += 1;
        let paths = self.value_paths(first, join, result);
        self.regions -= 1;
        self.allow_big = allow_big;
        self.region_cap = cap;
        let paths = match paths {
            Ok(Some(expr)) if !allow_big && expr_size(&expr) > 8 * (join_index - first) + 200 => {
                self.too_big = Some(first);
                if self.trace {
                    eprintln!("       value region at {} would copy paths: statements instead", insn.pc);
                }
                Ok(None)
            }
            other => other,
        };
        match paths {
            Ok(Some(expr)) => {
                if self.regions == 0 {
                    for (local, value) in std::mem::take(&mut self.hoisted) {
                        self.declare_local(local);
                        self.body.push(Stmt::Local { locals: vec![local], values: Vec::new().into() });
                        self.body.push(Stmt::Assign { targets: vec![Expr::Local(local)], values: vec![value].into() });
                    }
                }
                match target {
                    Some(l) => {
                        self.slots[result as usize] = Slot::Local(l);
                        self.write(result, expr)?;
                    }
                    None => {
                        if let Some(form) = self.region_form.take() {
                            self.exact.push((self.next_id, expr.clone(), form));
                        }
                        self.push(result, Span::One, Value::Expr(expr.into()))?;
                        let pushed = self.pending.last_mut().unwrap();
                        (pushed.from, pushed.to) = (from.min(pushed.from), join_index - 1);
                    }
                }
                Ok(Some(join_index))
            }
            failed => {
                if self.trace {
                    let why = match failed {
                        Err(e) => e.to_string(),
                        _ => "no expression shape".into(),
                    };
                    eprintln!("       value region at {} ({first}..{join}) failed: {why}", insn.pc);
                }
                self.restore(&start);
                Ok(None)
            }
        }
    }

    // `return if c then a else b` and `if c then return a end return b` are the same but for where
    // c is worked out, above the register the choice goes to or in it, and the lines. When the
    // test at `first` starts the former, the pc of its last RETURN
    fn returned_choice(&mut self, first: usize, other: usize) -> Option<usize> {
        if self.chunk.laid_out || self.nested > 0 {
            return None;
        }
        let other = self.idx(other).ok()?;
        let ends = |k: usize| self.insns.get(k).filter(|i| i.op == Op::RETURN && i.b == 2);
        let result = ends(other.checked_sub(1)?)?.a;
        if other < first + 3 || self.slots[result as usize] != Slot::Free {
            return None;
        }
        let mut end = other;
        let mut reach = other;
        loop {
            let i = self.insns.get(end)?;
            if is_test(i.op) {
                reach = reach.max(self.idx(i.target()?).ok().filter(|&t| t > end)?);
            } else if ends(end).is_some_and(|i| i.a == result) {
                if end >= reach {
                    break;
                }
            } else if !is_expression(i) {
                return None;
            }
            end += 1;
        }
        let live = self.live[first];
        let tested = liveness::reads(&self.insns[first]).iter().filter(|&r| r >= result && !live.has(r) && matches!(self.slots[r as usize], Slot::Pending(_))).min();
        let chosen = match tested {
            Some(r) => r > result,
            None => {
                let line = |k: usize| self.proto.lines.as_ref().and_then(|l| l.get(self.insns[k].pc)).copied();
                let (test, a, b) = (line(first)?, line(other - 1)?, line(other)?);
                test == a && a == b || test + 1 == a && a + 1 == b && !(other..end).any(|k| is_test(self.insns[k].op))
            }
        };
        if !chosen {
            return None;
        }
        self.kept = true;
        self.keep.then(|| self.insns[end].pc)
    }

    // whether there's room for an `else` between the two values the region at `first` chooses from:
    // they're a statement's then
    fn is_else_apart(&self, first: usize, join: usize) -> bool {
        let line = |k: usize| self.proto.lines.as_ref().and_then(|l| l.get(self.insns[k].pc)).copied().unwrap_or(0);
        let over = (first + 1..join).find(|&k| self.insns[k].op == Op::JUMP && self.insns[k].target() == Some(self.pc_at(join)));
        !self.chunk.laid_out && over.is_some_and(|k| line(k) > line(first) && line(k + 1) > line(k) + 1)
    }

    fn value_paths(&mut self, first: usize, join: usize, result: u8) -> Result<Option<Expr>, Error> {
        let test = self.test(first, Some(result))?;
        // whatever the first test made pending runs before the region, so it may flush; the
        // paths after it may not
        let fork = self.snapshot();
        let base = self.pending.iter().map(|p| p.id).collect::<Vec<_>>();
        let old = match self.slots[result as usize] {
            Slot::Pending(id) => Some(id),
            _ => None,
        };
        let mut budget = 2000;
        let fall = self.value_path(first + 1, join, result, &fork, &base, old, &mut budget)?;
        let fall_captured = self.captured();
        self.rewind(&fork)?;
        if let Some(id) = test.subject {
            self.push(result, Span::One, Value::Expr(Expr::Tested(id).into()))?;
        }
        let target = self.idx(self.insns[first].target().unwrap())?;
        let jump = self.value_path(target, join, result, &fork, &base, old, &mut budget)?;
        let jump_captured = self.captured();
        self.rewind(&fork)?;
        self.add_captured(&fall_captured);
        self.add_captured(&jump_captured);
        let compared = self.insns[first + 1].op == Op::LOADB && self.insns[first + 1].c != 0;
        let tree = Tree::Test { pred: test.pred, jump_when: test.jump_when, subject: test.subject, compared, start: first, fall: Box::new(fall), jump: Box::new(jump) };
        // (rewriting can copy code, so there only what it says counts)
        let exact = if self.nested == 0 && !self.chunk.laid_out { build_exact(&tree).filter(|v| !matches!(&v.expr, Expr::Tested(_))) } else { None };
        let Some(mut expr) = build_value(tree) else { return Ok(None) };
        self.region_form = None;
        if let Some(exact) = exact {
            if exact.expr != expr {
                self.kept = true;
                if self.keep {
                    expr = exact.expr.clone();
                }
            }
            self.region_form = Some(exact);
        }
        // the result register's old value, if the region started from one, is part of it now
        if let Some(id) = old {
            self.pending.retain(|p| p.id != id);
            self.slots[result as usize] = Slot::Free;
        }
        Ok(Some(expr))
    }

    #[allow(clippy::too_many_arguments)]
    fn value_path(
        &mut self,
        mut i: usize,
        join: usize,
        result: u8,
        fork: &Snapshot,
        base: &[u64],
        old: Option<u64>,
        budget: &mut usize,
    ) -> Result<Tree, Error> {
        let mut start = i;
        while let Some(insn) = self.insns.get(start).filter(|i| matches!(i.op, Op::JUMP | Op::JUMPX) && i.pc < join) {
            start = self.idx(insn.target().unwrap())?;
        }
        let first_id = self.next_id;
        loop {
            *budget = budget.checked_sub(1).ok_or_else(|| self.unsupported("value region too large"))?;
            let insn = *self.insns.get(i).ok_or_else(|| self.unsupported("value region runs off the end"))?;
            if insn.pc == join {
                return self.path_value(result, base, old, start, first_id);
            }
            if insn.pc > join {
                return Err(self.unsupported("value path past its join"));
            }
            if self.join_return(&insn, join) {
                self.enter(i)?;
                return self.path_value(result, base, old, start, first_id);
            }
            self.enter(i)?;
            // (a hoisted literal adds a name but no statement here)
            let clean = |l: &Self| l.body.len() == fork.body && l.names.len() - l.hoisted.len() == fork.names - fork.hoisted;
            let join_index = self.idx(join)?;
            if let Some(n) = self.try_inline(i, join_index)? {
                if !clean(self) {
                    return Err(self.unsupported("statement inside an expression"));
                }
                i += n;
                continue;
            }
            // an `x and y` of its own inside this path is just a value here
            if is_test(insn.op) && insn.a != result {
                let join_index = self.idx(join)?;
                if let Some(next) = self.value_region(i, join_index)? {
                    if !clean(self) {
                        return Err(self.unsupported("statement inside an expression"));
                    }
                    i = next;
                    continue;
                }
                // (a statement, then, and there's no room for one here)
                if self.assigned_at == i {
                    return Err(self.unsupported("an assignment inside an expression"));
                }
            }
            if is_test(insn.op) {
                if let Some(n) = self.dropped_test(i)? {
                    if !clean(self) {
                        return Err(self.unsupported("statement inside an expression"));
                    }
                    i += n;
                    continue;
                }
                let test = self.test(i, Some(result))?;
                if !clean(self) {
                    return Err(self.unsupported("statement inside an expression"));
                }
                // (each way on from here would work out for itself what was worked out before
                // the test, and after it)
                let early = |p: &Pending| {
                    !base.contains(&p.id) && Some(p.id) != test.subject && Some(p.id) != old && !matches!(&p.value, Value::Expr(e) if duplicable(e))
                };
                if self.pending.iter().any(early) {
                    return Err(self.unsupported("a value made before a test inside an expression"));
                }
                let here = self.snapshot();
                let fall = self.value_path(i + 1, join, result, fork, base, old, budget)?;
                let fall_captured = self.captured();
                self.rewind(&here)?;
                if let Some(id) = test.subject {
                    self.push(result, Span::One, Value::Expr(Expr::Tested(id).into()))?;
                }
                let target = self.idx(insn.target().unwrap())?;
                let jump = self.value_path(target, join, result, fork, base, old, budget)?;
                let jump_captured = self.captured();
                self.rewind(&here)?;
                self.add_captured(&fall_captured);
                self.add_captured(&jump_captured);
                let compared = self.insns.get(i + 1).is_some_and(|n| n.op == Op::LOADB && n.c != 0);
                return Ok(Tree::Test { pred: test.pred, jump_when: test.jump_when, subject: test.subject, compared, start, fall: Box::new(fall), jump: Box::new(jump) });
            }
            match insn.op {
                Op::JUMP | Op::JUMPX => i = self.idx(insn.target().unwrap())?,
                Op::LOADB if insn.c != 0 => {
                    self.write(insn.a, Expr::Bool(insn.b != 0))?;
                    i = self.idx(insn.target().unwrap())?;
                }
                _ => i += self.step(i)?,
            }
            if !clean(self) {
                return Err(self.unsupported("statement inside an expression"));
            }
        }
    }

    // what a path through a region that started at `start` gives
    fn path_value(&mut self, result: u8, base: &[u64], old: Option<u64>, start: usize, first_id: u64) -> Result<Tree, Error> {
        let id = if let Slot::Pending(id) = self.slots[result as usize] { id } else { u64::MAX };
        let e = self.region_value(result, base, old)?;
        let exact = self.exact.iter().rev().find(|(i, shown, _)| *i == id && *shown == e).map(|(_, _, x)| Box::new(Exact { start, before: id < first_id, ..x.clone() }));
        Ok(Tree::Value(e, start, id < first_id, exact))
    }

    // whether insn is a copy of the RETURN at a value region's join: returning there is the
    // same as going to the join and returning
    fn join_return(&self, insn: &Insn, join: usize) -> bool {
        let at_join = self.index_of.get(join).and_then(|&j| self.insns.get(j));
        insn.op == Op::RETURN && insn.b != 0 && at_join.is_some_and(|r| r.op == Op::RETURN && r.a == insn.a && r.b == insn.b)
    }

    // at the join: the result register holds the newest pending value and everything else
    // is as the region found it
    fn region_value(&mut self, result: u8, base: &[u64], old: Option<u64>) -> Result<Expr, Error> {
        let Slot::Pending(id) = self.slots[result as usize] else { return Err(self.unsupported("no value at the join")) };
        let ids = self.pending.iter().map(|p| p.id).filter(|&p| p != id).collect::<Vec<_>>();
        let expected = base.iter().copied().filter(|&p| Some(p) != old).collect::<Vec<_>>();
        if ids != expected || self.pending.last().map(|p| p.id) != Some(id) {
            return Err(self.unsupported("a value region that leaves other values behind"));
        }
        match &self.pending.last().unwrap() {
            Pending { span: Span::One, value: Value::Expr(e), .. } if expr_size(e) > self.region_cap => {
                Err(self.unsupported("value region too large"))
            }
            Pending { span: Span::One, value: Value::Expr(e), .. } => Ok((**e).clone()),
            Pending { span: Span::One, value: Value::Table(fields, ..), .. } => Ok(table(fields.as_ref().clone())),
            _ => Err(self.unsupported("a value region ending in a value list")),
        }
    }
}


// ---- loops ----
// Each loop is one range closed by its back-edge (FORNLOOP, FORGLOOP or JUMPBACK). `break`
// jumps to just past it (Luau threads that through JUMPs), `continue` to the back-edge.
impl Lifter<'_> {
    // a backward jump to here from inside the region: a while or repeat loop starts here
    fn back_edge(&self, head: usize, end: usize) -> Option<usize> {
        self.jumps_back_to.iter().find(|(h, _)| *h == head)?.1.iter().rev().copied().find(|&b| b >= head && b < end)
    }

    // Lifts a loop's body. Registers it writes that the next iteration or the code after the
    // loop reads are one variable around it, declared before it, like a branch's joins.
    fn loop_body(
        &mut self,
        start: usize,
        back: usize,
        exit: usize,
        breaks: Vec<usize>,
        internal: Regs,
        vars: &[(u8, u32)],
        far: &Far,
        until: Option<usize>,
    ) -> Result<(Vec<Stmt>, bool, usize), Error> {
        self.flush()?;
        let mut written = Regs::default();
        for i in start..back {
            written = written.union(self.effects[i].1);
        }
        let mut live = self.live_in[start].union(self.live_in.get(exit).copied().unwrap_or_default());
        if let Some((_, landing, _)) = far {
            live = live.union(self.live_in.get(*landing).copied().unwrap_or_default());
        }
        let mut joined = written.intersect(live).without(internal);
        // the loop's own registers (a generic for's iterator state) are free again past its end and
        // where a far exit lands, and the code there can read them: a way out that writes one (a
        // copy of what follows the loop, in rewritten code) writes a variable from before the loop
        let mut own = Regs::default();
        for &(r, _) in vars {
            own.add(r as usize);
        }
        let mut after = self.live_in.get(exit).copied().unwrap_or_default();
        if let Some((_, landing, _)) = far {
            after = after.union(self.live_in.get(*landing).copied().unwrap_or_default());
        }
        joined = joined.union(written.intersect(after).intersect(internal).without(own));
        // (what the loop itself left in them, a limit or a step, no source can say)
        if written.intersect(after).intersect(own) != Regs::default() || after.intersect(internal).without(written) != Regs::default() {
            return Err(self.unsupported("a loop's own registers read past the loop"));
        }
        // a variable a closure in the loop captured, still open when the next round starts, is the
        // same variable then: the closure sees what the next round writes to it
        for k in start..back {
            let c = self.insns[k];
            if c.op == Op::CAPTURE && c.a == 1 && written.has(c.b) && !internal.has(c.b) && self.open_at_end(k, start, back, c.b) {
                joined.add(c.b as usize);
            }
        }
        let joined = joined.iter().collect::<Vec<_>>();
        // `repeat ... until c` with a `continue` (which goes to c): what c reads from the body
        // has to be in variables on every path there, which only loop variables are
        if let Some(t) = until {
            let mut before_tail = Regs::default();
            for i in start..t {
                before_tail = before_tail.union(liveness::writes(&self.insns[i]));
            }
            if before_tail.intersect(self.live_in[t]).iter().any(|r| !joined.contains(&r)) {
                return Err(self.unsupported("an until condition reading the body's values"));
            }
        }
        // a register a closure in the loop captures, and the loop closes each time round, is a
        // new variable every iteration: it can't be one variable around the loop (the compiler
        // never asks for that; rewritten code can)
        for &r in &joined {
            let captured = (start..back).any(|k| self.insns[k].op == Op::CAPTURE && self.insns[k].a == 1 && self.insns[k].b == r);
            // (one on the way out, before a return or a jump past the loop, doesn't count)
            let leaves = |k: usize| {
                self.insns.get(k + 1).is_some_and(|n| n.op == Op::RETURN || matches!(n.op, Op::JUMP | Op::JUMPX) && n.target().is_some_and(|t| t >= self.pc_at(exit)))
            };
            let closed = (start..back).any(|k| self.insns[k].op == Op::CLOSEUPVALS && self.insns[k].a <= r && !leaves(k));
            // and one captured by value: the closure keeps the value it had then, where a variable
            // around the loop would show it every later iteration's value. The compiler captures
            // by value only a local that's never written again, so only rewritten code gets here
            let by_value = (start..back).any(|k| self.insns[k].op == Op::CAPTURE && self.insns[k].a == 0 && self.insns[k].b == r);
            if captured && closed || by_value {
                return Err(self.unsupported("a variable around a loop that each iteration captures anew"));
            }
        }
        for &r in &joined {
            let live = self.live_in.get(start).is_some_and(|l| l.has(r));
            let mut old_live = self.live_in.get(start).is_some_and(|l| l.has(r)) || self.live_in.get(exit).is_some_and(|l| l.has(r));
            if let Some((_, landing, _)) = far {
                old_live |= self.live_in.get(*landing).is_some_and(|l| l.has(r));
            }
            self.join_variable(r, live, old_live)?;
        }
        self.joins.push(Join { regs: joined, from: start, to: exit });
       let captures = (start..back).filter(|&k| self.insns[k].op == Op::CAPTURE && self.insns[k].a <= 1).map(|k| self.insns[k].b).collect();
        self.loop_captures.push(captures);
        let (far_pcs, flag) = match far {
            Some((pcs, _, flag)) => (pcs.clone(), Some(*flag)),
            None => (Vec::new(), None),
        };
        let cont = until.map_or(self.insns[back].pc, |t| self.pc_at(t));
        self.loops.push(LoopCtx { breaks, cont, continued: false, far: far_pcs, flag });
        let before = self.slots.clone();
        for &(reg, local) in vars {
            self.slots[reg as usize] = Slot::Local(local);
        }
        let exits = self.exits_from(back);
        // (with an until condition, the body and the condition lift apart: where one ends is
        // where a `continue` goes)
        let mut split = 0;
        let body = self.sub_body(|l| {
            for &(_, local) in vars {
                l.declare_local(local);
            }
            if let Some(t) = until {
                l.block(start, t, &[l.pc_at(t)])?;
                l.flush_branch()?;
                split = l.body.len();
                l.block(t, back, &exits)?;
            } else {
                l.block(start, back, &exits)?;
            }
            l.flush_branch()
        });
        let ctx = self.loops.pop().unwrap();
        self.joins.pop();
        self.loop_captures.pop();
        let body = body?;
        self.slots = before;
        Ok((body, ctx.continued, split))
    }

    // whether a variable captured at insns[from] can reach the loop's back edge without being
    // closed on the way (and is never closed for another round: that's one per iteration)
    fn open_at_end(&self, from: usize, start: usize, back: usize, reg: u8) -> bool {
        let closes = |k: usize| self.insns[k].op == Op::CLOSEUPVALS && self.insns[k].a <= reg;
        let mut seen = HashSet::default();
        let mut work = vec![from];
        let mut reaches = false;
        while let Some(k) = work.pop() {
            if k == back {
                reaches = true;
                continue;
            }
            if k < start || k > back || !seen.insert(k) {
                continue;
            }
            let i = &self.insns[k];
            if closes(k) || i.op == Op::RETURN {
                continue;
            }
            if let Some(t) = i.target().and_then(|t| self.index_of.get(t)) {
                work.push(*t);
            }
            if !matches!(i.op, Op::JUMP | Op::JUMPX | Op::JUMPBACK) && !(i.op == Op::LOADB && i.c != 0) {
                work.push(k + 1);
            }
        }
        // (a close on another way round makes it new each time there)
        reaches && !(start..back).any(|k| {
            closes(k) && !self.insns.get(k + 1).is_some_and(|n| n.op == Op::RETURN || matches!(n.op, Op::JUMP | Op::JUMPX) && n.target().is_some_and(|t| t > self.pc_at(back)))
        })
    }

    // Jumps from inside the loop past its end and past the code that follows it: an inlined
    // function `return`ing from inside a loop. One landing place is handled, through a flag
    // declared before the loop: `f = true; break` there, and the skipped code after the loop
    // in `if not f then ... end`.
    fn far_exits(&mut self, start: usize, back: usize, exit: usize, breaks: &[usize], end: usize, exits: &[usize]) -> Result<Far, Error> {
        let exit_pc = self.pc_at(exit);
        let mut pcs = Vec::new();
        let mut landing = None;
        // the enclosing loop's flag, when it leaves for the same place (a `return` from two
        // loops deep in an inlined function)
        let outer = self.loops.last().and_then(|l| Some((l.far.clone(), l.flag?)));
        for k in start..back {
            let Some(t) = self.insns[k].target() else { continue };
            // (an early `return` of a region lifted as a function body leaves from anywhere)
            if t <= exit_pc || breaks.contains(&t) || self.returns_to(t) {
                continue;
            }
            let index = if exits.contains(&t) { end } else { self.idx(t)? };
            let index = if index > end && outer.as_ref().is_some_and(|(far, _)| far.contains(&t)) { PROPAGATE } else { index };
            if (index > end && index != PROPAGATE) || landing.is_some_and(|l| l != index) {
                return Err(self.unsupported("a loop jumping out past more than its own end"));
            }
            landing = Some(index);
            if !pcs.contains(&t) {
                pcs.push(t);
            }
        }
        let Some(landing) = landing else { return Ok(None) };
        if landing == PROPAGATE {
            let (_, flag) = outer.expect("PROPAGATE only with an enclosing flag");
            return Ok(Some((pcs, PROPAGATE, flag)));
        }
        self.flush()?;
        let flag = self.new_local(u8::MAX, self.pc);
        self.declare_local(flag);
        self.body.push(Stmt::Local { locals: vec![flag], values: vec![Expr::Bool(false)].into() });
        Ok(Some((pcs, landing, flag)))
    }

    fn far_exit_stmts(&self) -> Result<Vec<Stmt>, Error> {
        // (a jump past the loop's end without the flag a far exit sets up: broken bytecode)
        let Some(flag) = self.loops.last().and_then(|l| l.flag) else {
            return Err(self.unsupported("a far exit from a loop without its flag"));
        };
        Ok(vec![Stmt::Assign { targets: vec![Expr::Local(flag)], values: vec![Expr::Bool(true)].into() }, Stmt::Break])
    }

    // after a loop with a far exit: the code it skips runs only when the loop ended normally
    fn after_far(&mut self, exit: usize, far: &Far, end: usize, exits: &[usize]) -> Result<usize, Error> {
        let Some((_, landing, flag)) = far else { return Ok(exit) };
        let (landing, flag) = (*landing, *flag);
        if landing == PROPAGATE {
            self.emit(Stmt::If { cond: Expr::Local(flag), then_body: vec![Stmt::Break], else_body: Vec::new(), after: After::Unknown, at: At(0) })?;
            return Ok(exit);
        }
        if landing > exit {
            let region_exits = if landing == end { exits.to_vec() } else { self.exits_from(landing) };
            let mut written = Regs::default();
            for i in exit..landing {
                written = written.union(self.effects[i].1);
            }
            let live = self.live_in.get(landing).copied().unwrap_or_default();
            let joined = written.intersect(live).iter().collect::<Vec<_>>();
            for &r in &joined {
                let live = self.live_in.get(exit).is_some_and(|l| l.has(r));
                let old_live = live || self.live_in.get(landing).is_some_and(|l| l.has(r));
                self.join_variable(r, live, old_live)?;
            }
            self.joins.push(Join { regs: joined, from: exit, to: landing });
            let before = self.slots.clone();
            let body = self.sub_body(|l| {
                l.block(exit, landing, &region_exits)?;
                l.flush_branch()
            });
            self.joins.pop();
            let body = body?;
            self.slots = before;
            let cond = Expr::Unary(UnOp::Not, Box::new(Expr::Local(flag)));
            self.emit(Stmt::If { cond, then_body: body, else_body: Vec::new(), after: After::Unknown, at: At(0) })?;
        }
        Ok(landing)
    }

    // where the loop's exits land; `start` is where the loop begins. When what follows the loop
    // is a RETURN, a jump from inside to an identical RETURN elsewhere (a jump the compiler
    // threaded through to the function's end) leaves the loop the same way
    fn breaks_from(&self, start: usize, exit: usize) -> Vec<usize> {
        let mut breaks = self.exits_from(exit);
        if let Some(&last) = breaks.last()
            && let Some(&i) = self.index_of.get(last)
            && let Some(ret) = self.insns.get(i).filter(|r| r.op == Op::RETURN && r.b != 0)
        {
            for (k, other) in self.insns.iter().enumerate() {
                if (k < start || k >= exit) && other.op == Op::RETURN && other.a == ret.a && other.b == ret.b && !breaks.contains(&other.pc) {
                    breaks.push(other.pc);
                }
            }
        }
        // a repeat's condition exits through the CLOSEUPVALS for its body's locals
        if let Some(i) = self.insns.get(exit)
            && i.op == Op::CLOSEUPVALS
        {
            breaks.extend(self.exits_from(exit + 1));
        }
        breaks
    }

    // whether a for loop's back-edge at pc `t` goes to the top of its body: the compiler threads
    // it through JUMPs there, and through one it then turned into a copy of the RETURN it led
    // to (`for ... do break end` right before a `break` out of an enclosing loop that ends
    // the function)
    fn back_to_top(&self, prep: usize, t: usize) -> bool {
        if self.exits_from(prep + 1).contains(&t) {
            return true;
        }
        let top = self.insns.get(prep + 1);
        let target = self.index_of.get(t).filter(|&&i| i != usize::MAX).and_then(|&i| self.insns.get(i));
        matches!((top, target), (Some(a), Some(b)) if a.op == Op::RETURN && b.op == Op::RETURN && a.a == b.a && a.b == b.b)
    }

    fn numeric_for(&mut self, prep: usize, end: usize, exits: &[usize]) -> Result<usize, Error> {
        let insn = self.insns[prep];
        let a = insn.a;
        // the FORNPREP's skip is threaded past JUMPs after the loop, so find the back-edge by
        // its registers: nested loops always use higher ones
        let Some(back) = (prep + 1..self.insns.len()).find(|&k| self.insns[k].op == Op::FORNLOOP && self.insns[k].a == a) else {
            return Err(self.unsupported("FORNPREP without its FORNLOOP"));
        };
        let exit = back + 1;
        // (the back-edge is threaded too: through JUMPs at the top of the body)
        if self.insns[back].op != Op::FORNLOOP || !self.insns[back].target().is_some_and(|t| self.back_to_top(prep, t)) {
            return Err(self.unsupported("FORNPREP without its FORNLOOP"));
        }
        // evaluated from, to, step: the order the source has them
        // (the loop instruction reads its registers on every iteration: that's the loop, not
        // a reason to keep the values in locals)
        let header = [a + 2, a, a + 1];
        let v = self.take_ignoring(&header, &header)?;
        let mut v = v.into_iter().map(|o| self.plain(o)).collect::<Result<Vec<_>, _>>()?.into_iter();
        let (from, to, step) = (v.next().unwrap(), v.next().unwrap(), v.next().unwrap());
        let step = (step != Expr::Number(1.0)).then_some(step);
        let var = self.new_local(a + 2, self.insns[prep + 1].pc);
        let line = self.line(self.from.min(prep), prep);
        let mut internal = Regs::default();
        internal.add_range(a as usize, a as usize + 3);
        let breaks = self.breaks_from(prep, exit);
        let far = self.far_exits(prep + 1, back, exit, &breaks, end, exits)?;
        let (body, _, _) = self.loop_body(prep + 1, back, exit, breaks, internal, &[(a + 2, var)], &far, None)?;
        self.emit(Stmt::NumericFor { var, from, to, step, body, at: line })?;
        self.after_far(exit, &far, end, exits)
    }

    fn generic_for(&mut self, prep: usize, end: usize, exits: &[usize]) -> Result<usize, Error> {
        let insn = self.insns[prep];
        let a = insn.a;
        let back = self.idx(insn.target().unwrap())?;
        let looping = self.insns[back];
        if looping.op != Op::FORGLOOP || !looping.target().is_some_and(|t| self.back_to_top(prep, t)) {
            return Err(self.unsupported("FORGPREP without its FORGLOOP"));
        }
        let exit = back + 1;
        // the generator, state and control: one call's three results, or values one by one
        if let Slot::Pending(id) = self.slots[a as usize]
            && matches!(self.pending[self.index_of(id)].span, Span::Many(3))
            && let newer = &self.pending[self.index_of(id) + 1..]
            && !newer.iter().all(|p| p.span == Span::One && matches!(&p.value, Value::Expr(e) if pure_constant(e)))
        {
            self.flush()?;
        }
        let start = match self.slots[a as usize] {
            Slot::Pending(id) => self.pending[self.index_of(id)].from.min(prep),
            _ => prep,
        };
        let line = self.line(start, prep);
        let values = match self.slots[a as usize] {
            Slot::Pending(id) if matches!(self.pending[self.index_of(id)], Pending { reg, span: Span::Many(3), .. } if reg == a) => {
                // (constants loaded after the call can as well come before it)
                self.flush_oldest(self.index_of(id))?;
                let pending = self.pending.remove(0);
                for r in a..a + 3 {
                    self.slots[r as usize] = Slot::Free;
                }
                let Value::Expr(e) = pending.value else { return Err(self.unsupported("generic for over a value list")) };
                vec![e.into_inner()]
            }
            _ => {
                let header = [a, a + 1, a + 2];
                let values = self.take_ignoring(&header, &header)?;
                let mut values = values.into_iter().map(|o| self.plain(o)).collect::<Result<Vec<_>, _>>()?;
                while values.len() > 1 && values.last() == Some(&Expr::Nil) {
                    values.pop();
                }
                values
            }
        };
        let count = (looping.aux & 0xff) as u8;
        let vars = (0..count).map(|k| (a + 3 + k, self.new_local(a + 3 + k, self.insns[prep + 1].pc))).collect::<Vec<_>>();
        let mut internal = Regs::default();
        internal.add_range(a as usize, a as usize + 3 + (count as usize).max(2));
        let breaks = self.breaks_from(prep, exit);
        let far = self.far_exits(prep + 1, back, exit, &breaks, end, exits)?;
        let (body, _, _) = self.loop_body(prep + 1, back, exit, breaks, internal, &vars, &far, None)?;
        let mut values = Values::from(values);
        values.at = line;
        self.emit(Stmt::GenericFor { vars: vars.iter().map(|v| v.1).collect(), values, body })?;
        self.after_far(exit, &far, end, exits)
    }

    // `while` and `repeat` are both one range closed by a JUMPBACK. Lifted as `while true`,
    // a leading `if c then break end` makes it `while not c`, and a trailing one (with no
    // `continue`, which would skip it) `repeat ... until c`; trailing continue tests before it
    // are the earlier parts of that condition.
    fn jumpback_loop(&mut self, head: usize, back: usize, end: usize, exits: &[usize]) -> Result<usize, Error> {
        let start = self.snapshot();
        match self.jumpback_loop_with(head, back, end, exits, None) {
            Ok(next) => Ok(next),
            Err(e) => {
                // a `continue` jumping to the loop's until condition
                let Some(t) = self.until_tail(head, back) else { return Err(e) };
                self.restore(&start);
                self.jumpback_loop_with(head, back, end, exits, Some(t)).map_err(|e2| {
                    if self.trace {
                        eprintln!("       loop at {} with its until condition at {}: {e2}", self.insns[head].pc, self.pc_at(t));
                    }
                    e
                })
            }
        }
    }

    // where a `repeat` loop's until condition starts, when the body jumps there: the run of
    // tests and expression code before the back edge, entered from before it only at its start
    fn until_tail(&self, head: usize, back: usize) -> Option<usize> {
        let back_pc = self.insns[back].pc;
        let mut t = back;
        while t > head + 1 && (is_test(self.insns[t - 1].op) || is_expression(&self.insns[t - 1])) {
            t -= 1;
        }
        // the first place in it that every jump into it from before goes to
        (t..back).find(|&ti| {
            let target = self.insns[ti].pc;
            let into = |k: usize| self.insns[k].target().filter(|&x| x >= target && x < back_pc);
            (head..ti).any(|k| into(k).is_some()) && (head..ti).all(|k| into(k).is_none_or(|x| x == target))
        })
    }

    fn jumpback_loop_with(&mut self, head: usize, back: usize, end: usize, exits: &[usize], until: Option<usize>) -> Result<usize, Error> {
        let exit = back + 1;
        let breaks = self.breaks_from(head, exit);
        let far = self.far_exits(head, back, exit, &breaks, end, exits)?;
        let (mut body, continued, split) = self.loop_body(head, back, exit, breaks, Regs::default(), &[], &far, until)?;
        if until.is_some() {
            // the condition is one `if c then break end` of its own
            let tail = body.split_off(split);
            let [Stmt::If { cond, then_body, else_body, .. }] = &tail[..] else { return Err(self.unsupported("an until condition that isn't one test")) };
            if !matches!(then_body[..], [Stmt::Break]) || !else_body.is_empty() || far.is_some() {
                return Err(self.unsupported("an until condition that isn't one test"));
            }
            self.emit(Stmt::Repeat { body, cond: cond.clone() })?;
            return self.after_far(exit, &far, end, exits);
        }
        let breaks_if = |s: Option<&Stmt>| matches!(s, Some(Stmt::If { then_body, else_body, .. }) if matches!(then_body[..], [Stmt::Break]) && else_body.is_empty());
        let stmt = if breaks_if(body.first()) {
            let Stmt::If { cond, at, .. } = body.remove(0) else { unreachable!() };
            Stmt::While { cond: tidy_condition(negate(cond)), body, at }
        } else if !continued && breaks_if(body.last()) {
            let Some(Stmt::If { cond, .. }) = body.pop() else { unreachable!() };
            Stmt::Repeat { body, cond }
        } else if let Some(cond) = trailing_until(&mut body) {
            Stmt::Repeat { body, cond }
        } else {
            Stmt::While { cond: Expr::Bool(true), body, at: At(0) }
        };
        self.emit(stmt)?;
        self.after_far(exit, &far, end, exits)
    }
}

pub(crate) fn negate(e: Expr) -> Expr {
    match e {
        Expr::Unary(UnOp::Not, inner) => *inner,
        e => Expr::Unary(UnOp::Not, Box::new(e)),
    }
}

// `while true do ... if c then continue end if d then break end end` asks c and d at the end of
// every round, as `repeat ... until not c and d` does. Another `continue` would skip them there
fn trailing_until(body: &mut Vec<Stmt>) -> Option<Expr> {
    fn only(s: &Stmt, wanted: &Stmt) -> bool {
        matches!(s, Stmt::If { then_body, else_body, .. } if else_body.is_empty() && matches!((&then_body[..], wanted), ([Stmt::Break], Stmt::Break) | ([Stmt::Continue], Stmt::Continue)))
    }
    fn has_continue(body: &[Stmt]) -> bool {
        body.iter().any(|s| match s {
            Stmt::Continue => true,
            Stmt::If { then_body, else_body, .. } => has_continue(then_body) || has_continue(else_body),
            Stmt::Do(body) => has_continue(body),
            _ => false,
        })
    }
    let (last, rest) = body.split_last()?;
    let tests = rest.iter().rev().take_while(|s| only(s, &Stmt::Continue)).count();
    let at = rest.len() - tests;
    if !only(last, &Stmt::Break) || tests == 0 || has_continue(&body[..at]) {
        return None;
    }
    let mut conds = body.split_off(at).into_iter().map(|s| match s {
        Stmt::If { cond, .. } => cond,
        _ => unreachable!(),
    });
    let first = conds.next()?;
    let mut until = tidy_condition(negate(first));
    for (k, cond) in conds.enumerate() {
        let cond = if k + 1 == tests { cond } else { tidy_condition(negate(cond)) };
        until = Expr::Binary(BinOp::And, Box::new(until), Box::new(cond));
    }
    Some(tidy_condition(until))
}

fn count_nots(e: &Expr) -> usize {
    match e {
        // (`x ~= y` has none)
        Expr::Unary(UnOp::Not, a) => !matches!(**a, Expr::Binary(BinOp::Eq | BinOp::Ne, ..)) as usize + count_nots(a),
        Expr::Binary(BinOp::And | BinOp::Or, a, b) => count_nots(a) + count_nots(b),
        _ => 0,
    }
}

// A condition with fewer `not`s. Only truthiness matters to a condition, so `not not x` is
// `x` here; De Morgan holds anywhere, as `not` always gives a boolean.
fn tidy_condition(e: Expr) -> Expr {
    match e {
        Expr::Unary(UnOp::Not, inner) => match *inner {
            Expr::Unary(UnOp::Not, x) => tidy_condition(*x),
            Expr::Binary(op @ (BinOp::And | BinOp::Or), a, b) => {
                let flipped = if op == BinOp::And { BinOp::Or } else { BinOp::And };
                let pushed = drop_literal_truth(flipped, tidy_condition(negate(*a.clone())), tidy_condition(negate(*b.clone())));
                let kept = Expr::Unary(UnOp::Not, Box::new(drop_literal_truth(op, tidy_condition(*a), tidy_condition(*b))));
                if count_nots(&pushed) <= count_nots(&kept) { pushed } else { kept }
            }
            other => Expr::Unary(UnOp::Not, Box::new(tidy_condition(other))),
        },
        Expr::Binary(op @ (BinOp::And | BinOp::Or), a, b) => drop_literal_truth(op, tidy_condition(*a), tidy_condition(*b)),
        e => e,
    }
}

// Only truth counts in a condition: `c and true` (an `if c then break end` whose break closes
// upvalues first reads as one) and `c or false` test just c
fn drop_literal_truth(op: BinOp, a: Expr, b: Expr) -> Expr {
    match (op, literal_truth(&b)) {
        (BinOp::And, Some(true)) | (BinOp::Or, Some(false)) => a,
        _ => Expr::Binary(op, Box::new(a), Box::new(b)),
    }
}

fn mentions(e: &Expr, l: u32) -> bool {
    let mut refs = Vec::new();
    expr_refs(e, &mut refs);
    refs.contains(&l)
}

fn literal_truth(e: &Expr) -> Option<bool> {
    match e {
        Expr::Bool(b) => Some(*b),
        Expr::Unary(UnOp::Not, inner) => literal_truth(inner).map(|t| !t),
        _ => None,
    }
}

// Each test sends control to two places: another test, the then branch, or the else branch.
// Luau's conditions are and/or trees, so a test whose successor has no other predecessor
// folds into it, until one test with then/else is left. No code is duplicated. When the
// folded-in test needs statements first (an inlined body), the pair goes through a flag:
// `a and b` is `local f = a; if f then <b's statements> f = b end`, in the same order.
impl Lifter<'_> {
    fn reduce_condition(&mut self, mut nodes: Vec<Option<CondNode>>) -> Option<(Vec<Stmt>, Expr)> {
        let not = |e: Expr| Expr::Unary(UnOp::Not, Box::new(e));
        // a test whose two ways lead to the same place (`x and nil` inside an `or`, which
        // folding leaves as a jump to the next instruction) only looks at a value. When looking
        // can't run anything, nothing depends on it, and the test goes
        while let Some(i) = (1..nodes.len())
            .find(|&i| matches!(&nodes[i], Some(n) if n.t == n.f && n.pre.is_empty() && inert(&n.pred)))
        {
            let to = nodes[i].take().unwrap().t;
            for n in nodes.iter_mut().flatten() {
                if n.t == Succ::Node(i) {
                    n.t = to;
                }
                if n.f == Succ::Node(i) {
                    n.f = to;
                }
            }
        }
        let mut scoped = Vec::new();
        loop {
            let mut changed = false;
            for a in 0..nodes.len() {
                let Some(node) = &nodes[a] else { continue };
                let preds = |b: usize, nodes: &[Option<CondNode>]| {
                    nodes.iter().flatten().filter(|n| n.t == Succ::Node(b) || n.f == Succ::Node(b)).count()
                };
                let (t, f) = (node.t, node.f);
                let merge = match (t, f) {
                    (Succ::Node(b), _) if preds(b, &nodes) == 1 => {
                        let nb = nodes[b].as_ref().unwrap();
                        if f == nb.f {
                            Some((b, true, false))
                        } else if f == nb.t {
                            Some((b, true, true))
                        } else {
                            None
                        }
                    }
                    (_, Succ::Node(b)) if preds(b, &nodes) == 1 => {
                        let nb = nodes[b].as_ref().unwrap();
                        if t == nb.t {
                            Some((b, false, false))
                        } else if t == nb.f {
                            Some((b, false, true))
                        } else {
                            None
                        }
                    }
                    _ => None,
                };
                let Some((b, through_true, negated)) = merge else { continue };
                let na = nodes[a].take().unwrap();
                let nb = nodes[b].take().unwrap();
                // (first, and_like): the combined truthiness is `first and b` or `first or b`
                let (first, and_like) = match (through_true, negated) {
                    // a truthy goes on to b, falsy agrees with b falsy: a and b
                    (true, false) => (na.pred, true),
                    // a falsy lands where b truthy does: (not a) or b
                    (true, true) => (not(na.pred), false),
                    // a truthy agrees with b truthy, falsy goes on to b: a or b
                    (false, false) => (na.pred, false),
                    // a truthy lands where b falsy does: (not a) and b
                    (false, true) => (not(na.pred), true),
                };
                let op = if and_like { BinOp::And } else { BinOp::Or };
                let (pre, pred) = if nb.pre.is_empty() {
                    (na.pre, Expr::Binary(op, Box::new(first), Box::new(nb.pred)))
                } else {
                    let flag = self.new_local(u8::MAX, self.pc);
                    self.declare_local(flag);
                    for stmt in &nb.pre {
                        declared_deep(stmt, &mut scoped);
                    }
                    let mut pre = na.pre;
                    pre.push(Stmt::Local { locals: vec![flag], values: vec![first].into() });
                    let mut inner = nb.pre;
                    inner.push(Stmt::Assign { targets: vec![Expr::Local(flag)], values: vec![nb.pred].into() });
                    let guard = if and_like { Expr::Local(flag) } else { not(Expr::Local(flag)) };
                    pre.push(Stmt::If { cond: guard, then_body: inner, else_body: Vec::new(), after: After::Unknown, at: At(0) });
                    (pre, Expr::Local(flag))
                };
                nodes[a] = Some(CondNode { pre, pred, t: nb.t, f: nb.f });
                changed = true;
            }
            if !changed {
                break;
            }
        }
        // locals declared inside a flag's `if` are out of scope after it
        for slot in &mut self.slots {
            if let Slot::Local(l) = slot
                && scoped.contains(l)
            {
                *slot = Slot::Free;
            }
        }
        let mut alive = nodes.into_iter().flatten();
        let node = alive.next()?;
        if alive.next().is_some() {
            return None;
        }
        match (node.t, node.f) {
            (Succ::Then, Succ::Else) => Some((node.pre, node.pred)),
            (Succ::Else, Succ::Then) => Some((node.pre, not(node.pred))),
            _ => None,
        }
    }
}

fn declared_deep(stmt: &Stmt, out: &mut Vec<u32>) {
    out.extend(declares(stmt));
    for nested in stmt.bodies() {
        for s in nested {
            declared_deep(s, out);
        }
    }
}

// A value as the compiler wrote its code: values are the same when it's the same code, not just
// the same text, and a value is `x and y` when x's was there before the test
#[derive(Clone)]
struct Exact {
    expr: Expr,
    start: usize,
    before: bool,
    form: Form,
}

#[derive(Clone)]
enum Form {
    Plain,
    // `if c then a else b`
    If(Expr, Rc<Exact>, Rc<Exact>),
    // `c and a`, `c or a`
    And(Expr, Rc<Exact>),
    Or(Expr, Rc<Exact>),
}

impl Exact {
    fn is(&self, other: &Exact) -> bool {
        self.start == other.start && self.expr == other.expr
    }

    fn joined(op: BinOp, c: Expr, a: Exact, start: usize) -> Exact {
        let expr = chain(op, c.clone(), a.expr.clone());
        let form = if op == BinOp::And { Form::And(c, Rc::new(a)) } else { Form::Or(c, Rc::new(a)) };
        Exact { expr, start, before: false, form }
    }

    fn choice(p: Expr, t: Exact, f: Exact, start: usize) -> Exact {
        let same = |a: &Exact, b: &Exact| a.is(b);
        match (&t.form, &f.form) {
            (_, Form::And(q, t1)) if same(t1, &t) => return Exact::joined(BinOp::And, chain(BinOp::Or, p, q.clone()), t, start),
            (Form::If(q, t1, f1), _) if same(f1, &f) => return Exact::choice(chain(BinOp::And, p, q.clone()), (**t1).clone(), f, start),
            (Form::If(q, f1, t1), _) if same(f1, &f) => return Exact::choice(chain(BinOp::And, p, negate_or(q.clone())), (**t1).clone(), f, start),
            (_, Form::If(q, t1, f1)) if same(t1, &t) => return Exact::choice(chain(BinOp::Or, p, q.clone()), t, (**f1).clone(), start),
            (_, Form::If(q, f1, t1)) if same(t1, &t) => return Exact::choice(chain(BinOp::Or, p, negate(q.clone())), t, (**f1).clone(), start),
            (Form::Or(x, y), _) if same(y, &f) => return Exact::joined(BinOp::Or, Expr::Binary(BinOp::And, Box::new(p), Box::new(x.clone())), f, start),
            _ => {}
        }
        if p.is_boolean() {
            if f.before && f.expr == Expr::Bool(false) {
                return Exact::joined(BinOp::And, p, t, start);
            }
            if t.before && t.expr == Expr::Bool(true) {
                return Exact::joined(BinOp::Or, p, f, start);
            }
            if t.before && t.expr == Expr::Bool(false) {
                return Exact::joined(BinOp::And, negate(p), f, start);
            }
            if f.before && f.expr == Expr::Bool(true) {
                return Exact::joined(BinOp::Or, negate(p), t, start);
            }
        }
        // (the first value's code comes first)
        let (p, t, f) = if f.start < t.start { (negate(p), f, t) } else { (p, t, f) };
        let expr = Expr::IfElse(Box::new(tidy_condition(p.clone())), Box::new(t.expr.clone()), Box::new(f.expr.clone()));
        Exact { expr, start, before: false, form: Form::If(p, Rc::new(t), Rc::new(f)) }
    }
}

fn build_exact(tree: &Tree) -> Option<Exact> {
    match tree {
        Tree::Value(e, start, before, exact) => Some(match exact {
            Some(x) => (**x).clone(),
            None => Exact { expr: e.clone(), start: *start, before: *before, form: Form::Plain },
        }),
        Tree::Test { pred, jump_when, subject, compared, start, fall, jump } => {
            let (t, f) = if *jump_when { (jump, fall) } else { (fall, jump) };
            let (t, f) = (build_exact(t)?, build_exact(f)?);
            if let Some(id) = *subject {
                if t.expr == Expr::Tested(id) && !f.expr.contains_tested(id) {
                    return Some(Exact::joined(BinOp::Or, pred.clone(), f, *start));
                }
                if f.expr == Expr::Tested(id) && !t.expr.contains_tested(id) {
                    return Some(Exact::joined(BinOp::And, pred.clone(), t, *start));
                }
                if t.expr.contains_tested(id) || f.expr.contains_tested(id) {
                    return None;
                }
            }
            // (a comparison's own `true` and `false`, one skipping the other)
            if *compared && pred.is_boolean() {
                let expr = match (&t.expr, &f.expr) {
                    (Expr::Bool(true), Expr::Bool(false)) => Some(pred.clone()),
                    (Expr::Bool(false), Expr::Bool(true)) => Some(Expr::Unary(UnOp::Not, Box::new(pred.clone()))),
                    _ => None,
                };
                if let Some(expr) = expr {
                    return Some(Exact { expr, start: *start, before: false, form: Form::Plain });
                }
            }
            Some(Exact::choice(pred.clone(), t, f, *start))
        }
    }
}

fn build_value(tree: Tree) -> Option<Expr> {
    match tree {
        Tree::Value(e, ..) => Some(e),
        Tree::Test { pred, jump_when, subject, fall, jump, .. } => {
            let (t, f) = if jump_when { (jump, fall) } else { (fall, jump) };
            let (t, f) = (build_value(*t)?, build_value(*f)?);
            if let Some(id) = subject {
                if t == Expr::Tested(id) && !f.contains_tested(id) {
                    return Some(Expr::Binary(BinOp::Or, Box::new(pred), Box::new(f)));
                }
                if f == Expr::Tested(id) && !t.contains_tested(id) {
                    return Some(Expr::Binary(BinOp::And, Box::new(pred), Box::new(t)));
                }
                if t.contains_tested(id) || f.contains_tested(id) {
                    return None;
                }
            }
            // (a choice jumps over its first value when the test fails)
            match simplify_choice(pred.clone(), t.clone(), f.clone()) {
                Expr::IfElse(p, a, b) if jump_when && *p == pred && *a == t && *b == f => Some(simplify_choice(negate(pred), f, t)),
                e => Some(e),
            }
        }
    }
}

// `if p then t else f` in the plainest form that means exactly the same
fn expr_size(e: &Expr) -> usize {
    1 + match e {
        Expr::Index(a, b) | Expr::Binary(_, a, b) => expr_size(a) + expr_size(b),
        Expr::Unary(_, a) => expr_size(a),
        Expr::IfElse(a, b, c) => expr_size(a) + expr_size(b) + expr_size(c),
        Expr::Call { func, args, .. } => expr_size(func) + args.iter().map(expr_size).sum::<usize>(),
        Expr::MethodCall { object, args, .. } => expr_size(object) + args.iter().map(expr_size).sum::<usize>(),
        Expr::Table(fields) => fields
            .iter()
            .map(|f| match f {
                Field::Positional(v) => expr_size(v),
                Field::Keyed(k, v) => expr_size(k) + expr_size(v),
            })
            .sum(),
        _ => 0,
    }
}

pub(crate) fn simplify_choice(p: Expr, t: Expr, f: Expr) -> Expr {
    // `p and t` / `p or f` already say it as one condition, unless merging makes the whole
    // thing a plain `and`/`or` chain
    if p.is_boolean() && (f == Expr::Bool(false) || t == Expr::Bool(true)) {
        return match merges(&t, &f).then(|| merge(p.clone(), t.clone(), f.clone())).flatten() {
            Some(merged) if !matches!(merged, Expr::IfElse(..)) => merged,
            _ => simplify_plain(p, t, f),
        };
    }
    match merges(&t, &f).then(|| merge(p.clone(), t.clone(), f.clone())).flatten() {
        Some(merged) => merged,
        None => simplify_plain(p, t, f),
    }
}

// whether `merge` has anything to do
fn merges(t: &Expr, f: &Expr) -> bool {
    matches!(f, Expr::Binary(BinOp::And, _, t1) if **t1 == *t)
        || matches!(t, Expr::IfElse(_, a, b) if **a == *f || **b == *f)
        || matches!(f, Expr::IfElse(_, a, b) if **a == *t || **b == *t)
}

// A branch that ends in the other branch's value again is one condition: only truthiness
// counts in a condition, and `p and q` / `p or q` test it in the same order. Paths that meet
// again are copied into every branch, so this undoes the copies.
fn merge(p: Expr, t: Expr, f: Expr) -> Option<Expr> {
    Some(match (t, f) {
        // `if p then t else q and t` is `(p or q) and t`
        (t, Expr::Binary(BinOp::And, q, t1)) if *t1 == t => {
            Expr::Binary(BinOp::And, Box::new(chain(BinOp::Or, p, *q)), Box::new(t))
        }
        (Expr::IfElse(q, t, f1), f) if *f1 == f => simplify_choice(chain(BinOp::And, p, *q), *t, f),
        (Expr::IfElse(q, f1, t), f) if *f1 == f => simplify_choice(chain(BinOp::And, p, negate_or(*q)), *t, f),
        (t, Expr::IfElse(q, t1, f)) if *t1 == t => simplify_choice(chain(BinOp::Or, p, *q), t, *f),
        (t, Expr::IfElse(q, f, t1)) if *t1 == t => simplify_choice(chain(BinOp::Or, p, negate(*q)), t, *f),
        _ => return None,
    })
}

// `not (a or b)` as `not a and not b`, which reads as one more step of an `and` chain (for truthiness)
fn negate_or(q: Expr) -> Expr {
    match q {
        Expr::Binary(BinOp::Or, a, b) => chain(BinOp::And, negate_or(*a), negate_or(*b)),
        q => negate(q),
    }
}

// `p and q` with q's own chain of the same operator kept flat: `p and (a and b)` is `p and a and b`
fn chain(op: BinOp, p: Expr, q: Expr) -> Expr {
    match q {
        Expr::Binary(o, a, b) if o == op => Expr::Binary(op, Box::new(chain(op, p, *a)), b),
        q => Expr::Binary(op, Box::new(p), Box::new(q)),
    }
}

fn simplify_plain(p: Expr, t: Expr, f: Expr) -> Expr {
    let boolean = p.is_boolean();
    match (t, f) {
        (Expr::Bool(true), Expr::Bool(false)) if boolean => p,
        (Expr::Bool(true), Expr::Bool(false)) => Expr::Unary(UnOp::Not, Box::new(Expr::Unary(UnOp::Not, Box::new(p)))),
        (Expr::Bool(false), Expr::Bool(true)) => Expr::Unary(UnOp::Not, Box::new(p)),
        (t, Expr::Bool(false)) if boolean => Expr::Binary(BinOp::And, Box::new(p), Box::new(t)),
        (Expr::Bool(true), f) if boolean => Expr::Binary(BinOp::Or, Box::new(p), Box::new(f)),
        // reading a local twice is reading it once
        (t, f) if f == p && matches!(p, Expr::Local(_)) => Expr::Binary(BinOp::And, Box::new(p), Box::new(t)),
        (t, f) if t == p && matches!(p, Expr::Local(_)) => Expr::Binary(BinOp::Or, Box::new(p), Box::new(f)),
        // `if p then x or f else f` is `p and x or f`: `a and b or c` compiles to this
        (Expr::Binary(BinOp::Or, x, y), f) if *y == f => {
            Expr::Binary(BinOp::Or, Box::new(Expr::Binary(BinOp::And, Box::new(p), x)), y)
        }
        (t, f) => Expr::IfElse(Box::new(p), Box::new(t), Box::new(f)),
    }
}

// `t.key` read at run time: when t is a global or a global's field, `t.key` written out would
// make Luau import it (look it up once, when the script loads), so the key keeps its brackets
fn runtime_key(table: &Expr, key: Vec<u8>) -> Expr {
    let short_path = match table {
        Expr::Global(_) => true,
        Expr::Index(root, k) => matches!(root.as_ref(), Expr::Global(_)) && matches!(k.as_ref(), Expr::String(_)),
        _ => false,
    };
    if short_path { Expr::RuntimeKey(key) } else { Expr::String(key) }
}

// reading it can't call anything (no metamethod, no environment lookup)
fn inert(e: &Expr) -> bool {
    match e {
        Expr::Local(_) | Expr::Upvalue(_) | Expr::Nil | Expr::Bool(_) | Expr::Number(_) | Expr::String(_) => true,
        Expr::Unary(UnOp::Not, inner) => inert(inner),
        _ => false,
    }
}

fn literal(e: &Expr) -> bool {
    match e {
        Expr::Nil | Expr::Bool(_) | Expr::Number(_) | Expr::String(_) | Expr::Vector(_) => true,
        Expr::Unary(_, a) => literal(a),
        Expr::Binary(_, a, b) => literal(a) && literal(b),
        _ => false,
    }
}

// exponents POWK computes differently from pow() (or that might fold to one)
fn power_special(e: &Expr) -> bool {
    match literal_value(e) {
        Some(n) => n == 2.0 || n == 0.5 || n == 3.0,
        None => numeric_constant(e),
    }
}

// `foldable`, without a global on its own: that's never a number at compile time (a
// global function only folds when called)
fn numeric_constant(e: &Expr) -> bool {
    !matches!(e, Expr::Global(_)) && foldable(e)
}

// the value of plain arithmetic on number literals, as Luau would fold it
fn literal_value(e: &Expr) -> Option<f64> {
    Some(match e {
        Expr::Number(n) => *n,
        Expr::Unary(UnOp::Neg, a) => -literal_value(a)?,
        Expr::Binary(op, a, b) => {
            let (a, b) = (literal_value(a)?, literal_value(b)?);
            match op {
                BinOp::Add => a + b,
                BinOp::Sub => a - b,
                BinOp::Mul => a * b,
                BinOp::Div => a / b,
                _ => return None,
            }
        }
        _ => return None,
    })
}

// a constant that storing under can't fail: a nil or NaN key raises an error, and so might
// a key only known when it runs
#[inline(always)]
fn safe_key(e: &Expr) -> bool {
    match e {
        Expr::Number(n) => !n.is_nan(),
        Expr::Bool(_) | Expr::String(_) | Expr::Vector(_) => true,
        _ => false,
    }
}

// reading it a second time right away gives the same value and runs nothing
#[inline(always)]
fn duplicable(e: &Expr) -> bool {
    matches!(e, Expr::Local(_) | Expr::Upvalue(_)) || pure_constant(e)
}

// Junk: a run nothing reaches made only of loads, moves, arithmetic and tests, ending in a jump
// or a return, the kind obfuscators (and Rosetta's hard tier) put after instructions that never
// fall through. The compiler's own unreachable code doesn't look like that (a loop's closing
// jump, the body of `while x and false do`, statements after `do return end`), and lifting junk
// as if it ran can put it on a path that does run, so it goes before anything else.
fn drop_junk(insns: &mut [Insn], index_of: &[usize]) {
    let junk_op = |i: &Insn| {
        matches!(i.op, Op::LOADN | Op::LOADK | Op::MOVE | Op::ADD | Op::SUB | Op::MUL | Op::NOT | Op::LOADNIL | Op::JUMPIF | Op::JUMPIFNOT | Op::NOP)
            || (i.op == Op::LOADB && i.c == 0)
    };
    let after_end = |i: &Insn| matches!(i.op, Op::JUMP | Op::JUMPX | Op::JUMPBACK | Op::RETURN) || i.op == Op::LOADB && i.c != 0;
    if !insns.windows(2).any(|w| after_end(&w[0]) && junk_op(&w[1])) {
        return;
    }
    let n = insns.len();
    let mut seen = vec![false; n];
    let mut work = vec![0];
    while let Some(k) = work.pop() {
        if k >= n || seen[k] {
            continue;
        }
        seen[k] = true;
        let mut next = [0; 3];
        let n = liveness::successors_into(insns, index_of, k, &mut next);
        work.extend_from_slice(&next[..n]);
        // (a fast call's fallback runs too)
        if let Some(i) = insns.get(k)
            && matches!(i.op, Op::FASTCALL | Op::FASTCALL1 | Op::FASTCALL2 | Op::FASTCALL2K | Op::FASTCALL3 | Op::FASTPCALL)
        {
            work.push(k + 1);
        }
    }
    let mut k = 0;
    while k < n {
        if seen[k] {
            k += 1;
            continue;
        }
        let start = k;
        while k < n && !seen[k] && junk_op(&insns[k]) {
            k += 1;
        }
        // (the compiler's own: the dead arm of a value, `c and true or false` folded, jumps to
        // the same join as the arm just before it)
        // (junk comes right after something that never falls through; inside code nothing reaches,
        // an arm after a test is that code's own)
        let after_end = start > 0 && (matches!(insns[start - 1].op, Op::JUMP | Op::JUMPX | Op::JUMPBACK | Op::RETURN) || insns[start - 1].op == Op::LOADB && insns[start - 1].c != 0);
        let same_join = start > 0 && matches!(insns[start - 1].op, Op::JUMP | Op::JUMPX) && insns[start - 1].target() == insns.get(k).and_then(|i| i.target());
        let ends_run = k < n && !seen[k] && (matches!(insns[k].op, Op::JUMP | Op::JUMPX) && !same_join || insns[k].op == Op::RETURN && insns[k].b == 1);
        if ends_run && after_end && k > start {
            for i in &mut insns[start..=k] {
                i.op = Op::NOP;
            }
        }
        // (a run can start right after something unreachable that isn't junk)
        k += 1;
    }
}

// A test that goes to the same place either way (`x and 0/0 or 0/0` is always true, and Luau
// leaves `JUMPIFNOT x -> L; JUMP -> L`) does nothing: only one on a value or against a
// constant, which can't call a metamethod. It becomes a NOP, and the value it would have
// looked at is evaluated like any other nobody reads.
fn drop_idle_code(insns: &mut [Insn], index_of: &[usize]) -> bool {
    let before = insns.iter().filter(|i| i.op == Op::NOP).count();
    let insns_ro: &[Insn] = insns;
    // where control ends up from insns[i], through unconditional forward jumps
    let land = |mut i: usize| {
        for _ in 0..8 {
            match insns_ro.get(i) {
                Some(j) if matches!(j.op, Op::JUMP | Op::JUMPX) && j.target().is_some_and(|t| t > j.pc) => {
                    match index_of.get(j.target().unwrap()) {
                        Some(&k) if k != usize::MAX => i = k,
                        _ => return i,
                    }
                }
                _ => return i,
            }
        }
        i
    };
    let idle = (0..insns_ro.len())
        .filter(|&k| {
            let i = insns_ro[k];
            let idle_kind = matches!(i.op, Op::JUMPIF | Op::JUMPIFNOT | Op::JUMPXEQKNIL | Op::JUMPXEQKB | Op::JUMPXEQKN | Op::JUMPXEQKS);
            i.target()
                .filter(|&t| idle_kind && t > i.pc)
                .and_then(|t| index_of.get(t).copied().filter(|&t| t != usize::MAX))
                .is_some_and(|to| land(to) == land(k + 1))
        })
        .collect::<Vec<_>>();
    for k in idle {
        insns[k].op = Op::NOP;
    }
    // and what a forward jump skips that nothing reaches, when all it does is load a constant
    // or copy a register: the arm `if <always true> then a else nil` never takes
    let targets = insns.iter().filter_map(|i| i.target()).collect::<crate::map::HashSet<_>>();
    let mut dead = Vec::new();
    for (j, i) in insns.iter().enumerate() {
        if !matches!(i.op, Op::JUMP | Op::JUMPX) {
            continue;
        }
        let Some(&to) = i.target().filter(|&t| t > i.pc).and_then(|t| index_of.get(t)).filter(|&&t| t != usize::MAX) else { continue };
        let skipped = j + 1..to;
        let loads = |x: &Insn| matches!(x.op, Op::LOADNIL | Op::LOADN | Op::LOADK | Op::LOADKX | Op::MOVE | Op::NOP) || x.op == Op::LOADB && x.c == 0;
        if !skipped.is_empty() && skipped.clone().all(|k| loads(&insns[k]) && !targets.contains(&insns[k].pc)) {
            dead.push(j);
            dead.extend(skipped);
        }
    }
    for k in dead {
        insns[k].op = Op::NOP;
    }
    // (a jump to the very next instruction, which those leave behind, is no jump either)
    for k in 0..insns.len().saturating_sub(1) {
        if matches!(insns[k].op, Op::JUMP | Op::JUMPX) && insns[k].target() == Some(insns[k + 1].pc) {
            insns[k].op = Op::NOP;
        }
    }
    insns.iter().filter(|i| i.op == Op::NOP).count() > before
}

#[inline(always)]
fn pure_constant(e: &Expr) -> bool {
    matches!(e, Expr::Nil | Expr::Bool(_) | Expr::Number(_) | Expr::String(_) | Expr::Vector(_) | Expr::Tested(_))
}

#[inline(always)]
fn table(fields: Vec<Field>) -> Expr {
    Expr::Table(fields)
}

// ---- de-inlining (see inline.rs) ----

// the function an instruction makes a closure of
fn closure_of(proto: &Proto, insn: &Insn) -> Option<usize> {
    match insn.op {
        Op::NEWCLOSURE => proto.children.get(insn.d() as usize).copied(),
        Op::DUPCLOSURE => match proto.constants.get(insn.d() as usize) {
            Some(Constant::Closure(f)) => Some(*f as usize),
            _ => None,
        },
        _ => None,
    }
}

// What the regions from one place are like, for every function a copy there could be of
#[derive(Default)]
struct Regions {
    // lifted on their own, by where they end, whether as a function body, and whether with the
    // known copies inside made calls
    lifted: HashMap<(usize, bool, bool), Result<Option<Rc<Vec<Sub>>>, Error>>,
    // the registers written up to each instruction, and how far a FASTCALL and a jump reach
    upto: Vec<(Regs, usize, usize)>,
    // whether one that ends there can be a copy, and one that returns before its end (see
    // `Lifter::whole_region`)
    whole: Vec<[Option<bool>; 2]>,
}

// what to do about copies of other functions inside the one being matched
#[derive(Clone, Copy, PartialEq)]
enum Inside {
    // they stay as they are
    Written,
    // the ones an earlier lift found are calls
    Known,
    // any that can be found are
    Searched,
}

impl Lifter<'_> {
    // insns[at..] may be an inlined copy of a function: if it is one exactly, it becomes a
    // call to that function; returns how many instructions that took. A copy can't go on past
    // `limit`, the end of the block being lifted: what follows would be read twice
    fn try_inline(&mut self, at: usize, limit: usize) -> Result<Option<usize>, Error> {
        let Some(ctx) = self.inline else { return Ok(None) };
        if self.inlining_off {
            return Ok(None);
        }
        let Some(run) = ctx.run_at(self.proto_id, at) else { return Ok(None) };
        // (anywhere in a run: the caller's own code around an inlined call keeps the callee's
        // line until the next statement)
        let run_end = run.end;
        let nested = self.nested;
        let first_found = self.first_found;
        let again = |callee: usize| nested > 0 || first_found.is_none_or(|found| found.iter().any(|f| f.at == at && f.callee == callee));
        if at == run.start {
            inline::RUNS_TRIED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        let callees: &[usize] = ctx.callees[self.proto_id].get(&at).map_or(&[], |v| v.as_slice());
        if ctx.trace {
            eprintln!("   try f{} at {at} (pc {}) nested {} callees {:?} run {}..{}", self.proto_id, self.insns[at].pc, self.nested, callees.iter().copied().filter(|&c| again(c)).collect::<Vec<_>>(), run.start, run.end);
        }
        // diagnostics: the first callee's reason when nothing matches
        let mut why: Option<&'static str> = None;
        // (a failed attempt leaves nothing behind, not even the closure it named made a local)
        let outer = self.snapshot();
        let extra_len = self.extra.len();
        let found_len = self.found.len();
        let kept_before = self.kept;
        let mut plain = Regions::default();
        // a copy is as long as the longest of the callees that matches it: one helper whose
        // body starts with another that was pasted into it needs to be tried before the one
        // its first instructions come from
        let mut best: Option<(usize, usize, Option<usize>, usize)> = None;
        let budget0 = self.nested_budget;
        let mut found_any = false;
        // the first bodies first, exactly as before
        for (ci, &callee) in callees.iter().enumerate() {
            if !again(callee) || self.known_only && !ctx.known[self.proto_id].iter().any(|f| f.at == at && f.callee == callee) {
                continue;
            }
            let most = if self.bounded { run_end.min(limit) } else { run_end }.min(at + 2 * self.chunk.protos[callee].code.len() + 8);
            if best.as_ref().is_some_and(|b| b.0 >= most - at) || !ctx.has_names(self.chunk, self.proto_id, at, most, callee, None) {
                continue;
            }
            self.restore(&outer);
            self.extra.truncate(extra_len);
            self.found.truncate(found_len);
            self.kept = kept_before;
            let budget_before = self.nested_budget;
            if let Some(n) = self.try_callee(ctx, at, limit, run_end, callee, None, &mut plain, &mut why)? {
                found_any = true;
                let better = best.as_ref().is_none_or(|b| n > b.0);
                if better {
                    best = Some((n, callee, None, budget_before));
                }
                // nothing after this can take more of the run: keep the call already made
                let rest = callees.iter().skip(ci + 1).any(|&q| {
                    if !again(q) || self.known_only && !ctx.known[self.proto_id].iter().any(|f| f.at == at && f.callee == q) {
                        return false;
                    }
                    let most = if self.bounded { run_end.min(limit) } else { run_end }.min(at + 2 * self.chunk.protos[q].code.len() + 8);
                    most - at > best.as_ref().map_or(0, |b| b.0)
                });
                if better && !rest {
                    return Ok(Some(n));
                }
            }
        }
        self.restore(&outer);
        self.extra.truncate(extra_len);
        self.found.truncate(found_len);
        self.kept = kept_before;
        let budget = self.nested_budget;
        // then, only where none of them matched, the bodies later lifts gave the same functions
        // with their own inlined calls made back into calls
        let mut alt_why: Option<&'static str> = None;
        if !found_any {
            for &callee in callees {
                if !again(callee) || self.known_only && !ctx.known[self.proto_id].iter().any(|f| f.at == at && f.callee == callee) {
                    continue;
                }
                // (the latest first: it has the most calls back)
                let most = if self.bounded { run_end.min(limit) } else { run_end }.min(at + 2 * self.chunk.protos[callee].code.len() + 8);
                for alt in (0..ctx.alts[callee].len()).rev() {
                    if !ctx.has_names(self.chunk, self.proto_id, at, most, callee, Some(alt)) {
                        continue;
                    }
                    self.restore(&outer);
                    self.extra.truncate(extra_len);
                    self.found.truncate(found_len);
                    self.kept = kept_before;
                    let budget_before = self.nested_budget;
                    if let Some(n) = self.try_callee(ctx, at, limit, run_end, callee, Some(alt), &mut plain, &mut alt_why)? {
                        if best.as_ref().is_none_or(|b| n > b.0) {
                            best = Some((n, callee, Some(alt), budget_before));
                        }
                    }
                }
            }
        }
        if let Some((_, callee, alt, budget_before)) = best {
            self.restore(&outer);
            self.extra.truncate(extra_len);
            self.found.truncate(found_len);
            self.kept = kept_before;
            self.nested_budget = budget_before;
            if let Some(n) = self.try_callee(ctx, at, limit, run_end, callee, alt, &mut plain, &mut why)? {
                return Ok(Some(n));
            }
            return Ok(None);
        }
        self.restore(&outer);
        self.extra.truncate(extra_len);
        self.found.truncate(found_len);
        self.kept = kept_before;
        self.nested_budget = if found_any { budget0 } else { budget };
        if ctx.trace {
            eprintln!("   try f{} at {at}: {}", self.proto_id, why.unwrap_or("nothing matched"));
        }
        if at == run.start {
            inline::reason(why.unwrap_or("no callee"));
        }
        Ok(None)
    }

    fn try_callee(
        &mut self,
        ctx: &Ctx,
        at: usize,
        limit: usize,
        run_end: usize,
        callee: usize,
        alt: Option<usize>,
        plain: &mut Regions,
        why: &mut Option<&'static str>,
    ) -> Result<Option<usize>, Error> {
        if self.trying.contains(&(at, callee)) {
            return Ok(None);
        }
        let note = |why: &mut Option<&'static str>, w: &'static str| {
            if why.is_none() {
                *why = Some(w);
            }
        };
        let flow = |b: &[Stmt]| b.iter().any(|s| !s.bodies().is_empty() || matches!(s, Stmt::Return(_)) && !std::ptr::eq(s, b.last().unwrap()));
        if ctx.reassigned[callee] {
            note(why, "callee's variable is assigned again");
            return Ok(None);
        }
        let raw = ctx.raw_of(callee, alt);
        if !raw.ok || raw.is_vararg {
            return Ok(None);
        }
        // (at the top of a loop, a copy shorter than the loop is in its body)
        let back = self.back_edge(at, limit);
        let callee_flow = flow(&raw.body);
        if callee_flow {
            note(why, "callee has control flow");
        }
        // A function whose body is only a return never starts with a store: after the sandbox
        // flushed pending values, a store is a statement, while such a callee's copy has none.
        if raw.body.iter().all(|s| matches!(s, Stmt::Return(_)))
            && matches!(
                self.insns[at].op,
                Op::SETTABLE | Op::SETTABLEKS | Op::SETTABLEN | Op::SETLIST | Op::SETGLOBAL | Op::SETUPVAL | Op::CLOSEUPVALS
            )
        {
            note(why, "a store can't start a copy of a returning function");
            return Ok(None);
        }
        // the callee's closure has to be somewhere the call can name it
        let mut named = false;
        if let Some(index) = self.pending.iter().position(|p| matches!(&p.value, Value::Expr(e) if matches!(&**e, Expr::Closure(c) if c.proto == callee))) {
            if self.pending[index].span != Span::One {
                return Ok(None);
            }
            self.flush_oldest(index + 1)?;
            named = true;
        }
        // created here: named by its local, its upvalues are its captures; created in an
        // enclosing function: named by this function's upvalue for that local
        let orphan = ctx.orphan[callee];
        // (one that makes closures stays inlined: the closures it makes are counted where
        // its copy makes them, and a call would move them into its own body)
        if orphan && !self.chunk.protos[callee].children.is_empty() {
            note(why, "closure expression that makes closures");
            return Ok(None);
        }
        let (func, captures) = match self.made.iter().rev().find(|m| m.0 == callee) {
            Some((_, local, captures)) => (Expr::Local(*local), Some(captures.clone())),
            // (the closure expression itself, once matching says what it captures)
            None if orphan => (Expr::Nil, None),
            None => {
                let Some(holder) = ctx.holder[callee] else {
                    note(why, if ctx.site[callee].is_none() { "callee created in several places" } else { "callee not kept in a local" });
                    return Ok(None);
                };
                // every call was inlined, so nothing captured it: it gets a new upvalue
                let k = match ctx.origin[self.proto_id].iter().position(|o| *o == Some(holder)) {
                    Some(k) => k,
                    None => self.proto.num_upvalues as usize + self.extra.iter().position(|&p| p == callee).unwrap_or(self.extra.len()),
                };
                if k > 255 {
                    return Ok(None);
                }
                if ctx.site[self.proto_id].is_none() {
                    note(why, "caller created in several places");
                }
                (Expr::Upvalue(k as u8), None)
            }
        };
        // the longest copy that matches: a shorter one can match by leaving the result out.
        // A copy is about as long as the callee (moves to the result instead of RETURN)
        let longest = if self.bounded { run_end.min(limit) } else { run_end }.min(at + 2 * self.chunk.protos[callee].code.len() + 8);
        // each length as a value first, then (for a callee with control flow) with its jumps
        // to the end as early returns
        // (and, failing that, with copies of other functions inside made back into calls:
        // one inlined into the callee before it was inlined here)
        let here = &ctx.callees[self.proto_id];
        let inner = ctx.calls_of(callee, alt);
        let any = ctx.calls_param_of(callee, alt);
        // (the first place inside where a copy of another could be)
        let other = std::cell::OnceCell::new();
        let others = |end: usize| other.get_or_init(|| (at + 1..longest).find(|k| here.get(k).is_some_and(|c| c.iter().any(|&q| q != callee && (any || inner.contains(&q)))))).is_some_and(|k| k < end);
        // (and before looking for those, with the ones found before)
        let known = &ctx.known[self.proto_id];
        let deeper = alt.is_some() || !ctx.extras[callee].is_empty();
        let inside = |end: usize| deeper && known.iter().any(|f| (f.at > at || f.at == at && f.callee != callee) && f.end <= end);
        // (part of one of those is no use)
        let cut = |end: usize| known.iter().any(|f| f.at > at && f.at < end && end < f.end);
        // (a copy makes the closures its function makes: up to the first other one, and with
        // calls made back inside, from where it has them all)
        let mut missing = ctx.makes_of(callee, alt).to_vec();
        let (mut stop, mut full) = (usize::MAX, at);
        let first = self.closures.partition_point(|c| c.0 < at);
        for &(k, proto) in &self.closures[first..] {
            match missing.iter().position(|&m| m == proto) {
                Some(i) => {
                    missing.swap_remove(i);
                    full = k + 1;
                }
                None => stop = stop.min(k),
            }
        }
        // (nor does it call more, write more fields and so on. One that never jumps makes all the
        // tables and method calls its function makes)
        let (most, straight) = &ctx.kinds[callee];
        let mut left = *most;
        let mut needed = if *straight { most[1] + most[2] } else { 0 };
        let mut enough = at;
        // (nor does it name other things)
        if let Some(k) = (at..longest.min(stop)).find(|&k| ctx.is_strange(self.proto_id, &self.insns[k], callee)) {
            stop = k;
        }
        for k in at..longest {
            let Some(kind) = inline::kind(self.insns[k].op) else { continue };
            if left[kind] == 0 {
                // (an alternate body calls what was pasted into its function)
                if kind != 0 || alt.is_none() {
                    stop = stop.min(k);
                    break;
                }
                continue;
            }
            left[kind] -= 1;
            if matches!(kind, 1 | 2) && needed > 0 {
                needed -= 1;
                enough = k + 1;
            }
        }
        if needed > 0 {
            enough = longest + 1;
        }
        let searches = !deeper && self.nested == 0 && self.nested_budget > 0;
        let longest = if searches || deeper && !known.is_empty() { longest } else { longest.min(stop) };
        use Inside::*;
        let modes = |e: usize| [(e, false, Written), (e, true, Written), (e, false, Known), (e, true, Known), (e, false, Searched), (e, true, Searched)];
        // (end, returns) whose plain sandbox lifted: a copy inside another is only looked
        // for where the region lifts at all, or the tries multiply (each nested sandbox
        // tries every copy inside it at every length)
        let mut lifted = Vec::new();
        // a match that binds arguments to values made before the region but leaves out the
        // newest one (arguments are evaluated just before the body) is a poor one: Luau
        // 0.746+ elides moves, so a longer region can take in the caller's next move and
        // still match with the arguments shifted. Those are tried last, after every length.
        let mut weak = Vec::new();
        let mut tries = Vec::new();
        for end in (at + 1..=longest).rev().filter(|&end| back.is_none_or(|b| end > b)) {
            let fits = [false, true].map(|returns| {
                (!returns || callee_flow)
                    && (!self.known_only || known.iter().any(|f| f.at == at && f.callee == callee && f.end == end && f.returns == returns))
                    && self.whole_region(at, end, returns, plain)
            });
            tries.extend(modes(end).into_iter().filter(|t| fits[t.1 as usize]).map(|t| (t, true)));
        }
        let mut k = 0;
        loop {
            if k == tries.len() {
                if weak.is_empty() {
                    break;
                }
                tries.extend(weak.drain(..).map(|t| (t, false)));
            }
            let ((end, returns, mode), strict) = tries[k];
            k += 1;
            if mode == Written && end < enough {
                continue;
            }
            // (a copy in a copy in a copy is as deep as Luau inlines)
            // (still lifted where looking for others inside depends on it)
            if mode == Written && end > stop && (!searches || !others(end)) || mode == Known && (self.nested > 8 || !callee_flow && end < full || !inside(end) || cut(end)) {
                continue;
            }
            if mode == Searched
                && (self.nested > 0
                    || deeper
                    || !others(end)
                    || !lifted.contains(&(end, returns))
                    || self.nested_budget == 0)
            {
                continue;
            }
            // (each nested sandbox tries every copy inside it at every length, so a
            // function only gets so many)
            if mode == Searched {
                self.nested_budget -= 1;
            }
            let start = self.snapshot();
            let off = self.inlining_off;
            let extra_before = self.extra.len();
            self.nested += 1;
            let only = std::mem::replace(&mut self.known_only, mode == Known);
            self.inlining_off = mode == Written;
            self.trying.push((at, callee));
            // (the same for every callee, as long as nothing had to be named first; and with calls
            // inside, as long as none starts right here, which can't be this callee's own copy)
            let same = !named && (mode == Written || mode == Known && !known.iter().any(|f| f.at == at));
            let sub = match plain.lifted.get(&(end, returns, mode == Known)).filter(|_| same) {
                Some(sub) => sub.clone(),
                None => {
                    let from = self.sandbox_from;
                    let sub = self.sandbox(at, end, returns).map(|s| s.map(Rc::new));
                    self.sandbox_from = from;
                    if same {
                        plain.lifted.insert((end, returns, mode == Known), sub.clone());
                    }
                    sub
                }
            };
            self.trying.pop();
            self.nested -= 1;
            self.inlining_off = off;
            self.known_only = only;
            self.restore(&start);
            let newest = self.pending.last().map(|p| p.reg);
            let pending_at = |slots: &[Slot], r: u8| matches!(slots[r as usize], Slot::Pending(_));
            let slots_before = self.slots.clone();
            // (or a variable the statement just before assigned, when it holds the value
            // through the region: the argument Luau put straight into it, see `starts_local`)
            let assigned = match self.body.last() {
                Some(Stmt::Assign { targets, values }) if values.len() == 1 => match targets[..] {
                    [Expr::Local(l)] => self.slots.iter().position(|s| *s == Slot::Local(l)).map(|r| r as u8),
                    _ => None,
                },
                _ => None,
            }
            .filter(|&r| self.live_in.get(end).is_some_and(|live| live.has(r)) && (at..end).all(|k| !self.effects[k].1.has(r)));
            // calls made back inside are only for matching: the new upvalues they took go
            // (the subject still names them, so matching sees them)
            let seen_extra = self.extra.clone();
            self.extra.truncate(extra_before);
            if self.inline.is_some_and(|c| c.trace) {
                match &sub {
                    Err(e) => eprintln!("   sandbox f{} {at}..{end}: {e}", self.proto_id),
                    Ok(None) => eprintln!("   sandbox f{} {at}..{end}: no shape", self.proto_id),
                    _ => {}
                }
            }
            let Ok(Some(variants)) = sub else {
                if end == run_end {
                    note(why, "region doesn't lift alone");
                }
                continue;
            };
            if mode == Written {
                lifted.push((end, returns));
            }
            for sub in variants.iter() {
                let found = std::cell::RefCell::new(vec![None; self.chunk.protos[callee].num_upvalues as usize]);
                let upvalues = match &captures {
                    Some(c) => Upvalues::Here { caps: c, extra: &seen_extra },
                    None if orphan => Upvalues::Infer { found: &found, count: self.proto.num_upvalues as usize },
                    None => Upvalues::Outer { callee, caller: self.proto_id, extra: &seen_extra },
                };
                let mut plan = inline::unify(ctx, callee, alt, self.proto_id, upvalues, sub);
                let mut func = func.clone();
                if orphan && plan.is_some() {
                    // every upvalue accounted for, and the match holds with exactly those
                    // (a try that failed part way may have named one first)
                    let named = found.borrow().iter().map(|k| k.map(Capture::Upvalue)).collect::<Option<Vec<_>>>();
                    plan = named.and_then(|captures| {
                        let plan = inline::unify(ctx, callee, alt, self.proto_id, Upvalues::Here { caps: &captures, extra: &seen_extra }, sub)?;
                        func = Expr::Closure(Box::new(Closure { proto: callee, captures }));
                        Some(plan)
                    });
                }
                let Some(plan) = plan else {
                    if end == run_end {
                        note(why, "no match");
                    }
                    if self.inline.is_some_and(|c| c.trace) {
                        eprintln!("== f{} {at}..{end} vs f{callee}: targets {:?} values {:?}\n   subject {:?}\n   callee {:?}", self.proto_id, sub.targets, sub.values, sub.stmts, raw.body);
                    }
                    continue;
                };
                if ctx.trace {
                    eprintln!("== f{} {at}..{end} is f{callee} (body {alt:?}): binds {:?} targets {:?} values {:?}\n   subject {:?}\n   callee {:?}", self.proto_id, plan.binds, sub.targets, sub.values, sub.stmts, raw.body);
                }
                // a register the copy writes that is read after it has to be one the call
                // writes: a parameter the callee assigns and then returns is one register in
                // the copy, and a call leaves the argument as it was
                // (a write to a captured local's register is the call's too: the callee
                // writes it through its upvalue)
                let live_after = self.live_in.get(end).copied().unwrap_or_default();
                let clobbers = |r: u8| plan.binds.contains(&Bind::Reg(r)) && !sub.targets.contains(&r);
                if (at..end).any(|k| self.effects[k].1.intersect(live_after).iter().any(clobbers)) {
                    note(why, "the copy writes a register read after it");
                    continue;
                }
                // (a local bound as an argument says nothing: Luau passes it without a copy)
                let binds_reg = plan.binds.iter().any(|b| matches!(b, Bind::Reg(_)));
                if strict
                    && (plan.binds.iter().any(|b| matches!(b, Bind::Reg(r) if pending_at(&slots_before, *r)))
                        && newest.is_some_and(|n| !plan.binds.contains(&Bind::Reg(n)))
                        || binds_reg
                            && assigned.is_some_and(|r| !plan.binds.contains(&Bind::Reg(r)))
                            && newest.is_none_or(|n| !plan.binds.contains(&Bind::Reg(n))))
                {
                    if !weak.contains(&(end, returns, mode)) {
                        weak.push((end, returns, mode));
                    }
                    continue;
                }
                // a new upvalue is numbered now: one level down, the sandbox may have given
                // other functions new upvalues since `func` was worked out
                let n = self.proto.num_upvalues as usize;
                let func = match func {
                    Expr::Upvalue(k) if k as usize >= n => {
                        let k = n + self.extra.iter().position(|&p| p == callee).unwrap_or(self.extra.len());
                        if k > 255 {
                            continue;
                        }
                        Expr::Upvalue(k as u8)
                    }
                    ref other => other.clone(),
                };
                let plan = self.unread_arguments(at, end, plan, sub);
                match self.call_inlined(at, end, func.clone(), &plan, sub) {
                    // the block was cut in the middle of the copy (a condition's part that ends
                    // at a test of the copy's own): another cut may keep it whole
                    Ok(()) if end > limit => return Err(self.unsupported("an inlined call that goes on past its block")),
                    Ok(()) => {
                        // a CLOSEUPVALS the copy took in still ends the caller's variables
                        // it closes: a write to their registers after it is a new local
                        for k in at..end {
                            if self.insns[k].op == Op::CLOSEUPVALS {
                                self.close_upvalues(self.insns[k].a);
                            }
                        }
                        if let Expr::Upvalue(k) = func
                            && k as usize >= n
                            && !self.extra.contains(&callee)
                        {
                            debug_assert_eq!(k as usize, n + self.extra.len());
                            self.extra.push(callee);
                        }
                        if self.trace {
                            eprintln!("       de-inlined f{callee} at {at}..{end}");
                        }
                        inline::CALLS_MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let found = inline::Found { at, end, returns, callee };
                        if self.nested == 0 && !self.found.contains(&found) {
                            self.found.push(found);
                        }
                        return Ok(Some(end - at));
                    }
                    Err(e) => {
                        note(why, "call doesn't fit");
                        if self.trace {
                            eprintln!("       de-inlining f{callee} at {at}..{end} failed: {e}");
                        }
                        self.restore(&start);
                    }
                }
            }
        }
        Ok(None)
    }

    // the pcs of every RETURN like the one at insns[end] (none if that isn't a RETURN)
    fn return_copies(&self, end: usize) -> Vec<usize> {
        let Some(r) = self.insns.get(end).filter(|i| i.op == Op::RETURN && i.b != 0) else { return Vec::new() };
        self.returns.iter().map(|&k| &self.insns[k]).filter(|i| i.a == r.a && i.b == r.b).map(|i| i.pc).collect()
    }

    // whether insns[at..end) jumps to its end from before its last instruction (or has a
    // copy of the RETURN there)
    fn returns_early(&self, at: usize, end: usize) -> bool {
        let mut ends = self.exits_from(end);
        ends.extend(self.return_copies(end));
        let mut tail = end;
        while tail > at + 1 && self.insns[tail - 1].op == Op::LOADNIL {
            tail -= 1;
        }
        if tail < end {
            ends.push(self.pc_at(tail));
        }
        let ret = self.insns.get(end).filter(|i| i.op == Op::RETURN && i.b != 0);
        between(&self.jumps_from, at, end - 1).iter().map(|&k| &self.insns[k]).any(|i| matches!(i.op, Op::JUMP | Op::JUMPX) && i.target().is_some_and(|t| ends.contains(&t)))
            || ret.is_some_and(|r| between(&self.returns, at, end).iter().map(|&k| &self.insns[k]).any(|i| i.a == r.a && i.b == r.b))
    }

    // An inlined body that returns no values ends by setting its results to nil, and an early
    // `return` in it jumps there: where that run of LOADNILs into exactly the results starts
    fn nil_tail(&self, at: usize, end: usize, targets: &[u8]) -> Option<usize> {
        if targets.is_empty() {
            return None;
        }
        let mut t = end;
        let mut set = Regs::default();
        while t > at + 1 && self.insns[t - 1].op == Op::LOADNIL && targets.contains(&self.insns[t - 1].a) {
            t -= 1;
            set.add(self.insns[t].a as usize);
        }
        let all = targets.iter().all(|&r| set.has(r));
        // (and something jumps to it: otherwise the body just ends in `return nil`)
        let pc = self.pc_at(t);
        let jumped = (at..t).any(|k| self.insns[k].target() == Some(pc) && matches!(self.insns[k].op, Op::JUMP | Op::JUMPX));
        (t < end && all && jumped).then_some(t)
    }

    // whether a jump to pc is an early `return` (see `sandbox`)
    fn returns_to(&self, pc: usize) -> bool {
        self.ret.as_ref().is_some_and(|r| r.ends.contains(&pc))
    }

    // whether insn is a copy of the RETURN ending a region lifted as a function body
    fn return_copy(&self, insn: &Insn) -> bool {
        insn.op == Op::RETURN && self.ret.as_ref().and_then(|r| r.at_end).is_some_and(|e| e.a == insn.a && e.b == insn.b)
    }

    // an early `return` from a region lifted as a function body: the result registers' values
    fn ret_from(&mut self, targets: &[u8]) -> Result<(), Error> {
        // (the reads after the end are this return's own)
        let values = self.take_ignoring(targets, targets)?;
        let values = values.into_iter().map(|o| self.plain(o)).collect::<Result<Vec<_>, _>>()?;
        self.emit(Stmt::Return(values.into()))
    }

    // lifts insns[at..end) as if it were a function body of its own. With `returns`, a jump
    // to its end is a `return` of the result registers (an inlined body's early return, which
    // an `if` can't say without repeating code), and so is reaching the end
    fn sandbox(&mut self, at: usize, end: usize, returns: bool) -> Result<Option<Vec<Sub>>, Error> {
        let before = self.names.len();
        // (before the flush below: a variable the statement just before the region assigned,
        // see `kept` and `starts_local`)
        let assigned_last = match self.body.last() {
            Some(Stmt::Assign { targets, values }) if values.len() == 1 => match targets[..] {
                [Expr::Local(l)] if !self.ever_by_ref[l as usize] => Some(l),
                _ => None,
            },
            _ => None,
        };
        // values made since the last statement (an argument is evaluated just before the body)
        let fresh = self.pending.iter().filter(|p| p.id >= self.emitted_id).map(|p| p.reg).collect::<Vec<_>>();
        self.flush_names()?;
        self.sandbox_from = self.names.len();
        let mut start = HashMap::default();
        for (r, slot) in self.slots.iter().enumerate() {
            if let Slot::Local(l) = *slot {
                start.entry(l).or_insert((r as u8, l as usize >= before));
            }
        }
        let mut written = Regs::default();
        for i in at..end {
            written = written.union(self.effects[i].1);
        }
        let live = self.live_in.get(end).copied().unwrap_or_default();
        let targets = written.intersect(live).iter().collect::<Vec<_>>();
        let together = |t: &[u8]| t.windows(2).all(|w| w[1] == w[0] + 1);
        let in_a_row = together(&targets);
        let exits = [self.pc_at(end)];
        if returns {
            let at_end = self.insns.get(end).filter(|i| i.op == Op::RETURN && i.b != 0).copied();
            let fork = self.snapshot();
            // (a region inside another one's sandbox puts the outer one's mode back after)
            let outer_ret = self.ret.take();
            let mut variants: Vec<Sub> = Vec::new();
            // a result nothing reads (`local _ = f()`) is still written on every way out: the
            // register the last instruction writes, tried after the region as it stands
            let mut target_sets = vec![targets.clone()];
            if targets.is_empty()
                && let [r] = self.effects[end - 1].1.iter().collect::<Vec<_>>()[..]
            {
                target_sets.push(vec![r]);
            }
            for (targets, values_to_end) in target_sets.iter().flat_map(|t| [(t, true), (t, false)]) {
                self.restore(&fork);
                let mut ends = self.exits_from(end);
                ends.extend(self.return_copies(end));
                let nil_tail = self.nil_tail(at, end, targets);
                let nil_at = nil_tail.map(|t| self.pc_at(t));
                ends.extend(nil_at);
                self.ret = Some(RetMode { ends, targets: targets.clone(), at_end, values_to_end, nil_at });
                let stmts = self.sub_body(|l| match nil_tail {
                    // the body up to the LOADNIL, falling off it with no values
                    Some(t) => {
                        l.block(at, t, &[l.pc_at(t)])?;
                        if inline::ends_in_return(&l.body) { Ok(()) } else { l.emit(Stmt::Return(vec![Expr::Nil; targets.len()].into())) }
                    }
                    None => {
                        l.block(at, end, &exits)?;
                        if inline::ends_in_return(&l.body) { Ok(()) } else { l.ret_from(&targets) }
                    }
                });
                self.ret = None;
                let stmts = match stmts {
                    Ok(s) => s,
                    Err(e) => {
                        if self.inline.is_some_and(|c| c.trace) {
                            eprintln!("   sandbox f{} {at}..{end} as returns: {e}", self.proto_id);
                        }
                        continue;
                    }
                };
                if self.pending.is_empty() && stmts.iter().any(|s| !s.bodies().is_empty()) && variants.iter().all(|v| v.stmts != stmts) {
                    variants.push(Sub { stmts, values: Vec::new(), many: false, targets: targets.clone(), dropped: Vec::new(), start: start.clone(), returns: true, laid: Default::default() });
                }
            }
            self.ret = outer_ret;
            return Ok((!variants.is_empty()).then_some(variants));
        }
        // Luau 0.746+ leaves out the move when an inlined call returns a parameter: the result
        // is the register the argument went into, which the region never writes. Those are
        // registers read after it that hold a value made just before (flushed into a new local,
        // or `assigned_last`)
        let kept = live
            .without(written)
            .iter()
            .filter(|&r| matches!(self.slots[r as usize], Slot::Local(l) if start.get(&l).is_some_and(|&(sr, new)| (new && fresh.contains(&r) || assigned_last == Some(l)) && sr == r)))
            .collect::<Vec<_>>();
        let stmts = self.sub_body(|l| l.block(at, end, &exits))?;
        if stmts.iter().any(Stmt::terminates) {
            return Ok(None);
        }
        let mut values = Vec::new();
        let mut used = Vec::new();
        let mut many = false;
        // registers of variables from before the region that it wrote: the call's result
        // when Luau put it straight there (`x = f()`), or the callee assigning its upvalue
        let mut outer = Vec::new();
        for &r in &targets {
            match self.slots[r as usize] {
                Slot::Pending(id) => {
                    let p = &self.pending[self.index_of(id)];
                    match (&p.span, &p.value) {
                        (Span::One, Value::Expr(e)) => values.push((**e).clone()),
                        (Span::One, Value::Table(fields, ..)) => values.push(table(fields.as_ref().clone())),
                        (Span::Many(n), Value::Expr(e)) if p.reg == targets[0] && *n as usize == targets.len() => {
                            if r == targets[0] {
                                values.push((**e).clone());
                                many = true;
                            }
                        }
                        _ => return Ok(None),
                    }
                    used.push(id);
                }
                Slot::Local(l) if start.contains_key(&l) => {
                    outer.push(r);
                    values.push(Expr::Local(l));
                }
                Slot::Local(l) => values.push(Expr::Local(l)),
                Slot::Free => return Ok(None),
            }
        }
        // anything else the region computed and left behind: a value nothing reads is still
        // the callee's return value when the call's result isn't used (`dropped`), a
        // value list or method can't be left behind like that
        let mut dropped = Vec::new();
        for p in &self.pending {
            if used.contains(&p.id) {
                continue;
            }
            match (&p.span, &p.value) {
                (Span::One, Value::Expr(e)) => dropped.push((p.reg, (**e).clone())),
                (Span::One, Value::Table(fields, ..)) => dropped.push((p.reg, table(fields.as_ref().clone()))),
                _ => return Ok(None),
            }
        }
        dropped.sort_by_key(|(r, _)| *r);
        let mut variants = Vec::new();
        // a call returning several values where only some are read after it: its results
        // landed in consecutive registers, so the call has to write all of them
        if !dropped.is_empty() && !targets.is_empty() && !many && values.len() == targets.len() {
            let mut both = targets.iter().copied().zip(values.iter().cloned()).collect::<Vec<_>>();
            both.extend(dropped.iter().cloned());
            both.sort_by_key(|(r, _)| *r);
            let regs = both.iter().map(|(r, _)| *r).collect::<Vec<_>>();
            if together(&regs) {
                let vals = both.into_iter().map(|(_, e)| e).collect::<Vec<_>>();
                variants.push(Sub { stmts: stmts.clone(), values: vals, many: false, targets: regs, dropped: Vec::new(), start: start.clone(), returns: false, laid: Default::default() });
            }
        }
        // a result the region never wrote (see `kept`), when it wrote none of its own
        // (the newest value first: arguments are evaluated just before the body)
        if targets.is_empty() && self.pending.is_empty() {
            let mut kept = kept.iter().filter_map(|&r| match self.slots[r as usize] {
                Slot::Local(l) => Some((l, r)),
                _ => None,
            }).collect::<Vec<_>>();
            // (the variable just assigned last: a value made after that statement is newer)
            kept.sort_unstable_by_key(|&(l, r)| (assigned_last == Some(l), std::cmp::Reverse((l, r))));
            for (l, r) in kept {
                variants.push(Sub { stmts: stmts.clone(), values: vec![Expr::Local(l)], many: false, targets: vec![r], dropped: Vec::new(), start: start.clone(), returns: false, laid: Default::default() });
            }
        }
        // as results: each one is an assignment at the very end
        if in_a_row {
            let mut stmts = stmts.clone();
            let mut values = values.clone();
            let mut ok = true;
            for (i, &r) in targets.iter().enumerate().rev() {
                if !outer.contains(&r) {
                    continue;
                }
                let Slot::Local(l) = self.slots[r as usize] else { unreachable!() };
                match stmts.last() {
                    Some(Stmt::Assign { targets: t, values: v }) if t[..] == [Expr::Local(l)] && v.len() == 1 => {
                        values[i] = v[0].clone();
                        stmts.pop();
                    }
                    _ => ok = false,
                }
            }
            if ok {
                variants.push(Sub { stmts, values, many, targets: targets.clone(), dropped: dropped.clone(), start: start.clone(), returns: false, laid: Default::default() });
            }
        }
        // as the callee's own assignments: not results at all
        if !outer.is_empty() && !many {
            let keep = targets.iter().map(|r| !outer.contains(r)).collect::<Vec<_>>();
            let targets2 = targets.iter().zip(&keep).filter(|(_, k)| **k).map(|(r, _)| *r).collect::<Vec<_>>();
            if together(&targets2) {
                let values2 = values.iter().zip(&keep).filter(|(_, k)| **k).map(|(v, _)| v.clone()).collect();
                variants.push(Sub { stmts, values: values2, many, targets: targets2, dropped, start, returns: false, laid: Default::default() });
            }
        }
        Ok(Some(variants))
    }

    // Arguments the copy never reads (the branch that did was folded away) are still evaluated
    // before it, and left in their registers. With as many of those as there are parameters
    // nothing is known about, in the order arguments are evaluated, each is the argument for one.
    // (Parameters a folded condition reads are bound to what the fold said: not these.)
    fn unread_arguments(&self, at: usize, end: usize, mut plan: inline::Plan, sub: &Sub) -> inline::Plan {
        let missing = plan.binds.iter().filter(|b| **b == Bind::Unbound).count();
        let read = |i: usize, r: u8| self.live_in.get(i).is_none_or(|live| live.has(r));
        let mut unread = self
            .pending
            .iter()
            .filter(|p| p.span == Span::One && matches!(p.value, Value::Expr(_)) && !read(at, p.reg) && !read(end, p.reg))
            .map(|p| p.reg)
            .filter(|r| !sub.targets.contains(r) && !plan.binds.contains(&Bind::Reg(*r)))
            .collect::<Vec<_>>();
        if missing == 0 || unread.len() != missing {
            return plan;
        }
        unread.sort_unstable();
        let mut unread = unread.into_iter();
        let binds = plan.binds.iter().map(|b| if *b == Bind::Unbound { Bind::Reg(unread.next().unwrap()) } else { b.clone() }).collect::<Vec<_>>();
        let made = |r: u8| self.pending.iter().any(|p| p.reg == r);
        let regs = binds.iter().filter_map(|b| if let Bind::Reg(r) = b { Some(*r) } else { None }).filter(|&r| made(r)).collect::<Vec<_>>();
        if regs.windows(2).all(|w| w[0] < w[1]) {
            plan.binds = binds;
        }
        plan
    }

    // the region as a call: arguments from the registers the parameters were bound to
    // `local a = n; return a * f()`, where f changes n, isn't `n * f()` where this function is
    // pasted in turn (see `Ctx::read_late`), so the value stays in a local
    fn keep_read_before(&mut self, at: usize, end: usize) -> Result<(), Error> {
        let Some(ctx) = self.inline else { return Ok(()) };
        let calls = self.insns[at..end].iter().any(|i| matches!(i.op, Op::CALL | Op::CALLFB));
        let late = self.pending.iter().rposition(|p| {
            let Value::Expr(e) = &p.value else { return false };
            let Expr::Upvalue(u) = &**e else { return false };
            let u = *u;
            let sets = self.insns[at..end].iter().any(|i| i.op == Op::SETUPVAL && i.b == u);
            // (what a call is given, a list and what's joined get a register of their own)
            let own = self.insns[end..].iter().find(|i| i.target().is_some() || liveness::reads(i).has(p.reg)).is_some_and(|i| matches!(i.op, Op::CALL | Op::CALLFB | Op::CONCAT | Op::SETLIST | Op::RETURN));
            !own && (sets || calls) && ctx.read_late(self.proto_id, u, sets)
        });
        late.map_or(Ok(()), |k| self.flush_oldest(k + 1))
    }

    fn call_inlined(&mut self, at: usize, end: usize, func: Expr, plan: &inline::Plan, sub: &Sub) -> Result<(), Error> {
        // operands are read as of the region's end
        self.at = end - 1;
        self.pc = self.insns[end - 1].pc;
        let regs = plan.binds.iter().filter_map(|b| if let Bind::Reg(r) = b { Some(*r) } else { None }).collect::<Vec<_>>();
        // what counts is whether an argument is read after the region: a loop in the callee's
        // body reads its parameter again within it. (A result register that also held an
        // argument, see `kept` in `sandbox`: its later reads are the call's result.)
        let after = self.live_in.get(end).copied().unwrap_or_default();
        let ignore = sub.targets.iter().copied().chain(regs.iter().copied().filter(|&r| !after.has(r))).collect::<Vec<_>>();
        // (the results' registers are set aside first, the arguments' above them: one below was in
        // a variable, and so was one that's still taken after the call)
        if self.nested == 0 && !self.chunk.laid_out && self.proto.locals.is_empty() {
            let fresh = sub.targets.first().filter(|&&t| !matches!(self.slots[t as usize], Slot::Local(_)));
            let pending = |r: u8| match self.slots[r as usize] {
                Slot::Pending(id) => Some(self.index_of(id)).filter(|&k| self.pending[k].span == Span::One),
                _ => None,
            };
            let local = regs.iter().filter(|&&r| fresh.is_some_and(|&t| r < t) || sub.targets.is_empty() && self.still_taken(r)).filter_map(|&r| pending(r)).max();
            if let Some(index) = local.filter(|&index| !self.inside_an_expression(index)) {
                self.kept = true;
                if self.keep {
                    self.flush_keeping(index + 1, &regs)?;
                }
            }
        }
        self.taking_arguments = true;
        let operands = self.take_ignoring(&regs, &ignore);
        self.taking_arguments = false;
        let operands = operands?
            .into_iter()
            .map(|o| self.plain(o))
            .collect::<Result<Vec<_>, _>>()?;
        let mut operands = operands.into_iter();
        let mut args = plan
            .binds
            .iter()
            .map(|b| match b {
                Bind::Unbound => Expr::Nil,
                Bind::Const(c) => c.clone(),
                Bind::Reg(_) => operands.next().unwrap(),
            })
            .collect::<Vec<_>>();
        while args.last() == Some(&Expr::Nil) {
            args.pop();
        }
        // `b = a; b = f(b)`, where Luau put the argument straight into b (see `starts_local`),
        // is `b = f(a)` when nothing else in the call can see the difference
        if let [t] = sub.targets[..]
            && let Slot::Local(l) = self.slots[t as usize]
            && !self.ever_by_ref[l as usize]
            // (a value still waiting to be read may be b's new value)
            && self.pending.iter().all(|p| matches!(p.value, Value::Table(..)))
            && let Some(Stmt::Assign { targets, values }) = self.body.last()
            && targets[..] == [Expr::Local(l)]
            && let [value] = &values[..]
            && (pure_constant(value) || matches!(value, Expr::Local(x) if *x != l && !self.ever_by_ref[*x as usize]))
            && args.iter().filter(|a| **a == Expr::Local(l)).count() == 1
            && args.iter().all(|a| pure_constant(a) || matches!(a, Expr::Local(_)))
        {
            let value = value.clone();
            if let Some(stmt) = self.body.pop() {
                self.popped.push((self.body.len(), stmt));
            }
            for a in &mut args {
                if *a == Expr::Local(l) {
                    *a = value.clone();
                }
            }
        }
        self.keep_read_before(at, end)?;
        let n = sub.targets.len();
        let call = Expr::Call { func: Box::new(func), args, multret: sub.many || n > 1, at: At(0) };
        match n {
            0 => self.emit(Stmt::Call(call)),
            1 => self.write(sub.targets[0], call),
            n => self.results(sub.targets[0], n as u8, call),
        }
    }
}

impl Lifter<'_> {
    // whether insns[at..end) can be a body of its own: its jumps stay inside or go to its end
    // (or where Luau threaded that), and nothing outside jumps into its middle
    // As a function body (`returns`), a jump to a RETURN like the one at its end is one to
    // its end: Luau threads jumps to a RETURN to wherever there's a copy of it.
    fn closed_region(&self, at: usize, end: usize, returns: bool, (call, reach): (usize, usize)) -> bool {
        let (lo, hi) = (self.pc_at(at), self.pc_at(end));
        // a FASTCALL belongs with the CALL it guards
        if call >= end {
            return false;
        }
        let mut exits = self.exits_from(end);
        if returns {
            exits.extend(self.return_copies(end));
        }
        let leaves = |t: usize| (t < lo || t >= hi) && !exits.contains(&t);
        !leaves(reach.max(lo))
            && between(&self.jumps_from, at, end).iter().all(|&k| self.insns[k].target().is_none_or(|t| if t == lo { k > at || exits.contains(&t) } else { !leaves(t) }))
            && !self.jumped_into(at, end, lo + 1, hi)
    }

    // Whether insns[at..end) is code of its own (or a function body's, returning before its end)
    // that leaves its results next to each other, as an inlined copy does
    fn whole_region(&self, at: usize, end: usize, returns: bool, regions: &mut Regions) -> bool {
        let n = end - at;
        for k in at + regions.upto.len()..end {
            let i = self.insns[k];
            let (written, call, reach) = regions.upto.last().copied().unwrap_or_default();
            let guarded = match i.op {
                Op::FASTCALL | Op::FASTCALL1 | Op::FASTCALL2 | Op::FASTCALL2K | Op::FASTCALL3 | Op::FASTPCALL => self.idx(i.pc + 1 + i.c as usize).unwrap_or(usize::MAX),
                _ => 0,
            };
            regions.upto.push((written.union(self.effects[k].1), call.max(guarded), reach.max(i.target().unwrap_or(0))));
        }
        if regions.whole.len() < n {
            regions.whole.resize(n, [None; 2]);
        }
        if let Some(whole) = regions.whole[n - 1][returns as usize] {
            return whole;
        }
        let (written, call, reach) = regions.upto[n - 1];
        let targets = written.intersect(self.live_in.get(end).copied().unwrap_or_default());
        let whole = self.in_a_row(targets, returns) && self.closed_region(at, end, returns, (call, reach)) && (!returns || self.returns_early(at, end));
        regions.whole[n - 1][returns as usize] = Some(whole);
        whole
    }

    // (results are next to each other. A variable from before the region that it wrote may be
    // one of them, or one the callee changes as its upvalue: then it can be anywhere)
    fn in_a_row(&self, targets: Regs, returns: bool) -> bool {
        let together = |t: Regs| {
            let mut last = None;
            t.iter().all(|r| last.replace(r).is_none_or(|l| l + 1 == r))
        };
        together(targets) || !returns && {
            let mut new = Regs::default();
            let theirs = |r: u8| matches!(self.slots[r as usize], Slot::Local(l) if self.ever_by_ref[l as usize]);
            targets.iter().filter(|&r| !theirs(r)).for_each(|r| new.add(r as usize));
            together(new)
        }
    }
}
