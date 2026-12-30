// What scripts mean by `script.Parent.Shop`: which module a `require` loads, which remote gets
// fired, which function of a module is called. Only where the source leaves no doubt.

use std::{
    cell::RefCell,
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
    fields: Vec<HashMap<(usize, &'a [u8]), ExprId>>,
    known: RefCell<HashMap<(Id, ExprId), Option<Thing>>>,
    // (a module can be in terms of itself)
    asking: RefCell<HashSet<(Id, ExprId)>>,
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
            Thing::Game => self.game.child(None, name).map(Thing::Node),
            Thing::Node(id) => {
                if let Some(child) = self.game.child(Some(*id), name) {
                    return Some(Thing::Node(child));
                }
                let node = &self.game.nodes[*id];
                match name {
                    "Parent" | "parent" => Some(node.parent.map_or(Thing::Game, Thing::Node)).filter(|_| !node.outside),
                    "Value" => self.game.points.get(id).map(|&n| Thing::Node(n)),
                    "Character" if node.class == "Player" => self.game.child(self.game.child(None, "Workspace"), "LocalPlayer").map(Thing::Node),
                    _ => None,
                }
            }
            Thing::Module(id) => Some(self.member(*id, name).unwrap_or_else(|| Thing::Member(*id, name.into()))),
            Thing::Member(..) => None,
        }
    }

    // what a module keeps under a name, when that's something in the game or of another module
    fn member(&self, module: Id, name: &str) -> Option<Thing> {
        let (code, script) = self.script(module)?;
        let returned = script.source.returns?;
        let value = self.field(code, returned, name.as_bytes())?;
        self.what(module, value)
    }

    fn field(&self, code: usize, table: ExprId, name: &[u8]) -> Option<ExprId> {
        let source = &self.scripts[code].source;
        match &source.exprs[table].0 {
            Expr::Table(fields) => fields.iter().find(|f| f.0 == name).map(|f| f.1),
            Expr::Var(var) => self.fields[code].get(&(*var, name)).copied().or_else(|| {
                let v = &source.variables[*var];
                // (straight from the table: following names could go round)
                v.value.filter(|&value| !v.changes && matches!(source.exprs[value].0, Expr::Table(_))).and_then(|value| self.field(code, value, name))
            }),
            _ => None,
        }
    }

    fn what(&self, script: Id, expr: ExprId) -> Option<Thing> {
        let key = (script, expr);
        if let Some(known) = self.known.borrow().get(&key) {
            return known.clone();
        }
        if self.asking.borrow().len() > 200 || !self.asking.borrow_mut().insert(key) {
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
                    ("GetService" | "FindService" | "service", Thing::Game) => self.game.child(None, name?).map(Thing::Node),
                    // (a child, never a property)
                    ("WaitForChild" | "FindFirstChild" | "findFirstChild", Thing::Game) => self.game.child(None, name?).map(Thing::Node),
                    ("WaitForChild" | "FindFirstChild" | "findFirstChild", Thing::Node(id)) => {
                        let name = name?;
                        let deep = (method != "WaitForChild" && args.len() > 1).then(|| self.below(*id, name)).flatten();
                        self.game.child(Some(*id), name).or(deep).map(Thing::Node)
                    }
                    ("FindFirstChildOfClass" | "FindFirstChildWhichIsA", Thing::Node(id)) => {
                        let name = name?;
                        self.game.nodes[*id].children.iter().copied().find(|&c| self.game.nodes[c].class == name).map(Thing::Node)
                    }
                    ("FindFirstAncestor" | "FindFirstAncestorOfClass" | "FindFirstAncestorWhichIsA", Thing::Node(id)) => {
                        let name = name?;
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
                    ("require", Thing::Node(id)) if self.game.nodes[id].class == "ModuleScript" => Some(self.returned(id)),
                    _ => None,
                }
            }
            // (`a:FindFirstChild("X") or a:WaitForChild("X")`)
            Expr::Either(a, b) => {
                let (a, b) = (self.what(script, *a), self.what(script, *b));
                if a.is_some() && b.is_some() && a != b { None } else { a.or(b) }
            }
            _ => None,
        }
    }

    // the variable a module returns, when that's a table it made itself
    fn returns(&self, module: Id) -> Option<usize> {
        let source = &self.script(module)?.1.source;
        let Expr::Var(var) = source.exprs[source.returns?].0 else { return None };
        let value = source.variables[var].value?;
        (!source.variables[var].changes && matches!(source.exprs[value].0, Expr::Table(_) | Expr::Other)).then_some(var)
    }

    // (a module can hand on what another returns)
    fn returned(&self, module: Id) -> Thing {
        let on = self.script(module).and_then(|(_, s)| self.what(module, s.source.returns?));
        on.unwrap_or(Thing::Module(module))
    }

    fn below(&self, id: Id, name: &str) -> Option<Id> {
        let mut left = self.game.nodes[id].children.iter().rev().copied().collect::<Vec<_>>();
        while let Some(at) = left.pop() {
            if self.game.nodes[at].name == name {
                return Some(at);
            }
            left.extend(self.game.nodes[at].children.iter().rev());
        }
        None
    }
}

const FIRES: [&str; 8] = ["FireServer", "InvokeServer", "Fire", "Invoke", "FireClient", "FireAllClients", "InvokeClient", "fireServer"];
const LISTENS: [&str; 7] = ["OnClientEvent", "OnClientInvoke", "OnServerEvent", "OnServerInvoke", "Event", "OnInvoke", "OnClientEvent"];

/// `shown`: the scripts to look into (see `Game::scripts`)
pub fn links(game: &Game, scripts: &[Script], shown: &[Id]) -> Links {
    let fields = scripts.iter().map(|s| s.source.fields()).collect();
    let reader = Reader { game, scripts, fields, known: RefCell::default(), asking: RefCell::default() };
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
                        how.insert(*function, (How::Calls, source.exprs[*function].1));
                    }
                    inside.insert(e);
                }
                _ => {}
            }
        }
        for (e, &(ref expr, token)) in source.exprs.iter().enumerate() {
            let named = matches!(expr, Expr::Var(_) | Expr::Index(..) | Expr::Method(..));
            if !named || inside.contains(&e) && !how.contains_key(&e) {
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
