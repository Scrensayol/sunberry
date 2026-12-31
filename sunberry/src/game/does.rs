// What a script has to do with the world outside of it: the remotes it fires and listens to, the
// modules it loads, and what it asks of a few services. Works for a script on its own, where things
// go by the way the script gets to them, and says which one it is when the whole game is there.

use std::collections::HashMap;

use serde::Serialize;
use serde_json::{Value, json};

use super::{
    Game, Id,
    links::{How, Links, Thing},
    source::{Expr, ExprId, Kind, Source},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum What {
    ToServer,
    FromServer,
    ToPlayers,
    FromPlayers,
    /// something a module has: a packet, or a signal of its own
    Through,
    /// bindables
    Fires,
    Listens,
    Loads,
    Web,
    Purchases,
    Teleports,
}

#[derive(Clone, Debug)]
pub struct Did {
    pub what: What,
    pub name: String,
    /// which one it is, in a whole game
    pub node: Option<Id>,
    /// where, from 0
    pub lines: Vec<usize>,
}

/// How many different things are told, and how many places of each
const MOST: usize = 300;
const PLACES: usize = 50;
const DEEPEST: usize = 60;

fn remote(method: &str) -> Option<What> {
    Some(match method {
        "FireServer" | "fireServer" | "InvokeServer" | "invokeServer" => What::ToServer,
        "OnClientEvent" | "OnClientInvoke" => What::FromServer,
        "FireClient" | "FireAllClients" | "InvokeClient" => What::ToPlayers,
        "OnServerEvent" | "OnServerInvoke" => What::FromPlayers,
        _ => return None,
    })
}

fn service(name: &str, method: &str) -> Option<What> {
    match name {
        "HttpService" => ["GetAsync", "PostAsync", "RequestAsync"].contains(&method).then_some(What::Web),
        "MarketplaceService" => method.starts_with("Prompt").then_some(What::Purchases),
        "TeleportService" => method.starts_with("Teleport").then_some(What::Teleports),
        _ => None,
    }
}

struct Ways<'a> {
    text: &'a str,
    source: &'a Source,
    known: HashMap<ExprId, Option<String>>,
}

impl Ways<'_> {
    fn word(&self, token: usize) -> &str {
        self.source.tokens.get(token).map_or("", |t| &self.text[t.from..t.to])
    }

    fn said(&self, e: Option<&ExprId>) -> Option<String> {
        match &self.source.exprs[*e?].0 {
            Expr::Text(name) => String::from_utf8(name.clone()).ok(),
            _ => None,
        }
    }

    // whether it's a module's, and whether it's the module itself
    fn from_module(&self, mut e: ExprId) -> Option<bool> {
        let mut itself = true;
        for _ in 0..DEEPEST {
            match &self.source.exprs[e].0 {
                Expr::Var(var) => e = self.source.variables[*var].value.filter(|_| !self.source.variables[*var].changes)?,
                Expr::Index(of, _) => (e, itself) = (*of, false),
                Expr::Call(function, _) => return matches!(&self.source.exprs[*function].0, Expr::Global(name) if name == "require").then_some(itself),
                _ => return None,
            }
        }
        None
    }

    // how the script gets to something, like `ReplicatedStorage/Remotes/Buy`
    fn way(&mut self, e: ExprId, deep: usize) -> Option<String> {
        if let Some(known) = self.known.get(&e) {
            return known.clone();
        }
        if deep > DEEPEST {
            return None;
        }
        let source = self.source;
        let on = |of: Option<String>, name: &str| of.map(|of| if of.is_empty() { name.to_string() } else { format!("{of}/{name}") });
        let way = match &source.exprs[e].0 {
            Expr::Global(name) => Some(match &name[..] {
                "game" | "Game" => String::new(),
                "workspace" => "Workspace".into(),
                name => name.into(),
            }),
            Expr::Var(var) => {
                let var = &source.variables[*var];
                let from = var.value.filter(|_| !var.changes).and_then(|v| self.way(v, deep + 1));
                Some(from.unwrap_or_else(|| var.name.clone()))
            }
            Expr::Index(of, name) => match (self.way(*of, deep + 1), std::str::from_utf8(name)) {
                (Some(of), Ok("workspace")) if of.is_empty() => Some("Workspace".into()),
                (of, Ok(name)) => on(of, name),
                _ => None,
            },
            Expr::Method(of, method, args) => match &method[..] {
                "GetService" | "FindService" | "service" => self.said(args.first()),
                "WaitForChild" | "FindFirstChild" | "findFirstChild" => {
                    let name = self.said(args.first()).unwrap_or_else(|| "?".into());
                    on(self.way(*of, deep + 1), &name)
                }
                _ => None,
            },
            Expr::Call(function, args) => match (&source.exprs[*function].0, args.first()) {
                (Expr::Global(name), Some(&module)) if name == "require" => self.way(module, deep + 1),
                _ => None,
            },
            Expr::Or(a, b) | Expr::Either(a, b) => self.way(*a, deep + 1).or_else(|| self.way(*b, deep + 1)),
            Expr::And(_, b) => self.way(*b, deep + 1),
            _ => None,
        };
        // (what was cut short here may be found from closer by)
        let way = way.map(|w| crate::commands::visible(&w).take(200).collect::<String>());
        if way.is_some() || deep == 0 {
            self.known.insert(e, way.clone());
        }
        way
    }
}

// each thing once, with every place it's in
fn together(all: Vec<(What, String, Option<Id>, usize)>) -> Vec<Did> {
    let mut at = HashMap::new();
    let mut out = Vec::<Did>::new();
    for (what, name, node, line) in all {
        let i = *at.entry((what, name.clone(), node)).or_insert_with(|| {
            out.push(Did { what, name, node, lines: Vec::new() });
            out.len() - 1
        });
        if out[i].lines.last() != Some(&line) {
            out[i].lines.push(line);
        }
    }
    out.sort_by_key(|d| (d.what, d.lines[0]));
    out
}

/// `script` and what's known about the whole game, when there is one
pub fn does(text: &str, source: &Source, game: Option<(&Game, &Links, Id)>) -> Vec<Did> {
    let mut ways = Ways { text, source, known: HashMap::new() };
    // which remote or module it is, by where the script says it
    let (mut sure, mut members) = (HashMap::new(), HashMap::new());
    let mut all = Vec::new();
    if let Some((game, links, script)) = game {
        for u in &links.uses[links.uses.partition_point(|u| u.script < script)..] {
            if u.script != script {
                break;
            }
            let id = match &u.thing {
                Thing::Node(id) => *id,
                Thing::Member(id, name) => {
                    members.insert(u.token, format!("{}/{name}", game.path(*id)));
                    continue;
                }
                _ => continue,
            };
            sure.insert(u.token, id);
            match u.how {
                How::Fires if game.nodes[id].is_bindable() => all.push((What::Fires, game.path(id), Some(id), u.line)),
                How::Listens if game.nodes[id].is_bindable() => all.push((What::Listens, game.path(id), Some(id), u.line)),
                _ => {}
            }
        }
    }
    let mut add = |ways: &mut Ways, what: What, of: ExprId, token: usize, event: Option<String>| {
        let node = sure.get(&source.exprs[of].1).copied();
        let name = match (node, game) {
            (Some(id), Some((game, ..))) => game.path(id),
            _ if source.tokens.get(source.exprs[of].1).is_some_and(|t| t.kind == Kind::Number) && matches!(source.exprs[of].0, Expr::Other) => format!("asset {}", ways.word(source.exprs[of].1)),
            _ => ways.way(of, 0).filter(|w| !w.is_empty()).unwrap_or_else(|| "?".into()),
        };
        // (`Net:Fire("Buy")`: which one is in what it's given)
        let name = match event.filter(|_| node.is_none()) {
            Some(event) => crate::commands::visible(&format!("{name}/{event}")).take(200).collect(),
            None => members.get(&source.exprs[of].1).filter(|_| node.is_none()).cloned().unwrap_or(name),
        };
        all.push((what, name, node, source.line_of(token)));
    };
    let mut others = Vec::new();
    for (expr, token) in &source.exprs {
        match expr {
            Expr::Method(of, method, args) => {
                let module = ways.from_module(*of);
                let event = ways.said(args.first()).filter(|_| module == Some(true));
                if let Some(what) = remote(method) {
                    add(&mut ways, what, *of, *token, event);
                } else if ["Fire", "fire", "Invoke", "invoke"].contains(&&method[..]) && module.is_some() && !sure.contains_key(&source.exprs[*of].1) {
                    add(&mut ways, What::Through, *of, *token, event);
                } else if ["Async", "Prompt", "Teleport"].iter().any(|w| method.contains(w)) {
                    let what = ways.way(*of, 0).and_then(|of| service(&of, method));
                    if let Some(what) = what {
                        let to = ways.said(args.first()).filter(|_| what == What::Web).map(|url| format!(" {url}")).unwrap_or_default();
                        let name = crate::commands::visible(&format!("{method}{to}")).take(200).collect();
                        others.push((what, name, None, source.line_of(*token)));
                    }
                }
            }
            // (`remote.OnClientEvent`, and `remote.FireServer(remote)`)
            Expr::Index(of, name) => {
                if let Some(what) = std::str::from_utf8(name).ok().and_then(remote) {
                    add(&mut ways, what, *of, *token, None);
                }
            }
            Expr::Call(function, args) => {
                if let (Expr::Global(name), Some(&module)) = (&source.exprs[*function].0, args.first())
                    && name == "require"
                {
                    add(&mut ways, What::Loads, module, *token, None);
                }
            }
            _ => {}
        }
    }
    all.extend(others);
    all.sort_by_key(|a| a.3);
    together(all)
}

pub fn told(did: &[Did]) -> Value {
    did.iter().take(MOST).map(|d| json!([d.what, d.name, d.node, d.lines.iter().take(PLACES).collect::<Vec<_>>(), d.lines.len()])).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{commands::Outcome, game::{Script, links::links, source::read, tests::made}};

    fn alone(text: &str) -> Vec<(What, String, Vec<usize>)> {
        let source = read(text);
        assert!(source.whole);
        does(text, &source, None).into_iter().map(|d| (d.what, d.name, d.lines)).collect()
    }

    #[test]
    fn a_script_on_its_own() {
        let text = "local RS = game:GetService(\"ReplicatedStorage\")
local Remotes = RS:WaitForChild(\"Remotes\")
local Buy = Remotes.Buy
Buy:FireServer(1)
if x then
	Buy:FireServer(2)
end
Remotes.Shop.OnClientEvent:Connect(print)
Remotes.Ask.OnClientInvoke = print
local Net = require(RS.Net)
Net:FireServer(\"Hello\")
local function f(remote)
	remote:InvokeServer()
end
Remotes[name]:FireServer()
get():FireServer()
Buy.FireServer(Buy)
require(12345)
local Http = game:GetService(\"HttpService\")
Http:GetAsync(\"https://example.com\")
Http:JSONEncode({})
game:GetService(\"MarketplaceService\"):PromptGamePassPurchase(p, 1)
signal:Fire()
Net.Focus:Fire(true)
local Focus = Net.Focus
Focus:Fire(\"no name\")
Net:Fire(x)
";
        let was = alone(text);
        let has = |what: What, name: &str, lines: &[usize]| assert!(was.contains(&(what, name.into(), lines.to_vec())), "{name} in {was:#?}");
        has(What::ToServer, "ReplicatedStorage/Remotes/Buy", &[3, 5, 16]);
        has(What::FromServer, "ReplicatedStorage/Remotes/Shop", &[7]);
        has(What::FromServer, "ReplicatedStorage/Remotes/Ask", &[8]);
        has(What::Loads, "ReplicatedStorage/Net", &[9]);
        has(What::ToServer, "ReplicatedStorage/Net/Hello", &[10]);
        has(What::Through, "ReplicatedStorage/Net/Focus", &[23, 25]);
        has(What::Through, "ReplicatedStorage/Net", &[26]);
        has(What::ToServer, "remote", &[12]);
        has(What::ToServer, "?", &[14, 15]);
        has(What::Loads, "asset 12345", &[17]);
        has(What::Web, "GetAsync https://example.com", &[19]);
        has(What::Purchases, "PromptGamePassPurchase", &[21]);
        assert_eq!(was.len(), 12);
        assert!(alone("print(1)").is_empty());
    }

    #[test]
    fn in_a_game() {
        let tree = [
            (0, "ReplicatedStorage", "ReplicatedStorage", 0),
            (1, "RemoteEvent", "Buy", 0),
            (1, "BindableEvent", "Local", 0),
            (1, "ModuleScript", "Remotes", 1),
            (1, "LocalScript", "Main", 2),
        ];
        let game = Game::read(&made(&tree, &[b"1", b"2"])).unwrap();
        let scripts = ["return { Event = script.Parent.Buy }", "local R = require(script.Parent.Remotes)\nR.Event:FireServer()\nscript.Parent.Local.Event:Connect(print)\nscript.Parent.Local:Fire()\nother:FireServer()"].map(|s| Script::new(s.into(), Outcome::Exact));
        let links = links(&game, &scripts, &[3, 4]);
        let did = does(&scripts[1].text, &scripts[1].source, Some((&game, &links, 4)));
        let was = did.iter().map(|d| (d.what, &d.name[..], d.node, &d.lines[..])).collect::<Vec<_>>();
        assert_eq!(was, [
            (What::ToServer, "ReplicatedStorage/Buy", Some(1), &[1][..]),
            (What::ToServer, "other", None, &[4]),
            (What::Fires, "ReplicatedStorage/Local", Some(2), &[3]),
            (What::Listens, "ReplicatedStorage/Local", Some(2), &[2]),
            (What::Loads, "ReplicatedStorage/Remotes", Some(3), &[0]),
        ]);
    }

    #[test]
    fn long_ways_end() {
        let chain = (1..400).map(|i| format!("local a{i} = a{0} or a{0}\n", i - 1)).collect::<String>();
        alone(&format!("local a0 = f()\n{chain}a399:FireServer()\n"));
        let deep = (1..400).map(|i| format!("local a{i} = a{}.x\n", i - 1)).collect::<String>();
        assert!(alone(&format!("local a0 = game\n{deep}a399:FireServer()\n"))[0].1.len() <= 200);
    }
}
