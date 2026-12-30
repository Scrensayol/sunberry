// What a script says about each of its variables: what it's made from, which of its members are
// used, what it's passed to and stored as. For guess.rs, which knows what people call a variable
// like that. A clue is a short text (`f:Character` for a field that's read), of which only the hash
// is kept; a name the code itself suggests comes with the rule that found it.

use crate::{
    ast::{BinOp, Capture, Closure, Expr, Field, Function, Stmt, UnOp},
    map::{HashMap, HashSet},
    print::is_identifier,
};

pub type Var = (usize, u32);

#[derive(Default)]
pub struct Found {
    pub clues: Vec<u64>,
    members: HashSet<crate::about::Member>,
    // the rule's clue and the name
    pub names: Vec<(u64, Vec<u8>)>,
    // the bytecode says it's true or false
    pub boolean: bool,
    // what it is by what the code does, when nothing says what it's for
    pub plain: Option<Vec<u8>>,
    // (only for core/tools/names.py, which learns from them)
    pub texts: Vec<String>,
}

const MOST_CLUES: usize = 48;
const MOST_NAMES: usize = 16;

// FNV-1a, the same in core/examples/weigh_names.rs
pub fn hash(parts: &[&[u8]]) -> u64 {
    parts.iter().copied().flatten().fold(0xcbf2_9ce4_8422_2325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3))
}

pub struct Collector<'a> {
    functions: &'a [Function],
    protos: &'a [Option<Vec<u8>>],
    // the variables to find out about (all of them, to learn)
    open: Option<&'a [Vec<bool>]>,
    learn: bool,
    main: usize,
    pub found: Vec<Vec<Found>>,
    made: HashMap<Var, usize>,
    // the variable a function returns in each place, where it's always the same one
    returned: Vec<Vec<Option<u32>>>,
    // the functions kept in a field, by its name (None where there's more than one)
    fields: HashMap<&'a [u8], Option<usize>>,
    walked: Vec<bool>,
}

type Up = [Option<Var>];

// what's called, as far as it can be one of the script's own functions
#[derive(Clone, Copy)]
enum Callee<'a> {
    Var(Var),
    Field(&'a [u8]),
    Method(&'a [u8]),
    Unknown,
}

#[derive(Clone, Copy)]
struct At<'a> {
    proto: usize,
    up: &'a Up,
    loops: usize,
}

pub fn collect<'a>(functions: &'a [Function], protos: &'a [Option<Vec<u8>>], main: usize, open: Option<&'a [Vec<bool>]>) -> Vec<Vec<Found>> {
    let found = functions.iter().map(|f| f.names.iter().map(|_| Found::default()).collect()).collect();
    let learn = open.is_none();
    let mut c = Collector { functions, protos, open, learn, main, found, made: HashMap::default(), returned: functions.iter().map(|f| returned(&f.body)).collect(), fields: in_fields(functions), walked: vec![false; functions.len()] };
    c.function(main, &[]);
    for id in 0..functions.len() {
        for l in 0..functions[id].names.len() {
            let members = std::mem::take(&mut c.found[id][l].members);
            if members.len() > 1 && let Some(class) = crate::classes::only(&members) {
                c.clue((id, l as u32), "class:", class.as_bytes(), 0);
                c.suggest((id, l as u32), "", "class", lower(class.as_bytes()));
                // (a table of the script's own can have a Name and a Position too)
                if members.iter().any(|m| m.1 || m.0 == b"Parent") {
                    c.found[id][l].plain.get_or_insert_with(|| lower(class.as_bytes()));
                }
            }
        }
    }
    c.found
}

// the functions a script puts in fields, by the field
fn in_fields(functions: &[Function]) -> HashMap<&[u8], Option<usize>> {
    fn put<'a>(k: &'a Expr, v: &Expr, out: &mut HashMap<&'a [u8], Option<usize>>) {
        if let (Expr::String(k), Expr::Closure(c)) = (k, v) {
            out.entry(k).and_modify(|p| *p = p.filter(|&p| p == c.proto)).or_insert(Some(c.proto));
        }
    }
    fn walk<'a>(body: &'a [Stmt], out: &mut HashMap<&'a [u8], Option<usize>>) {
        for stmt in body {
            let values: &'a [Expr] = match stmt {
                Stmt::Assign { targets, values } => {
                    for (t, v) in targets.iter().zip(values) {
                        if let Expr::Index(_, k) = t {
                            put(k, v, out);
                        }
                    }
                    values
                }
                Stmt::Local { values, .. } | Stmt::Return(values) => values,
                _ => &[],
            };
            for v in values {
                if let Expr::Table(fields) = v {
                    for f in fields {
                        if let Field::Keyed(k, v) = f {
                            put(k, v, out);
                        }
                    }
                }
            }
            stmt.bodies().iter().for_each(|b| walk(b, out));
        }
    }
    let mut out = HashMap::default();
    functions.iter().for_each(|f| walk(&f.body, &mut out));
    out
}

// (a `return nil` says nothing against the others)
fn returned(body: &[Stmt]) -> Vec<Option<u32>> {
    fn walk(body: &[Stmt], out: &mut Vec<Result<Option<u32>, ()>>) {
        for stmt in body {
            if let Stmt::Return(values) = stmt {
                for (i, v) in values.iter().enumerate().take(8) {
                    if out.len() <= i {
                        out.resize(i + 1, Ok(None));
                    }
                    match v {
                        Expr::Local(l) if out[i].is_ok_and(|o| o.is_none_or(|o| o == *l)) => out[i] = Ok(Some(*l)),
                        // (nor one that asks again: `return part or find()`)
                        Expr::Nil | Expr::Bool(false) | Expr::Call { .. } => {}
                        _ => out[i] = Err(()),
                    }
                }
            }
            stmt.bodies().iter().for_each(|b| walk(b, out));
        }
    }
    let mut out = Vec::new();
    walk(body, &mut out);
    out.into_iter().map(|o| o.ok().flatten()).collect()
}

// `Players` of `game:GetService("Players")`, `x` of `a.b.x`: the last word of a path
fn last<'e>(e: &'e Expr) -> Option<&'e [u8]> {
    match e {
        Expr::Index(_, k) => match k.as_ref() {
            Expr::String(s) | Expr::RuntimeKey(s) => Some(s),
            _ => None,
        },
        Expr::Global(g) => Some(g),
        Expr::MethodCall { method, args, .. } => match &args[..] {
            [Expr::String(s), ..] if is_identifier(s) => Some(s),
            _ => Some(method),
        },
        _ => None,
    }
}

// (words to go in a clue: nothing long, and nothing that would split it)
fn short(word: &[u8]) -> bool {
    !word.is_empty() && word.len() <= 32 && word.iter().all(|b| b.is_ascii_graphic())
}

fn lower(name: &[u8]) -> Vec<u8> {
    let mut out = name.to_vec();
    // (an acronym stays as it is: UIStroke, but Part is part)
    if out.get(1).is_none_or(|c| !c.is_ascii_uppercase()) && let Some(c) = out.first_mut() {
        c.make_ascii_lowercase();
    }
    out
}

fn upper(name: &[u8]) -> Vec<u8> {
    let mut out = name.to_vec();
    if let Some(c) = out.first_mut() {
        c.make_ascii_uppercase();
    }
    out
}

const VERBS: &[&str] = &[
    "get", "create", "make", "new", "build", "find", "calculate", "calc", "compute", "load", "fetch", "generate", "read", "parse", "resolve", "select", "pick", "choose", "ensure", "clone", "copy", "spawn", "add", "play",
    "request", "random", "try", "to", "is", "has", "can", "query", "retrieve", "init", "setup", "render", "draw", "convert", "decode", "encode", "sort", "filter", "merge", "wait", "require", "use",
];

// createButton: `create`, `button`
fn verb(name: &[u8]) -> Option<(&'static str, Vec<u8>)> {
    let name = &name[name.iter().position(|&b| b != b'_')?..];
    VERBS.iter().find_map(|v| {
        let (start, rest) = name.split_at_checked(v.len())?;
        let rest = rest.strip_prefix(b"_").unwrap_or(rest);
        let word = start.eq_ignore_ascii_case(v.as_bytes()) && (rest.first()?.is_ascii_uppercase() || name[v.len()] == b'_');
        word.then(|| (*v, lower(rest)))
    })
}

// more of what a function does to what it's given
const DOES: &[&[u8]] = &[
    b"set", b"on", b"update", b"remove", b"destroy", b"delete", b"handle", b"apply", b"equip", b"unequip", b"register", b"unregister", b"toggle", b"show", b"hide", b"open", b"close", b"start", b"stop", b"send", b"give", b"take",
    b"damage", b"check", b"validate", b"format", b"process", b"refresh", b"reset", b"clear", b"save", b"push", b"insert", b"track", b"attach", b"bind", b"connect", b"change", b"increment", b"kill", b"kick", b"ban",
];

// setPartColor: set, Part, Color
fn words(name: &[u8]) -> Vec<&[u8]> {
    let mut out = Vec::new();
    let mut start = 0;
    for i in 1..=name.len() {
        let split = i == name.len()
            || name[i] == b'_'
            || name[i].is_ascii_uppercase() && (!name[i - 1].is_ascii_uppercase() || name.get(i + 1).is_some_and(u8::is_ascii_lowercase));
        if split {
            let word = &name[start..i];
            let word = word.strip_prefix(b"_").unwrap_or(word);
            if !word.is_empty() {
                out.push(word);
            }
            start = i;
        }
    }
    out
}

fn enumeration(e: &Expr) -> bool {
    match e {
        Expr::Global(g) => g == b"Enum",
        Expr::Index(t, _) => enumeration(t),
        _ => false,
    }
}

// functions whose result is still what went in
const SAME: &[&[u8]] = &[b"tonumber", b"tostring", b"math.floor", b"math.ceil", b"math.round", b"math.abs", b"math.clamp", b"math.max", b"math.min", b"string.lower", b"string.upper", b"table.clone", b"table.freeze", b"table.unpack", b"unpack", b"assert"];

const LISTS: &[&[u8]] = &[b"ipairs", b"table.insert", b"table.remove", b"table.concat", b"table.sort", b"table.unpack", b"table.find", b"unpack"];

// types that say how a value is written, not what it is
const PLAIN: &[&[u8]] = &[b"Vector3", b"Vector2", b"CFrame", b"Color3", b"UDim2", b"UDim", b"BrickColor", b"NumberRange", b"Rect", b"Ray", b"Region3", b"TweenInfo"];

impl Collector<'_> {
    fn wanted(&self, var: Var) -> bool {
        self.open.is_none_or(|open| open[var.0].get(var.1 as usize) == Some(&true))
    }

    fn clue(&mut self, var: Var, kind: &str, word: &[u8], n: usize) {
        if !self.wanted(var) {
            return;
        }
        let learn = self.learn;
        // (being returned or tested says one thing about a parameter and another about a local)
        let own = matches!(kind, "ret" | "called" | "if" | "not" | "len" | "key") && self.functions[var.0].params.contains(&var.1);
        let kind = if own { &format!("p.{kind}") } else { kind };
        let Some(found) = self.found[var.0].get_mut(var.1 as usize) else { return };
        if found.clues.len() >= MOST_CLUES || !word.is_empty() && !short(word) {
            return;
        }
        let digits = [b'#', b'0' + n.min(9) as u8];
        let h = hash(&[kind.as_bytes(), word, if n == 0 { &[] } else { &digits }]);
        if found.clues.contains(&h) {
            return;
        }
        found.clues.push(h);
        if learn {
            let n = if n == 0 { String::new() } else { format!("#{}", n.min(9)) };
            found.texts.push(format!("{kind}{}{n}", String::from_utf8_lossy(word)));
        }
    }

    fn has(&mut self, var: Var, member: &[u8], method: bool) {
        if self.wanted(var)
            && let Some(found) = self.found[var.0].get_mut(var.1 as usize)
            && found.members.len() < 24
        {
            found.members.insert((member.to_vec(), method));
        }
    }

    fn suggest(&mut self, var: Var, from: &str, rule: &str, name: Vec<u8>) {
        if !self.wanted(var) {
            return;
        }
        let learn = self.learn;
        let Some(found) = self.found[var.0].get_mut(var.1 as usize) else { return };
        // (a private field's `_`, and the numbers of `part2`, say nothing outside where they were)
        let start = name.iter().position(|&b| b != b'_').unwrap_or(0);
        let name = name[start..].to_vec();
        if found.names.len() >= MOST_NAMES || name.len() < 2 || name.len() > 32 || !is_identifier(&name) || name == b"self" {
            return;
        }
        let h = hash(&[b"r:", from.as_bytes(), rule.as_bytes()]);
        if found.names.iter().any(|(r, n)| *r == h && *n == name) {
            return;
        }
        if learn {
            found.texts.push(format!("r:{from}{rule}={}", String::from_utf8_lossy(&name)));
        }
        found.names.push((h, name));
    }

    fn name(&self, var: Var) -> Option<&[u8]> {
        self.functions[var.0].names.get(var.1 as usize)?.as_deref()
    }

    // a variable's name if that says anything (not a loop's `i`)
    fn telling(&self, var: Var) -> Option<Vec<u8>> {
        self.name(var).filter(|n| n.len() > 1 && *n != b"self").map(<[u8]>::to_vec)
    }

    fn var(&self, e: &Expr, at: At) -> Option<Var> {
        match e {
            Expr::Local(l) => Some((at.proto, *l)),
            Expr::Upvalue(u) => at.up.get(*u as usize).copied().flatten(),
            _ => None,
        }
    }

    fn word(&self, e: &Expr, at: At) -> Option<Vec<u8>> {
        match self.var(e, at) {
            Some(v) => self.telling(v),
            None => last(e).map(<[u8]>::to_vec),
        }
    }

    // what's called: `math.floor`, `.new` of anything else, or a function's own name
    fn called(&self, func: &Expr, at: At) -> Option<Vec<u8>> {
        match func {
            Expr::Global(g) => Some(g.clone()),
            Expr::Index(t, k) => {
                let (Expr::String(k) | Expr::RuntimeKey(k)) = k.as_ref() else { return None };
                let mut out = match t.as_ref() {
                    Expr::Global(g) => g.clone(),
                    t => self.var(t, at).and_then(|v| self.telling(v)).filter(|_| k == b"new").unwrap_or_default(),
                };
                out.push(b'.');
                out.extend(k);
                Some(out)
            }
            e => {
                let v = self.var(e, at)?;
                self.made.get(&v).and_then(|&p| self.protos[p].clone()).or_else(|| self.telling(v))
            }
        }
    }

    fn function(&mut self, proto: usize, up: &Up) {
        if std::mem::replace(&mut self.walked[proto], true) {
            return;
        }
        let functions = self.functions;
        let f = &functions[proto];
        for (i, &p) in f.params.iter().enumerate() {
            if let Some(name) = self.protos[proto].clone() {
                self.clue((proto, p), "p:", &name, i + 1);
            }
            self.clue((proto, p), "param", b"", i + 1);
            // (what's next to it: `min` and `max`)
            for (j, &o) in f.params.iter().enumerate().filter(|o| o.0 != i) {
                if let Some(name) = self.telling((proto, o)) {
                    self.clue((proto, p), if j < i { "after:" } else { "before:" }, &name, 0);
                }
            }
            if let Some(name) = self.protos[proto].clone() {
                self.role((proto, p), &name, i);
            }
        }
        for (l, &t) in f.types.iter().enumerate() {
            if t & 0x7f == 1 {
                self.found[proto][l].boolean = true;
            }
            if t != crate::types::ANY {
                self.clue((proto, l as u32), "ty:", (t & 0x7f).to_string().as_bytes(), 0);
            }
        }
        self.body(&f.body, At { proto, up, loops: 0 });
    }

    // what a function's name says about what it's given: setTransparency(p) and onPlayerAdded(p)
    fn role(&mut self, p: Var, name: &[u8], i: usize) {
        if !self.wanted(p) {
            return;
        }
        let words = words(name);
        let count = self.functions[p.0].params.len().min(4);
        let (Some(first), Some(end)) = (words.first(), words.last()) else { return };
        self.clue(p, "pv:", &first.to_ascii_lowercase(), i + 1);
        if words.len() > 1 {
            self.clue(p, "pn:", &end.to_ascii_lowercase(), i + 1);
            let start = first.to_ascii_lowercase();
            if VERBS.contains(&std::str::from_utf8(&start).unwrap_or_default()) || DOES.contains(&&start[..]) {
                let rest = words[1..].concat();
                let verb = String::from_utf8_lossy(&start).into_owned();
                self.suggest(p, "fn:", &format!("{verb}#{}/{count}", i + 1), lower(&rest));
                if words.len() > 2 {
                    self.suggest(p, "fn1:", &format!("{verb}#{}/{count}", i + 1), lower(words[1]));
                    self.suggest(p, "fnl:", &format!("{verb}#{}/{count}", i + 1), lower(end));
                }
            }
        }
    }

    // a function made somewhere: `kind` and `word` say where
    fn closure(&mut self, c: &Closure, kind: &str, word: &[u8], n: usize, at: At) {
        let up = c.captures.iter().map(|cap| match cap {
            Capture::Local(l) => Some((at.proto, *l)),
            Capture::Upvalue(u) => at.up.get(*u as usize).copied().flatten(),
        });
        let up = up.collect::<Vec<_>>();
        if !kind.is_empty() {
            for (i, &p) in self.functions[c.proto].params.iter().enumerate() {
                let mut word = word.to_vec();
                word.extend([b'/', b'1' + i.min(8) as u8]);
                self.clue((c.proto, p), kind, &word, n);
            }
        }
        self.function(c.proto, &up);
    }

    fn arguments(&mut self, name: Option<&[u8]>, func: Callee, args: &[Expr], at: At) {
        let callee = match func {
            Callee::Var(v) => self.made.get(&v).copied(),
            Callee::Field(k) | Callee::Method(k) => self.fields.get(k).copied().flatten(),
            Callee::Unknown => None,
        };
        let skip = usize::from(matches!(func, Callee::Method(_)));
        for (i, arg) in args.iter().enumerate() {
            // (what a function of the script's own is given)
            if let Some(proto) = callee
                && let Some(&p) = self.functions[proto].params.get(i + skip)
                && !matches!(arg, Expr::Closure(_))
                && self.wanted((proto, p))
            {
                if let Some(word) = self.word(arg, at) {
                    self.clue((proto, p), "u:", &word, 0);
                }
                let mut names = Vec::new();
                self.names(arg, "", at, &mut names, 0);
                for (rule, name) in names {
                    self.suggest((proto, p), "u:", &rule, name);
                }
            }
            if let Some(v) = self.var(arg, at) {
                if i == 0 && name.is_some_and(|n| LISTS.contains(&n)) {
                    self.list(v);
                }
                match name {
                    Some(name) => self.clue(v, "a:", name, i + 1),
                    None => self.clue(v, "passed", b"", 0),
                }
                if let Some(proto) = callee
                    && let Some(&p) = self.functions[proto].params.get(i + skip)
                    && let Some(n) = self.telling((proto, p))
                {
                    self.suggest(v, "", "param", n);
                }
            }
            match arg {
                Expr::Closure(c) => {
                    self.closure(c, "h:", name.unwrap_or_default(), i + 1, at);
                }
                e => self.expr(e, at),
            }
        }
    }

    fn compared(&mut self, op: BinOp, a: &Expr, b: &Expr, at: At) {
        if let (Expr::Call { func, args, .. }, Expr::String(kind)) = (a, b)
            && matches!(func.as_ref(), Expr::Global(g) if g == b"type" || g == b"typeof")
            && let Some(v) = args.first().and_then(|a| self.var(a, at))
        {
            self.clue(v, "type:", kind, 0);
        }
        let Some(v) = self.var(a, at) else { return };
        match (op, b) {
            (BinOp::And, _) => self.clue(v, "guard", b"", 0),
            (BinOp::Or, Expr::Table(_)) => self.clue(v, "or{}", b"", 0),
            (BinOp::Or, Expr::Bool(_)) => self.clue(v, "orbool", b"", 0),
            (BinOp::Or, Expr::Number(_)) => self.clue(v, "ornum", b"", 0),
            (BinOp::Or, Expr::String(_)) => self.clue(v, "orstr", b"", 0),
            (BinOp::Or, _) => self.clue(v, "or", b"", 0),
            (BinOp::Concat, _) => self.clue(v, "concat", b"", 0),
            (op, b) if op.compares() => match b {
                Expr::Nil => self.clue(v, "=nil", b"", 0),
                Expr::Bool(_) => self.clue(v, "=bool", b"", 0),
                Expr::String(s) => {
                    self.clue(v, "=str", b"", 0);
                    self.clue(v, "=s:", s, 0)
                }
                Expr::Number(n) => {
                    let n = n.to_string();
                    self.clue(v, if matches!(op, BinOp::Eq | BinOp::Ne) { "=n:" } else { "<n:" }, n.as_bytes(), 0)
                }
                Expr::Index(t, _) if enumeration(b) => {
                    if let Some(t) = last(t) {
                        self.clue(v, "=e:", t, 0);
                    }
                }
                b => {
                    if let Some(w) = self.word(b, at) {
                        if matches!(op, BinOp::Eq | BinOp::Ne) {
                            self.suggest(v, "", "equals", lower(&w));
                        }
                        self.clue(v, if matches!(op, BinOp::Eq | BinOp::Ne) { "=v:" } else { "<v:" }, &w, 0);
                    }
                }
            },
            (op, b) => {
                self.clue(v, "math:", format!("{op:?}").as_bytes(), 0);
                if let Some(w) = self.word(b, at) {
                    self.clue(v, "with:", &w, 0);
                }
            }
        }
    }

    // a parameter that's gone through is a list, whatever is in it
    fn list(&mut self, var: Var) {
        if self.functions[var.0].params.contains(&var.1) && let Some(found) = self.found[var.0].get_mut(var.1 as usize) {
            found.plain.get_or_insert_with(|| b"list".to_vec());
        }
    }

    fn after_text(&mut self, v: Var, text: &[u8]) {
        let text = text.strip_prefix(b"*").unwrap_or(text);
        let word = text.split(|b| !b.is_ascii_alphanumeric()).rfind(|w| w.len() > 1).unwrap_or_default().to_ascii_lowercase();
        if !word.is_empty() {
            self.clue(v, "cat:", &word, 0);
            // (`Score: ` and `score=` name what follows; `with ` doesn't)
            if text.trim_ascii_end().last().is_some_and(|b| b":=".contains(b)) {
                self.suggest(v, "", "text", word);
            }
        }
    }

    fn stored(&mut self, value: &Expr, key: &[u8], at: At) {
        if let Some(v) = self.var(value, at) {
            self.clue(v, "s:", key, 0);
            // (`__index` is what a class is for its objects, not what it's called)
            if key.starts_with(b"__") {
                if key == b"__index" && let Some(found) = self.found[v.0].get_mut(v.1 as usize) {
                    found.plain.get_or_insert_with(|| b"class".to_vec());
                }
                return;
            }
            let start = key.iter().position(|&b| b != b'_').unwrap_or(0);
            self.suggest(v, "", "stored", lower(&key[start..]));
        }
    }

    fn expr(&mut self, e: &Expr, at: At) {
        match e {
            Expr::Index(t, k) => {
                self.member(t, k, "f:", at);
                self.expr(t, at);
                self.expr(k, at);
            }
            Expr::MethodCall { object, method, args, .. } => {
                if let Some(v) = self.var(object, at) {
                    self.clue(v, "m:", method, 0);
                    self.has(v, method, true);
                    if let Some(Expr::String(s)) = args.first() {
                        self.clue(v, "ms:", s, 0);
                    }
                }
                // (a handler: which event says more than `Connect`)
                let event = matches!(&method[..], b"Connect" | b"Once" | b"connect").then(|| last(object)).flatten();
                self.expr(object, at);
                self.arguments(Some(event.unwrap_or(method)), Callee::Method(method), args, at);
                // `"{score} points"`, which is `("%* points"):format(score)`
                if let Expr::String(text) = object.as_ref() && method == b"format" {
                    let mut before = text.split(|&b| b == b'%');
                    for arg in args {
                        let Some(part) = before.next() else { break };
                        if let Some(v) = self.var(arg, at) {
                            self.after_text(v, part);
                        }
                    }
                }
            }
            Expr::Call { func, args, .. } => {
                let var = self.var(func, at);
                if let Some(v) = var {
                    self.clue(v, "called", b"", args.len().min(4) + 1);
                }
                let name = self.called(func, at);
                self.expr(func, at);
                let callee = match (var, func.as_ref()) {
                    (Some(v), _) => Callee::Var(v),
                    (_, Expr::Index(_, k)) if let Expr::String(k) = k.as_ref() => Callee::Field(k),
                    _ => Callee::Unknown,
                };
                self.arguments(name.as_deref(), callee, args, at);
            }
            Expr::Binary(op, a, b) => {
                self.compared(*op, a, b, at);
                if !matches!(op, BinOp::And | BinOp::Or) {
                    self.compared(*op, b, a, at);
                }
                if *op == BinOp::Concat
                    && let (Expr::String(s), Some(v)) = (a.as_ref(), self.var(b, at))
                {
                    self.after_text(v, s);
                }
                self.expr(a, at);
                self.expr(b, at);
            }
            Expr::Unary(op, a) => {
                if let Some(v) = self.var(a, at) {
                    match op {
                        UnOp::Not => self.clue(v, "not", b"", 0),
                        UnOp::Neg => self.clue(v, "neg", b"", 0),
                        UnOp::Len => self.clue(v, "len", b"", 0),
                        UnOp::Plain => {}
                    }
                }
                self.expr(a, at);
            }
            Expr::IfElse(a, b, c) => {
                self.condition(a, at);
                [a, b, c].into_iter().for_each(|e| self.expr(e, at));
            }
            Expr::Table(fields) => {
                for field in fields {
                    match field {
                        Field::Positional(v) => {
                            if let Some(v) = self.var(v, at) {
                                self.clue(v, "listed", b"", 0);
                            }
                            self.expr(v, at);
                        }
                        Field::Keyed(k, v) => {
                            if let Expr::String(k) = k {
                                self.stored(v, k, at);
                            }
                            self.expr(k, at);
                            match (k, v) {
                                (Expr::String(k), Expr::Closure(c)) => self.closure(c, "k:", k, 0, at),
                                _ => self.expr(v, at),
                            }
                        }
                    }
                }
            }
            Expr::Closure(c) => self.closure(c, "", b"", 0, at),
            _ => {}
        }
    }

    fn member(&mut self, t: &Expr, k: &Expr, kind: &str, at: At) {
        let table = self.var(t, at);
        if let (Some(t), Expr::String(k) | Expr::RuntimeKey(k)) = (table, k) {
            self.clue(t, kind, k, 0);
            self.has(t, k, false);
        }
        if let Some(k) = self.var(k, at) {
            self.clue(k, "key", b"", 0);
            if let Some(w) = self.word(t, at) {
                self.clue(k, "key:", &w, 0);
            }
        }
        if let Some(t) = table && !matches!(k, Expr::String(_) | Expr::RuntimeKey(_)) {
            self.clue(t, "looked", b"", 0);
            if let Some(w) = self.word(k, at) {
                self.clue(t, "by:", &w, 0);
            }
        }
    }

    fn condition(&mut self, e: &Expr, at: At) {
        if let Some(v) = self.var(e, at) {
            self.clue(v, "if", b"", 0);
        }
    }

    // what a variable is made from
    fn given(&mut self, var: Var, e: &Expr, from: &str, at: At) {
        if !self.wanted(var) {
            return;
        }
        match e {
            Expr::Nil => self.clue(var, from, b"nil", 0),
            Expr::Bool(b) => self.clue(var, from, if *b { b"true" } else { b"false" }, 0),
            Expr::Number(n) => self.clue(var, from, if *n == 0.0 { b"0" } else if *n == 1.0 { b"1" } else { b"num" }, 0),
            Expr::String(s) => self.clue(var, from, if s.is_empty() { b"\"\"" } else { b"str" }, 0),
            Expr::VarArg { .. } => self.clue(var, from, b"...", 0),
            Expr::Closure(_) => self.clue(var, from, b"function", 0),
            Expr::Table(fields) => {
                self.clue(var, from, if fields.is_empty() { b"{}" } else { b"{..}" }, 0);
                for f in fields.iter().take(6) {
                    if let Field::Keyed(Expr::String(k), _) = f {
                        self.clue(var, "t:", k, 0);
                    }
                }
            }
            Expr::Call { func, args, .. } => {
                if let Some(name) = self.called(func, at) {
                    self.clue(var, &format!("{from}c:"), &name, 0);
                    if let Some(Expr::String(s)) = args.first() {
                        self.clue(var, &format!("{from}c:{}:", String::from_utf8_lossy(&name)), s, 0);
                    }
                }
            }
            Expr::MethodCall { method, args, .. } => {
                self.clue(var, &format!("{from}m:"), method, 0);
                if let Some(Expr::String(s)) = args.first() {
                    self.clue(var, &format!("{from}ms:"), s, 0);
                }
            }
            Expr::Index(t, k) => match k.as_ref() {
                Expr::String(k) | Expr::RuntimeKey(k) => {
                    self.clue(var, &format!("{from}f:"), k, 0);
                    if let Some(t) = self.word(t, at) {
                        self.clue(var, &format!("{from}f:{}.", String::from_utf8_lossy(&t)), k, 0);
                    }
                }
                _ => {
                    self.clue(var, &format!("{from}[]"), b"", 0);
                    if let Some(t) = self.word(t, at) {
                        self.clue(var, &format!("{from}[]"), &t, 0);
                    }
                }
            },
            Expr::Binary(op, a, _) => {
                self.clue(var, &format!("{from}op:"), format!("{op:?}").as_bytes(), 0);
                if self.var(a, at) == Some(var) {
                    self.clue(var, "grows", format!("{op:?}").as_bytes(), 0);
                }
            }
            Expr::Unary(op, _) => self.clue(var, &format!("{from}op:"), format!("{op:?}").as_bytes(), 0),
            Expr::IfElse(..) => self.clue(var, from, b"if", 0),
            Expr::Local(_) | Expr::Upvalue(_) => {
                self.clue(var, from, b"copy", 0);
                if let Some(name) = self.var(e, at).and_then(|v| self.telling(v)) {
                    self.clue(var, &format!("{from}v:"), &name, 0);
                }
            }
            Expr::Global(g) => self.clue(var, &format!("{from}g:"), g, 0),
            _ => {}
        }
        if !matches!(e, Expr::Closure(_) | Expr::Table(_)) {
            let mut words = Vec::new();
            self.words(e, at, &mut words);
            for w in words {
                self.clue(var, "in:", &w, 0);
            }
        }
        if from == "i:" && let Some(name) = self.plain(e, at, 0) {
            self.found[var.0][var.1 as usize].plain = Some(name).filter(|n| n.len() <= 32 && is_identifier(n));
        }
        if let Some(name) = self.gives(e, 0, at) {
            self.suggest(var, "", "gives", name);
        }
        let mut names = Vec::new();
        self.names(e, "", at, &mut names, 0);
        for (rule, name) in names {
            self.suggest(var, from, &rule, name);
        }
    }

    // the words in an expression
    fn words(&self, e: &Expr, at: At, out: &mut Vec<Vec<u8>>) {
        if out.len() >= 8 {
            return;
        }
        match e {
            Expr::Local(_) | Expr::Upvalue(_) | Expr::Global(_) => out.extend(self.word(e, at)),
            Expr::Index(t, k) => {
                match k.as_ref() {
                    Expr::String(s) | Expr::RuntimeKey(s) => out.push(s.clone()),
                    k => self.words(k, at, out),
                }
                self.words(t, at, out);
            }
            Expr::Call { func, args, .. } => {
                self.words(func, at, out);
                args.iter().for_each(|a| self.words(a, at, out));
            }
            Expr::MethodCall { object, method, args, .. } => {
                out.push(method.clone());
                self.words(object, at, out);
                args.iter().for_each(|a| self.words(a, at, out));
            }
            Expr::Binary(_, a, b) => {
                self.words(a, at, out);
                self.words(b, at, out);
            }
            Expr::Unary(_, a) => self.words(a, at, out),
            Expr::IfElse(a, b, c) => [a, b, c].into_iter().for_each(|e| self.words(e, at, out)),
            _ => {}
        }
    }

    // names an expression suggests for what it gives, each with how it does
    fn names(&self, e: &Expr, via: &str, at: At, out: &mut Vec<(String, Vec<u8>)>, depth: usize) {
        if depth > 6 {
            return;
        }
        let mut add = |rule: &str, name: Vec<u8>| out.push((format!("{via}{rule}"), name));
        // (what a part of it would be called, for a name made from that)
        let part = |e: &Expr| self.word(e, at).filter(|n| is_identifier(n));
        match e {
            Expr::Local(_) | Expr::Upvalue(_) => {
                if let Some(name) = part(e) {
                    add("copy", name);
                }
            }
            Expr::Index(t, k) if !enumeration(t) => match k.as_ref() {
                Expr::String(k) | Expr::RuntimeKey(k) => {
                    if k == b"Value" {
                        if let Some(t) = part(t) {
                            add("value", lower(&t));
                            add("valueof", [lower(&t), b"Value".to_vec()].concat());
                        }
                    } else {
                        add("field", lower(k));
                        if let Some(t) = part(t) {
                            add("both", [lower(&t), upper(k)].concat());
                        }
                    }
                }
                _ => {
                    if let Some(t) = part(t) {
                        if let Some(one) = crate::names::singular(&t) {
                            add("one", one);
                        }
                        for (rule, end) in [("list", &b"List"[..]), ("table", b"Table"), ("map", b"Map"), ("data", b"Data"), ("cache", b"Cache"), ("by", b"ById")] {
                            if let Some(t) = t.strip_suffix(end) {
                                add(rule, lower(t));
                            }
                        }
                    }
                }
            },
            Expr::Call { func, args, .. } => {
                let Some(name) = self.called(func, at) else { return };
                if SAME.contains(&&name[..]) {
                    if let Some(a) = args.first() {
                        self.names(a, &format!("{via}same>"), at, out, depth + 1);
                    }
                    return;
                }
                let split = name.iter().rposition(|&b| b == b'.').map(|i| (&name[..i], &name[i + 1..]));
                let own = split.map_or(&name[..], |s| s.1);
                if let Some((of, b"new")) = split {
                    if of == b"Instance" {
                        if let Some(Expr::String(s)) = args.first() {
                            add("instance", lower(s));
                        }
                    } else if !of.is_empty() && !PLAIN.contains(&of) {
                        add("made", lower(of));
                    }
                } else if name == b"require" {
                    if let Some(w) = args.first().and_then(last) {
                        add("require", w.to_vec());
                    }
                } else if let Some((verb, rest)) = verb(own) {
                    add(verb, rest);
                } else {
                    add("function", lower(own));
                    add("result", [lower(own), b"Result".to_vec()].concat());
                }
                if let [Expr::String(s)] = &args[..] {
                    add("text", lower(s));
                }
            }
            Expr::MethodCall { object, method, args, .. } => {
                let text = match args.first() {
                    Some(Expr::String(s)) => Some(s),
                    _ => None,
                };
                match &method[..] {
                    b"Clone" | b"clone" => {
                        if let Some(name) = part(object) {
                            add("cloneof", lower(&name));
                            add("clonenew", [b"new".to_vec(), upper(&name)].concat());
                            add("clone", [lower(&name), b"Clone".to_vec()].concat());
                        }
                        add("cloned", b"clone".to_vec());
                    }
                    b"Connect" | b"Once" | b"connect" => {
                        if let Some(name) = last(object) {
                            add("connection", [lower(name), b"Connection".to_vec()].concat());
                            add("conn", [lower(name), b"Conn".to_vec()].concat());
                        }
                    }
                    b"Wait" | b"wait" => self.names(object, &format!("{via}wait>"), at, out, depth + 1),
                    b"GetAttribute" | b"FindFirstChild" | b"WaitForChild" | b"FindFirstChildOfClass" | b"FindFirstChildWhichIsA" | b"FindFirstAncestor" | b"FindFirstAncestorOfClass" | b"GetService" => {
                        if let Some(s) = text {
                            add(std::str::from_utf8(method).unwrap_or_default(), lower(s));
                        }
                    }
                    m => {
                        if let Some((verb, rest)) = verb(m) {
                            add(verb, rest);
                        } else {
                            add("method", lower(m));
                        }
                        if let Some(s) = text {
                            add("text", lower(s));
                        }
                    }
                }
            }
            Expr::Binary(BinOp::And, a, b) => {
                self.names(b, &format!("{via}and>"), at, out, depth + 1);
                if b.is_boolean() {
                    self.names(a, &format!("{via}test>"), at, out, depth + 1);
                }
            }
            Expr::Binary(BinOp::Or, a, b) => {
                let before = out.len();
                self.names(a, &format!("{via}or>"), at, out, depth + 1);
                if out.len() == before {
                    self.names(b, &format!("{via}else>"), at, out, depth + 1);
                }
            }
            Expr::Binary(op, a, b) if !op.compares() && *op != BinOp::Concat => {
                if matches!(b.as_ref(), Expr::Number(_)) {
                    self.names(a, &format!("{via}{op:?}n>"), at, out, depth + 1);
                } else if matches!(a.as_ref(), Expr::Number(_)) {
                    self.names(b, &format!("{via}n{op:?}>"), at, out, depth + 1);
                } else {
                    self.names(a, &format!("{via}{op:?}>"), at, out, depth + 1);
                }
            }
            Expr::Unary(UnOp::Len, a) => {
                if let Some(name) = part(a) {
                    let one = crate::names::singular(&name).unwrap_or_else(|| lower(&name));
                    add("count", [&one[..], b"Count"].concat());
                    add("num", [b"num".to_vec(), upper(&name)].concat());
                    add("len", [lower(&name), b"Length".to_vec()].concat());
                }
            }
            Expr::IfElse(_, a, b) => {
                let before = out.len();
                self.names(a, &format!("{via}if>"), at, out, depth + 1);
                if out.len() == before {
                    self.names(b, &format!("{via}else>"), at, out, depth + 1);
                }
            }
            _ => {}
        }
    }

    // A name that says what an expression does, where nobody can tell what it's for: true whatever
    // the source called it
    fn plain(&self, e: &Expr, at: At, depth: usize) -> Option<Vec<u8>> {
        let part = |e: &Expr| self.word(e, at).filter(|n| n.len() > 1 && is_identifier(n));
        let with = |start: &[u8], name: &[u8], end: &[u8]| {
            let name = &name[name.iter().position(|&b| b != b'_').unwrap_or(0)..];
            let name = if start.is_empty() { lower(name) } else { upper(name) };
            Some([start, &name, end].concat())
        };
        if depth > 6 {
            return None;
        }
        match e {
            Expr::Binary(BinOp::And, _, b) => self.plain(b, at, depth + 1),
            Expr::Binary(BinOp::Or, a, _) | Expr::IfElse(_, a, _) => self.plain(a, at, depth + 1),
            Expr::Index(t, k) if !enumeration(t) => match k.as_ref() {
                Expr::String(k) | Expr::RuntimeKey(k) if k == b"Value" => with(b"", &part(t)?, b"Value"),
                Expr::String(k) | Expr::RuntimeKey(k) => with(b"", k, b""),
                _ => crate::names::singular(&part(t)?),
            },
            // x == "Open", x == Enum.KeyCode.E, x.Parent ~= nil
            Expr::Binary(BinOp::Eq, _, b) => match b.as_ref() {
                Expr::String(s) if s.len() <= 20 && is_identifier(s) => with(b"is", s, b""),
                b if enumeration(b) => with(b"is", last(b)?, b""),
                _ => None,
            },
            Expr::Binary(BinOp::Ne, a, b) if **b == Expr::Nil => with(b"has", &part(a)?, b""),
            Expr::Binary(BinOp::Div, a, b) if **b == Expr::Number(2.0) => with(b"half", &part(a)?, b""),
            Expr::Unary(UnOp::Not, a) => with(b"not", &part(a)?, b""),
            Expr::Unary(UnOp::Len, a) => {
                let name = part(a)?;
                with(b"", &crate::names::singular(&name).unwrap_or(name), b"Count")
            }
            Expr::Call { func, args, .. } => {
                let name = self.called(func, at)?;
                if SAME.contains(&&name[..]) {
                    return self.plain(args.first()?, at, depth + 1);
                }
                let own = &name[name.iter().rposition(|&b| b == b'.').map_or(0, |i| i + 1)..];
                // (Vector3.new, and what's too short to say anything)
                if own == b"new" || own.len() < 4 {
                    return None;
                }
                match verb(own) {
                    Some(("is" | "has" | "can", _)) => with(b"", own, b""),
                    Some((_, rest)) => Some(rest),
                    None => with(b"", own, b"Result"),
                }
            }
            Expr::MethodCall { object, method, args, .. } => match (&method[..], args.first()) {
                (b"Clone" | b"clone", _) => with(b"", &part(object)?, b"Clone"),
                (b"Connect" | b"Once" | b"connect", _) => with(b"", last(object)?, b"Connection"),
                (b"Wait" | b"wait", _) => self.plain(object, at, depth + 1),
                (b"GetAttribute", Some(Expr::String(s))) => with(b"", s, b""),
                (m, first) if crate::names::LOOKUPS.contains(&m) => match first {
                    Some(Expr::String(s)) => with(b"", s, b""),
                    _ => None,
                },
                (m, _) => match verb(m) {
                    Some(("is" | "has" | "can", _)) => with(b"", m, b""),
                    Some((_, rest)) => Some(rest),
                    None if m.len() >= 4 => with(b"", m, b"Result"),
                    None => None,
                },
            },
            _ => None,
        }
    }

    // what one of the script's own functions calls the value it returns there
    fn gives(&self, call: &Expr, i: usize, at: At) -> Option<Vec<u8>> {
        let Expr::Call { func, .. } = call else { return None };
        let &proto = self.made.get(&self.var(func, at)?)?;
        self.telling((proto, (*self.returned[proto].get(i)?)?))
    }

    // `a, b = f()`: the values a call gives, by place
    fn several(&mut self, vars: &[u32], call: &Expr, first: usize, kind: &str, at: At) {
        for (i, &l) in vars.iter().enumerate().skip(first) {
            if let Some(name) = self.gives(call, i - first, at) {
                self.suggest((at.proto, l), "", "gives", name);
            }
        }
        let name = match call {
            Expr::Call { func, .. } => self.called(func, at),
            Expr::MethodCall { method, .. } => Some(method.clone()),
            Expr::VarArg { .. } => Some(b"...".to_vec()),
            _ => None,
        };
        for (i, &l) in vars.iter().enumerate().skip(first) {
            self.clue((at.proto, l), "several", b"", i - first + 1);
            if let Some(name) = &name {
                self.clue((at.proto, l), kind, name, i - first + 1);
            }
        }
    }

    fn body(&mut self, body: &[Stmt], at: At) {
        // (a function can be called above where it's made)
        for stmt in body {
            match stmt {
                Stmt::LocalFunction { local, closure } => {
                    self.made.insert((at.proto, *local), closure.proto);
                }
                Stmt::Local { locals, values } => {
                    if let ([l], [Expr::Closure(c)]) = (&locals[..], &values[..]) {
                        self.made.insert((at.proto, *l), c.proto);
                    }
                }
                Stmt::Assign { targets, values } => {
                    if let ([t], [Expr::Closure(c)]) = (&targets[..], &values[..])
                        && let Some(v) = self.var(t, at)
                    {
                        self.made.entry(v).or_insert(c.proto);
                    }
                }
                _ => {}
            }
        }
        for stmt in body {
            self.stmt(stmt, at);
        }
    }

    fn stmt(&mut self, stmt: &Stmt, at: At) {
        let mut inner = at;
        match stmt {
            Stmt::Local { locals, values } => {
                if values.is_empty() {
                    locals.iter().for_each(|&l| self.clue((at.proto, l), "i:", b"none", 0));
                }
                let spreads = values.last().is_some_and(Expr::expands) && locals.len() > values.len();
                let own = if spreads { values.len() - 1 } else { values.len() };
                for (&l, v) in locals.iter().zip(&values[..own]) {
                    self.given((at.proto, l), v, "i:", at);
                }
                if spreads {
                    self.several(locals, &values[own], own, "n:", at);
                }
                values.iter().for_each(|v| self.expr(v, at));
            }
            Stmt::LocalFunction { closure, .. } => self.closure(closure, "", b"", 0, at),
            Stmt::Assign { targets, values } => {
                let spreads = values.last().is_some_and(Expr::expands) && targets.len() > values.len();
                for (i, t) in targets.iter().enumerate() {
                    let value = values.get(i).filter(|_| !spreads || i + 1 < values.len());
                    if let (Some(v), Some(value)) = (self.var(t, at), value) {
                        self.given(v, value, "g:", at);
                        // (`self.x = v`, but between variables)
                        if let (Some(from), Some(n)) = (self.var(value, at), self.telling(v)) {
                            self.suggest(from, "", "into", n);
                        }
                    }
                    if let Expr::Index(table, k) = t {
                        if let (Expr::String(k) | Expr::RuntimeKey(k), Some(value)) = (k.as_ref(), value) {
                            self.stored(value, k, at);
                        } else if let Some(v) = value.and_then(|v| self.var(v, at)) {
                            self.clue(v, "put", b"", 0);
                            if let Some(w) = self.word(table, at) {
                                self.clue(v, "put:", &w, 0);
                            }
                        }
                        self.member(table, k, "w:", at);
                        self.expr(table, at);
                        self.expr(k, at);
                    }
                }
                for (i, v) in values.iter().enumerate() {
                    match (v, targets.get(i)) {
                        (Expr::Closure(c), Some(Expr::Index(_, k))) if let Expr::String(k) = k.as_ref() => self.closure(c, "k:", k, 0, at),
                        _ => self.expr(v, at),
                    }
                }
            }
            Stmt::Call(e) => self.expr(e, at),
            Stmt::Return(values) => {
                for (i, v) in values.iter().enumerate() {
                    if let Some(var) = self.var(v, at) {
                        self.clue(var, "ret", b"", i + 1);
                        if at.up.is_empty() && at.proto == self.main {
                            self.clue(var, "module", b"", 0);
                            if self.word(v, at).is_none() && let Some(found) = self.found[var.0].get_mut(var.1 as usize) {
                                found.plain.get_or_insert_with(|| b"module".to_vec());
                            }
                        }
                        if let Some(name) = self.protos[at.proto].clone() {
                            self.clue(var, "ret:", &name, i + 1);
                            if let (0, Some((_, rest))) = (i, verb(&name)) {
                                self.suggest(var, "", "returned", rest);
                            }
                        }
                    }
                    self.expr(v, at);
                }
            }
            Stmt::Class { values, .. } => values.iter().for_each(|v| self.expr(v, at)),
            Stmt::If { cond, .. } | Stmt::While { cond, .. } | Stmt::Repeat { cond, .. } => {
                self.condition(cond, at);
                self.expr(cond, at);
                if !matches!(stmt, Stmt::If { .. }) {
                    inner.loops += 1;
                }
            }
            Stmt::NumericFor { var, from, to, step, .. } => {
                self.clue((at.proto, *var), "for", b"", at.loops + 1);
                if let Expr::Unary(UnOp::Len, t) = to {
                    self.clue((at.proto, *var), "forlen", b"", 0);
                    if let Some(w) = self.word(t, at) {
                        self.clue((at.proto, *var), "forlen:", &w, 0);
                    }
                }
                for e in [Some(from), Some(to), step.as_ref()].into_iter().flatten() {
                    if let Some(v) = self.var(e, at) {
                        self.clue(v, "bound", b"", 0);
                    }
                    self.expr(e, at);
                }
                inner.loops += 1;
            }
            Stmt::GenericFor { vars, values, .. } => {
                let (how, over) = match &values[..] {
                    [Expr::Call { func, args, .. }] if matches!(func.as_ref(), Expr::Global(g) if g == b"pairs" || g == b"ipairs") && !args.is_empty() => (last(func).unwrap(), &args[0]),
                    [first, ..] => (&b"in"[..], first),
                    [] => return,
                };
                let called = match over {
                    Expr::Call { func, .. } => self.called(func, at),
                    _ => None,
                };
                let word = called.or_else(|| self.word(over, at));
                for (i, &v) in vars.iter().enumerate() {
                    let v = (at.proto, v);
                    self.clue(v, "each:", how, i + 1);
                    if let Some(w) = &word {
                        self.clue(v, "of:", w, i + 1);
                        if i == 1 && let Some(one) = crate::names::singular(w) {
                            self.suggest(v, "", "each", one);
                        }
                    }
                }
                if let Some(v) = self.var(over, at) {
                    self.clue(v, "iterated", b"", 0);
                    if how != b"pairs" {
                        self.list(v);
                    }
                }
                values.iter().for_each(|v| self.expr(v, at));
                inner.loops += 1;
            }
            Stmt::Break | Stmt::Continue | Stmt::Do(_) => {}
        }
        for nested in stmt.bodies() {
            self.body(nested, inner);
        }
        if let Stmt::Repeat { cond, .. } = stmt {
            self.condition(cond, at);
        }
    }
}

// For core/tools/names.py: every variable that debug info names, what infer calls it without that,
// and the clues about it
pub fn learn(functions: &[Function], protos: &[Option<Vec<u8>>], main: usize, script: Option<&str>) {
    let mut blank = functions.to_vec();
    blank.iter_mut().for_each(|f| f.names.iter_mut().for_each(|n| *n = None));
    crate::names::infer(&mut blank, protos, main, script);
    let mut guessed = blank.clone();
    let none = functions.iter().map(|f| vec![false; f.names.len()]).collect::<Vec<_>>();
    crate::guess::guess(&mut guessed, &none, protos, main);
    // (as the second round sees it, but for a variable's own name, which isn't a clue)
    let found = collect(&guessed, protos, main, None);
    let text = |n: &Option<Vec<u8>>| n.as_ref().map_or("-".into(), |n| String::from_utf8_lossy(n).into_owned());
    let mut out = String::new();
    for (id, f) in functions.iter().enumerate() {
        for (l, name) in f.names.iter().enumerate() {
            if name.is_none() {
                continue;
            }
            let plain = &found[id][l].plain;
            out += &format!("{}\t{}\t{}\t={}\t{}\t{}\n", text(name), text(&blank[id].names[l]), if f.params.contains(&(l as u32)) { "p" } else { "v" }, text(plain), text(&guessed[id].names[l]), found[id][l].texts.join("\t"));
        }
    }
    print!("{out}");
}
