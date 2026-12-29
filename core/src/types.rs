// Type annotations on locals. The compiler notes what each local is, whether someone wrote it down
// or it worked it out from the value itself, so only what it couldn't have worked out (Types.cpp)
// was written: `local name: string = item.name`, but not `local n = 1`.

use crate::ast::{BinOp, Expr, Function, Stmt, UnOp};

pub const ANY: u8 = 15;
const BOOLEAN: u8 = 1;
const NUMBER: u8 = 2;
const STRING: u8 = 3;
const TABLE: u8 = 4;
const FUNCTION: u8 = 5;
// an object of the host's: its type was a name the compiler didn't know
const USERDATA: u8 = 7;
const VECTOR: u8 = 8;

// `name`, or for a table or a function the type any table or function has. Luau's compiler makes the
// same tag of it, which is all the bytecode says
pub fn loose_name(tag: u8, userdata: &[(u8, Vec<u8>)], roblox: bool) -> Option<String> {
    let optional = tag & 0x80 != 0;
    Some(match (tag & 0x7f, optional) {
        (TABLE, false) => "{ [any]: any }".to_string(),
        (TABLE, true) => "{ [any]: any }?".to_string(),
        (FUNCTION, false) => "(...any) -> ...any".to_string(),
        (FUNCTION, true) => "((...any) -> ...any)?".to_string(),
        _ => return name(tag, userdata, roblox),
    })
}

// What a type tag is in source, where an annotation can say just that: not `any`, nor tables and
// functions, whose shape is gone
pub fn name(tag: u8, userdata: &[(u8, Vec<u8>)], roblox: bool) -> Option<String> {
    let base = match tag & 0x7f {
        0 => "nil".to_string(),
        1 => "boolean".to_string(),
        2 => "number".to_string(),
        3 => "string".to_string(),
        6 => "thread".to_string(),
        8 => if roblox { "Vector3" } else { "vector" }.to_string(),
        9 => "buffer".to_string(),
        10 => "integer".to_string(),
        tag @ 64..=95 => {
            let name = &userdata.iter().find(|(index, _)| *index == tag - 63)?.1;
            let name = std::str::from_utf8(name).ok()?;
            name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_').then(|| name.to_string())?
        }
        _ => return None,
    };
    Some(if tag & 0x80 != 0 { format!("{base}?") } else { base })
}

// what a tag is in words, for a comment
pub fn words(tag: u8) -> Option<&'static str> {
    Some(match tag {
        0 => "nil",
        BOOLEAN => "a boolean",
        NUMBER => "a number",
        STRING => "a string",
        TABLE => "a table",
        FUNCTION => "a function",
        6 => "a thread",
        VECTOR => "a vector",
        9 => "a buffer",
        10 => "an integer",
        _ => return None,
    })
}

// The locals with a type of the host's
pub fn objects(function: &Function) -> impl Iterator<Item = u32> + '_ {
    function.types.iter().enumerate().filter(|(_, t)| *t & 0x7f == USERDATA).map(|(l, _)| l as u32)
}

enum Value {
    // what the compiler makes of it
    Is(u8),
    Unknown,
    // it could come from a type that's lost: a field of an annotated table, a function's result
    Maybe,
}

struct Types<'a> {
    function: &'a Function,
}

impl Types<'_> {
    fn local(&self, l: u32) -> u8 {
        self.function.types.get(l as usize).copied().unwrap_or(ANY)
    }

    fn of(&self, e: &Expr) -> Value {
        let known = |tag: u8| if tag == ANY { Value::Unknown } else { Value::Is(tag) };
        match e {
            Expr::Bool(_) => Value::Is(BOOLEAN),
            Expr::Number(_) => Value::Is(NUMBER),
            Expr::String(_) => Value::Is(STRING),
            Expr::Local(l) => known(self.local(*l)),
            Expr::Upvalue(u) => known(self.function.upvalue_types.get(*u as usize).copied().unwrap_or(ANY)),
            Expr::Unary(UnOp::Not, _) => Value::Is(BOOLEAN),
            Expr::Unary(UnOp::Len, _) => Value::Is(NUMBER),
            Expr::Unary(UnOp::Neg, a) => match self.of(a) {
                Value::Is(t @ (NUMBER | VECTOR)) => Value::Is(t),
                Value::Maybe => Value::Maybe,
                _ => Value::Unknown,
            },
            Expr::Binary(op, ..) if op.compares() => Value::Is(BOOLEAN),
            Expr::Binary(BinOp::Concat | BinOp::And | BinOp::Or, ..) => Value::Unknown,
            Expr::Binary(_, a, b) => match (self.of(a), self.of(b)) {
                (Value::Maybe, _) | (_, Value::Maybe) => Value::Maybe,
                (Value::Is(VECTOR), Value::Is(_)) | (Value::Is(_), Value::Is(VECTOR)) => Value::Is(VECTOR),
                (Value::Is(NUMBER), Value::Is(NUMBER)) => Value::Is(NUMBER),
                _ => Value::Unknown,
            },
            Expr::IfElse(_, a, b) => match (self.of(a), self.of(b)) {
                (Value::Maybe, _) | (_, Value::Maybe) => Value::Maybe,
                (Value::Is(a), Value::Is(b)) if a == b => Value::Is(a),
                _ => Value::Unknown,
            },
            Expr::Index(t, _) => {
                let mut root = &**t;
                while let Expr::Index(t, _) = root {
                    root = t;
                }
                match self.of(root) {
                    // (its fields' types were in the annotation)
                    Value::Is(tag) if tag & 0x7f == TABLE => Value::Maybe,
                    Value::Is(VECTOR) => Value::Is(NUMBER),
                    Value::Maybe => Value::Maybe,
                    // (`Vector3.zero`: the host can say what a library's members are)
                    _ if matches!(root, Expr::Global(_)) => Value::Maybe,
                    _ => Value::Unknown,
                }
            }
            // a template string
            Expr::MethodCall { object, method, .. } if matches!(**object, Expr::String(_)) && method == b"format" => Value::Is(STRING),
            Expr::Call { func, .. } => match &**func {
                // (one with a return type says what its results are)
                Expr::Local(_) | Expr::Upvalue(_) => Value::Maybe,
                Expr::Global(_) => Value::Maybe,
                Expr::Index(t, _) if matches!(**t, Expr::Global(_)) => Value::Maybe,
                _ => Value::Unknown,
            },
            _ => Value::Unknown,
        }
    }
}

// Leaves a type only on the locals whose declaration said it
pub fn settle(function: &mut Function) {
    if function.types.iter().all(|&t| t == ANY) {
        return;
    }
    let mut written = vec![ANY; function.types.len()];
    for &p in &function.params {
        written[p as usize] = function.types[p as usize];
    }
    walk(&function.body, &Types { function }, &mut written);
    function.types = written;
}

fn walk(body: &[Stmt], types: &Types, written: &mut [u8]) {
    for stmt in body {
        if let Stmt::Local { locals, values } = stmt {
            for (i, &l) in locals.iter().enumerate() {
                let own = types.local(l);
                let value = match values.get(i) {
                    // (nil says nothing: it's where a variable starts out)
                    None | Some(Expr::Nil) => Value::Unknown,
                    Some(v) => types.of(v),
                };
                let said = match value {
                    Value::Is(t) => t != own,
                    Value::Unknown => true,
                    Value::Maybe => false,
                };
                if said && let Some(slot) = written.get_mut(l as usize) {
                    *slot = own;
                }
            }
        }
        for nested in stmt.bodies() {
            walk(nested, types, written);
        }
    }
}
