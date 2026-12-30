// Reads decompiled source back, as far as looking things up in it needs: which variable each name
// is, what the variables hold, what's called on what, and where the functions are.

use std::collections::HashMap;

/// How deep expressions and blocks can nest: more than that isn't looked into
const DEEPEST: usize = 400;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Name,
    Keyword,
    Number,
    Text,
    /// a piece of a template string, with its quotes and braces
    Template,
    Symbol,
}

#[derive(Clone, Copy, Debug)]
pub struct Token {
    pub kind: Kind,
    pub from: usize,
    pub to: usize,
    /// from 0
    pub line: usize,
}

pub type Var = usize;
pub type ExprId = usize;

#[derive(Debug)]
pub enum Expr {
    Var(Var),
    Global(String),
    Text(Vec<u8>),
    Index(ExprId, Vec<u8>),
    Method(ExprId, String, Vec<ExprId>),
    Call(ExprId, Vec<ExprId>),
    Table(Vec<(Vec<u8>, ExprId)>),
    True,
    And(ExprId, ExprId),
    Or(ExprId, ExprId),
    /// both ways of an if
    Either(ExprId, ExprId),
    Function,
    Other,
}

#[derive(Debug)]
pub struct Variable {
    pub name: String,
    pub value: Option<ExprId>,
    /// given something else later
    pub changes: bool,
}

#[derive(Debug)]
pub struct Function {
    pub name: String,
    pub first: usize,
    pub last: usize,
}

#[derive(Debug, Default)]
pub struct Source {
    pub tokens: Vec<Token>,
    /// for each token, the variable it names
    pub names: Vec<Option<Var>>,
    pub variables: Vec<Variable>,
    /// each expression, and the token it's about: the last name in it
    pub exprs: Vec<(Expr, usize)>,
    pub assigned: Vec<(ExprId, ExprId)>,
    pub functions: Vec<Function>,
    /// what the script itself returns, when there's only one such thing
    pub returns: Option<ExprId>,
    /// how many such things there are
    pub returned: usize,
    pub whole: bool,
}

const KEYWORDS: [&str; 21] = [
    "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "if", "in", "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while",
];
const SYMBOLS: [&str; 20] = ["...", "..=", "//=", "->", "==", "~=", "<=", ">=", "..", "//", "::", "+=", "-=", "*=", "/=", "%=", "^=", "&", "|", "?"];

fn tokens(text: &str) -> Option<Vec<Token>> {
    let s = text.as_bytes();
    let mut out = Vec::new();
    let (mut at, mut line) = (0, 0);
    // the braces open in each template string we're inside of
    let mut templates = Vec::<usize>::new();
    // how long a `[==[ ... ]==]` is
    let long = |at: usize| {
        let level = s[at + 1..].iter().take_while(|c| **c == b'=').count();
        (s.get(at + 1 + level) == Some(&b'[')).then(|| {
            let close = format!("]{}]", "=".repeat(level));
            text[at..].find(&close).map(|n| n + close.len())
        })
    };
    while at < s.len() {
        let from = at;
        let c = s[at];
        let resumes = c == b'}' && templates.last() == Some(&0);
        let kind = match c {
            b'\n' => {
                line += 1;
                at += 1;
                continue;
            }
            b' ' | b'\t' | b'\r' => {
                at += 1;
                continue;
            }
            b'-' if s[at..].starts_with(b"--") => {
                let length = if s.get(at + 2) == Some(&b'[') { long(at + 2).map(|l| l.map(|l| l + 2)) } else { None };
                at += match length {
                    Some(length) => length?,
                    None => s[at..].iter().position(|c| *c == b'\n').unwrap_or(s.len() - at),
                };
                line += s[from..at].iter().filter(|c| **c == b'\n').count();
                continue;
            }
            b'[' if matches!(s.get(at + 1), Some(b'[' | b'=')) && long(at).is_some() => {
                at += long(at)??;
                Kind::Text
            }
            b'"' | b'\'' => {
                at += 1;
                while *s.get(at)? != c {
                    at += if s[at] == b'\\' { 2 } else { 1 };
                }
                at += 1;
                Kind::Text
            }
            _ if c == b'`' || resumes => {
                at += 1;
                loop {
                    match *s.get(at)? {
                        b'\\' => at += 2,
                        b'`' => {
                            if resumes {
                                templates.pop();
                            }
                            break;
                        }
                        b'{' => {
                            if !resumes {
                                templates.push(0);
                            }
                            break;
                        }
                        _ => at += 1,
                    }
                }
                at += 1;
                Kind::Template
            }
            b'0'..=b'9' | b'.' if c != b'.' || s.get(at + 1).is_some_and(u8::is_ascii_digit) => {
                let hex = c == b'0' && matches!(s.get(at + 1), Some(b'x' | b'X' | b'b' | b'B'));
                at += 1;
                while let Some(&d) = s.get(at) {
                    let sign = !hex && matches!(d, b'+' | b'-') && matches!(s[at - 1], b'e' | b'E');
                    if !(d.is_ascii_alphanumeric() || d == b'.' || d == b'_' || sign) {
                        break;
                    }
                    at += 1;
                }
                Kind::Number
            }
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                at += s[at..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'_').count();
                if KEYWORDS.binary_search(&&text[from..at]).is_ok() { Kind::Keyword } else { Kind::Name }
            }
            _ => {
                match (c, templates.last_mut()) {
                    (b'{', Some(open)) => *open += 1,
                    (b'}', Some(open)) => *open -= 1,
                    _ => {}
                }
                at += SYMBOLS.iter().find(|y| s[at..].starts_with(y.as_bytes())).map_or(1, |y| y.len());
                Kind::Symbol
            }
        };
        // (a backslash as the very last thing)
        if at > s.len() || !text.is_char_boundary(at) {
            return None;
        }
        out.push(Token { kind, from, to: at, line });
        line += s[from..at].iter().filter(|c| **c == b'\n').count();
    }
    Some(out)
}

/// What a string literal says
pub fn unquote(literal: &str) -> Vec<u8> {
    let s = literal.as_bytes();
    if s[0] == b'[' {
        let level = s.iter().position(|c| *c == b'[').and_then(|a| s[a + 1..].iter().position(|c| *c == b'[')).unwrap_or(0) + 2;
        let inner = &s[level.min(s.len())..s.len().saturating_sub(level).max(level.min(s.len()))];
        return inner.strip_prefix(b"\n").unwrap_or(inner).to_vec();
    }
    let s = &s[1..s.len() - 1];
    let mut out = Vec::with_capacity(s.len());
    let mut at = 0;
    while at < s.len() {
        if s[at] != b'\\' {
            out.push(s[at]);
            at += 1;
            continue;
        }
        let Some(&c) = s.get(at + 1) else { break };
        at += 2;
        match c {
            b'n' => out.push(b'\n'),
            b't' => out.push(b'\t'),
            b'r' => out.push(b'\r'),
            b'a' => out.push(7),
            b'b' => out.push(8),
            b'f' => out.push(12),
            b'v' => out.push(11),
            b'z' => at += s[at..].iter().take_while(|c| c.is_ascii_whitespace()).count(),
            b'x' => {
                let digits = s.get(at..at + 2).and_then(|d| std::str::from_utf8(d).ok()).and_then(|d| u8::from_str_radix(d, 16).ok());
                out.extend(digits);
                at += 2;
            }
            b'u' => {
                let end = s[at..].iter().position(|c| *c == b'}').map_or(s.len(), |n| at + n);
                let digits = s.get(at + 1..end).and_then(|d| std::str::from_utf8(d).ok()).and_then(|d| u32::from_str_radix(d, 16).ok());
                if let Some(c) = digits.and_then(char::from_u32) {
                    out.extend(c.encode_utf8(&mut [0; 4]).bytes());
                }
                at = end + 1;
            }
            b'0'..=b'9' => {
                let more = s[at..].iter().take(2).take_while(|c| c.is_ascii_digit()).count();
                let value = s[at - 1..at + more].iter().fold(0u32, |n, c| n * 10 + u32::from(c - b'0'));
                out.push(value as u8);
                at += more;
            }
            other => out.push(other),
        }
    }
    out
}

fn readable(key: &[u8]) -> Option<String> {
    std::str::from_utf8(key).ok().filter(|k| !k.is_empty() && k.len() <= 100 && !k.contains(char::is_control)).map(Into::into)
}

/// None where it isn't source this can read
type Read<T> = Option<T>;

struct Reader<'a> {
    text: &'a str,
    out: Source,
    at: usize,
    deep: usize,
    functions: usize,
    // every name in sight, the innermost last
    scope: Vec<(&'a str, Var)>,
}

/// Always gives the tokens, when there are any to give; `whole` says whether it understood the rest
pub fn read(text: &str) -> Source {
    let Some(tokens) = tokens(text) else { return Source::default() };
    let names = vec![None; tokens.len()];
    let mut r = Reader { text, out: Source { tokens, names, ..Default::default() }, at: 0, deep: 0, functions: 0, scope: Vec::new() };
    r.out.whole = r.block().is_some() && r.at == r.out.tokens.len();
    r.out
}

impl<'a> Reader<'a> {
    fn peek(&self) -> &'a str {
        self.out.tokens.get(self.at).map_or("", |t| &self.text[t.from..t.to])
    }

    fn kind(&self) -> Option<Kind> {
        self.out.tokens.get(self.at).map(|t| t.kind)
    }

    fn eat(&mut self, what: &str) -> bool {
        let found = self.peek() == what && !matches!(self.kind(), Some(Kind::Text | Kind::Template) | None);
        self.at += usize::from(found);
        found
    }

    fn need(&mut self, what: &str) -> Read<()> {
        self.eat(what).then_some(())
    }

    fn name(&mut self) -> Read<&'a str> {
        let name = self.peek();
        (self.kind()? == Kind::Name).then(|| {
            self.at += 1;
            name
        })
    }

    fn expr_at(&mut self, expr: Expr, token: usize) -> ExprId {
        self.out.exprs.push((expr, token));
        self.out.exprs.len() - 1
    }

    fn declare(&mut self, token: usize, value: Option<ExprId>) -> Var {
        let t = self.out.tokens[token];
        let name = &self.text[t.from..t.to];
        let var = self.out.variables.len();
        self.out.variables.push(Variable { name: name.into(), value, changes: false });
        self.out.names[token] = Some(var);
        self.scope.push((name, var));
        var
    }

    // a type after a `:`, up to where the declaration goes on
    fn skip_type(&mut self) -> Read<()> {
        if !self.eat(":") {
            return Some(());
        }
        let mut open = 0;
        let mut value = false;
        loop {
            let ends = match (self.kind()?, self.peek()) {
                (Kind::Symbol, "(" | "{" | "[" | "<") => {
                    open += 1;
                    self.at += 1;
                    value = false;
                    continue;
                }
                (Kind::Symbol, ")" | "}" | "]" | ">") if open > 0 => {
                    open -= 1;
                    self.at += 1;
                    value = true;
                    continue;
                }
                _ if open > 0 => false,
                (Kind::Symbol, ")" | "," | "=") => true,
                (Kind::Symbol, "?") => false,
                (Kind::Symbol, _) => {
                    self.at += 1;
                    value = false;
                    continue;
                }
                // (two of them in a row: the next statement)
                _ => value,
            };
            if ends {
                return Some(());
            }
            value = true;
            self.at += 1;
            if self.kind().is_none() && open == 0 {
                return Some(());
            }
        }
    }

    // `a: T, b, c`: which tokens the names are
    fn declared(&mut self) -> Read<Vec<usize>> {
        let mut names = Vec::new();
        loop {
            names.push(self.at);
            self.name()?;
            self.skip_type()?;
            if !self.eat(",") {
                return Some(names);
            }
        }
    }

    fn block(&mut self) -> Read<()> {
        let outside = self.scope.len();
        self.open_block()?;
        self.scope.truncate(outside);
        Some(())
    }

    // (what it declares stays in sight, for the condition after `until`)
    fn open_block(&mut self) -> Read<()> {
        self.deep += 1;
        if self.deep > DEEPEST {
            return None;
        }
        while self.kind().is_some() && !(self.kind() == Some(Kind::Keyword) && matches!(self.peek(), "end" | "else" | "elseif" | "until")) {
            self.statement()?;
        }
        self.deep -= 1;
        Some(())
    }

    fn statement(&mut self) -> Read<()> {
        let word = if self.kind()? == Kind::Keyword { self.peek() } else { "" };
        match word {
            "local" => {
                self.at += 1;
                if self.eat("function") {
                    let token = self.at;
                    let name = self.name()?;
                    let var = self.declare(token, None);
                    let function = self.function(name.into(), token, false)?;
                    self.out.variables[var].value = Some(function);
                    return Some(());
                }
                let names = self.declared()?;
                let values = if self.eat("=") { self.list()? } else { Vec::new() };
                for (i, token) in names.into_iter().enumerate() {
                    let var = self.declare(token, values.get(i).copied());
                    if let Some(&value) = values.get(i) {
                        self.call_it(value, |s| Some(s.variables[var].name.clone()));
                    }
                }
            }
            "function" => {
                let first = self.at;
                self.at += 1;
                let token = self.at;
                let name = self.name()?;
                let mut target = self.variable(name, token);
                let mut full = name.to_string();
                let mut method = false;
                while matches!(self.peek(), "." | ":") {
                    method = self.peek() == ":";
                    self.at += 1;
                    let key = self.name()?;
                    full = format!("{full}{}{key}", if method { ':' } else { '.' });
                    target = self.expr_at(Expr::Index(target, key.into()), self.at - 1);
                }
                let value = self.function(full, first, method)?;
                self.assign(target, value);
            }
            "if" => {
                self.at += 1;
                loop {
                    self.expr()?;
                    self.need("then")?;
                    self.block()?;
                    if !self.eat("elseif") {
                        break;
                    }
                }
                if self.eat("else") {
                    self.block()?;
                }
                self.need("end")?;
            }
            "while" => {
                self.at += 1;
                self.expr()?;
                self.need("do")?;
                self.block()?;
                self.need("end")?;
            }
            "do" => {
                self.at += 1;
                self.block()?;
                self.need("end")?;
            }
            "repeat" => {
                self.at += 1;
                let outside = self.scope.len();
                self.open_block()?;
                self.need("until")?;
                self.expr()?;
                self.scope.truncate(outside);
            }
            "for" => {
                self.at += 1;
                let names = self.declared()?;
                if !self.eat("=") {
                    self.need("in")?;
                }
                self.list()?;
                self.need("do")?;
                let outside = self.scope.len();
                for token in names {
                    self.declare(token, None);
                }
                self.block()?;
                self.need("end")?;
                self.scope.truncate(outside);
            }
            "return" => {
                self.at += 1;
                let ends = self.kind().is_none() || matches!(self.peek(), ";" | "end" | "else" | "elseif" | "until") && self.kind() != Some(Kind::Text);
                let values = if ends { Vec::new() } else { self.list()? };
                if self.functions == 0
                    && let Some(&value) = values.first()
                {
                    self.out.returned += 1;
                    self.out.returns = (self.out.returned == 1).then_some(value);
                }
            }
            "break" => self.at += 1,
            _ if self.eat(";") => {}
            _ => {
                let start = self.at;
                let first = self.suffixed()?;
                if self.at == start + 1 && self.text[self.out.tokens[start].from..].starts_with("continue") && !matches!(self.peek(), "=" | "," | "+=" | "-=" | "*=" | "/=" | "//=" | "%=" | "^=" | "..=") {
                    return Some(());
                }
                let mut targets = vec![first];
                while self.eat(",") {
                    targets.push(self.suffixed()?);
                }
                if self.eat("=") {
                    let values = self.list()?;
                    let none = self.expr_at(Expr::Other, start);
                    for (i, target) in targets.into_iter().enumerate() {
                        self.assign(target, values.get(i).copied().unwrap_or(none));
                    }
                } else if matches!(self.peek(), "+=" | "-=" | "*=" | "/=" | "//=" | "%=" | "^=" | "..=") {
                    self.at += 1;
                    self.expr()?;
                    let value = self.expr_at(Expr::Other, start);
                    self.assign(first, value);
                } else if !matches!(self.out.exprs[first].0, Expr::Call(..) | Expr::Method(..)) || targets.len() > 1 {
                    return None;
                }
            }
        }
        Some(())
    }

    // `M.f = function` and `["f"] = function` are what that function is called
    fn call_it(&mut self, value: ExprId, name: impl FnOnce(&Source) -> Option<String>) {
        if !matches!(self.out.exprs[value].0, Expr::Function) {
            return;
        }
        let first = self.out.exprs[value].1;
        let Ok(at) = self.out.functions.binary_search_by_key(&first, |f| f.first) else { return };
        if self.out.functions[at].name.is_empty()
            && let Some(name) = name(&self.out)
        {
            self.out.functions[at].name = name;
        }
    }

    fn assign(&mut self, target: ExprId, value: ExprId) {
        self.call_it(value, |s| s.said(target, 0));
        if let Expr::Var(var) = self.out.exprs[target].0 {
            let variable = &mut self.out.variables[var];
            // (`local x` and then `x = ...` once is still one value)
            if variable.value.is_none() && !variable.changes {
                variable.value = Some(value);
            } else {
                variable.changes = true;
            }
        }
        self.out.assigned.push((target, value));
    }

    // from its parameters to its `end`
    fn function(&mut self, name: String, first: usize, method: bool) -> Read<ExprId> {
        let index = self.out.functions.len();
        self.out.functions.push(Function { name, first, last: first });
        self.need("(")?;
        let outside = self.scope.len();
        if method {
            let var = self.out.variables.len();
            self.out.variables.push(Variable { name: "self".into(), value: None, changes: true });
            self.scope.push(("self", var));
        }
        while !self.eat(")") {
            if self.eat("...") {
                self.skip_type()?;
            } else {
                let token = self.at;
                self.name()?;
                self.skip_type()?;
                // (whatever it's called with, so nothing it's given later is the one value it has)
                let var = self.declare(token, None);
                self.out.variables[var].changes = true;
            }
            if !self.eat(",") && self.peek() != ")" {
                return None;
            }
        }
        self.functions += 1;
        self.block()?;
        self.functions -= 1;
        self.scope.truncate(outside);
        self.out.functions[index].last = self.at;
        self.need("end")?;
        Some(self.expr_at(Expr::Function, first))
    }

    fn list(&mut self) -> Read<Vec<ExprId>> {
        let mut out = vec![self.expr()?];
        while self.eat(",") {
            out.push(self.expr()?);
        }
        Some(out)
    }

    fn expr(&mut self) -> Read<ExprId> {
        self.deep += 1;
        if self.deep > DEEPEST {
            return None;
        }
        let start = self.at;
        let mut left = self.all_of()?;
        while self.kind() == Some(Kind::Keyword) && self.eat("or") {
            let right = self.all_of()?;
            left = self.expr_at(Expr::Or(left, right), start);
        }
        self.deep -= 1;
        Some(left)
    }

    fn all_of(&mut self) -> Read<ExprId> {
        let start = self.at;
        let mut left = self.worked_out()?;
        while self.kind() == Some(Kind::Keyword) && self.eat("and") {
            let right = self.worked_out()?;
            left = self.expr_at(Expr::And(left, right), start);
        }
        Some(left)
    }

    // everything that comes before `and` and `or`
    fn worked_out(&mut self) -> Read<ExprId> {
        let start = self.at;
        let mut left = self.operand()?;
        loop {
            match self.peek() {
                "+" | "-" | "*" | "/" | "//" | "%" | "^" | ".." | "==" | "~=" | "<" | ">" | "<=" | ">=" if self.kind() == Some(Kind::Symbol) => {
                    self.at += 1;
                    self.operand()?;
                    left = self.expr_at(Expr::Other, start);
                }
                "::" if self.kind() == Some(Kind::Symbol) => {
                    self.at += 1;
                    self.name()?;
                }
                _ => return Some(left),
            }
        }
    }

    fn operand(&mut self) -> Read<ExprId> {
        let start = self.at;
        let mut changed = false;
        while self.eat("not") || self.eat("-") || self.eat("#") {
            changed = true;
        }
        let value = self.simple()?;
        Some(if changed { self.expr_at(Expr::Other, start) } else { value })
    }

    fn simple(&mut self) -> Read<ExprId> {
        let start = self.at;
        let word = self.peek();
        match self.kind()? {
            Kind::Number => {
                self.at += 1;
                Some(self.expr_at(Expr::Other, start))
            }
            Kind::Text => {
                self.at += 1;
                Some(self.expr_at(Expr::Text(unquote(word)), start))
            }
            Kind::Template => {
                self.at += 1;
                let mut piece = word;
                // (the first starts with a quote, the ones after a value with a brace)
                while piece.ends_with('{') {
                    self.expr()?;
                    piece = self.peek();
                    if self.kind()? != Kind::Template {
                        return None;
                    }
                    self.at += 1;
                }
                Some(self.expr_at(Expr::Other, start))
            }
            Kind::Keyword => {
                self.at += 1;
                match word {
                    "true" => Some(self.expr_at(Expr::True, start)),
                    "nil" | "false" => Some(self.expr_at(Expr::Other, start)),
                    "function" => self.function(String::new(), start, false),
                    "if" => {
                        self.expr()?;
                        self.need("then")?;
                        let mut value = self.expr()?;
                        while self.eat("elseif") {
                            self.expr()?;
                            self.need("then")?;
                            let other = self.expr()?;
                            value = self.expr_at(Expr::Either(value, other), start);
                        }
                        self.need("else")?;
                        let other = self.expr()?;
                        Some(self.expr_at(Expr::Either(value, other), start))
                    }
                    _ => None,
                }
            }
            Kind::Symbol if word == "..." => {
                self.at += 1;
                Some(self.expr_at(Expr::Other, start))
            }
            Kind::Symbol if word == "{" => self.table(),
            _ => self.suffixed(),
        }
    }

    fn table(&mut self) -> Read<ExprId> {
        let start = self.at;
        self.need("{")?;
        let mut fields = Vec::new();
        while !self.eat("}") {
            if self.eat("[") {
                let key = self.expr()?;
                self.need("]")?;
                self.need("=")?;
                let value = self.expr()?;
                if let Expr::Text(key) = &self.out.exprs[key].0 {
                    let key = key.clone();
                    self.call_it(value, |_| readable(&key));
                    fields.push((key, value));
                }
            } else if self.kind()? == Kind::Name && self.out.tokens.get(self.at + 1).is_some_and(|t| &self.text[t.from..t.to] == "=") {
                let key = self.name()?;
                self.at += 1;
                let value = self.expr()?;
                self.call_it(value, |_| Some(key.into()));
                fields.push((key.into(), value));
            } else {
                self.expr()?;
            }
            if !self.eat(",") && !self.eat(";") && self.peek() != "}" {
                return None;
            }
        }
        Some(self.expr_at(Expr::Table(fields), start))
    }

    fn variable(&mut self, name: &str, token: usize) -> ExprId {
        let var = self.scope.iter().rev().find(|s| s.0 == name).map(|s| s.1);
        self.out.names[token] = var;
        self.expr_at(var.map_or_else(|| Expr::Global(name.into()), Expr::Var), token)
    }

    fn suffixed(&mut self) -> Read<ExprId> {
        let start = self.at;
        let mut value = if self.eat("(") {
            let inner = self.expr()?;
            self.need(")")?;
            inner
        } else if self.kind()? == Kind::Text {
            self.at += 1;
            self.expr_at(Expr::Other, start)
        } else {
            let name = self.name()?;
            self.variable(name, start)
        };
        loop {
            match (self.kind(), self.peek()) {
                (Some(Kind::Symbol), ".") => {
                    self.at += 1;
                    let key = self.name()?;
                    value = self.expr_at(Expr::Index(value, key.into()), self.at - 1);
                }
                (Some(Kind::Symbol), "[") => {
                    self.at += 1;
                    let token = self.at;
                    let key = self.expr()?;
                    self.need("]")?;
                    let key = if let Expr::Text(key) = &self.out.exprs[key].0 { Some(key.clone()) } else { None };
                    value = self.expr_at(key.map_or(Expr::Other, |key| Expr::Index(value, key)), token);
                }
                (Some(Kind::Symbol), ":") => {
                    self.at += 1;
                    let method = self.name()?;
                    let token = self.at - 1;
                    let args = self.arguments()?;
                    value = self.expr_at(Expr::Method(value, method.into(), args), token);
                }
                (Some(Kind::Symbol), "(" | "{") | (Some(Kind::Text), _) => {
                    let token = self.at.saturating_sub(1);
                    let args = self.arguments()?;
                    value = self.expr_at(Expr::Call(value, args), token);
                }
                _ => return Some(value),
            }
        }
    }

    fn arguments(&mut self) -> Read<Vec<ExprId>> {
        if self.eat("(") {
            if self.eat(")") {
                return Some(Vec::new());
            }
            let list = self.list()?;
            self.need(")")?;
            return Some(list);
        }
        matches!((self.kind()?, self.peek()), (Kind::Text, _) | (Kind::Symbol, "{")).then_some(())?;
        Some(vec![self.simple()?])
    }
}

impl Source {
    // `a.b.c` for something that's written like that
    fn said(&self, expr: ExprId, deep: usize) -> Option<String> {
        match &self.exprs[expr].0 {
            Expr::Var(var) => Some(self.variables[*var].name.clone()),
            Expr::Global(name) => Some(name.clone()),
            Expr::Index(table, key) => {
                let key = readable(key)?;
                Some(if deep < 5 && let Some(table) = self.said(*table, deep + 1) { format!("{table}.{key}") } else { key })
            }
            _ => None,
        }
    }

    pub fn line_of(&self, token: usize) -> usize {
        self.tokens.get(token).map_or(0, |t| t.line)
    }

    /// The function around a line, the innermost one with a name
    pub fn around(&self, line: usize) -> Option<&Function> {
        let inside = |f: &&Function| self.line_of(f.first) <= line && line <= self.line_of(f.last) && !f.name.is_empty();
        self.functions.iter().filter(inside).min_by_key(|f| f.last - f.first)
    }

    /// `M.key = value` for each variable M, where that's the only value the key is ever given (None:
    /// it isn't)
    pub fn fields(&self) -> HashMap<(Var, &[u8]), Option<ExprId>> {
        let mut out = HashMap::new();
        for (i, var) in self.variables.iter().enumerate() {
            if let Some(Expr::Table(fields)) = var.value.map(|v| &self.exprs[v].0) {
                for (key, value) in fields {
                    out.entry((i, &key[..])).and_modify(|v| *v = None).or_insert(Some(*value));
                }
            }
        }
        for &(target, value) in &self.assigned {
            if let Expr::Index(table, key) = &self.exprs[target].0
                && let Expr::Var(var) = self.exprs[*table].0
            {
                out.entry((var, &key[..])).and_modify(|v| *v = None).or_insert(Some(value));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_the_printer_writes() {
        let text = r#"local a: Player?, b: { [any]: any } = require(script.Parent.X), 0x1F
local f: (...any) -> ...any
f = 1
function a.go(x: number, ...)
	if x then return if x == 1 then 2 else `n {x + 1} {({ y = 2 }).y}` elseif b then a.b, a["c d"] = 1, {} else continue end
	repeat local q = 1; q += 2 until q > 3
	for i = 1, 2 do f(i)"s"{ k = function() return end, ["z"] = 1; 3 } end
	for k, v in b do (k or v):Go(...) end
	while not f do break end
end
function a:m() self.x = -#b ^ 2 end
--[==[ local no ]==]
return a"#;
        let s = read(text);
        assert!(s.whole, "stopped at {:?}", s.tokens.len());
        assert_eq!(s.functions.iter().map(|f| &f.name[..]).collect::<Vec<_>>(), ["a.go", "k", "a:m"]);
        assert!(matches!(s.exprs[s.returns.unwrap()].0, Expr::Var(0)));
        assert_eq!(s.around(6).unwrap().name, "k");
        assert_eq!(s.around(7).unwrap().name, "a.go");
    }

    #[test]
    fn functions_are_called_what_they_are_given_to() {
        let text = "M.a = function() end\nlocal b = function() end\nlocal t = {[\"c d\"] = function() end, f(function() end)}\nv1.x[\"y\"], z = function() end, function() end\nx = f(function() end)\ny = function() q = function() end end";
        let s = read(text);
        assert!(s.whole);
        assert_eq!(s.functions.iter().map(|f| &f.name[..]).collect::<Vec<_>>(), ["M.a", "b", "c d", "", "v1.x.y", "z", "", "y", "q"]);
    }

    #[test]
    fn nonsense_is_not_understood() {
        for text in ["local = 1", "a.b", "(((", "`{", "\"\\", "f(", "end", &"(".repeat(5000), &"do ".repeat(5000), "[==[", "é"] {
            assert!(!read(text).whole, "{}", &text[..text.len().min(9)]);
        }
    }

    #[test]
    fn literals() {
        assert_eq!(unquote(r#""a\n\65\x41\u{e9}\"\z  b""#), "a\nAAé\"b".as_bytes());
        assert_eq!(unquote("[==[\nhi]]]==]"), b"hi]]");
    }
}
