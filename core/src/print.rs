use std::collections::{HashMap, HashSet};

use crate::map::{HashMap as QMap, HashSet as QSet};

use crate::about;
use crate::ast::{BinOp, Capture, Closure, Expr, Field, Function, Member, Place, Stmt, UnOp};
use crate::shape::ITSELF;

const KEYWORDS: &[&str] = &[
    "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "if", "in", "local", "nil", "not",
    "or", "repeat", "return", "then", "true", "until", "while",
];
// (`continue` isn't one: Luau only reads it as a statement where it can't be a call or an
// assignment, so `while continue do` reads a variable)

pub fn is_identifier(name: &[u8]) -> bool {
    let Ok(name) = std::str::from_utf8(name) else { return false };
    let mut chars = name.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !KEYWORDS.contains(&name)
}

// Precedence, loosest first. Atoms and prefix expressions sit above every operator.
const IF_ELSE: u8 = 0;
const OR: u8 = 1;
const AND: u8 = 2;
const COMPARE: u8 = 3;
const CONCAT: u8 = 4;
const ADD: u8 = 5;
const MUL: u8 = 6;
const UNARY: u8 = 7;
const POW: u8 = 8;
const ATOM: u8 = 10;

fn binary_precedence(op: BinOp) -> (u8, bool, &'static str) {
    match op {
        BinOp::Or => (OR, false, "or"),
        BinOp::And => (AND, false, "and"),
        BinOp::Concat => (CONCAT, true, ".."),
        BinOp::Add => (ADD, false, "+"),
        BinOp::Sub => (ADD, false, "-"),
        BinOp::Mul => (MUL, false, "*"),
        BinOp::Div => (MUL, false, "/"),
        BinOp::IDiv => (MUL, false, "//"),
        BinOp::Mod => (MUL, false, "%"),
        BinOp::Pow => (POW, true, "^"),
        BinOp::Eq => (COMPARE, false, "=="),
        BinOp::Ne => (COMPARE, false, "~="),
        BinOp::Lt => (COMPARE, false, "<"),
        BinOp::Le => (COMPARE, false, "<="),
        BinOp::Gt => (COMPARE, false, ">"),
        BinOp::Ge => (COMPARE, false, ">="),
    }
}

fn precedence(expr: &Expr) -> u8 {
    match expr {
        Expr::Binary(op, ..) => binary_precedence(*op).0,
        // printed as `a ~= b`
        Expr::Unary(UnOp::Not, inner) if matches!(inner.as_ref(), Expr::Binary(BinOp::Eq | BinOp::Ne, ..)) => COMPARE,
        Expr::Unary(UnOp::Plain, inner) => precedence(inner),
        Expr::Unary(..) => UNARY,
        Expr::Number(n) if n.is_finite() && n.is_sign_negative() => UNARY,
        Expr::Number(n) if n.is_nan() && n.is_sign_positive() => UNARY,
        Expr::IfElse(..) => IF_ELSE,
        _ => ATOM,
    }
}

fn is_prefix(expr: &Expr) -> bool {
    matches!(
        expr,
        Expr::Local(_) | Expr::Upvalue(_) | Expr::Global(_) | Expr::Index(..) | Expr::Call { .. } | Expr::MethodCall { .. }
    )
}

// the operands of a chain of one operator, `a or b or c` however it nests
fn flatten<'e>(op: BinOp, e: &'e Expr, out: &mut Vec<&'e Expr>) {
    match e {
        Expr::Binary(o, left, right) if *o == op => {
            flatten(op, left, out);
            flatten(op, right, out);
        }
        e => out.push(e),
    }
}

fn is_chain(e: &Expr) -> bool {
    matches!(e, Expr::Binary(BinOp::And | BinOp::Or, ..))
}

// printed text moved one level deeper (strings never hold a raw line break)
fn deeper(text: &str) -> String {
    text.replace('\n', "\n\t")
}

// whether parts joined by `sep` fit in `limit` on the lines where they meet: the lines inside a
// part spread over several (a closure, a table, a wrapped call) were already laid out at its level
fn fits(parts: &[&str], sep: &str, limit: usize) -> bool {
    let mut line = 0;
    for (i, part) in parts.iter().enumerate() {
        let first = part.split('\n').next().unwrap();
        line += if i == 0 { 0 } else { sep.len() } + first.len();
        if let Some((_, last)) = part.rsplit_once('\n') {
            if line > limit {
                return false;
            }
            line = last.len();
        }
    }
    line <= limit
}

pub fn number(n: f64) -> String {
    // 0 / 0 makes x86's default NaN, which has the sign bit set; negating it clears the sign.
    // The lifter refuses NaNs with any other payload.
    if n.is_nan() {
        if n.is_sign_negative() { "(0 / 0)".into() } else { "-(0 / 0)".into() }
    } else if n.is_infinite() {
        if n > 0.0 { "(1 / 0)".into() } else { "(-1 / 0)".into() }
    } else if n == 0.0 {
        if n.is_sign_negative() { "-0".into() } else { "0".into() }
    } else if n == n.trunc() && n.abs() < 1e16 {
        format!("{}", n as i64)
    } else if n.abs() >= 1e16 || n.abs() < 1e-5 {
        format!("{n:e}")
    } else {
        format!("{n}")
    }
}

// 4294967295 as 0xFFFFFFFF, which is the same number to Luau. 86400 says more as it is
fn hex(n: f64) -> Option<String> {
    let whole = n == n.trunc() && (65536.0..=9007199254740992.0).contains(&n.abs()) && n % 100.0 != 0.0;
    whole.then(|| format!("{}0x{:X}", if n < 0.0 { "-" } else { "" }, n.abs() as u64))
}

// How the source is written, where Luau has more than one way to say the same thing: none of these
// change what a script does. The default is what reads best
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Style {
    // name locals after how they're used, when the bytecode doesn't say what they were called
    pub guess_names: bool,
    // how guessed names are written
    pub casing: Casing,
    // `_` for loop variables and parameters nothing uses
    pub underscore_unused: bool,
    // `x += y`
    pub compound: bool,
    // `{x}` in backticks, or the `string.format` call it stands for
    pub interpolation: bool,
    // `function t:m()`, or `function t.m(self)`
    pub methods: bool,
    pub types: bool,
    // on parameters known only to be a table or a function too, as the widest type that is one
    pub loose_types: bool,
    // on parameters without a type, what they have to be from how they're used (see proven.rs)
    pub proven_types: bool,
    // letters outside ASCII as they are, or as `\u{...}`
    pub unicode: bool,
    pub single_quotes: bool,
    // spaces per level, 0 for tabs
    pub indent: u8,
    // around functions
    pub blank_lines: bool,
    // where a function was and what it uses from outside, above its code (see about.rs)
    pub function_comments: bool,
    // the line each statement was on in the source, after it
    pub line_comments: bool,
    // how long a line may get, indentation included (a tab counts as 4), where it can be broken.
    // 0 for the usual: some 100 characters of code
    pub width: u16,
    // tables with more than a few fields on one line too, while they fit
    pub short_tables: bool,
    // whole numbers from 65536 on in hexadecimal, unless they're round in decimal
    pub hex: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Casing {
    AsFound,
    Camel,
    Pascal,
    Snake,
}

impl Default for Style {
    fn default() -> Style {
        Style {
            guess_names: true,
            casing: Casing::AsFound,
            underscore_unused: true,
            compound: true,
            interpolation: true,
            methods: true,
            types: true,
            loose_types: false,
            proven_types: false,
            unicode: true,
            single_quotes: false,
            indent: 0,
            blank_lines: false,
            function_comments: false,
            line_comments: false,
            width: 0,
            short_tables: false,
            hex: false,
        }
    }
}

impl Casing {
    // the name in this casing, or as it was when that isn't a name anymore
    pub fn apply(self, name: &str) -> String {
        let chars = name.chars().collect::<Vec<_>>();
        let mut words = vec![String::new()];
        for (i, &c) in chars.iter().enumerate() {
            let before = i.checked_sub(1).map(|i| chars[i]);
            let after = chars.get(i + 1);
            // `fooBar`, and `HTTPService` before the S
            let starts = c.is_ascii_uppercase() && before.is_some_and(|b| !b.is_ascii_uppercase() || after.is_some_and(char::is_ascii_lowercase));
            if c == '_' || starts {
                words.push(String::new());
            }
            if c != '_' {
                words.last_mut().unwrap().push(c.to_ascii_lowercase());
            }
        }
        words.retain(|w| !w.is_empty());
        let capital = |w: &String| w[..1].to_ascii_uppercase() + &w[1..];
        let out = match self {
            Casing::AsFound => return name.into(),
            Casing::Snake => words.join("_"),
            Casing::Pascal => words.iter().map(capital).collect(),
            Casing::Camel => words.iter().enumerate().map(|(i, w)| if i == 0 { w.clone() } else { capital(w) }).collect::<String>(),
        };
        if is_identifier(out.as_bytes()) && !TAKEN.contains(&&out[..]) { out } else { name.into() }
    }
}

fn escape_into(bytes: &[u8], quote: char, unicode: bool, out: &mut String) {
    let mut rest = bytes;
    while !rest.is_empty() {
        let (valid, bad) = match std::str::from_utf8(rest) {
            Ok(s) => (s, &[][..]),
            Err(e) => (std::str::from_utf8(&rest[..e.valid_up_to()]).unwrap(), &rest[e.valid_up_to()..]),
        };
        for c in valid.chars() {
            match c {
                c if c == quote => {
                    out.push('\\');
                    out.push(c);
                }
                // `{` opens an expression in an interpolated string
                '{' if quote == '`' => out.push_str("\\{"),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                c if (c as u32) < 0x20 || c as u32 == 0x7f => out.push_str(&format!("\\{:03}", c as u32)),
                c if !unicode && !c.is_ascii() => out.push_str(&format!("\\u{{{:X}}}", c as u32)),
                c => out.push(c),
            }
        }
        match bad.split_first() {
            Some((&byte, after)) => {
                out.push_str(&format!("\\{byte:03}"));
                rest = after;
            }
            None => rest = &[],
        }
    }
}

// whether `local` is indexed or has a method called on it in `body`, or in a closure there that
// captures it
fn used_as_object(functions: &[Function], body: &[Stmt], local: u32) -> bool {
    fn uses(functions: &[Function], body: &[Stmt], var: &Expr) -> bool {
        let expr = |e: &Expr| {
            let mut found = false;
            visit_expr(e, &mut |e| match e {
                Expr::Index(t, _) | Expr::MethodCall { object: t, .. } if **t == *var => found = true,
                Expr::Closure(c) => found |= captured_use(functions, c, var),
                _ => {}
            });
            found
        };
        body.iter().any(|stmt| {
            let here = match stmt {
                Stmt::Local { values, .. } | Stmt::Return(values) | Stmt::Class { values, .. } => values.iter().any(expr),
                Stmt::Assign { targets, values } => targets.iter().chain(values).any(expr),
                Stmt::Call(e) => expr(e),
                Stmt::If { cond, .. } | Stmt::While { cond, .. } | Stmt::Repeat { cond, .. } => expr(cond),
                Stmt::NumericFor { from, to, step, .. } => expr(from) || expr(to) || step.as_ref().is_some_and(expr),
                Stmt::GenericFor { values, .. } => values.iter().any(expr),
                Stmt::LocalFunction { closure, .. } => captured_use(functions, closure, var),
                Stmt::Break | Stmt::Continue | Stmt::Do(_) => false,
            };
            here || stmt.bodies().into_iter().any(|b| uses(functions, b, var))
        })
    }
    fn captured_use(functions: &[Function], closure: &Closure, var: &Expr) -> bool {
        closure.captures.iter().enumerate().any(|(k, c)| {
            let same = match (c, var) {
                (Capture::Local(l), Expr::Local(v)) => l == v,
                (Capture::Upvalue(u), Expr::Upvalue(v)) => u == v,
                _ => false,
            };
            same && uses(functions, &functions[closure.proto].body, &Expr::Upvalue(k as u8))
        })
    }
    uses(functions, body, &Expr::Local(local))
}

// every expression inside `e`, `e` included, but not inside functions it creates
fn visit_expr(e: &Expr, f: &mut impl FnMut(&Expr)) {
    f(e);
    match e {
        Expr::Index(a, b) | Expr::Binary(_, a, b) => {
            visit_expr(a, f);
            visit_expr(b, f);
        }
        Expr::Unary(_, a) => visit_expr(a, f),
        Expr::IfElse(a, b, c) => {
            visit_expr(a, f);
            visit_expr(b, f);
            visit_expr(c, f);
        }
        Expr::Call { func, args, .. } => {
            visit_expr(func, f);
            args.iter().for_each(|a| visit_expr(a, f));
        }
        Expr::MethodCall { object, args, .. } => {
            visit_expr(object, f);
            args.iter().for_each(|a| visit_expr(a, f));
        }
        Expr::Table(fields) => fields.iter().for_each(|field| match field {
            Field::Positional(v) => visit_expr(v, f),
            Field::Keyed(k, v) => {
                visit_expr(k, f);
                visit_expr(v, f);
            }
        }),
        _ => {}
    }
}

fn compound(target: &Expr) -> bool {
    match target {
        Expr::Local(_) | Expr::Upvalue(_) | Expr::Global(_) => true,
        Expr::Index(table, key) => {
            matches!(table.as_ref(), Expr::Local(_)) && matches!(key.as_ref(), Expr::Local(_) | Expr::String(_) | Expr::Number(_))
        }
        _ => false,
    }
}

fn plainly(e: &Expr) -> &Expr {
    if let Expr::Unary(UnOp::Plain, e) = e { e } else { e }
}

pub fn compound_symbol(op: BinOp, right: &Expr) -> Option<&'static str> {
    Some(match op {
        BinOp::Add => "+",
        BinOp::Sub => "-",
        BinOp::Mul => "*",
        BinOp::Div => "/",
        BinOp::IDiv => "//",
        BinOp::Mod => "%",
        BinOp::Pow => "^",
        // `s = s .. a .. b` concatenates all three at once; `s ..= a .. b` doesn't
        BinOp::Concat if !matches!(right, Expr::Binary(BinOp::Concat, ..)) => "..",
        _ => return None,
    })
}

// Names a new one shouldn't hide
const TAKEN: &[&str] = &[
    "_", "self", "continue", "type", "export", "typeof", "assert", "error", "getmetatable", "setmetatable", "ipairs", "next", "pairs", "pcall", "xpcall",
    "print", "warn", "rawequal", "rawget", "rawlen", "rawset", "require", "select", "tonumber", "tostring", "unpack", "loadstring", "newproxy", "getfenv",
    "setfenv", "gcinfo", "bit32", "buffer", "coroutine", "debug", "math", "os", "string", "table", "utf8", "vector", "task", "game", "workspace", "script",
    "plugin", "shared", "Enum", "Instance", "Vector2", "Vector3", "CFrame", "Color3", "UDim", "UDim2",
];

// `("%* of %*"):format(a, b)` is exactly what Luau compiles `{a} of {b}` in backticks to:
// the literal text with `%` doubled and `%*` for each expression
// (one value, like the call it stands for: one whose results spread stays a call)
fn interpolation(object: &Expr, method: &[u8], args: &[Expr], multret: bool) -> Option<Vec<Vec<u8>>> {
    let Expr::String(format) = object else { return None };
    if multret || method != b"format" || args.is_empty() || args.last().is_some_and(Expr::expands) {
        return None;
    }
    let mut parts = vec![Vec::new()];
    let mut bytes = format.iter();
    while let Some(&b) = bytes.next() {
        if b != b'%' {
            parts.last_mut().unwrap().push(b);
            continue;
        }
        match bytes.next() {
            Some(b'%') => parts.last_mut().unwrap().push(b'%'),
            Some(b'*') => parts.push(Vec::new()),
            _ => return None,
        }
    }
    (parts.len() == args.len() + 1).then_some(parts)
}

struct Scope {
    proto: usize,
    locals: Vec<Option<String>>,
    upvalues: Vec<String>,
    // the variables those are
    origins: Vec<Option<about::Var>>,
}

struct Printer<'a> {
    style: Style,
    // for the comments on functions
    about: &'a [about::Proto],
    facts: about::Facts,
    // what each function's locals are annotated with
    types: &'a [Vec<Option<String>>],
    // which locals the bytecode has the name of
    known: &'a [Vec<bool>],
    // the ones guess.rs named
    guessed: &'a [Vec<bool>],
    functions: &'a [Function],
    main: usize,
    // per function: anonymous in the source, so printed in a form that doesn't name it
    anonymous: &'a [bool],
    reserved: QSet<Vec<u8>>,
    // the names in sight, with how many variables have each, and in the order they came: with the
    // name each is a numbered copy of
    taken: QMap<String, usize>,
    visible: Vec<(String, Option<(String, usize)>)>,
    // for each name, the number its next numbered copy starts looking from: the smallest that may be
    // free (without this, n locals wanting one name take n² tries)
    next_number: QMap<String, usize>,
    counter: usize,
    scopes: Vec<Scope>,
    // names called with `:` somewhere: a function stored under one is likely a method
    methods: QSet<Vec<u8>>,
    // tables set up as classes (`X.__index = X`), by printed name
    class_tables: QSet<String>,
    // globals Luau won't import here: assigned somewhere in the chunk, or all of them when it
    // uses getfenv/setfenv (None)
    no_imports: Option<QSet<Vec<u8>>>,
    // what a vector constant is built with: Roblox's spelling for Roblox's bytecode, the
    // vector library's elsewhere (plain Luau has no Vector3)
    vector_ctor: &'static str,
    // per function, the locals something reads, writes or captures
    used: Vec<QSet<u32>>,
    // what to call a local instead of the name it gets here (see `Naming`), and every name given
    renames: HashMap<String, String>,
    given: Vec<String>,
    // the functions about to be declared, by function and local, that can hide the variable of their
    // name (see `can_hide`), and how many times that was asked
    hides: QSet<(usize, u32)>,
    asked: usize,
    // how much is on the line before the expression being printed, for `Style::width`
    lead: usize,
}

// Globals whose fields Roblox's compiler never imports (its mutable globals), and Enum, whose
// values never change, so a cached lookup and one at run time read the same thing
const ROBLOX_NOT_IMPORTED: &[&[u8]] = &[b"game", b"Game", b"workspace", b"Workspace", b"script", b"plugin", b"shared", b"_G", b"Enum"];

// `roblox`: the bytecode came from Roblox's compiler, which imports differently (see
// Expr::RuntimeKey)
pub fn print_chunk(functions: &[Function], main: usize, roblox: bool, anonymous: &[bool], about: &[about::Proto], types: &[Vec<Option<String>>], known: &[Vec<bool>], guessed: &[Vec<bool>], style: Style, renames: Option<&HashMap<String, String>>) -> String {
    let print_with = |renames| print_with(functions, main, roblox, anonymous, about, types, known, guessed, style, renames);
    let (text, given, reserved) = print_with(HashMap::new());
    let text = match renames.map(|r| settle_names(r, &given, &reserved)) {
        Some(renames) if !renames.is_empty() => print_with(renames).0,
        _ => text,
    };
    if style.indent == 0 { text } else { spaces(&text, style.indent.into()) }
}

// (strings never hold a raw line break, so a line that starts with tabs is indented by them)
fn spaces(text: &str, each: usize) -> String {
    let mut out = String::with_capacity(text.len() * 5 / 4);
    for line in text.split_inclusive('\n') {
        let code = line.trim_start_matches('\t');
        out.extend(std::iter::repeat_n(' ', (line.len() - code.len()) * each));
        out.push_str(code);
    }
    out
}

// The new names that can be used, each made different from every other name in the script: from
// the locals that keep theirs, from the globals it reads, and from Luau's own
fn settle_names(renames: &HashMap<String, String>, given: &[String], reserved: &QSet<Vec<u8>>) -> HashMap<String, String> {
    let wanted = |n: &String| renames.get(n).filter(|w| *w != n && is_identifier(w.as_bytes()) && w.len() <= 64);
    let mut taken = given.iter().filter(|n| wanted(n).is_none()).cloned().collect::<HashSet<_>>();
    let mut out = HashMap::new();
    for name in given {
        let Some(want) = wanted(name).filter(|_| !out.contains_key(name)) else { continue };
        let free = |n: &str| !taken.contains(n) && !reserved.contains(n.as_bytes()) && !TAKEN.contains(&n);
        let new = std::iter::once(want.clone()).chain((2..).map(|i| format!("{want}{i}"))).find(|n| free(n)).unwrap();
        taken.insert(new.clone());
        out.insert(name.clone(), new);
    }
    out
}

fn print_with(functions: &[Function], main: usize, roblox: bool, anonymous: &[bool], about: &[about::Proto], types: &[Vec<Option<String>>], known: &[Vec<bool>], guessed: &[Vec<bool>], style: Style, renames: HashMap<String, String>) -> (String, Vec<String>, QSet<Vec<u8>>) {
    let mut reserved = QSet::default();
    let mut methods = QSet::default();
    for function in functions {
        collect_globals(&function.body, &mut reserved);
        collect_methods(&function.body, &mut methods);
    }
    // printed for vector constants
    reserved.insert(b"Vector3".to_vec());
    reserved.insert(b"vector".to_vec());
    let mut written = QSet::default();
    for function in functions {
        collect_written_globals(&function.body, &mut written);
    }
    let fenv = reserved.contains(&b"getfenv"[..]) || reserved.contains(&b"setfenv"[..]);
    if roblox {
        written.extend(ROBLOX_NOT_IMPORTED.iter().map(|g| g.to_vec()));
    }
    let no_imports = (!fenv).then_some(written);
    let used = functions
        .iter()
        .map(|f| {
            let mut used = QSet::default();
            used_in(&f.body, &mut used);
            used
        })
        .collect();
    let facts = if style.function_comments { about::facts(functions, main) } else { Default::default() };
    let mut printer = Printer { style, about, facts, types, known, guessed, functions, main, anonymous, reserved, taken: QMap::default(), visible: Vec::new(), next_number: QMap::default(), counter: 0, scopes: Vec::new(), methods, used, class_tables: QSet::default(), no_imports, renames, given: Vec::new(), hides: QSet::default(), asked: 0, lead: 0, vector_ctor: if roblox { "Vector3.new" } else { "vector.create" } };
    printer.scopes.push(Scope { proto: main, locals: vec![None; functions[main].names.len()], upvalues: Vec::new(), origins: Vec::new() });
    let mut out = String::new();
    printer.body(&functions[main].body, 0, &mut out);
    (out, printer.given, printer.reserved)
}

// whether any of the variables is used in there, or by a function made there
fn mentions(body: &[Stmt], variables: &dyn Fn(Capture) -> bool) -> bool {
    body.iter().any(|stmt| {
        let mut found = false;
        crate::lift::stmt_exprs(stmt, &mut |e| found = found || mentions_in(e, variables));
        found || stmt.bodies().iter().any(|b| mentions(b, variables))
    })
}

fn mentions_in(e: &Expr, variables: &dyn Fn(Capture) -> bool) -> bool {
    let mut found = false;
    visit_expr(e, &mut |e| {
        found |= match e {
            Expr::Local(l) => variables(Capture::Local(*l)),
            Expr::Upvalue(u) => variables(Capture::Upvalue(*u)),
            Expr::Closure(c) => c.captures.iter().any(|&c| variables(c)),
            _ => false,
        };
    });
    found
}

fn used_in(body: &[Stmt], out: &mut QSet<u32>) {
    fn expr(e: &Expr, out: &mut QSet<u32>) {
        match e {
            Expr::Local(l) => {
                out.insert(*l);
            }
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
            Expr::Closure(c) => closure(c, out),
            Expr::Nil | Expr::Bool(_) | Expr::Number(_) | Expr::String(_) | Expr::RuntimeKey(_) | Expr::Vector(_) | Expr::VarArg { .. } => {}
            Expr::Upvalue(_) | Expr::Global(_) | Expr::Tested(_) => {}
        }
    }
    fn closure(c: &Closure, out: &mut QSet<u32>) {
        for capture in &c.captures {
            if let Capture::Local(l) = capture {
                out.insert(*l);
            }
        }
    }
    for stmt in body {
        match stmt {
            Stmt::Local { values, .. } | Stmt::Return(values) | Stmt::Class { values, .. } => values.iter().for_each(|v| expr(v, out)),
            Stmt::Assign { targets, values } => targets.iter().chain(values).for_each(|v| expr(v, out)),
            Stmt::Call(e) => expr(e, out),
            Stmt::LocalFunction { local, closure: c } => {
                out.insert(*local);
                closure(c, out);
            }
            Stmt::If { cond, .. } | Stmt::While { cond, .. } | Stmt::Repeat { cond, .. } => expr(cond, out),
            Stmt::NumericFor { from, to, step, .. } => {
                expr(from, out);
                expr(to, out);
                step.iter().for_each(|s| expr(s, out));
            }
            Stmt::GenericFor { values, .. } => values.iter().for_each(|v| expr(v, out)),
            Stmt::Break | Stmt::Continue | Stmt::Do(_) => {}
        }
        for body in stmt.bodies() {
            used_in(body, out);
        }
    }
}

fn collect_written_globals(body: &[Stmt], out: &mut QSet<Vec<u8>>) {
    for stmt in body {
        if let Stmt::Assign { targets, .. } = stmt {
            for target in targets {
                if let Expr::Global(g) = target {
                    out.insert(g.clone());
                }
            }
        }
        for body in stmt.bodies() {
            collect_written_globals(body, out);
        }
    }
}

// whether something calls `object:method()`
fn called_on(body: &[Stmt], table: &Expr, name: &[u8]) -> bool {
    body.iter().any(|stmt| {
        let mut found = false;
        crate::lift::stmt_exprs(stmt, &mut |e| visit_expr(e, &mut |e| found |= matches!(e, Expr::MethodCall { object, method, .. } if **object == *table && method == name)));
        found || stmt.bodies().into_iter().any(|b| called_on(b, table, name))
    })
}

fn collect_methods(body: &[Stmt], out: &mut QSet<Vec<u8>>) {
    fn expr(e: &Expr, out: &mut QSet<Vec<u8>>) {
        match e {
            Expr::MethodCall { object, method, args, .. } => {
                out.insert(method.clone());
                expr(object, out);
                args.iter().for_each(|a| expr(a, out));
            }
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
                expr(func, out);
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
    for stmt in body {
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
            collect_methods(body, out);
        }
    }
}

fn collect_globals(body: &[Stmt], out: &mut QSet<Vec<u8>>) {
    for stmt in body {
        if let Stmt::Class { shape, .. } = stmt
            && shape.place == Place::Global
        {
            out.insert(shape.name.clone());
        }
    }
    fn expr(e: &Expr, out: &mut QSet<Vec<u8>>) {
        match e {
            Expr::Global(name) => {
                out.insert(name.clone());
            }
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
    for stmt in body {
        match stmt {
            Stmt::Local { values, .. } | Stmt::Return(values) | Stmt::Class { values, .. } => values.iter().for_each(|v| expr(v, out)),
            Stmt::Assign { targets, values } => targets.iter().chain(values).for_each(|v| expr(v, out)),
            Stmt::Call(e) => expr(e, out),
            Stmt::LocalFunction { .. } => {}
            Stmt::If { cond, .. } | Stmt::While { cond, .. } | Stmt::Repeat { cond, .. } => expr(cond, out),
            Stmt::NumericFor { from, to, step, .. } => {
                expr(from, out);
                expr(to, out);
                step.iter().for_each(|s| expr(s, out));
            }
            Stmt::GenericFor { values, .. } => values.iter().for_each(|v| expr(v, out)),
            Stmt::Break | Stmt::Continue | Stmt::Do(_) => {}
        }
        for body in stmt.bodies() {
            collect_globals(body, out);
        }
    }
}

impl Printer<'_> {
    fn declare(&mut self, local: u32) -> String {
        self.declare_as(local, "v")
    }

    // `prefix` for a local with no name to go on: v1, or p1 for a parameter
    fn declare_as(&mut self, local: u32, prefix: &str) -> String {
        let proto = self.scopes.last().unwrap().proto;
        let wanted = self.functions[proto].names.get(local as usize).cloned().flatten().filter(|n| is_identifier(n));
        // every method has a `self` of its own, so `self` isn't handed out once like other
        // names; it's only given where no other `self` could be in sight
        if wanted.as_deref() == Some(b"self") {
            // (one further out that nothing in here uses can be hidden)
            let visible = self.scopes.last().is_some_and(|s| s.locals.iter().flatten().chain(&s.upvalues).any(|n| n == "self"));
            // the main chunk's objects are class tables, not a constructor's object
            if !visible && self.scopes.len() > 1 && !self.reserved.contains(&b"self"[..]) {
                self.scopes.last_mut().unwrap().locals[local as usize] = Some("self".into());
                return "self".into();
            }
        }
        let wanted = wanted.filter(|n| n != b"self");
        let free = |p: &Self, n: &str| !p.taken.contains_key(n) && !p.reserved.contains(n.as_bytes()) && n != "self";
        let mut copy = None;
        let name = match wanted.map(|n| String::from_utf8(n).unwrap()) {
            Some(base) if self.hides.remove(&(proto, local)) => base,
            // a name of its own, numbered from 2 when it's taken
            Some(base) => {
                let from = self.next_number.get(&base).copied().unwrap_or(1);
                let (i, name) = (from..).map(|i| (i, if i == 1 { base.clone() } else { format!("{base}{i}") })).find(|(_, c)| free(self, c)).unwrap();
                self.next_number.insert(base.clone(), i);
                copy = Some((base, i));
                name
            }
            None => loop {
                self.counter += 1;
                let candidate = format!("{prefix}{}", self.counter);
                if free(self, &candidate) {
                    break candidate;
                }
            },
        };
        *self.taken.entry(name.clone()).or_default() += 1;
        self.visible.push((name.clone(), copy));
        self.given.push(name.clone());
        let name = self.renames.get(&name).cloned().unwrap_or(name);
        self.scopes.last_mut().unwrap().locals[local as usize] = Some(name.clone());
        name
    }

    // the variables declared since there were `count` in sight are out of it: others can have their
    // names
    fn out_of_sight(&mut self, count: usize) {
        for (name, copy) in self.visible.split_off(count) {
            // (it hid another of its name)
            if self.taken[&name] > 1 {
                *self.taken.get_mut(&name).unwrap() -= 1;
                continue;
            }
            self.taken.remove(&name);
            if let Some((base, i)) = copy {
                self.next_number.entry(base).and_modify(|n| *n = i.min(*n));
            }
            let printed = self.renames.get(&name).unwrap_or(&name);
            self.class_tables.retain(|t| t != printed && !t.strip_prefix(printed.as_str()).is_some_and(|rest| rest.starts_with('.')));
        }
    }

    // a loop variable or parameter nothing uses is `_`, unless `_` already names something
    // that could be in scope or is a global the chunk reads
    fn declare_maybe_unused(&mut self, local: u32, prefix: &str) -> String {
        let proto = self.scopes.last().unwrap().proto;
        // (one the bytecode has a name for was called that, used or not)
        let known = self.known[proto].get(local as usize) == Some(&true);
        if self.style.underscore_unused && !known && !self.used[proto].contains(&local) && !self.taken.contains_key("_") && !self.reserved.contains(&b"_"[..]) {
            self.scopes.last_mut().unwrap().locals[local as usize] = Some("_".into());
            return "_".into();
        }
        self.declare_as(local, prefix)
    }

    // with its type, where there's one to say
    fn typed(&self, local: u32, name: String) -> String {
        let proto = self.scopes.last().unwrap().proto;
        match self.types[proto].get(local as usize) {
            Some(Some(t)) if self.style.types => format!("{name}: {t}"),
            _ => name,
        }
    }

    // the same for `local` in front of it
    fn declare_typed(&mut self, local: u32) -> String {
        let name = self.declare(local);
        self.typed(local, name)
    }

    fn local(&self, local: u32) -> String {
        self.scopes.last().unwrap().locals[local as usize].clone().expect("locals are declared before use")
    }

    fn body(&mut self, body: &[Stmt], indent: usize, out: &mut String) {
        // a trailing bare `return` is implied at the end of a function
        let body = match body.last() {
            Some(Stmt::Return(values)) if values.is_empty() => &body[..body.len() - 1],
            _ => body,
        };
        self.block(body, indent, out);
    }

    // how much of an expression fits on a line at this level. `usual`: without a width to keep to
    fn room(&self, indent: usize, usual: usize) -> usize {
        if self.style.width == 0 { usual } else { self.left(indent, self.style.width) }
    }

    fn left(&self, indent: usize, width: u16) -> usize {
        let tab = if self.style.indent == 0 { 4 } else { self.style.indent.into() };
        usize::from(width).saturating_sub(indent * tab + self.lead).max(20)
    }

    // about how long `local a, b = ` gets. (They get their names after their values are printed)
    fn declaring(&self, locals: &[u32]) -> usize {
        let names = &self.functions[self.scopes.last().unwrap().proto].names;
        locals.iter().map(|&l| names.get(l as usize).and_then(Option::as_ref).map_or(4, Vec::len) + 2).sum::<usize>() + 7
    }

    fn stmt(&mut self, stmt: &Stmt, indent: usize) -> String {
        let lead = match stmt {
            _ if self.style.width == 0 && !self.style.short_tables => 0,
            Stmt::Local { locals, .. } => self.declaring(locals),
            Stmt::Return(_) => "return ".len(),
            _ => 0,
        };
        let before = std::mem::replace(&mut self.lead, lead);
        let text = self.stmt_on(stmt, indent);
        self.lead = before;
        text
    }

    fn stmt_on(&mut self, stmt: &Stmt, indent: usize) -> String {
        if let Stmt::Assign { targets, values } = stmt
            && let ([Expr::Index(table, key)], [value]) = (&targets[..], &values[..])
            && **key == Expr::String(b"__index".to_vec())
            && **table == *value
            && let Some(path) = self.path(value)
        {
            self.class_tables.insert(path);
        }
        match stmt {
            // `local f = function` can't see f, so it is `local function f` (unless the function
            // had no name: `local function` would give it one)
            Stmt::Local { locals, values } if locals.len() == 1 && matches!(&values[..], [Expr::Closure(c)] if !self.anonymous[c.proto]) => {
                let Expr::Closure(closure) = &values[0] else { unreachable!() };
                let function = self.closure(closure, indent);
                let name = self.declare(locals[0]);
                format!("local function {name}{}", &function["function".len()..])
            }
            // nil is what a bare local starts as
            Stmt::Local { locals, values } if !values.is_empty() && values.len() <= locals.len() && values.iter().all(|v| *v == Expr::Nil) => {
                let names = locals.iter().map(|&l| self.declare_typed(l)).collect::<Vec<_>>();
                format!("local {}", names.join(", "))
            }
            Stmt::Assign { targets, values } if targets.len() == 1 && matches!(&values[..], [Expr::Closure(c)] if !self.anonymous[c.proto]) && self.path(&targets[0]).is_some() => {
                let Expr::Closure(closure) = &values[0] else { unreachable!() };
                let path = self.path(&targets[0]).unwrap();
                let method = match &targets[0] {
                    Expr::Index(table, key) => matches!(key.as_ref(), Expr::String(k) if self.is_method(closure, table, k)),
                    _ => false,
                };
                if method {
                    let (dot, name) = path.rsplit_once('.').unwrap();
                    let function = self.closure_as(closure, indent, true);
                    format!("function {dot}:{name}{}", &function["function".len()..])
                } else {
                    let function = self.closure(closure, indent);
                    format!("function {path}{}", &function["function".len()..])
                }
            }
            Stmt::Local { locals, values } if locals.len() == 1 && values.len() == 1 && is_chain(&values[0]) => {
                let name = self.declare_typed(locals[0]);
                let prefix = format!("local {name} = ");
                format!("{prefix}{}", self.chain(&values[0], prefix.len(), indent))
            }
            Stmt::Local { locals, values } => {
                // `Roact.Component:extend("Name")` makes a class whose functions are methods
                let class = matches!(&values[..], [Expr::MethodCall { method, args, .. }] if method == b"extend" && matches!(args[..], [Expr::String(_)]));
                let values = self.list_for(values, locals.len(), indent);
                let names = locals.iter().map(|&l| self.declare_typed(l)).collect::<Vec<_>>();
                if class {
                    self.class_tables.insert(names[0].clone());
                }
                if values.is_empty() {
                    format!("local {}", names.join(", "))
                } else {
                    format!("local {} = {values}", names.join(", "))
                }
            }
            Stmt::LocalFunction { local, closure } => {
                let name = self.declare(*local);
                let function = self.closure(closure, indent);
                format!("local function {name}{}", &function["function".len()..])
            }
            // `x = x + y` as `x += y`, where the target is read and written the same way both
            // times: a register, a global, or a register's field with a constant or register key
            Stmt::Assign { targets, values }
                if let ([target], [Expr::Binary(op, left, right)]) = (&targets[..], &values[..])
                    && (**left == ITSELF || self.style.compound && **left == *target && compound(target))
                    && let Some(symbol) = compound_symbol(*op, right) =>
            {
                let target = self.expr(target, indent);
                self.lead = target.len() + symbol.len() + 3;
                format!("{target} {symbol}= {}", self.expr(right, indent))
            }
            Stmt::Assign { targets, values } if targets.len() == 1 && values.len() == 1 && is_chain(plainly(&values[0])) => {
                let prefix = format!("{} = ", self.expr(&targets[0], indent));
                format!("{prefix}{}", self.chain(plainly(&values[0]), prefix.len(), indent))
            }
            Stmt::Assign { targets, values } => {
                let targets = targets.iter().map(|t| self.expr(t, indent)).collect::<Vec<_>>();
                self.lead = targets.iter().map(|t| t.len() + 2).sum::<usize>() + 1;
                let values = self.list_for(values, targets.len(), indent);
                format!("{} = {values}", targets.join(", "))
            }
            // a string literal can't start a statement, so no interpolation here
            Stmt::Call(Expr::MethodCall { object, method, args, .. }) => self.method_call(object, method, args, indent),
            Stmt::Call(call) => self.expr(call, indent),
            Stmt::Return(values) if values.len() == 1 && is_chain(&values[0]) => format!("return {}", self.chain(&values[0], "return ".len(), indent)),
            Stmt::Return(values) => {
                let values = self.list(values, indent);
                if values.is_empty() { "return".into() } else { format!("return {values}") }
            }
            Stmt::If { cond, then_body, else_body, .. } => {
                let mut out = String::new();
                self.if_chain(cond, then_body, else_body, indent, &mut out);
                out
            }
            Stmt::While { cond, body, .. } => {
                let cond = self.condition(cond, indent);
                let mut out = if cond.starts_with('\n') { format!("while{cond}do\n") } else { format!("while {cond} do\n") };
                self.block(body, indent + 1, &mut out);
                out.push_str(&"\t".repeat(indent));
                out.push_str("end");
                out
            }
            Stmt::Repeat { body, cond } => {
                let mut out = "repeat\n".to_string();
                self.block_until(body, Some(cond), indent + 1, &mut out);
                // the condition sees the body's locals, so it is printed after them
                let cond = if is_chain(cond) { self.chain(cond, "until ".len(), indent) } else { self.expr(cond, indent) };
                out.push_str(&"\t".repeat(indent));
                out.push_str(&format!("until {cond}"));
                out
            }
            Stmt::NumericFor { var, from, to, step, body, .. } => {
                let (from, to) = (self.expr(from, indent), self.expr(to, indent));
                let step = step.as_ref().map(|s| format!(", {}", self.expr(s, indent))).unwrap_or_default();
                let var = self.declare_maybe_unused(*var, "v");
                let mut out = format!("for {var} = {from}, {to}{step} do\n");
                self.block(body, indent + 1, &mut out);
                out.push_str(&"\t".repeat(indent));
                out.push_str("end");
                out
            }
            Stmt::GenericFor { vars, values, body } => {
                let values = self.list(values, indent);
                let vars = vars.iter().map(|&v| self.declare_maybe_unused(v, "v")).collect::<Vec<_>>();
                let mut out = format!("for {} in {values} do\n", vars.join(", "));
                self.block(body, indent + 1, &mut out);
                out.push_str(&"\t".repeat(indent));
                out.push_str("end");
                out
            }
            Stmt::Class { local, shape, values } => {
                let parent = if shape.extends { format!(" extends {}", self.prefix(&values[0], indent)) } else { String::new() };
                let name = match shape.place {
                    Place::New => self.declare(*local),
                    Place::Assigned => self.local(*local),
                    Place::Global => {
                        let name = String::from_utf8_lossy(&shape.name).into_owned();
                        self.scopes.last_mut().unwrap().locals[*local as usize] = Some(name.clone());
                        name
                    }
                };
                let pad = "\t".repeat(indent + 1);
                let word = |member: &Member| if member.private { "private " } else { "" };
                let mut out = format!("{}{}class {name}{parent}\n", if shape.place == Place::New { "local " } else { "" }, if shape.open { "open " } else { "" });
                for field in &shape.fields {
                    out.push_str(&format!("{pad}{} {}\n", if field.private { "private" } else { "public" }, String::from_utf8_lossy(&field.name)));
                }
                for (method, value) in shape.methods.iter().zip(&values[shape.extends as usize..]) {
                    let Expr::Closure(closure) = value else { continue };
                    let function = self.closure(closure, indent + 1);
                    out.push_str(&format!("{pad}{}function {}{}\n", word(method), String::from_utf8_lossy(&method.name), &function["function".len()..]));
                }
                out.push_str(&"\t".repeat(indent));
                out.push_str("end");
                out
            }
            Stmt::Break => "break".into(),
            Stmt::Continue => "continue".into(),
            Stmt::Do(body) => {
                let mut out = "do\n".to_string();
                self.block(body, indent + 1, &mut out);
                out.push_str(&"\t".repeat(indent));
                out.push_str("end");
                out
            }
        }
    }

    // the line a statement was on in the source, 0 when that isn't known
    fn line_of(&self, stmt: &Stmt) -> u32 {
        match stmt {
            Stmt::Local { values, .. } | Stmt::Assign { values, .. } | Stmt::Return(values) | Stmt::GenericFor { values, .. } => values.at.0,
            Stmt::Call(Expr::Call { at, .. } | Expr::MethodCall { at, .. }) | Stmt::If { at, .. } | Stmt::While { at, .. } | Stmt::NumericFor { at, .. } => at.0,
            Stmt::LocalFunction { closure, .. } => self.about[closure.proto].line,
            _ => 0,
        }
    }

    fn if_chain(&mut self, cond: &Expr, then_body: &[Stmt], else_body: &[Stmt], indent: usize, out: &mut String) {
        let pad = "\t".repeat(indent);
        let cond = self.condition(cond, indent);
        out.push_str(&if cond.starts_with('\n') { format!("if{cond}then\n") } else { format!("if {cond} then\n") });
        self.branch(then_body, indent + 1, out);
        match else_body {
            [] => {}
            [stmt @ Stmt::If { cond, then_body, else_body, .. }] => {
                out.push_str(&pad);
                let start = out.len();
                out.push_str("else");
                self.if_chain(cond, then_body, else_body, indent, out);
                let line = self.line_of(stmt);
                if self.style.line_comments && line > 0 {
                    let end = start + out[start..].find('\n').unwrap();
                    out.insert_str(end, &format!(" -- {line}"));
                }
                return;
            }
            body => {
                out.push_str(&pad);
                out.push_str("else\n");
                self.branch(body, indent + 1, out);
            }
        }
        out.push_str(&pad);
        out.push_str("end");
    }

    // a nested block: unlike a function body, a trailing bare `return` is kept
    // Notes whether the function `body` starts with can hide the variable that has its name now: when
    // nothing after its name uses that one, up to where the block ends (`until` is a `repeat`'s
    // condition). Its name isn't just for reading, as `debug.info` and error messages have it.
    fn can_hide(&mut self, body: &[Stmt], until: Option<&Expr>) {
        let (local, function) = match &body[0] {
            Stmt::LocalFunction { local, closure } => (*local, closure.proto),
            Stmt::Local { locals, values } if let ([l], [Expr::Closure(c)]) = (&locals[..], &values[..]) => (*l, c.proto),
            _ => return,
        };
        let scope = self.scopes.last().unwrap();
        let name = self.functions[scope.proto].names.get(local as usize).and_then(Option::as_deref);
        let Some(name) = name.filter(|&n| self.about[function].name.as_deref().is_some_and(|a| a.as_bytes() == n)) else { return };
        let Ok(name) = std::str::from_utf8(name) else { return };
        // (each looks through the rest of the block)
        if !self.taken.contains_key(name) || self.reserved.contains(name.as_bytes()) || name == "self" || self.asked >= 500 {
            return;
        }
        self.asked += 1;
        let printed = self.renames.get(name).map_or(name, String::as_str);
        let same = |c: Capture| match c {
            Capture::Local(l) => scope.locals[l as usize].as_deref() == Some(printed),
            Capture::Upvalue(u) => scope.upvalues.get(u as usize).is_some_and(|n| n == printed),
        };
        if !mentions(body, &same) && !until.is_some_and(|e| mentions_in(e, &same)) {
            self.hides.insert((scope.proto, local));
        }
    }

    fn block(&mut self, body: &[Stmt], indent: usize, out: &mut String) {
        self.block_until(body, None, indent, out);
    }

    fn block_until(&mut self, body: &[Stmt], until: Option<&Expr>, indent: usize, out: &mut String) {
        let pad = "\t".repeat(indent);
        let mut previous_end = None;
        let mut previous_function = false;
        for (i, stmt) in body.iter().enumerate() {
            let visible = self.visible.len();
            self.can_hide(&body[i..], until);
            let text = self.stmt(stmt, indent);
            // (what a statement with a body declares ends with it)
            if !stmt.bodies().is_empty() {
                self.out_of_sight(visible);
            }
            if self.style.blank_lines {
                let function = text.starts_with("local function ") || text.starts_with("function ");
                if previous_end.is_some() && (function || previous_function) {
                    out.push('\n');
                }
                previous_function = function;
            }
            // a statement starting with `(` would otherwise continue the previous line as a call
            if text.starts_with('(')
                && let Some(end) = previous_end
            {
                out.insert(end, ';');
            }
            out.push_str(&pad);
            let line = if self.style.line_comments { self.line_of(stmt) } else { 0 };
            if line > 0 {
                // (after its first line, and after the `;` it may still get)
                let first = text.find('\n').unwrap_or(text.len());
                out.push_str(&text[..first]);
                previous_end = Some(out.len());
                out.push_str(&format!(" -- {line}"));
                out.push_str(&text[first..]);
                if first < text.len() {
                    previous_end = Some(out.len());
                }
            } else {
                out.push_str(&text);
                previous_end = Some(out.len());
            }
            out.push('\n');
        }
    }

    // one of several blocks of a statement: the others don't see its variables
    fn branch(&mut self, body: &[Stmt], indent: usize, out: &mut String) {
        let visible = self.visible.len();
        self.block(body, indent, out);
        self.out_of_sight(visible);
    }

    // values assigned to `targets` names: a single-valued call in last place needs no
    // parentheses unless there are more names than values for it to spread into
    fn list_for(&mut self, values: &[Expr], targets: usize, indent: usize) -> String {
        let last = values.len().saturating_sub(1);
        values
            .iter()
            .enumerate()
            .map(|(i, v)| {
                if i == last && targets > values.len() { self.expr_last(v, indent) } else { self.expr(v, indent) }
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn string(&self, bytes: &[u8]) -> String {
        let quote = if self.style.single_quotes { '\'' } else { '"' };
        let mut out = String::with_capacity(bytes.len() + 2);
        out.push(quote);
        escape_into(bytes, quote, self.style.unicode, &mut out);
        out.push(quote);
        out
    }

    fn interpolation(&self, object: &Expr, method: &[u8], args: &[Expr], multret: bool) -> Option<Vec<Vec<u8>>> {
        if self.style.interpolation { interpolation(object, method, args, multret) } else { None }
    }

    // an expression list where the last value spreads (arguments, returns)
    fn list(&mut self, values: &[Expr], indent: usize) -> String {
        let last = values.len().saturating_sub(1);
        values
            .iter()
            .enumerate()
            .map(|(i, v)| if i == last { self.expr_last(v, indent) } else { self.expr(v, indent) })
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn expr_last(&mut self, expr: &Expr, indent: usize) -> String {
        let truncated = matches!(
            expr,
            Expr::VarArg { multret: false } | Expr::Call { multret: false, .. } | Expr::MethodCall { multret: false, .. }
        ) && !matches!(expr, Expr::MethodCall { object, method, args, multret, .. } if self.interpolation(object, method, args, *multret).is_some());
        let text = self.expr(expr, indent);
        if truncated { format!("({text})") } else { text }
    }

    fn operand(&mut self, expr: &Expr, wrap: bool, indent: usize) -> String {
        let text = self.expr(expr, indent);
        if wrap { format!("({text})") } else { text }
    }

    fn prefix(&mut self, expr: &Expr, indent: usize) -> String {
        // `(`{a}`):upper()`: an interpolated string can't be called or indexed bare
        let interpolated = matches!(expr, Expr::MethodCall { object, method, args, multret, .. } if self.interpolation(object, method, args, *multret).is_some());
        let wrap = !is_prefix(expr) || interpolated;
        self.operand(expr, wrap, indent)
    }

    fn expr(&mut self, expr: &Expr, indent: usize) -> String {
        match expr {
            Expr::Nil => "nil".into(),
            Expr::Bool(b) => b.to_string(),
            Expr::Number(n) => hex(*n).filter(|_| self.style.hex).unwrap_or_else(|| number(*n)),
            Expr::String(s) | Expr::RuntimeKey(s) => self.string(s),
            // (a build of Luau with a fourth. The sign of a 0 there comes from folding `-v`, and nobody wrote it)
            Expr::Vector(v) if v[3] != 0.0 => format!("{}({}, {}, {}, {})", self.vector_ctor, number(v[0]), number(v[1]), number(v[2]), number(v[3])),
            Expr::Vector(v) => format!("{}({}, {}, {})", self.vector_ctor, number(v[0]), number(v[1]), number(v[2])),
            Expr::VarArg { .. } => "...".into(),
            Expr::Local(l) => self.local(*l),
            Expr::Upvalue(u) => self.scopes.last().unwrap().upvalues[*u as usize].clone(),
            Expr::Global(name) => String::from_utf8_lossy(name).into_owned(),
            Expr::Index(table, key) => {
                // a key read at run time stays in brackets unless Luau wouldn't import the path
                // anyway (see Expr::RuntimeKey)
                let dotted = match key.as_ref() {
                    Expr::String(name) => is_identifier(name),
                    Expr::RuntimeKey(name) => {
                        let root = match table.as_ref() {
                            Expr::Global(g) => Some(g),
                            Expr::Index(t, _) => match t.as_ref() {
                                Expr::Global(g) => Some(g),
                                _ => None,
                            },
                            _ => None,
                        };
                        is_identifier(name) && self.no_imports.as_ref().is_none_or(|w| root.is_some_and(|g| w.contains(g)))
                    }
                    _ => false,
                };
                let table = self.prefix(table, indent);
                match key.as_ref() {
                    Expr::String(name) | Expr::RuntimeKey(name) if dotted => format!("{table}.{}", String::from_utf8_lossy(name)),
                    key => format!("{table}[{}]", self.expr(key, indent)),
                }
            }
            Expr::Call { func, args, .. } => {
                let func = self.prefix(func, indent);
                self.arguments(func, args, indent)
            }
            Expr::MethodCall { object, method, args, multret, .. } if let Some(parts) = self.interpolation(object, method, args, *multret) => {
                let mut out = String::from("`");
                // (not broken in there)
                let width = std::mem::take(&mut self.style.width);
                for (i, part) in parts.iter().enumerate() {
                    escape_into(part, '`', self.style.unicode, &mut out);
                    if let Some(arg) = args.get(i) {
                        let text = self.expr(arg, indent);
                        // `{{` isn't allowed in an interpolated string
                        let text = if text.starts_with('{') { format!("({text})") } else { text };
                        out.push('{');
                        out.push_str(&text);
                        out.push('}');
                    }
                }
                out.push('`');
                self.style.width = width;
                out
            }
            Expr::MethodCall { object, method, args, .. } => self.method_call(object, method, args, indent),
            // `0 < x` reads better as `x > 0`, and `a > b` is defined as `b < a`
            Expr::Binary(op @ (BinOp::Lt | BinOp::Le), left, right)
                if matches!(left.as_ref(), Expr::Number(_) | Expr::String(_))
                    && !matches!(right.as_ref(), Expr::Number(_) | Expr::String(_)) =>
            {
                let (p, ..) = binary_precedence(*op);
                let symbol = if *op == BinOp::Lt { ">" } else { ">=" };
                let right = self.operand(right, precedence(right) <= p, indent);
                let left = self.operand(left, precedence(left) <= p, indent);
                format!("{right} {symbol} {left}")
            }
            Expr::Binary(op, left, right) => {
                let (p, right_assoc, symbol) = binary_precedence(*op);
                let (lp, rp) = (precedence(left), precedence(right));
                let compare = p == COMPARE;
                let left = self.operand(left, lp < p || (lp == p && (right_assoc || compare)), indent);
                // `a and (b and c)` is `a and b and c`: same value, same order of evaluation
                let same = matches!(op, BinOp::And | BinOp::Or) && matches!(right.as_ref(), Expr::Binary(o, ..) if o == op);
                let right = self.operand(right, rp < p || (rp == p && (!right_assoc || compare) && !same), indent);
                let breaks = self.style.width > 0 && !compare && !matches!(op, BinOp::And | BinOp::Or);
                if breaks && !fits(&[&left, symbol, &right], " ", self.room(indent, 0)) {
                    return format!("{left}\n{}{symbol} {right}", "\t".repeat(indent + 1));
                }
                format!("{left} {symbol} {right}")
            }
            // `a ~= b` is defined as `not (a == b)`, metamethods included (unlike `<`, where
            // NaN makes `not (a < b)` and `a >= b` differ)
            Expr::Unary(UnOp::Plain, inner) => self.expr(inner, indent),
            Expr::Unary(UnOp::Not, inner) if matches!(inner.as_ref(), Expr::Binary(BinOp::Eq | BinOp::Ne, ..)) => {
                let Expr::Binary(op, a, b) = inner.as_ref() else { unreachable!() };
                let flipped = if *op == BinOp::Eq { BinOp::Ne } else { BinOp::Eq };
                self.expr(&Expr::Binary(flipped, a.clone(), b.clone()), indent)
            }
            Expr::Unary(op, operand) => {
                // `- -x` would start a comment, so a negated negation keeps its parentheses
                let wrap = precedence(operand) < UNARY || (*op == UnOp::Neg && precedence(operand) == UNARY);
                let operand = self.operand(operand, wrap, indent);
                match op {
                    UnOp::Not => format!("not {operand}"),
                    UnOp::Neg => format!("-{operand}"),
                    UnOp::Len => format!("#{operand}"),
                    UnOp::Plain => operand,
                }
            }
            Expr::Table(fields) => self.table(fields, indent),
            Expr::Closure(closure) => self.closure(closure, indent),
            Expr::IfElse(..) => {
                // `else if` chains read as `elseif`; a long one gets a line per branch
                let mut branches = Vec::new();
                let mut rest = expr;
                while let Expr::IfElse(cond, a, b) = rest {
                    let cond_text = self.operand(cond, precedence(cond) == IF_ELSE, indent + 1);
                    let text = self.operand(a, precedence(a) == IF_ELSE, indent + 1);
                    branches.push((Some(cond_text), a.as_ref(), text));
                    rest = b;
                }
                let text = self.expr(rest, indent + 1);
                branches.push((None, rest, text));
                let heads = branches
                    .iter()
                    .enumerate()
                    .map(|(i, (cond, ..))| match cond {
                        Some(cond) => format!("{} {cond} then", if i == 0 { "if" } else { "elseif" }),
                        None => "else".into(),
                    })
                    .collect::<Vec<_>>();
                let parts = heads.iter().zip(&branches).map(|(head, (.., text))| format!("{head} {text}")).collect::<Vec<_>>();
                // a nested if-expression spread over lines reads best with every branch around it on its own line
                let nested = branches.iter().any(|(_, value, text)| matches!(value, Expr::IfElse(..)) && text.contains('\n'));
                if !nested && fits(&parts.iter().map(String::as_str).collect::<Vec<_>>(), " ", self.room(indent, 100)) {
                    return parts.join(" ");
                }
                // a value too long to follow its condition goes on a line of its own below it
                let mut lines = Vec::new();
                for (head, (.., text)) in heads.iter().zip(&branches) {
                    if fits(&[head, text], " ", self.room(indent + 1, 120)) {
                        lines.push(format!("{head} {text}"));
                    } else {
                        lines.push(format!("{head}\n{}{}", "\t".repeat(indent + 2), deeper(text)));
                    }
                }
                lines.join(&format!("\n{}", "\t".repeat(indent + 1)))
            }
            Expr::Tested(_) => unreachable!("value regions never leave a tested placeholder"),
        }
    }

    // A statement's only value that is an `and`/`or` chain; past 120 characters (with the
    // statement's start, `prefix` long) a line per operand of its loosest operator. Each
    // operand is printed once: printing a closure again would name its locals again.
    fn chain(&mut self, value: &Expr, prefix: usize, indent: usize) -> String {
        let Expr::Binary(op, ..) = value else { unreachable!() };
        let mut parts = Vec::new();
        flatten(*op, value, &mut parts);
        let (p, _, symbol) = binary_precedence(*op);
        let texts = parts.iter().map(|part| self.operand(part, precedence(part) <= p, indent + 1)).collect::<Vec<_>>();
        let line = texts.join(&format!(" {symbol} "));
        self.lead = 0;
        if prefix + line.len() <= self.room(indent, 120) || line.contains('\n') {
            return line;
        }
        texts.join(&format!("\n{}{symbol} ", "\t".repeat(indent + 1)))
    }

    // an `if` or `while` condition; a long `a and b or c` chain gets a line per operand of its
    // loosest operator, between the keyword and `then`/`do`
    fn condition(&mut self, cond: &Expr, indent: usize) -> String {
        let line = self.operand(cond, precedence(cond) == IF_ELSE, indent);
        let Expr::Binary(op @ (BinOp::And | BinOp::Or), ..) = cond else { return line };
        if line.len() <= self.room(indent, 108) - 8 || line.contains('\n') {
            return line;
        }
        // `(a or b) or c` and `a or (b or c)` both read as `a or b or c`
        let mut parts = Vec::new();
        flatten(*op, cond, &mut parts);
        let (p, _, symbol) = binary_precedence(*op);
        let inner = "\t".repeat(indent + 1);
        let mut out = String::from("\n");
        for (i, part) in parts.iter().enumerate() {
            let text = self.operand(part, precedence(part) <= p, indent + 1);
            out.push_str(&inner);
            if i > 0 {
                out.push_str(symbol);
                out.push(' ');
            }
            out.push_str(&text);
            out.push('\n');
        }
        out.push_str(&"\t".repeat(indent));
        out
    }

    fn method_call(&mut self, object: &Expr, method: &[u8], args: &[Expr], indent: usize) -> String {
        let object = self.prefix(object, indent);
        self.arguments(format!("{object}:{}", String::from_utf8_lossy(method)), args, indent)
    }

    // `f(a, b)`; past 120 characters, with two or more arguments that fit on a line each, one
    // argument per line
    fn arguments(&mut self, func: String, args: &[Expr], indent: usize) -> String {
        let last = args.len().saturating_sub(1);
        let items = args
            .iter()
            .enumerate()
            .map(|(i, a)| if i == last { self.expr_last(a, indent) } else { self.expr(a, indent) })
            .collect::<Vec<_>>();
        let list = items.join(", ");
        let open = format!("{func}(");
        if args.len() < 2 || fits(&[&open, &list, ")"], "", self.room(indent, 120)) || func.contains('\n') {
            return format!("{func}({list})");
        }
        // printed once: printing a closure again would name its locals again
        let inner = "\t".repeat(indent + 1);
        let lines = items.iter().map(|item| format!("{inner}{}", deeper(item))).collect::<Vec<_>>();
        format!("{func}(\n{}\n{})", lines.join(",\n"), "\t".repeat(indent))
    }

    fn table(&mut self, fields: &[Field], indent: usize) -> String {
        if fields.is_empty() {
            return "{}".into();
        }
        let last = fields.len() - 1;
        let before = std::mem::take(&mut self.lead);
        let mut parts = Vec::with_capacity(fields.len());
        for (i, field) in fields.iter().enumerate() {
            self.lead = 0;
            let key = match field {
                Field::Positional(v) => {
                    parts.push(if i == last { self.expr_last(v, indent + 1) } else { self.expr(v, indent + 1) });
                    continue;
                }
                Field::Keyed(Expr::String(k), v) if is_identifier(k) && !matches!(v, Expr::Closure(c) if self.anonymous[c.proto]) => String::from_utf8_lossy(k).into_owned(),
                Field::Keyed(k, _) => format!("[{}]", self.expr(k, indent + 1)),
            };
            let Field::Keyed(_, value) = field else { unreachable!() };
            self.lead = key.len() + 3;
            parts.push(format!("{key} = {}", self.expr(value, indent + 1)));
        }
        self.lead = before;
        let long = parts.iter().map(String::len).sum::<usize>();
        let room = self.left(indent, if self.style.width == 0 { 100 } else { self.style.width });
        // (a few fields don't count what's between them: that's how it always was)
        let few = parts.len() <= 4 && long < 80 && (self.style.width == 0 || long + 2 * parts.len() <= room);
        let inline = (few || self.style.short_tables && long + 2 * parts.len() <= room) && parts.iter().all(|p| !p.contains('\n'));
        if inline {
            format!("{{{}}}", parts.join(", "))
        } else {
            let pad = "\t".repeat(indent + 1);
            let body = parts.iter().map(|p| format!("{pad}{p}")).collect::<Vec<_>>().join(",\n");
            format!("{{\n{body}\n{}}}", "\t".repeat(indent))
        }
    }

    // `a.b.c` for a place a function statement can name
    fn path(&self, e: &Expr) -> Option<String> {
        match e {
            Expr::Local(l) => self.scopes.last().unwrap().locals[*l as usize].clone(),
            Expr::Upvalue(u) => self.scopes.last().unwrap().upvalues.get(*u as usize).cloned(),
            Expr::Global(g) if is_identifier(g) => Some(String::from_utf8_lossy(g).into_owned()),
            Expr::Index(t, k) => match k.as_ref() {
                Expr::String(k) if is_identifier(k) => Some(format!("{}.{}", self.path(t)?, String::from_utf8_lossy(k))),
                _ => None,
            },
            _ => None,
        }
    }

    // `t.m = function(self, ...)` as `function t:m(...)`: when debug info calls the first
    // parameter self, or it's used as an object and the function sits on a class table
    // (`t.__index = t`) or its name is called with `:` somewhere. Not when the body sees an
    // outer `self` (the parameter would hide it) or `self` is a global here.
    fn is_method(&self, closure: &Closure, table: &Expr, name: &[u8]) -> bool {
        let function = &self.functions[closure.proto];
        let Some(&first) = function.params.first() else { return false };
        // (a guess at what it is doesn't make it something else than `self`)
        let guessed = self.guessed[closure.proto].get(first as usize) == Some(&true);
        let named = function.names.get(first as usize).cloned().flatten().filter(|_| !guessed);
        let likely = match &named {
            Some(n) => n == b"self",
            None => {
                let class = self.path(table).is_some_and(|p| self.class_tables.contains(&p));
                // React calls these on the class, not on an object
                let stat = matches!(name, b"getDerivedStateFromProps" | b"getDerivedStateFromError");
                let called = self.methods.contains(name);
                // (one that has no use for its object, but is called on that very table)
                let bare = || called && called_on(&self.functions[self.scopes.last().unwrap().proto].body, table, name) && !self.used[closure.proto].contains(&first);
                (class || called) && !stat && (used_as_object(self.functions, &function.body, first) || bare())
            }
        };
        let parent = self.scopes.last().unwrap();
        let outer_self = closure.captures.iter().any(|c| {
            let n = match c {
                Capture::Local(l) => parent.locals[*l as usize].clone(),
                Capture::Upvalue(u) => parent.upvalues.get(*u as usize).cloned(),
            };
            n.as_deref() == Some("self")
        });
        self.style.methods && likely && !outer_self && !self.reserved.contains(&b"self"[..])
    }

    fn closure(&mut self, closure: &Closure, indent: usize) -> String {
        self.closure_as(closure, indent, false)
    }

    // a method's first parameter is `self`, left out of the list
    fn closure_as(&mut self, closure: &Closure, indent: usize, method: bool) -> String {
        let visible = self.visible.len();
        let parent = self.scopes.last().unwrap();
        let upvalues = closure
            .captures
            .iter()
            .map(|c| match c {
                Capture::Local(l) => parent.locals[*l as usize].clone().expect("captured locals are declared"),
                Capture::Upvalue(u) => parent.upvalues[*u as usize].clone(),
            })
            .collect();
        let captured = closure.captures.iter().map(|c| match c {
            Capture::Local(l) => Some((parent.proto, *l)),
            Capture::Upvalue(u) => parent.origins[*u as usize],
        });
        let origins = captured.collect();
        let outer = parent.proto;
        let function = &self.functions[closure.proto];
        self.scopes.push(Scope { proto: closure.proto, locals: vec![None; function.names.len()], upvalues, origins });
        let mut params = Vec::new();
        for (i, &p) in function.params.iter().enumerate() {
            if method && i == 0 {
                self.scopes.last_mut().unwrap().locals[p as usize] = Some("self".into());
                continue;
            }
            let name = self.declare_maybe_unused(p, "p");
            params.push(self.typed(p, name));
        }
        if function.is_vararg {
            params.push("...".into());
        }
        let mut body = String::new();
        if self.style.function_comments {
            for line in self.about(outer) {
                body += &format!("{}-- {line}\n", "\t".repeat(indent + 1));
            }
        }
        self.body(&function.body, indent + 1, &mut body);
        self.scopes.pop();
        self.out_of_sight(visible);
        format!("function({})\n{body}{}end", params.join(", "), "\t".repeat(indent))
    }

    // the comments on the function being printed, made in `outer`
    fn about(&mut self, outer: usize) -> Vec<String> {
        let scope = self.scopes.last().unwrap();
        let (proto, upvalues, origins) = (scope.proto, scope.upvalues.clone(), scope.origins.clone());
        let this = &self.about[proto];
        let mut place = Vec::new();
        if this.line > 0 {
            place.push(format!("line {}", this.line));
        }
        if let Some(i) = self.about[outer].children.iter().position(|&c| c == proto) {
            place.push(format!("proto {}", i + 1));
        }
        let mut out = if place.is_empty() { Vec::new() } else { vec![place.join(", ")] };
        for (i, (name, var)) in upvalues.iter().zip(origins).enumerate() {
            // (a call the compiler inlined is a call again here, so this needs the function it calls)
            if i >= this.upvalues {
                out.push(format!("also uses {name}, which the compiler pasted in"));
                continue;
            }
            let owner = var.filter(|v| v.0 != self.main).map(|v| format!(" from {}", self.called(v.0)));
            let mut known = vec![name.clone() + &owner.unwrap_or_default()];
            let tag = self.functions[proto].upvalue_types.get(i).and_then(|&t| crate::types::words(t));
            let (value, changed, late) = var.map_or((&about::Value::Unknown, Vec::new(), false), |v| self.facts.of(v));
            let value = match value {
                about::Value::Constant(e) => Some(e.clone()),
                about::Value::Table if changed.is_empty() => {
                    known.push("a table".into());
                    None
                }
                about::Value::Function if changed.is_empty() => {
                    known.push("a function".into());
                    None
                }
                _ => {
                    known.extend(tag.map(String::from));
                    None
                }
            };
            if let Some(value) = value {
                let text = self.expr(&value, 0);
                let text = if text.chars().count() > 60 { "a long string".into() } else { text };
                known.push(format!("{} {text}", if late { "nil, then" } else if changed.is_empty() { "always" } else { "starts as" }));
            }
            if !changed.is_empty() {
                let mut by = changed.iter().filter(|&&p| p != proto).map(|&p| format!("by {}", self.called(p))).collect::<Vec<_>>();
                if by.len() > 3 {
                    let more = by.split_off(3).len();
                    by.push(format!("by {more} more"));
                }
                if changed.contains(&proto) {
                    by.insert(0, "here".into());
                }
                let last = by.pop().unwrap();
                known.push(if by.is_empty() { format!("changed {last}") } else { format!("changed {} and {last}", by.join(", ")) });
            }
            out.push(format!("upvalue {}: {}", i + 1, known.join(", ")));
        }
        out
    }

    // a function, for a comment
    fn called(&self, proto: usize) -> String {
        let about = &self.about[proto];
        match &about.name {
            _ if proto == self.main => "the main script".into(),
            Some(name) if is_identifier(name.as_bytes()) => {
                // (two of the same name get different ones here, but the line tells)
                let same = self.about.iter().filter(|a| a.name.as_ref() == Some(name)).count() > 1;
                if same && about.line > 0 { format!("{name} (line {})", about.line) } else { name.clone() }
            }
            _ if about.line > 0 => format!("line {}", about.line),
            _ => "another function".into(),
        }
    }
}
