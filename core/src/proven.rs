// The types of parameters nothing in the bytecode says a type of, from what the function does with
// them: only a number can be compared with 5, only a string has `:upper()`. For
// `Style::proven_types`. Signs of two types say nothing, and neither does asking for the type.

use crate::{
    about::Var,
    ast::{BinOp, Expr, Stmt, UnOp},
    map::{HashMap, HashSet},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Number,
    String,
    Boolean,
    Table,
    Function,
}

#[derive(Default)]
pub struct Signs {
    pub kinds: HashMap<Var, HashSet<Kind>>,
    // the ones that may be nil: they're asked, or there's something for when they are
    pub nil: HashSet<Var>,
    // given something of an unknown type, or asked what they are
    pub unclear: HashSet<Var>,
}

const NUMBER: Option<Kind> = Some(Kind::Number);
const STRING: Option<Kind> = Some(Kind::String);
const TABLE: Option<Kind> = Some(Kind::Table);
const FUNCTION: Option<Kind> = Some(Kind::Function);

// what a function of Luau's or Roblox's takes, by its name
fn takes(library: Option<&[u8]>, name: &[u8], i: usize) -> Option<Kind> {
    let text = |t: Option<&[u8]>| t.map(|t| std::str::from_utf8(t).unwrap_or_default().to_string());
    match (text(library).as_deref(), std::str::from_utf8(name).ok()?) {
        (Some("math" | "bit32"), _) => NUMBER,
        (Some("Vector3" | "Vector2" | "UDim" | "UDim2" | "Color3" | "vector"), "new" | "create" | "fromRGB" | "fromHSV" | "fromScale" | "fromOffset") => NUMBER.filter(|_| library != Some(b"UDim2") || name != b"new"),
        (Some("CFrame"), "Angles" | "fromEulerAnglesXYZ" | "fromEulerAnglesYXZ" | "fromOrientation") => NUMBER,
        (Some("task"), "wait") | (None, "wait") => NUMBER,
        (Some("task"), "delay") | (None, "delay") => [NUMBER, FUNCTION].get(i).copied().flatten(),
        (Some("string"), "rep") => [STRING, NUMBER, STRING].get(i).copied().flatten(),
        (Some("string"), "sub" | "byte") => if i == 0 { STRING } else { NUMBER },
        (Some("string"), "char") => NUMBER,
        (Some("string"), "format") => STRING.filter(|_| i == 0),
        (Some("string"), "find" | "match" | "gmatch" | "split") => STRING.filter(|_| i < 2),
        (Some("string"), "gsub") => STRING.filter(|_| i < 2),
        (Some("string"), "lower" | "upper" | "len" | "reverse") => STRING,
        (Some("table"), "insert" | "remove" | "concat" | "sort" | "find" | "unpack" | "clear" | "clone" | "freeze" | "isfrozen" | "move" | "maxn") => TABLE.filter(|_| i == 0),
        (None, "pairs" | "ipairs" | "next" | "setmetatable" | "unpack") => TABLE.filter(|_| i == 0),
        (None, "pcall" | "xpcall") => FUNCTION.filter(|_| i == 0),
        (Some("coroutine"), "create" | "wrap") => FUNCTION,
        (Some("Instance"), "new") => STRING.filter(|_| i == 0),
        _ => None,
    }
}

// what a method takes, for the ones only Roblox's objects have
fn method_takes(method: &[u8], i: usize) -> Option<Kind> {
    match std::str::from_utf8(method).ok()? {
        "FindFirstChild" | "WaitForChild" | "FindFirstChildOfClass" | "FindFirstChildWhichIsA" | "FindFirstAncestor" | "FindFirstAncestorOfClass" | "FindFirstAncestorWhichIsA" | "GetAttribute" | "SetAttribute"
        | "GetAttributeChangedSignal" | "GetPropertyChangedSignal" | "IsA" | "GetService" => STRING.filter(|_| i == 0),
        "TakeDamage" => NUMBER.filter(|_| i == 0),
        "Connect" | "Once" | "ConnectParallel" => FUNCTION.filter(|_| i == 0),
        _ => None,
    }
}

// (`find`, `match` and `format` are also what people call methods of their own)
const OF_STRINGS: [&[u8]; 6] = [b"lower", b"upper", b"gsub", b"gmatch", b"byte", b"split"];

fn literal(e: &Expr) -> Option<Kind> {
    match e {
        Expr::Number(_) => NUMBER,
        Expr::String(_) => STRING,
        Expr::Bool(_) => Some(Kind::Boolean),
        Expr::Table(_) => TABLE,
        Expr::Closure(_) => FUNCTION,
        _ => None,
    }
}

impl Signs {
    fn sign(&mut self, var: Option<Var>, kind: Option<Kind>) {
        if let (Some(var), Some(kind)) = (var, kind) {
            self.kinds.entry(var).or_default().insert(kind);
        }
    }

    fn maybe(&mut self, var: Option<Var>) {
        self.nil.extend(var);
    }

    /// The type a variable must have, and whether it can be nil
    pub fn of(&self, var: Var) -> Option<(Kind, bool)> {
        if self.unclear.contains(&var) {
            return None;
        }
        let kinds = self.kinds.get(&var)?;
        let kind = *kinds.iter().next().filter(|_| kinds.len() == 1)?;
        Some((kind, self.nil.contains(&var)))
    }

    // `if x then`, `not x`, and each side of an `and` in one
    pub fn condition(&mut self, e: &Expr, var: &dyn Fn(&Expr) -> Option<Var>) {
        match e {
            Expr::Unary(UnOp::Not, a) => self.condition(a, var),
            Expr::Binary(BinOp::And | BinOp::Or, a, b) => {
                self.condition(a, var);
                self.condition(b, var);
            }
            e => self.maybe(var(e)),
        }
    }

    pub fn stmt(&mut self, stmt: &Stmt, var: &dyn Fn(&Expr) -> Option<Var>) {
        match stmt {
            Stmt::If { cond, .. } | Stmt::While { cond, .. } | Stmt::Repeat { cond, .. } => self.condition(cond, var),
            Stmt::NumericFor { from, to, step, .. } => [from, to].into_iter().chain(step).for_each(|e| self.sign(var(e), NUMBER)),
            Stmt::Assign { targets, values } => {
                for (i, target) in targets.iter().enumerate() {
                    let Some(own) = var(target) else { continue };
                    match values.get(i) {
                        // (`x = x or 5`)
                        Some(Expr::Binary(BinOp::Or, a, _)) if var(a) == Some(own) => {}
                        Some(Expr::Binary(op, a, _)) if !op.compares() && !matches!(op, BinOp::And | BinOp::Or) && var(a) == Some(own) => {}
                        Some(v) if literal(v).is_some() => self.sign(Some(own), literal(v)),
                        _ => drop(self.unclear.insert(own)),
                    }
                }
            }
            _ => {}
        }
    }

    pub fn expr(&mut self, e: &Expr, var: &dyn Fn(&Expr) -> Option<Var>) {
        match e {
            Expr::Binary(op, a, b) => {
                for (x, y) in [(a, b), (b, a)] {
                    let Some(own) = var(x) else { continue };
                    let kind = match (op, literal(y)) {
                        // (a vector can be multiplied and divided too)
                        (BinOp::Add | BinOp::Sub | BinOp::Mod | BinOp::Pow | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge, Some(Kind::Number)) => NUMBER,
                        (BinOp::Eq | BinOp::Ne, kind @ Some(Kind::Number | Kind::String | Kind::Boolean)) => kind,
                        (BinOp::Eq | BinOp::Ne, _) if **y == Expr::Nil => {
                            self.nil.insert(own);
                            None
                        }
                        // (`x or 5`, not `5 or x`)
                        (BinOp::Or, kind) if std::ptr::eq(x, a) => {
                            self.nil.insert(own);
                            kind
                        }
                        (BinOp::And, _) if std::ptr::eq(x, a) => {
                            self.nil.insert(own);
                            None
                        }
                        _ => None,
                    };
                    self.sign(Some(own), kind);
                }
            }
            Expr::Unary(UnOp::Not, a) => self.maybe(var(a)),
            Expr::IfElse(cond, ..) => self.condition(cond, var),
            // (`object[property]` is how some set what an Instance has)
            Expr::Index(t, key) if matches!(**key, Expr::Number(_) | Expr::Unary(UnOp::Len, _)) => self.sign(var(t), TABLE),
            Expr::MethodCall { object, method, args, .. } => {
                if OF_STRINGS.contains(&&method[..]) {
                    self.sign(var(object), STRING);
                }
                args.iter().enumerate().for_each(|(i, a)| self.sign(var(a), method_takes(method, i)));
            }
            Expr::Call { func, args, .. } => {
                self.sign(var(func), FUNCTION);
                let (library, name) = match &**func {
                    Expr::Global(name) => (None, name),
                    Expr::Index(t, k) => match (&**t, &**k) {
                        (Expr::Global(t), Expr::String(k)) => (Some(&t[..]), k),
                        _ => return,
                    },
                    _ => return,
                };
                if library.is_none() && matches!(&name[..], b"type" | b"typeof") {
                    self.unclear.extend(args.first().and_then(var));
                }
                args.iter().enumerate().for_each(|(i, a)| self.sign(var(a), takes(library, name, i)));
            }
            _ => {}
        }
    }
}
