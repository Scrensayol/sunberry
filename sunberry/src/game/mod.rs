// A whole game: every script with its place in it, as scripts/dump.luau saves them.

pub mod changes;
pub mod does;
pub mod find;
pub mod links;
pub mod project;
pub mod source;

use std::{
    collections::{HashMap, HashSet},
    io::Error,
    path::Path,
    sync::atomic::{AtomicUsize, Ordering},
};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::commands::{Job, Outcome};
use source::Source;

const MAGIC: &[u8] = b"SBGAME1\n";
/// What's in the tree of one game at most, how many places a script can be in, and how deep
const MOST: usize = 2_000_000;
const SCRIPTS: usize = 200_000;
const DEEPEST: usize = 500;
/// (Roblox doesn't take longer ones than 100)
const LONGEST_NAME: usize = 200;

pub type Id = usize;

/// Where a `Script` runs when that isn't up to where it is (its RunContext)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Context {
    Server,
    Client,
    Plugin,
}

#[derive(Debug, Clone)]
pub struct Node {
    /// None for what sits right under the game, and for scripts outside of it
    pub parent: Option<Id>,
    pub outside: bool,
    pub class: String,
    pub name: String,
    pub code: Option<usize>,
    pub context: Option<Context>,
    pub children: Vec<Id>,
}

impl Node {
    pub fn is_script(&self) -> bool {
        matches!(&self.class[..], "Script" | "LocalScript" | "ModuleScript")
    }

    pub fn is_remote(&self) -> bool {
        matches!(&self.class[..], "RemoteEvent" | "RemoteFunction" | "UnreliableRemoteEvent")
    }

    pub fn is_bindable(&self) -> bool {
        matches!(&self.class[..], "BindableEvent" | "BindableFunction")
    }
}

/// The game as it was saved
pub struct Game {
    pub title: String,
    pub place: u64,
    pub version: u64,
    pub time: u64,
    pub nodes: Vec<Node>,
    /// what each ObjectValue has in it
    pub points: HashMap<Id, Id>,
    pub codes: Vec<Vec<u8>>,
    tops: Vec<Id>,
    // the first child of each name, by what it's in (0 for the game itself)
    names: HashMap<(usize, String), Id>,
    // the names of which there's more than one, and not just copies of one script
    unclear: HashSet<(usize, String)>,
}

#[derive(Serialize, Deserialize)]
struct Index {
    title: String,
    place: u64,
    version: u64,
    time: u64,
    // (Roblox writes an empty table as [])
    tree: Vec<(i64, String, String, usize)>,
    points: Vec<(usize, usize)>,
    // (files from before 1.0 don't have it, and Roblox could come up with more of them)
    #[serde(default)]
    contexts: Vec<(usize, Value)>,
    sizes: Vec<usize>,
}

/// A game's file up to where the bytecode of its scripts goes
pub fn whole(index: &[u8]) -> Vec<u8> {
    [MAGIC, &(index.len() as u32).to_le_bytes(), index].concat()
}

impl Game {
    pub fn read(data: &[u8]) -> Result<Game, Error> {
        let broken = |why: &str| Error::other(format!("that isn't a game saved with scripts/dump.luau ({why})"));
        let rest = data.strip_prefix(MAGIC).ok_or_else(|| broken("it starts differently"))?;
        let limit = |why: &str| Error::other(format!("that game can't be read: {why}"));
        let (size, rest) = rest.split_first_chunk::<4>().ok_or_else(|| broken("it's cut off"))?;
        let (index, mut rest) = rest.split_at_checked(u32::from_le_bytes(*size) as usize).ok_or_else(|| broken("it's cut off"))?;
        let index = serde_json::from_slice::<Index>(index).map_err(|e| broken(&e.to_string()))?;
        if index.tree.len() > MOST {
            return Err(limit("there's too much in it"));
        }
        if index.sizes.len() > SCRIPTS {
            return Err(limit("it has too many scripts"));
        }
        let mut codes = Vec::new();
        for size in index.sizes {
            let (code, after) = rest.split_at_checked(size).ok_or_else(|| broken("it's cut off"))?;
            codes.push(code.to_vec());
            rest = after;
        }
        if !rest.is_empty() {
            return Err(broken("there's more after its end"));
        }
        if index.tree.iter().filter(|t| t.3 > 0).count() > SCRIPTS {
            return Err(limit("it has too many scripts"));
        }
        let mut nodes = Vec::<Node>::with_capacity(index.tree.len());
        let mut deep = Vec::with_capacity(index.tree.len());
        let (mut tops, mut names, mut unclear) = (Vec::new(), HashMap::new(), HashSet::new());
        for (i, (parent, class, name, code)) in index.tree.into_iter().enumerate() {
            // (a parent always comes first, so nothing can contain itself)
            let above = usize::try_from(parent).ok().filter(|&p| p > 0).map(|p| p - 1);
            if above.is_some_and(|p| p >= i) || code > codes.len() {
                return Err(broken("its tree makes no sense"));
            }
            deep.push(above.map_or(1, |p| deep[p] + 1));
            if deep[i] > DEEPEST {
                return Err(limit(&format!("something is in {DEEPEST} others")));
            }
            let short = |text: String| if text.len() > LONGEST_NAME { text.chars().take(LONGEST_NAME).collect() } else { text };
            let (class, name) = (short(class), short(name));
            match above {
                Some(p) => nodes[p].children.push(i),
                None if parent == 0 => tops.push(i),
                None => {}
            }
            if parent >= 0 {
                let key = (above.map_or(0, |p| p + 1), name.clone());
                match names.get(&key) {
                    None => drop(names.insert(key, i)),
                    Some(&first) => {
                        let first: &Node = &nodes[first];
                        if code == 0 || first.code != code.checked_sub(1) || first.class != class {
                            unclear.insert(key);
                        }
                    }
                }
            }
            nodes.push(Node { parent: above, outside: parent < 0, class, name, code: code.checked_sub(1), context: None, children: Vec::new() });
        }
        for (id, context) in index.contexts {
            if let Some(node) = id.checked_sub(1).and_then(|id| nodes.get_mut(id)) {
                node.context = serde_json::from_value(context).ok();
            }
        }
        let count = nodes.len();
        let points = index.points.into_iter().filter(|p| p.0 > 0 && p.1 > 0 && p.0 <= count && p.1 <= count).map(|p| (p.0 - 1, p.1 - 1)).collect();
        Ok(Game { title: index.title, place: index.place, version: index.version, time: index.time, nodes, points, codes, tops, names, unclear })
    }

    /// The same as a file again
    pub fn data(&self) -> Vec<u8> {
        let tree = self.nodes.iter().map(|n| (n.parent.map_or(if n.outside { -1 } else { 0 }, |p| p as i64 + 1), n.class.clone(), n.name.clone(), n.code.map_or(0, |c| c + 1)));
        let mut points = self.points.iter().map(|(&from, &to)| (from + 1, to + 1)).collect::<Vec<_>>();
        points.sort_unstable();
        let contexts = self.nodes.iter().enumerate().filter_map(|(id, n)| Some((id + 1, serde_json::to_value(n.context?).ok()?))).collect();
        let index = Index { title: self.title.clone(), place: self.place, version: self.version, time: self.time, tree: tree.collect(), points, contexts, sizes: self.codes.iter().map(Vec::len).collect() };
        let index = serde_json::to_vec(&index).expect("it's all numbers and text");
        let mut out = whole(&index);
        self.codes.iter().for_each(|c| out.extend_from_slice(c));
        out
    }

    pub fn open(path: &Path) -> Result<Game, Error> {
        let data = std::fs::read(path).map_err(|e| Error::new(e.kind(), format!("{}: {e}", path.display())))?;
        Game::read(&data).map_err(|e| Error::other(format!("{}: {e}", path.display())))
    }

    pub fn child(&self, of: Option<Id>, name: &str) -> Option<Id> {
        let found = self.names.get(&(of.map_or(0, |id| id + 1), name.to_string())).copied();
        // (a service can be called something else than it is)
        found.or_else(|| if of.is_none() { self.tops().find(|&c| self.nodes[c].class == name) } else { None })
    }

    /// The same, unless there are several it could be
    pub fn only_child(&self, of: Option<Id>, name: &str) -> Option<Id> {
        self.child(of, name).filter(|_| !self.unclear.contains(&(of.map_or(0, |id| id + 1), name.to_string())))
    }

    /// The services
    pub fn tops(&self) -> impl Iterator<Item = Id> + '_ {
        self.tops.iter().copied()
    }

    /// Where it is, from the top down
    pub fn way(&self, id: Id) -> Vec<Id> {
        let mut out = std::iter::successors(Some(id), |&i| self.nodes[i].parent).collect::<Vec<_>>();
        out.reverse();
        out
    }

    pub fn path(&self, id: Id) -> String {
        let way = self.way(id);
        let names = way.iter().map(|&i| crate::commands::visible(&self.nodes[i].name).collect::<String>()).collect::<Vec<_>>().join("/");
        if self.nodes[way[0]].outside { format!("(outside the game)/{names}") } else { names }
    }

    /// Where a copy Roblox made for the player was copied from, like PlayerScripts from
    /// StarterPlayerScripts, when the same script is there
    pub fn starter(&self, id: Id) -> Option<Id> {
        let way = self.way(id);
        let names = way.iter().map(|&i| &self.nodes[i].name[..]).collect::<Vec<_>>();
        let (from, rest) = match names[..] {
            ["Players", "LocalPlayer", "PlayerScripts", ..] => (&["StarterPlayer", "StarterPlayerScripts"][..], &names[3..]),
            ["Players", "LocalPlayer", "PlayerGui", ..] => (&["StarterGui"][..], &names[3..]),
            ["Players", "LocalPlayer", "Backpack" | "StarterGear", ..] => (&["StarterPack"][..], &names[3..]),
            ["Workspace", "LocalPlayer", ..] => (&["StarterPlayer", "StarterCharacterScripts"][..], &names[2..]),
            _ => return None,
        };
        let mut at = None;
        for name in from.iter().chain(rest) {
            at = Some(self.child(at, name)?);
        }
        at.filter(|&at| at != id && self.nodes[at].code == self.nodes[id].code && self.nodes[at].class == self.nodes[id].class)
    }

    /// Everything with code, each script that's in the game many times only once: which to show,
    /// and for each of the others the one it's a copy of
    pub fn scripts(&self) -> (Vec<Id>, HashMap<Id, Id>) {
        let mut copies = HashMap::new();
        let mut first = HashMap::<(&str, &str, Option<Context>, usize), Id>::new();
        let mut shown = Vec::new();
        // (what's under ScriptContext is Roblox's)
        let mut all = (0..self.nodes.len()).filter(|&i| self.nodes[i].code.is_some() && self.nodes[self.way(i)[0]].class != "ScriptContext").collect::<Vec<_>>();
        // (what's kept in storage is the original of what's out in the world)
        let world = |id: Id| {
            let top = &self.nodes[self.way(id)[0]];
            if top.outside { 3 } else { ["Workspace", "Players"].iter().position(|n| top.class == *n).map_or(0, |n| n + 1) }
        };
        all.sort_by_cached_key(|&i| (world(i), i));
        for id in all {
            let node = &self.nodes[id];
            if let Some(from) = self.starter(id) {
                copies.insert(id, from);
                continue;
            }
            // (one with scripts inside is more than its code)
            let alone = !node.children.iter().any(|&c| self.nodes[c].is_script());
            let key = (&node.name[..], &node.class[..], node.context, node.code.unwrap());
            match first.get(&key) {
                // (in storage two copies are two packages with the same script in them, say)
                Some(&other) if alone && world(id) > 0 => {
                    copies.insert(id, other);
                }
                _ => {
                    first.entry(key).or_insert(id);
                    shown.push(id);
                }
            }
        }
        shown.sort_unstable();
        // (a copy of a copy)
        let ends = copies.keys().map(|&id| (id, std::iter::successors(Some(id), |i| copies.get(i).copied()).last().unwrap())).collect();
        (shown, ends)
    }
}

/// One decompiled script. `read` is what `links`, `find` and `changes` look at
pub struct Script {
    pub text: String,
    pub outcome: Outcome,
    pub source: Source,
}

impl Script {
    pub fn new(text: String, outcome: Outcome) -> Script {
        let source = source::read(&text);
        Script { text, outcome, source }
    }
}

/// Runs work for each of `0..count` on every core
pub fn each<T: Send>(count: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(count).max(1);
    let next = AtomicUsize::new(0);
    let mut done = std::thread::scope(|scope| {
        let spawned = (0..threads)
            .map(|_| {
                let run = || {
                    let mut out = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= count {
                            return out;
                        }
                        out.push((i, work(i)));
                    }
                };
                // (source can nest deep)
                std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(scope, run).expect("couldn't start a thread")
            })
            .collect::<Vec<_>>();
        spawned.into_iter().flat_map(|t| t.join().unwrap()).collect::<Vec<_>>()
    });
    done.sort_unstable_by_key(|d| d.0);
    done.into_iter().map(|d| d.1).collect()
}

/// Decompiles every different script of the game once, named after the first place it's in
pub fn decompile(game: &Game, run: impl Fn(&[u8], &Job) -> (String, Outcome) + Sync, job: &Job) -> Vec<Script> {
    let mut names = vec![None; game.codes.len()];
    for node in &game.nodes {
        if let Some(code) = node.code {
            names[code].get_or_insert(&node.name);
        }
    }
    each(game.codes.len(), |i| {
        // (nothing in the game has this one)
        if names[i].is_none() {
            return Script::new(String::new(), Outcome::Exact);
        }
        let (text, outcome) = run(&game.codes[i], &Job { name: names[i].cloned(), ..job.clone() });
        Script::new(text, outcome)
    })
}

/// One of its scripts once more, with other names for its variables
pub fn again(game: &Game, code: usize, names: HashMap<String, String>, run: impl Fn(&[u8], &Job) -> (String, Outcome), job: &Job) -> Script {
    let name = game.nodes.iter().find(|n| n.code == Some(code)).map(|n| n.name.clone());
    let (text, outcome) = run(&game.codes[code], &Job { names: Some(names), name, ..job.clone() });
    Script::new(text, outcome)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A game out of (parent, class, name, code), like the dump has them
    pub fn made(tree: &[(i64, &str, &str, usize)], codes: &[&[u8]]) -> Vec<u8> {
        let index = serde_json::json!({ "title": "Test", "place": 1, "version": 2, "time": 3, "tree": tree, "points": [], "sizes": codes.iter().map(|c| c.len()).collect::<Vec<_>>() }).to_string();
        [MAGIC, &(index.len() as u32).to_le_bytes(), index.as_bytes(), &codes.concat()].concat()
    }

    #[test]
    fn broken_games_are_refused() {
        let good = made(&[(0, "Workspace", "Workspace", 0), (1, "LocalScript", "A", 1)], &[b"abc"]);
        assert_eq!(Game::read(&good).unwrap().path(1), "Workspace/A");
        for cut in 0..good.len() {
            assert!(Game::read(&good[..cut]).is_err());
        }
        assert!(Game::read(&made(&[(1, "Folder", "itself", 0)], &[])).is_err());
        assert!(Game::read(&made(&[(0, "Script", "no code", 1)], &[])).is_err());
        let deep = |n: i64| (0..n).map(|i| (i, "Folder", "x", 0)).collect::<Vec<_>>();
        assert!(Game::read(&made(&deep(DEEPEST as i64), &[])).is_ok() && Game::read(&made(&deep(DEEPEST as i64 + 1), &[])).is_err());
    }

    #[test]
    fn the_same_file_again() {
        let tree = [(0, "ReplicatedStorage", "ReplicatedStorage", 0), (1, "ModuleScript", "A", 2), (2, "ObjectValue", "V", 0), (-1, "LocalScript", "Gone \u{1F431}", 1)];
        let data = made(&tree, &[b"abc", b"", b"de"]);
        let first = Game::read(&data).unwrap();
        let again = Game::read(&first.data()).unwrap();
        assert_eq!(format!("{:?}", first.nodes), format!("{:?}", again.nodes));
        assert!(first.codes == again.codes && first.title == again.title && (again.place, again.version, again.time) == (1, 2, 3));
        assert_eq!(first.data(), again.data());
    }

    #[test]
    fn where_scripts_run() {
        let index = serde_json::json!({ "title": "", "place": 1, "version": 1, "time": 1, "tree": [[0, "Folder", "F", 0], [1, "Script", "A", 1], [1, "Script", "B", 1], [1, "Script", "C", 1]],
            "points": [], "contexts": [[2, "Client"], [3, "Something new"], [4, "Plugin"], [0, "Client"], [99, "Client"]], "sizes": [1] });
        let game = Game::read(&[whole(index.to_string().as_bytes()), b"x".to_vec()].concat()).unwrap();
        let contexts = |g: &Game| g.nodes.iter().map(|n| n.context).collect::<Vec<_>>();
        assert_eq!(contexts(&game), [None, Some(Context::Client), None, Some(Context::Plugin)]);
        assert_eq!(contexts(&Game::read(&game.data()).unwrap()), contexts(&game));
        let files = project::layout(&game, &[1, 2, 3]);
        assert_eq!([1, 2, 3].map(|i| &files[&i][..]), ["src/F/A.client.luau", "src/F/B.server.luau", "src/F/C.plugin.luau"]);
    }

    #[test]
    fn copies() {
        let tree = [
            (0, "StarterPlayer", "StarterPlayer", 0),
            (1, "StarterPlayerScripts", "StarterPlayerScripts", 0),
            (2, "LocalScript", "Main", 1),
            (0, "Players", "Players", 0),
            (4, "Player", "LocalPlayer", 0),
            (5, "PlayerScripts", "PlayerScripts", 0),
            (6, "LocalScript", "Main", 1),
            (0, "Workspace", "Workspace", 0),
            (8, "Script", "Door", 2),
            (8, "Script", "Door", 2),
            (-1, "ModuleScript", "Gone", 2),
        ];
        let game = Game::read(&made(&tree, &[b"a", b"b"])).unwrap();
        let (shown, copies) = game.scripts();
        assert_eq!(shown, [2, 8, 10]);
        assert_eq!(copies, HashMap::from([(6, 2), (9, 8)]));
        assert_eq!(game.path(10), "(outside the game)/Gone");
    }
}

/// `SBGAMES=folder cargo test games -- --ignored --nocapture`: what isn't understood in real games
#[cfg(test)]
#[test]
#[ignore]
fn games() {
    let folder = std::env::var("SBGAMES").unwrap();
    for file in std::fs::read_dir(folder).unwrap().map(|f| f.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "sbgame")) {
        let game = Game::open(&file).unwrap();
        let job = Job { encode_key: None, name: None, ..Job::sample() };
        let scripts = decompile(&game, |b, j| crate::commands::run(b, j, &mut |_| ()), &job);
        let shown = game.scripts().0;
        let links = links::links(&game, &scripts, &shown);
        println!("== {}: {} of {} requires", game.title, links.found, links.requires);
        let files = project::layout(&game, &shown);
        let to = game.scripts().1;
        for u in links.uses.iter().filter(|u| u.how == links::How::Requires) {
            let links::Thing::Node(id) = &u.thing else { continue };
            println!("LINK {}\t{}\t{}\t{}", game.place, files[&u.script], u.line, files.get(to.get(id).unwrap_or(id)).map_or("no code", |f| f));
        }
        for &id in &shown {
            let s = &scripts[game.nodes[id].code.unwrap()];
            if !s.source.whole {
                println!("not read: {} {:?}", game.path(id), s.outcome);
            }
            for (i, line) in s.text.lines().enumerate().filter(|l| l.1.contains("require(")) {
                if !links.uses.iter().any(|u| u.script == id && u.line == i && u.how == links::How::Requires) {
                    println!("{}:{}: {}", game.path(id), i + 1, line.trim());
                }
            }
        }
    }
}
