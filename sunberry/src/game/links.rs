// What scripts mean by `script.Parent.Shop`: which module a `require` loads, which remote gets
// fired, which function of a module is called. Only where the source leaves no doubt.

use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
};

use super::{
    Game, Id, Script,
    source::{Expr, ExprId},
};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Thing {
    Game,
    /// something in the game
    Node(Id),
    /// what a module returns
    Module(Id),
    /// a field of that, like a function of the module
    Member(Id, String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum How {
    Requires,
    Fires,
    Listens,
    Calls,
    Mentions,
}

#[derive(Clone, Debug)]
pub struct Use {
    /// the script it's in
    pub script: Id,
    pub thing: Thing,
    pub how: How,
    /// where in the script's text: line from 0, and the token
    pub line: usize,
    pub token: usize,
}

pub struct Links {
    pub uses: Vec<Use>,
    /// how many requires there are, and how many of them could be told
    pub requires: usize,
    pub found: usize,
}

struct Reader<'a> {
    game: &'a Game,
    scripts: &'a [Script],
    fields: Vec<HashMap<(usize, &'a [u8]), Option<ExprId>>>,
    // fields of modules that other scripts give a value, and ObjectValues any script does
    given: HashSet<(Id, Vec<u8>)>,
    known: RefCell<HashMap<(Id, ExprId), Option<Thing>>>,
    // (a module can be in terms of itself)
    asking: RefCell<HashSet<(Id, ExprId)>>,
    // how many times that, or how far one leads to another, was why there's no answer
    cut: Cell<usize>,
}

fn text(name: &[u8]) -> Option<&str> {
    std::str::from_utf8(name).ok()
}

impl<'a> Reader<'a> {
    fn script(&self, id: Id) -> Option<(usize, &'a Script)> {
        let code = self.game.nodes[id].code?;
        Some((code, &self.scripts[code]))
    }

    fn child(&self, of: &Thing, name: &str) -> Option<Thing> {
        match of {
            Thing::Game if name == "Workspace" || name == "workspace" => self.game.child(None, "Workspace").map(Thing::Node),
            Thing::Game => self.game.only_child(None, name).map(Thing::Node),
            Thing::Node(id) => {
                let node = &self.game.nodes[*id];
                // (what an Instance has itself comes before a child of that name)
                match name {
                    "Parent" | "parent" => Some(node.parent.map_or(Thing::Game, Thing::Node)).filter(|_| !node.outside),
                    "Name" | "ClassName" => None,
                    "Value" if node.class.ends_with("Value") => self.game.points.get(id).filter(|_| !self.given.contains(&(*id, b"Value".into()))).map(|&n| Thing::Node(n)),
                    "Character" if node.class == "Player" => self.game.only_child(self.game.child(None, "Workspace"), "LocalPlayer").map(Thing::Node),
                    _ => self.game.only_child(Some(*id), name).map(Thing::Node),
                }
            }
            Thing::Module(id) => Some(self.member(*id, name).unwrap_or_else(|| Thing::Member(*id, name.into()))),
            Thing::Member(..) => None,
        }
    }

    // what a module keeps under a name, when that's something in the game or of another module
    fn member(&self, module: Id, name: &str) -> Option<Thing> {
        if self.given.contains(&(module, name.as_bytes().into())) {
            return None;
        }
        let (code, script) = self.script(module)?;
        let returned = script.source.returns?;
        let value = self.field(code, returned, name.as_bytes())?;
        self.what(module, value)
    }

    fn field(&self, code: usize, table: ExprId, name: &[u8]) -> Option<ExprId> {
        let source = &self.scripts[code].source;
        match &source.exprs[table].0 {
            Expr::Table(fields) => fields.iter().find(|f| f.0 == name).map(|f| f.1),
            Expr::Var(var) => self.fields[code].get(&(*var, name)).copied().flatten().filter(|_| !source.variables[*var].changes && source.variables[*var].value.is_some_and(|v| self.is_table(code, v))),
            _ => None,
        }
    }

    // a table that has what it's given: `{}`, also with a metatable (one that does something else
    // with it says so)
    fn is_table(&self, code: usize, value: ExprId) -> bool {
        let source = &self.scripts[code].source;
        match &source.exprs[value].0 {
            Expr::Table(_) => true,
            Expr::Call(function, args) => {
                matches!(&source.exprs[*function].0, Expr::Global(name) if name == "setmetatable")
                    && args.first().is_some_and(|&t| matches!(source.exprs[t].0, Expr::Table(_)))
                    && !self.scripts[code].text.contains("__newindex")
            }
            _ => false,
        }
    }

    fn what(&self, script: Id, expr: ExprId) -> Option<Thing> {
        let key = (script, expr);
        if let Some(known) = self.known.borrow().get(&key) {
            return known.clone();
        }
        if self.asking.borrow().len() > 200 || !self.asking.borrow_mut().insert(key) {
            self.cut.set(self.cut.get() + 1);
            return None;
        }
        let thing = self.find(script, expr);
        self.asking.borrow_mut().remove(&key);
        // (what's found while in the middle of something can be cut short by it)
        if thing.is_some() || self.asking.borrow().is_empty() {
            self.known.borrow_mut().insert(key, thing.clone());
        }
        thing
    }

    fn find(&self, script: Id, expr: ExprId) -> Option<Thing> {
        let source = &self.script(script)?.1.source;
        let string = |e: Option<&ExprId>| match e.map(|&e| &source.exprs[e].0) {
            Some(Expr::Text(name)) => text(name),
            _ => None,
        };
        match &source.exprs[expr].0 {
            Expr::Global(name) => match &name[..] {
                "script" => Some(Thing::Node(script)),
                "game" | "Game" => Some(Thing::Game),
                "workspace" | "Workspace" => self.child(&Thing::Game, "Workspace"),
                _ => None,
            },
            // (the table a module returns, in the module itself)
            Expr::Var(var) if self.game.nodes[script].class == "ModuleScript" && self.returns(script) == Some(*var) => Some(Thing::Module(script)),
            Expr::Var(var) => {
                let var = &source.variables[*var];
                self.what(script, var.value.filter(|_| !var.changes)?)
            }
            Expr::Index(of, name) => match self.what(script, *of) {
                Some(of) => self.child(&of, text(name)?),
                None => self.what(script, self.field(self.script(script)?.0, *of, name)?),
            },
            Expr::Method(of, method, args) => {
                let of = self.what(script, *of)?;
                let name = string(args.first());
                match (&method[..], &of) {
                    ("GetService" | "FindService" | "service", Thing::Game) => self.game.only_child(None, name?).map(Thing::Node),
                    // (a child, never a property)
                    ("WaitForChild" | "FindFirstChild" | "findFirstChild", Thing::Game) => self.game.only_child(None, name?).map(Thing::Node),
                    ("WaitForChild" | "FindFirstChild" | "findFirstChild", Thing::Node(id)) => {
                        let name = name?;
                        if method == "WaitForChild" || args.len() < 2 {
                            return self.game.only_child(Some(*id), name).map(Thing::Node);
                        }
                        // (in everything below: only when it says so)
                        matches!(source.exprs[args[1]].0, Expr::True).then(|| self.below(*id, name)).flatten().map(Thing::Node)
                    }
                    ("FindFirstChildOfClass" | "FindFirstChildWhichIsA", Thing::Node(id)) => {
                        let name = name.filter(|n| method == "FindFirstChildOfClass" || ALONE.contains(n))?;
                        let mut found = self.game.nodes[*id].children.iter().copied().filter(|&c| self.game.nodes[c].class == name);
                        found.next().filter(|_| found.next().is_none()).map(Thing::Node)
                    }
                    ("FindFirstAncestor" | "FindFirstAncestorOfClass" | "FindFirstAncestorWhichIsA", Thing::Node(id)) => {
                        let name = name.filter(|n| method != "FindFirstAncestorWhichIsA" || ALONE.contains(n))?;
                        let above = self.game.way(*id);
                        let is = |&&i: &&Id| if method == "FindFirstAncestor" { self.game.nodes[i].name == name } else { self.game.nodes[i].class == name };
                        above[..above.len() - 1].iter().rev().find(is).map(|&i| Thing::Node(i))
                    }
                    _ => None,
                }
            }
            Expr::Call(function, args) => {
                let Expr::Global(name) = &source.exprs[*function].0 else { return None };
                match (&name[..], self.what(script, *args.first()?)?) {
                    ("require", Thing::Node(id)) if self.game.nodes[id].class == "ModuleScript" => self.returned(id),
                    _ => None,
                }
            }
            // (`a:FindFirstChild("X") or a:WaitForChild("X")`)
            Expr::Or(a, b) => {
                if let Some(a) = self.what(script, *a) {
                    return Some(a);
                }
                // (what it could have been instead isn't known, unless it's the same thing looked
                // for in another way)
                self.what(script, *b).filter(|b| self.looks_for(script, *a, b))
            }
            Expr::And(a, b) => self.what(script, *a).and_then(|_| self.what(script, *b)),
            Expr::Either(a, b) => self.what(script, *a).filter(|a| self.what(script, *b).as_ref() == Some(a)),
            _ => None,
        }
    }

    // the variable a module returns, when that's a table it made itself
    fn returns(&self, module: Id) -> Option<usize> {
        let source = &self.script(module)?.1.source;
        let Expr::Var(var) = source.exprs[source.returns?].0 else { return None };
        let value = source.variables[var].value?;
        (!source.variables[var].changes && matches!(source.exprs[value].0, Expr::Table(_))).then_some(var)
    }

    // whether something that wasn't found is asked for by the name of `other`, or is nothing that
    // could be anything
    fn looks_for(&self, script: Id, expr: ExprId, other: &Thing) -> bool {
        let Some((_, s)) = self.script(script) else { return false };
        let Thing::Node(other) = other else { return false };
        match &s.source.exprs[expr].0 {
            Expr::Method(_, method, args) if method.starts_with("FindFirstChild") || method == "WaitForChild" => {
                args.first().is_some_and(|&a| matches!(&s.source.exprs[a].0, Expr::Text(name) if *name == self.game.nodes[*other].name.as_bytes()))
            }
            Expr::Index(_, name) => *name == self.game.nodes[*other].name.as_bytes(),
            _ => false,
        }
    }

    // (a module can hand on what another returns)
    fn returned(&self, module: Id) -> Option<Thing> {
        let before = self.cut.get();
        let source = self.script(module).map(|(_, s)| &s.source);
        let value = source.and_then(|s| s.returns);
        if let Some(on) = value.and_then(|v| self.what(module, v)) {
            return Some(on);
        }
        // (text has methods of its own, and a number nothing at all)
        let table = value.is_none_or(|v| !matches!(source.unwrap().exprs[v].0, Expr::Text(_) | Expr::True | Expr::Other));
        (table && self.cut.get() == before).then_some(Thing::Module(module))
    }

    // (the only one of its name)
    fn below(&self, id: Id, name: &str) -> Option<Id> {
        let mut left = self.game.nodes[id].children.clone();
        let mut found = None;
        while let Some(at) = left.pop() {
            if self.game.nodes[at].name == name && found.replace(at).is_some() {
                return None;
            }
            left.extend(&self.game.nodes[at].children);
        }
        found
    }

    // what scripts write where others read it
    fn given(&self, shown: &[Id]) -> HashSet<(Id, Vec<u8>)> {
        let mut out = HashSet::new();
        for &id in shown {
            let Some((_, script)) = self.script(id) else { continue };
            for &(target, _) in &script.source.assigned {
                let Expr::Index(of, name) = &script.source.exprs[target].0 else { continue };
                match self.what(id, *of) {
                    Some(Thing::Module(module)) if module != id => drop(out.insert((module, name.clone()))),
                    Some(Thing::Node(node)) if name == b"Value" => drop(out.insert((node, name.clone()))),
                    _ => {}
                }
            }
        }
        out
    }
}

// classes nothing else is one of
const ALONE: [&str; 9] = ["LocalScript", "ModuleScript", "RemoteEvent", "UnreliableRemoteEvent", "RemoteFunction", "BindableEvent", "BindableFunction", "Folder", "ObjectValue"];
const FIRES: [&str; 8] = ["FireServer", "InvokeServer", "Fire", "Invoke", "FireClient", "FireAllClients", "InvokeClient", "fireServer"];
const LISTENS: [&str; 6] = ["OnClientEvent", "OnClientInvoke", "OnServerEvent", "OnServerInvoke", "Event", "OnInvoke"];

/// `shown`: the scripts to look into (see `Game::scripts`)
pub fn links(game: &Game, scripts: &[Script], shown: &[Id]) -> Links {
    let fields = scripts.iter().map(|s| s.source.fields()).collect();
    let mut reader = Reader { game, scripts, fields, given: HashSet::new(), known: RefCell::default(), asking: RefCell::default(), cut: Cell::new(0) };
    reader.given = reader.given(shown);
    reader.known.take();
    let mut out = Links { uses: Vec::new(), requires: 0, found: 0 };
    for &id in shown {
        let Some((_, script)) = reader.script(id) else { continue };
        let source = &script.source;
        // what each expression is for, when that says more than that it's there
        let mut how = HashMap::<ExprId, (How, usize)>::new();
        let mut inside = HashSet::new();
        for (e, (expr, token)) in source.exprs.iter().enumerate() {
            match expr {
                Expr::Method(of, method, _) => {
                    let kind = if FIRES.contains(&&method[..]) { How::Fires } else { How::Mentions };
                    how.insert(*of, (kind, *token));
                    // (`Shop:Buy()` is about the module's Buy)
                    if let Some(module @ Thing::Module(_)) = reader.what(id, *of) {
                        inside.insert(*of);
                        let thing = reader.child(&module, method).unwrap_or(module);
                        out.uses.push(Use { script: id, thing, how: How::Calls, line: source.line_of(*token), token: *token });
                    }
                }
                Expr::Index(of, name) => {
                    inside.insert(*of);
                    if LISTENS.iter().any(|l| l.as_bytes() == name) && matches!(reader.what(id, *of), Some(Thing::Node(n)) if game.nodes[n].is_remote() || game.nodes[n].is_bindable()) {
                        how.insert(*of, (How::Listens, *token));
                        inside.remove(of);
                    }
                }
                Expr::Call(function, args) => {
                    let requires = matches!(&source.exprs[*function].0, Expr::Global(name) if name == "require");
                    if requires {
                        out.requires += 1;
                        if let Some(&arg) = args.first() {
                            inside.insert(arg);
                            if let Some(Thing::Node(module)) = reader.what(id, arg).filter(|t| matches!(t, Thing::Node(n) if game.nodes[*n].class == "ModuleScript")) {
                                out.found += 1;
                                out.uses.push(Use { script: id, thing: Thing::Node(module), how: How::Requires, line: source.line_of(*token), token: source.exprs[arg].1 });
                            }
                        }
                    } else {
                        // (`remote.FireServer(remote)`)
                        if let Expr::Index(of, name) = &source.exprs[*function].0
                            && text(name).is_some_and(|n| FIRES.contains(&n))
                        {
                            how.insert(*of, (How::Fires, source.exprs[*function].1));
                        }
                        how.insert(*function, (How::Calls, source.exprs[*function].1));
                    }
                    inside.insert(e);
                }
                _ => {}
            }
        }
        for (e, &(ref expr, token)) in source.exprs.iter().enumerate() {
            let named = matches!(expr, Expr::Var(_) | Expr::Index(..) | Expr::Method(..));
            if !named && !how.contains_key(&e) || inside.contains(&e) && !how.contains_key(&e) {
                continue;
            }
            let (kind, _) = how.get(&e).copied().unwrap_or((How::Mentions, token));
            let thing = match reader.what(id, e) {
                Some(Thing::Node(n)) if game.nodes[n].is_remote() || game.nodes[n].is_bindable() || game.nodes[n].is_script() => Thing::Node(n),
                Some(member @ Thing::Member(..)) => member,
                _ => continue,
            };
            // (a remote has no functions of its own to call)
            let kind = if kind == How::Calls && matches!(thing, Thing::Node(_)) { How::Mentions } else { kind };
            out.uses.push(Use { script: id, thing, how: kind, line: source.line_of(token), token });
        }
    }
    out.uses.sort_by_key(|u| (u.script, u.line, u.token, u.how));
    out.uses.dedup_by(|a, b| a.script == b.script && a.token == b.token && a.thing == b.thing);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{commands::Outcome, game::tests::made};

    // which remotes `main` fires, with `shop` in a module beside them
    fn fired(shop: &str, main: &str) -> Vec<String> {
        let tree = [
            (0, "ReplicatedStorage", "ReplicatedStorage", 0),
            (1, "RemoteEvent", "A", 0),
            (1, "RemoteEvent", "B", 0),
            (1, "ModuleScript", "Shop", 1),
            (1, "LocalScript", "Main", 2),
            (5, "Folder", "Parent", 0),
            (6, "RemoteEvent", "A", 0),
            (5, "Folder", "Deep", 0),
            (8, "RemoteEvent", "C", 0),
            (5, "RemoteEvent", "Two", 0),
            (5, "RemoteEvent", "Two", 0),
        ];
        let game = Game::read(&made(&tree, &[b"1", b"2"])).unwrap();
        let start = "local RS = game.ReplicatedStorage\nlocal A, B = RS.A, RS.B\n";
        let scripts = [shop, main].map(|s| Script::new(format!("{start}{s}"), Outcome::Exact));
        assert!(scripts.iter().all(|s| s.source.whole));
        let links = links(&game, &scripts, &[3, 4]);
        links.uses.iter().filter(|u| u.script == 4 && u.how == How::Fires).map(|u| match &u.thing {
            Thing::Node(id) => game.path(*id).replace("ReplicatedStorage/", ""),
            Thing::Member(id, name) => format!("{}.{name}", game.nodes[*id].name),
            _ => unreachable!(),
        }).collect()
    }

    #[test]
    fn says_only_what_is_certain() {
        let main = |s: &str| fired("return {}", s);
        assert_eq!(main("A:FireServer()"), ["A"]);
        assert_eq!(main("A.FireServer(A, 1)"), ["A"]);
        assert_eq!(main("local _;(A or A):FireServer()"), ["A"]);
        assert_eq!(main("local t = { x = A }\nt.x:FireServer()"), ["A"]);
        // given two values, one of them later, elsewhere or maybe never
        assert!(main("local t = { x = B }\nt.x:FireServer()\nt.x = A").is_empty());
        assert!(main("local t = {}\nt.x = A\nlocal function f()\n\tt = { x = B }\nend\nf()\nt.x:FireServer()").is_empty());
        assert!(main("local t = setmetatable({}, { __newindex = f, __index = { x = B } })\nt.x = A\nt.x:FireServer()").is_empty());
        // one of two
        assert_eq!(main("local r = A and B\nr:FireServer()"), ["B"]);
        assert!(main("local r = A and get()\nr:FireServer()").is_empty());
        assert!(main("local r = get() or A\nr:FireServer()").is_empty());
        assert_eq!(main("local r = A or get() and B\nr:FireServer()"), ["A"]);
        assert!(main("local r = if x then A else get()\nr:FireServer()").is_empty());
        assert_eq!(main("local r = RS:FindFirstChild(\"A\") or RS:WaitForChild(\"A\")\nr:FireServer()"), ["A"]);
        // the property, not the child
        assert_eq!(main("script.Parent.A:FireServer()"), ["A"]);
        assert_eq!(main("script:WaitForChild(\"Parent\").A:FireServer()"), ["Main/Parent/A"]);
        assert!(main("script:FindFirstChild(\"C\", false):FireServer()").is_empty());
        assert_eq!(main("script:FindFirstChild(\"C\", true):FireServer()"), ["Main/Deep/C"]);
        assert!(main("script.Two:FireServer()").is_empty());
        // modules
        let shop = |shop: &str| fired(shop, "local Shop = require(RS.Shop)\nShop.event:FireServer()");
        assert_eq!(shop("return { event = A }"), ["A"]);
        assert_eq!(shop("local Shop = {}\nShop.event = A\nreturn Shop"), ["A"]);
        assert_eq!(shop("local Shop = { event = A }\nif x then\n\tShop.event = B\nend\nreturn Shop"), ["Shop.event"]);
        assert_eq!(shop("if x then\n\treturn { event = A }\nend\nreturn { event = B }"), ["Shop.event"]);
        assert!(shop("return \"text\"").is_empty() && shop("return 5").is_empty());
        assert_eq!(fired("return { event = A }", "local Shop = require(RS.Shop)\nShop.event = B\nShop.event:FireServer()"), ["Shop.event"]);
    }

    #[test]
    fn follows_paths() {
        let tree = [
            (0, "ReplicatedStorage", "ReplicatedStorage", 0),
            (1, "Folder", "Remotes", 0),
            (2, "RemoteEvent", "Buy", 0),
            (1, "ModuleScript", "Shop", 1),
            (4, "ModuleScript", "Prices", 2),
            (0, "StarterGui", "StarterGui", 0),
            (6, "LocalScript", "Main", 3),
        ];
        let sources = [
            "local Shop = {}\nShop.event = script.Parent.Remotes:WaitForChild(\"Buy\")\nfunction Shop.Buy(item)\n\tShop.event:FireServer(item)\nend\nShop.Prices = require(script.Prices)\nreturn Shop",
            "return { apple = 1 }",
            "local Shop = require(game:GetService(\"ReplicatedStorage\"):WaitForChild(\"Shop\"))\nShop.Buy(1)\nShop.event.OnClientEvent:Connect(print)\nlocal x = Shop.Prices.apple\nlocal s = script\ns = 1\nrequire(s.Nope)\n",
        ];
        let game = Game::read(&made(&tree, &[b"1", b"2", b"3"])).unwrap();
        let scripts = sources.map(|s| Script::new(s.into(), Outcome::Exact));
        assert!(scripts.iter().all(|s| s.source.whole));
        let links = links(&game, &scripts, &[3, 4, 6]);
        assert_eq!((links.requires, links.found), (3, 2));
        let has = |script: Id, line: usize, how: How, thing: Thing| {
            assert!(links.uses.iter().any(|u| (u.script, u.line, u.how, &u.thing) == (script, line, how, &thing)), "{line} {thing:?} in {:#?}", links.uses);
        };
        has(3, 3, How::Fires, Thing::Node(2));
        has(3, 5, How::Requires, Thing::Node(4));
        has(6, 0, How::Requires, Thing::Node(3));
        has(6, 1, How::Calls, Thing::Member(3, "Buy".into()));
        has(6, 2, How::Listens, Thing::Node(2));
        has(6, 3, How::Mentions, Thing::Member(4, "apple".into()));
    }
}
