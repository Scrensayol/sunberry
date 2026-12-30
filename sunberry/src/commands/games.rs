// The whole games people have on the dashboard. Only in memory, like every script's source, and gone
// when the server stops.

use std::{
    collections::{HashMap, VecDeque},
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicU64, AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

use serde_json::{Value, json};

use super::{Job, Outcome, Workers, sealed::now, visible};
use crate::game::{self, Game, Id, Script, changes, find, links, links::How, links::Thing, project, source, source::Source};

/// What the games of one account, and everyone's together, can take in memory. The oldest go first
const EACH: usize = 96 << 20;
const TOGETHER: usize = 256 << 20;
/// How many different scripts a game can have
const MOST: usize = 20_000;
/// and how much source all of its places have together
const MOST_TEXT: usize = 256 << 20;
const LONGEST: Duration = Duration::from_secs(600);
/// How many lines a search shows of each thing it found
const HITS: usize = 300;

pub struct Kept {
    pub id: u64,
    account: String,
    added: u64,
    game: Game,
    // without their `source`, which takes many times the memory of the text
    scripts: Vec<Script>,
    shown: Vec<Id>,
    copies: HashMap<Id, Id>,
    links: links::Links,
    // where each function of a module starts
    functions: HashMap<(Id, String), usize>,
    job: Job,
    size: usize,
}

struct Work {
    done: AtomicUsize,
    total: AtomicUsize,
    failed: Mutex<Option<String>>,
}

struct Compared {
    old: Arc<Kept>,
    new: Arc<Kept>,
    // the old game's text, with the options the new one has
    before: Vec<String>,
    changes: changes::Changes,
}

#[derive(Default)]
pub struct Games {
    list: Mutex<VecDeque<Arc<Kept>>>,
    // one at a time for each account
    working: Mutex<HashMap<String, Arc<Work>>>,
    next: AtomicU64,
    // what was looked at last: its scripts are asked for one by one
    compared: Mutex<Option<Arc<Compared>>>,
}

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(|e| e.into_inner())
}

// browsers count text in pieces of 16 bits
fn width(text: &str) -> usize {
    text.chars().map(char::len_utf16).sum()
}

fn shown(name: &str) -> String {
    visible(name).take(200).collect()
}

impl Kept {
    fn new(id: u64, account: &str, game: Game, mut scripts: Vec<Script>, job: Job) -> Result<Kept, String> {
        let (shown, copies) = game.scripts();
        if shown.iter().map(|&id| scripts[game.nodes[id].code.unwrap()].text.len()).sum::<usize>() > MOST_TEXT {
            return Err("That game has too much source.".into());
        }
        let links = links::links(&game, &scripts, &shown);
        let mut functions = HashMap::new();
        for &id in &shown {
            let source = &scripts[game.nodes[id].code.unwrap()].source;
            for f in &source.functions {
                if let Some((_, name)) = f.name.rsplit_once(['.', ':']) {
                    functions.entry((id, name.to_string())).or_insert(source.line_of(f.first));
                }
            }
        }
        // (only as much of it as is needed to show a link)
        scripts.iter_mut().for_each(|s| s.source = Source { tokens: std::mem::take(&mut s.source.tokens), ..Source::default() });
        let size = scripts.iter().map(|s| s.text.len() + s.source.tokens.len() * size_of::<source::Token>()).sum::<usize>()
            + game.codes.iter().map(Vec::len).sum::<usize>()
            + game.nodes.len() * 160
            + links.uses.len() * size_of::<links::Use>();
        Ok(Kept { id, account: account.into(), added: now(), game, scripts, shown, copies, links, functions, job, size })
    }

    fn text(&self, id: Id) -> &str {
        &self.scripts[self.game.nodes[id].code.unwrap()].text
    }

    // the script that's shown for one that may be a copy
    fn original(&self, id: Id) -> Id {
        self.copies.get(&id).copied().unwrap_or(id)
    }

    fn about(&self) -> Value {
        let count = |outcome: Outcome| self.shown.iter().filter(|&&id| self.scripts[self.game.nodes[id].code.unwrap()].outcome == outcome).count();
        json!({
            "id": self.id, "title": shown(&self.game.title), "place": self.game.place, "version": self.game.version, "saved": self.game.time, "added": self.added,
            "scripts": self.shown.len(), "old": count(Outcome::Old), "refused": count(Outcome::Refused), "remotes": self.game.nodes.iter().filter(|n| n.is_remote()).count(),
            "lines": self.shown.iter().map(|&id| self.text(id).lines().count()).sum::<usize>(), "requires": self.links.requires, "found": self.links.found, "account": self.account,
        })
    }

    // everything that's a script or a remote, and what those are in
    fn tree(&self) -> Value {
        let mut number = HashMap::<Id, usize>::new();
        let mut out = Vec::new();
        let is_shown = self.shown.iter().copied().collect::<std::collections::HashSet<_>>();
        for id in 0..self.game.nodes.len() {
            let node = &self.game.nodes[id];
            if !is_shown.contains(&id) && !((node.is_remote() || node.is_bindable()) && !self.copies.contains_key(&id)) {
                continue;
            }
            for at in self.game.way(id) {
                if number.contains_key(&at) {
                    continue;
                }
                let n = &self.game.nodes[at];
                let above = n.parent.map(|p| number[&p]);
                number.insert(at, out.len());
                out.push(json!([at, above, n.class, shown(&n.name), is_shown.contains(&at), n.outside]));
            }
        }
        out.into()
    }

    fn script(&self, id: Id) -> Result<Value, String> {
        let id = self.original(id);
        if !self.shown.contains(&id) {
            return Err("There's no such script in this game.".into());
        }
        let script = &self.scripts[self.game.nodes[id].code.unwrap()];
        let mut lines = Vec::new();
        for u in self.links.uses.iter().filter(|u| u.script == id) {
            let Some(token) = script.source.tokens.get(u.token) else { continue };
            let start = script.text[..token.from].rfind('\n').map_or(0, |n| n + 1);
            let place = (u.line, width(&script.text[start..token.from]), width(&script.text[token.from..token.to]));
            let to = match &u.thing {
                Thing::Node(n) if self.game.nodes[*n].is_script() => json!({ "node": self.original(*n) }),
                Thing::Node(n) => json!({ "find": self.game.path(*n) }),
                Thing::Member(n, name) => {
                    let n = self.original(*n);
                    let line = self.functions.get(&(n, name.clone()));
                    // (where it's made itself)
                    if n == id && line.is_none_or(|&l| l == u.line) {
                        continue;
                    }
                    json!({ "node": n, "line": line })
                }
                _ => continue,
            };
            lines.push(json!([place.0, place.1, place.2, to]));
        }
        let uses = self.links.uses.iter().filter(|u| u.how == How::Requires && matches!(u.thing, Thing::Node(n) if self.original(n) == id));
        let copies = self.copies.iter().filter(|c| *c.1 == id).map(|c| self.game.path(*c.0));
        Ok(json!({
            "node": id, "path": self.game.path(id), "class": self.game.nodes[id].class, "text": script.text, "outcome": script.outcome, "links": lines,
            "used": uses.take(HITS).map(|u| json!([u.script, u.line, self.game.path(u.script)])).collect::<Vec<_>>(), "copies": copies.take(50).collect::<Vec<_>>(),
        }))
    }

    fn find(&self, what: &str) -> Value {
        let groups = find::find(&self.game, &self.scripts, &self.links, &self.shown, what);
        let hit = |h: &find::Hit| {
            let line = self.text(h.script).lines().nth(h.line).unwrap_or_default().trim();
            json!([h.script, h.line, h.how.title(), self.game.path(h.script), line.chars().take(200).collect::<String>()])
        };
        let group = |g: &find::Group| {
            let node = match &g.thing {
                Some(Thing::Node(id) | Thing::Member(id, _)) => Some(*id),
                _ => None,
            };
            json!({
                "title": g.thing.as_ref().map(|t| find::name(&self.game, t)), "class": node.filter(|_| matches!(g.thing, Some(Thing::Node(_)))).map(|n| &self.game.nodes[n].class),
                "node": node.map(|n| self.original(n)).filter(|n| self.shown.contains(n)), "count": g.hits.len(), "hits": g.hits.iter().take(HITS).map(hit).collect::<Vec<_>>(),
            })
        };
        groups.iter().take(HITS).map(group).collect()
    }

    fn files(&self) -> Result<Value, String> {
        project::files(&self.game, &self.scripts).map(|f| json!(f)).map_err(|e| e.to_string())
    }
}

impl Games {
    /// Starts decompiling a game, in the background: it can take longer than a request may
    pub fn add(self: &Arc<Self>, account: &str, data: Vec<u8>, job: Job, workers: Arc<Workers>, counted: impl FnOnce(usize) -> Result<(), String>) -> Result<(), String> {
        let work = Arc::new(Work { done: AtomicUsize::new(0), total: AtomicUsize::new(0), failed: Mutex::new(None) });
        {
            let mut working = lock(&self.working);
            if working.get(account).is_some_and(|w| lock(&w.failed).is_none()) {
                return Err("Another game of yours is still being decompiled.".into());
            }
            working.insert(account.into(), work.clone());
        }
        let ready = Game::read(&data).map_err(|e| e.to_string()).and_then(|game| match game.codes.len() {
            0 => Err("There are no scripts in that game.".to_string()),
            n if n > MOST => Err(format!("That game has more than {MOST} different scripts.")),
            n => counted(n).map(|()| game),
        });
        let game = match ready {
            Ok(game) => game,
            Err(why) => {
                lock(&self.working).remove(account);
                return Err(why);
            }
        };
        work.total.store(game.codes.len(), Ordering::Relaxed);
        let (games, account) = (self.clone(), account.to_string());
        std::thread::spawn(move || {
            let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let until = Instant::now() + LONGEST;
                let run = |bytecode: &[u8], job: &Job| {
                    let done = if Instant::now() < until { workers.run(bytecode, job, &account) } else { ("-- sunberry: this game took too long\n".into(), Outcome::Refused) };
                    work.done.fetch_add(1, Ordering::Relaxed);
                    done
                };
                let scripts = game::decompile(&game, run, &job);
                Kept::new(games.next.fetch_add(1, Ordering::Relaxed) + 1, &account, game, scripts, job)
            }));
            match made {
                Ok(Err(why)) => *lock(&work.failed) = Some(why),
                Ok(Ok(kept)) => {
                    games.keep(kept);
                    lock(&games.working).remove(&account);
                }
                Err(_) => *lock(&work.failed) = Some("That game broke the decompiler.".into()),
            }
        });
        Ok(())
    }

    fn keep(&self, kept: Kept) {
        let mut list = lock(&self.list);
        let account = kept.account.clone();
        list.push_back(Arc::new(kept));
        let own = |list: &VecDeque<Arc<Kept>>| list.iter().filter(|k| k.account == account).map(|k| k.size).sum::<usize>();
        // (the one that just came always stays)
        while own(&list) > EACH && list.iter().filter(|k| k.account == account).count() > 1 {
            let at = list.iter().position(|k| k.account == account).unwrap();
            list.remove(at);
        }
        while list.iter().map(|k| k.size).sum::<usize>() > TOGETHER && list.len() > 1 {
            list.pop_front();
        }
    }

    fn get(&self, id: u64, only: Option<&str>) -> Result<Arc<Kept>, String> {
        lock(&self.list).iter().find(|k| k.id == id && only.is_none_or(|o| o == k.account)).cloned().ok_or_else(|| "That game isn't kept anymore. Drop its file here again to see it.".into())
    }

    /// `me`: whose work to tell about
    pub fn list(&self, only: Option<&str>, me: &str) -> Value {
        let list = lock(&self.list).iter().rev().filter(|k| only.is_none_or(|o| o == k.account)).cloned().collect::<Vec<_>>();
        let mut working = lock(&self.working);
        let failed = working.get(me).and_then(|w| lock(&w.failed).clone());
        // (told once)
        if failed.is_some() {
            working.remove(me);
        }
        let going = working.get(me).map(|w| json!({ "done": w.done.load(Ordering::Relaxed), "total": w.total.load(Ordering::Relaxed) }));
        json!({ "games": list.iter().map(|k| k.about()).collect::<Vec<_>>(), "working": going, "failed": failed })
    }

    pub fn tree(&self, id: u64, only: Option<&str>) -> Result<Value, String> {
        let kept = self.get(id, only)?;
        let others = lock(&self.list).iter().filter(|k| k.id != id && k.game.place == kept.game.place && only.is_none_or(|o| o == k.account)).map(|k| json!([k.id, k.game.version, k.game.time])).collect::<Vec<_>>();
        Ok(json!({ "about": kept.about(), "tree": kept.tree(), "others": others }))
    }

    pub fn script(&self, id: u64, node: Id, only: Option<&str>) -> Result<Value, String> {
        self.get(id, only)?.script(node)
    }

    pub fn find(&self, id: u64, what: &str, only: Option<&str>) -> Result<Value, String> {
        Ok(self.get(id, only)?.find(what))
    }

    pub fn files(&self, id: u64, only: Option<&str>) -> Result<Value, String> {
        self.get(id, only)?.files()
    }

    pub fn remove(&self, id: u64, only: Option<&str>) {
        self.drop_all(|k| k.id == id && only.is_none_or(|o| o == k.account));
    }

    /// Every game of an account, everyone's when left out
    pub fn clear(&self, account: Option<&str>) {
        self.drop_all(|k| account.is_none_or(|a| a == k.account));
    }

    fn drop_all(&self, which: impl Fn(&Kept) -> bool) {
        lock(&self.list).retain(|k| !which(k));
        let mut compared = lock(&self.compared);
        if compared.as_ref().is_some_and(|c| which(&c.old) || which(&c.new)) {
            *compared = None;
        }
    }

    // takes a while the first time
    fn compare(&self, old: u64, new: u64, only: Option<&str>, workers: &Workers) -> Result<Arc<Compared>, String> {
        let (old, new) = (self.get(old, only)?, self.get(new, only)?);
        // (one at a time: it uses every core)
        let mut last = lock(&self.compared);
        if let Some(done) = last.as_ref().filter(|c| Arc::ptr_eq(&c.old, &old) && Arc::ptr_eq(&c.new, &new)) {
            return Ok(done.clone());
        }
        let run = |bytecode: &[u8], job: &Job| workers.run(bytecode, job, &new.account);
        let read = |kept: &Kept| game::each(kept.scripts.len(), |i| Script::new(kept.scripts[i].text.clone(), kept.scripts[i].outcome));
        let same = old.job.options == new.job.options && old.job.core == new.job.core;
        let before = if same { read(&old) } else { game::decompile(&old.game, run, &Job { encode_key: old.job.encode_key, ..new.job.clone() }) };
        let after = read(&new);
        let changes = changes::changes(&old.game, &before, &new.game, &after, |code, names| game::again(&new.game, code, names, run, &new.job));
        let done = Arc::new(Compared { old, new, before: before.into_iter().map(|s| s.text).collect(), changes });
        *last = Some(done.clone());
        Ok(done)
    }

    pub fn changes(&self, old: u64, new: u64, only: Option<&str>, workers: &Workers) -> Result<Value, String> {
        let c = self.compare(old, new, only, workers)?;
        let list = |kept: &Kept, ids: &[Id]| ids.iter().map(|&id| json!([id, kept.game.path(id), kept.game.nodes[id].class])).collect::<Vec<_>>();
        let changed = c.changes.changed.iter().map(|s| {
            let count = |want: fn(&changes::Line) -> bool| s.lines.iter().filter(|l| want(l)).count();
            let (from, to) = (c.old.game.path(s.old), c.new.game.path(s.new));
            json!({
                "node": s.new, "path": to, "from": (from != to).then_some(from), "more": count(|l| matches!(l, changes::Line::New(_))), "less": count(|l| matches!(l, changes::Line::Gone(_))),
                "new": s.functions.new, "gone": s.functions.gone, "changed": s.functions.changed,
            })
        });
        Ok(json!({
            "old": c.old.about(), "new": c.new.about(), "added": list(&c.new, &c.changes.new), "gone": list(&c.old, &c.changes.gone),
            "moved": c.changes.moved.iter().map(|&(a, b)| json!([b, c.new.game.path(b), c.old.game.path(a)])).collect::<Vec<_>>(),
            "changed": changed.collect::<Vec<_>>(), "same": c.changes.same, "new_remotes": list(&c.new, &c.changes.new_remotes), "gone_remotes": list(&c.old, &c.changes.gone_remotes),
        }))
    }

    /// One changed script: what's around the changes, each line with where it was and is
    pub fn diff(&self, old: u64, new: u64, node: Id, only: Option<&str>, workers: &Workers) -> Result<Value, String> {
        let c = self.compare(old, new, only, workers)?;
        let s = c.changes.changed.iter().find(|s| s.new == node).ok_or("That script didn't change.")?;
        let before = c.before[c.old.game.nodes[s.old].code.unwrap()].lines().collect::<Vec<_>>();
        let after = s.text.lines().collect::<Vec<_>>();
        let part = |range: std::ops::Range<usize>| {
            let line = |l: &changes::Line| match *l {
                changes::Line::Same(i, j) => json!([i, j, after[j]]),
                changes::Line::Gone(i) => json!([i, null, before[i]]),
                changes::Line::New(j) => json!([null, j, after[j]]),
            };
            s.lines[range].iter().map(line).collect::<Vec<_>>()
        };
        Ok(changes::hunks(&s.lines, 4).into_iter().map(part).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{commands::dashboard::SAMPLE, game::tests::made};

    #[test]
    fn whose_games_they_are() {
        let games = Arc::new(Games::default());
        let data = made(&[(0, "ReplicatedStorage", "ReplicatedStorage", 0), (1, "ModuleScript", "Greeter", 1), (1, "RemoteEvent", "Hi", 0)], &[SAMPLE]);
        let workers = Arc::new(Workers::none());
        let add = |who: &str| {
            games.add(who, data.clone(), Job::sample(), workers.clone(), |n| if n == 1 { Ok(()) } else { Err("counted wrong".into()) }).unwrap();
            while !games.list(Some(who), who)["working"].is_null() {
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        add("a");
        add("a");
        add("b");
        assert_eq!(games.list(Some("a"), "a")["games"].as_array().unwrap().len(), 2);
        assert_eq!(games.list(None, "a")["games"].as_array().unwrap().len(), 3);
        assert!(games.tree(1, Some("b")).is_err() && games.script(1, 1, Some("b")).is_err() && games.changes(1, 3, Some("a"), &workers).is_err());
        assert_eq!(games.tree(1, Some("a")).unwrap()["tree"].as_array().unwrap().len(), 3);
        assert!(games.script(1, 0, Some("a")).is_err() && games.script(1, 99, None).is_err());
        assert_eq!(games.changes(1, 2, Some("a"), &workers).unwrap()["changed"], json!([]));
        games.remove(1, Some("b"));
        assert!(games.tree(1, Some("a")).is_ok());
        games.clear(Some("a"));
        assert_eq!(games.list(None, "a")["games"].as_array().unwrap().len(), 1);
        assert!(games.add("a", b"nonsense".to_vec(), Job::sample(), workers.clone(), |_| Ok(())).is_err());
        assert!(games.add("a", data.clone(), Job::sample(), workers, |_| Err("not today".into())).is_err_and(|e| e == "not today"));
        assert!(games.list(None, "a")["working"].is_null());
    }
}
