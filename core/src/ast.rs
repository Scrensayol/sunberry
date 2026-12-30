// The output tree. Locals are numbered per function; upvalues are slots resolved through
// the capture list of the closure expression that creates the function, so each function
// can be lifted on its own and names are only decided when printing.

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Nil,
    Bool(bool),
    Number(f64),
    String(Vec<u8>),
    Vector([f64; 4]),
    // `multret` when every value is used; otherwise a single value, which needs parentheses
    // wherever the position would expand it (last argument, last field, return list)
    VarArg { multret: bool },
    Local(u32),
    Upvalue(u8),
    Global(Vec<u8>),
    Index(Box<Expr>, Box<Expr>),
    // a string key read at run time off a global path short enough that `a.b.c` would compile
    // to an import, which is looked up once when the script loads: printed `a.b["c"]` so it
    // stays a read at run time. Only ever an Index's key
    RuntimeKey(Vec<u8>),
    Call { func: Box<Expr>, args: Vec<Expr>, multret: bool, at: At },
    MethodCall { object: Box<Expr>, method: Vec<u8>, args: Vec<Expr>, multret: bool, at: At },
    Binary(BinOp, Box<Expr>, Box<Expr>),
    Unary(UnOp, Box<Expr>),
    Table(Vec<Field>),
    Closure(Box<Closure>),
    IfElse(Box<Expr>, Box<Expr>, Box<Expr>),
    // while lifting a value region: the value a test just looked at, where `x and y` or
    // `x or y` keeps it; never left in a finished tree
    Tested(u64),
}

impl Expr {
    pub fn expands(&self) -> bool {
        matches!(
            self,
            Expr::VarArg { multret: true } | Expr::Call { multret: true, .. } | Expr::MethodCall { multret: true, .. }
        )
    }

    pub fn single(self) -> Expr {
        match self {
            Expr::VarArg { .. } => Expr::VarArg { multret: false },
            Expr::Call { func, args, at, .. } => Expr::Call { func, args, multret: false, at },
            Expr::MethodCall { object, method, args, at, .. } => Expr::MethodCall { object, method, args, multret: false, at },
            other => other,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    IDiv,
    Mod,
    Pow,
    Concat,
    And,
    Or,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl BinOp {
    pub fn compares(self) -> bool {
        matches!(self, BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge)
    }
}

impl Expr {
    // always true or false, so `if e then true else false` is `e` itself
    pub fn is_boolean(&self) -> bool {
        match self {
            Expr::Bool(_) | Expr::Unary(UnOp::Not, _) => true,
            Expr::Binary(op, a, b) => op.compares() || (matches!(op, BinOp::And | BinOp::Or) && a.is_boolean() && b.is_boolean()),
            _ => false,
        }
    }

    pub fn contains_tested(&self, id: u64) -> bool {
        match self {
            Expr::Tested(t) => *t == id,
            Expr::Index(a, b) | Expr::Binary(_, a, b) => a.contains_tested(id) || b.contains_tested(id),
            Expr::Unary(_, a) => a.contains_tested(id),
            Expr::IfElse(a, b, c) => a.contains_tested(id) || b.contains_tested(id) || c.contains_tested(id),
            Expr::Call { func, args, .. } => func.contains_tested(id) || args.iter().any(|a| a.contains_tested(id)),
            Expr::MethodCall { object, args, .. } => object.contains_tested(id) || args.iter().any(|a| a.contains_tested(id)),
            Expr::Table(fields) => fields.iter().any(|f| match f {
                Field::Positional(v) => v.contains_tested(id),
                Field::Keyed(k, v) => k.contains_tested(id) || v.contains_tested(id),
            }),
            _ => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnOp {
    Not,
    Neg,
    Len,
    // does nothing: `x = x + 1` as the source had it, not `x += 1`. Only ever what is assigned
    Plain,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Field {
    Positional(Expr),
    Keyed(Expr, Expr),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Closure {
    pub proto: usize,
    pub captures: Vec<Capture>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Capture {
    Local(u32),
    Upvalue(u8),
}

// What follows an `if` whose then branch leaves: `if a then return x elseif b` compiles to the
// same code as two `if`s, but line info tells them apart (see shape.rs)
#[derive(Clone, Copy, Debug, Default)]
pub enum After {
    #[default]
    Unknown,
    // the rest of the block was its `else`: the `return` is only the jump over it
    Else,
    // the `if` right after it was an `elseif`
    Elseif,
    // that, and the values it returns are ones the function ends in returning
    SharedElseif,
    // no line info to tell
    Guess,
}

// (it says how to write the statement, not what it does)
impl PartialEq for After {
    fn eq(&self, _: &After) -> bool {
        true
    }
}

// The line something was on in the source, 0 when that isn't known. Only for the comments of
// `Style::line_comments`: what's the same on another line is the same
#[derive(Clone, Copy, Debug, Default)]
pub struct At(pub u32);

impl PartialEq for At {
    fn eq(&self, _: &At) -> bool {
        true
    }
}

// The values of a statement, and the line it was on
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Values {
    list: Vec<Expr>,
    pub at: At,
}

impl From<Vec<Expr>> for Values {
    fn from(list: Vec<Expr>) -> Values {
        Values { list, at: At(0) }
    }
}

impl FromIterator<Expr> for Values {
    fn from_iter<T: IntoIterator<Item = Expr>>(values: T) -> Values {
        values.into_iter().collect::<Vec<_>>().into()
    }
}

impl std::ops::Deref for Values {
    type Target = Vec<Expr>;
    fn deref(&self) -> &Vec<Expr> {
        &self.list
    }
}

impl std::ops::DerefMut for Values {
    fn deref_mut(&mut self) -> &mut Vec<Expr> {
        &mut self.list
    }
}

impl IntoIterator for Values {
    type Item = Expr;
    type IntoIter = std::vec::IntoIter<Expr>;
    fn into_iter(self) -> Self::IntoIter {
        self.list.into_iter()
    }
}

impl<'a> IntoIterator for &'a Values {
    type Item = &'a Expr;
    type IntoIter = std::slice::Iter<'a, Expr>;
    fn into_iter(self) -> Self::IntoIter {
        self.list.iter()
    }
}

impl<'a> IntoIterator for &'a mut Values {
    type Item = &'a mut Expr;
    type IntoIter = std::slice::IterMut<'a, Expr>;
    fn into_iter(self) -> Self::IntoIter {
        self.list.iter_mut()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Stmt {
    Local { locals: Vec<u32>, values: Values },
    // `local function f` — the closure captures `local` itself
    LocalFunction { local: u32, closure: Closure },
    Assign { targets: Vec<Expr>, values: Values },
    Call(Expr),
    Return(Values),
    If { cond: Expr, then_body: Vec<Stmt>, else_body: Vec<Stmt>, after: After, at: At },
    While { cond: Expr, body: Vec<Stmt>, at: At },
    Repeat { body: Vec<Stmt>, cond: Expr },
    NumericFor { var: u32, from: Expr, to: Expr, step: Option<Expr>, body: Vec<Stmt>, at: At },
    GenericFor { vars: Vec<u32>, values: Values, body: Vec<Stmt> },
    Break,
    Continue,
    Do(Vec<Stmt>),
    // `class Name ... end`: what it extends (if anything), then its methods in order
    Class { local: u32, shape: Box<ClassShape>, values: Values },
}

impl Stmt {
    // the statement lists nested directly in this one
    #[inline(always)]
    pub fn bodies(&self) -> Bodies<'_> {
        let (first, second) = match self {
            Stmt::If { then_body, else_body, .. } => (Some(then_body), Some(else_body)),
            Stmt::While { body, .. } | Stmt::Repeat { body, .. } | Stmt::NumericFor { body, .. } | Stmt::GenericFor { body, .. } | Stmt::Do(body) => (Some(body), None),
            _ => (None, None),
        };
        Bodies { first, second }
    }

    #[inline(always)]
    pub fn bodies_mut(&mut self) -> BodiesMut<'_> {
        let (first, second) = match self {
            Stmt::If { then_body, else_body, .. } => (Some(then_body), Some(else_body)),
            Stmt::While { body, .. } | Stmt::Repeat { body, .. } | Stmt::NumericFor { body, .. } | Stmt::GenericFor { body, .. } | Stmt::Do(body) => (Some(body), None),
            _ => (None, None),
        };
        BodiesMut { first, second }
    }

    // control never continues past it
    #[inline(always)]
    pub fn terminates(&self) -> bool {
        matches!(self, Stmt::Return(_) | Stmt::Break | Stmt::Continue)
    }
}

#[derive(Clone, Copy)]
pub struct Bodies<'a> {
    first: Option<&'a Vec<Stmt>>,
    second: Option<&'a Vec<Stmt>>,
}

impl<'a> Bodies<'a> {
    pub fn iter(self) -> Self {
        self
    }

    pub fn is_empty(&self) -> bool {
        self.first.is_none() && self.second.is_none()
    }
}

impl<'a> Iterator for Bodies<'a> {
    type Item = &'a Vec<Stmt>;
    fn next(&mut self) -> Option<&'a Vec<Stmt>> {
        self.first.take().or_else(|| self.second.take())
    }
}

pub struct BodiesMut<'a> {
    first: Option<&'a mut Vec<Stmt>>,
    second: Option<&'a mut Vec<Stmt>>,
}

impl<'a> Iterator for BodiesMut<'a> {
    type Item = &'a mut Vec<Stmt>;
    fn next(&mut self) -> Option<&'a mut Vec<Stmt>> {
        self.first.take().or_else(|| self.second.take())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ClassShape {
    pub name: Vec<u8>,
    pub place: Place,
    pub open: bool,
    pub extends: bool,
    pub fields: Vec<Member>,
    // one for each function in the statement's values
    pub methods: Vec<Member>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Member {
    pub name: Vec<u8>,
    pub private: bool,
}

// where a class goes
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    // `local class Name`
    New,
    // `class Name` where Name is a local from before
    Assigned,
    // `class Name` where it isn't
    Global,
}

#[derive(Clone, Debug)]
pub struct Function {
    pub params: Vec<u32>,
    pub is_vararg: bool,
    pub body: Vec<Stmt>,
    // debug names (debug level 2), indexed by local
    pub names: Vec<Option<Vec<u8>>>,
    // what the compiler's type info says each local is, as a tag (see types.rs), and each upvalue
    pub types: Vec<u8>,
    pub upvalue_types: Vec<u8>,
    // the register each local lived in and what put its value there (empty when that says nothing
    // about the source)
    pub regs: Vec<(u8, Put)>,
    // locals declared in one statement with the one before them: `local a, b = x, y`
    pub beside: Vec<u32>,
    // locals every closure that has them took the value of. The compiler does that only for
    // variables nothing is ever assigned to
    pub by_value: Vec<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Put {
    // a call, right where its function was
    Called,
    // a copy of another register
    Copied,
    Computed,
}
