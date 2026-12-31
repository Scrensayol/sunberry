// The whole games people have on the dashboard. In memory, like every script's source, and gone when
// the server stops, unless a master wants them on the disk (see saved.rs). Then the ones in memory are
// those that were looked at last.

use std::{
    collections::{HashMap, VecDeque},
    sync::{
        Arc, Condvar, Mutex, MutexGuard, OnceLock,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use serde_json::{Value, json};

use super::{
    Job, Outcome, Workers,
    accounts::Book,
    dashboard::Went,
    saved::{Head, Saved},
    sealed::{now, random},
    visible,
};
use crate::game::{self, Game, Id, Script, changes, does, find, links, links::How, links::Thing, project, source, source::Source};

/// What the games of one account, and everyone's together, can take in memory. The oldest go first
const EACH: usize = 96 << 20;
const TOGETHER: usize = 256 << 20;
/// How many different scripts a game can have
const MOST: usize = 20_000;
/// how much source all of its places have together, and the different ones (to follow what loads what
/// they're all looked at together, which takes many times as much)
const MOST_TEXT: usize = 256 << 20;
const MOST_SOURCE: usize = 48 << 20;
const LONGEST: Duration = Duration::from_secs(600);
/// and what comparing two can take
const COMPARING: Duration = Duration::from_secs(120);
/// About what each thing in a game's tree takes in memory
const NODE: usize = 320;
/// How many lines a search shows of each thing it found, and all together
const HITS: usize = 300;
const ALL_HITS: usize = 2000;
/// How many games are decompiled at the same moment, whoever's they are. The others wait
const AT_ONCE: usize = 2;
const DAY: u64 = 86400;
/// How long the next piece of a game that's being sent can take
const NEXT_PIECE: Duration = Duration::from_secs(120);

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
    // what each script fires, loads and so on, ready to be sent
    does: HashMap<Id, Value>,
    job: Job,
    size: usize,
}

/// What a master decided about games. 0 is no limit
#[derive(Clone, Default)]
pub struct Rules {
    disk: bool,
    /// what everyone's can take on the disk, in bytes
    all: u64,
    /// each account that exists, and what it can have
    accounts: HashMap<String, Room>,
}

#[derive(Clone, Copy, Default)]
struct Room {
    games: usize,
    bytes: u64,
}

impl Rules {
    pub fn of(book: &Book) -> Rules {
        let all = &book.settings;
        let mb = |mb: u32| u64::from(mb) * 1_000_000;
        let room = |a: &super::accounts::Account| match a.master {
            true => Room::default(),
            false => Room { games: a.limits.games_kept.unwrap_or(all.games_kept) as usize, bytes: mb(a.limits.games_mb.unwrap_or(all.games_mb)) },
        };
        Rules { disk: all.games_on_disk, all: mb(all.all_games_mb), accounts: book.accounts.iter().map(|a| (a.id.clone(), room(a))).collect() }
    }
}

// a game that arrives in pieces, straight from an executor
struct Coming {
    id: String,
    next: u32,
    data: Vec<u8>,
    at: Instant,
}

// the ones in memory, the one looked at last at the end, and the ones on the disk, the newest at the end
#[derive(Default)]
struct Shelf {
    open: VecDeque<Arc<Kept>>,
    saved: Vec<Saved>,
}

struct Work {
    done: AtomicUsize,
    total: AtomicUsize,
    failed: Mutex<Option<String>>,
    // whoever removed this account's games meant this one too
    dropped: AtomicBool,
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
    shelf: Mutex<Shelf>,
    // where they go on the disk, and what's allowed
    folder: Option<PathBuf>,
    rules: OnceLock<Box<dyn Fn() -> Option<Rules> + Send + Sync>>,
    // held by whoever moves them there or back
    moving: Mutex<()>,
    // and by whoever reads one from there: two people could want the same
    reading: Mutex<()>,
    coming: Mutex<HashMap<String, Coming>>,
    // the last one each account sent that way, and how that went: the answer can get lost
    came: Mutex<HashMap<String, (String, Result<(), String>)>>,
    // one at a time for each account
    working: Mutex<HashMap<String, Arc<Work>>>,
    running: Mutex<usize>,
    ended: Condvar,
    // what was looked at last: its scripts are asked for one by one
    compared: Mutex<Option<Arc<Compared>>>,
    // held by whoever compares two: it uses every core
    comparing: Mutex<()>,
    // when each game of the last day was sent, by whom and with how many scripts, and the file that
    // keeps it for after a restart
    sent: Mutex<Vec<(u64, String, usize)>>,
    file: Option<PathBuf>,
}

// one of the games being decompiled
struct Running<'a>(&'a Games);

impl Drop for Running<'_> {
    fn drop(&mut self) {
        *lock(&self.0.running) -= 1;
        self.0.ended.notify_one();
    }
}

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(|e| e.into_inner())
}

// browsers count text in pieces of 16 bits
fn width(text: &str) -> usize {
    text.chars().map(char::len_utf16).sum()
}

fn amount(bytes: u64) -> String {
    if bytes < 1_000_000 { format!("{} KB", bytes.div_ceil(1000)) } else { format!("{:.1} MB", bytes as f64 / 1e6) }
}

impl Shelf {
    fn has(&self, id: u64) -> bool {
        self.open.iter().any(|k| k.id == id) || self.is_saved(id)
    }

    fn is_saved(&self, id: u64) -> bool {
        self.saved.iter().any(|s| s.head.id == id)
    }

    // (on the disk, or when it's only in memory, there)
    fn unsaved(&self) -> impl Iterator<Item = &Arc<Kept>> {
        self.open.iter().filter(|k| !self.is_saved(k.id))
    }

    fn remove(&mut self, which: impl Fn(&str, u64) -> bool) {
        self.open.retain(|k| !which(&k.account, k.id));
        self.saved.retain(|s| {
            let goes = which(&s.head.account, s.head.id);
            if goes {
                s.remove();
            }
            !goes
        });
    }

    // the oldest go until everything fits
    fn tidy(&mut self, rules: Option<&Rules>) {
        if let Some(rules) = rules {
            self.remove(|account, _| !rules.accounts.contains_key(account));
            for (account, room) in &rules.accounts {
                loop {
                    let theirs = || self.saved.iter().filter(|s| s.head.account == *account);
                    if (room.games == 0 || theirs().count() <= room.games) && (room.bytes == 0 || theirs().map(|s| s.bytes).sum::<u64>() <= room.bytes) {
                        break;
                    }
                    let Some(oldest) = theirs().next().map(|s| s.head.id) else { break };
                    self.remove(|_, id| id == oldest);
                }
                loop {
                    let theirs = || self.unsaved().filter(|k| k.account == *account);
                    if (room.games == 0 || theirs().count() <= room.games) && (room.bytes == 0 || theirs().map(|k| k.size as u64).sum::<u64>() <= room.bytes) {
                        break;
                    }
                    let Some(oldest) = theirs().min_by_key(|k| k.added).map(|k| k.id) else { break };
                    self.remove(|_, id| id == oldest);
                }
            }
            // (whoever has the most loses the oldest: nobody can push out what others have)
            while rules.all > 0 && self.saved.iter().map(|s| s.bytes).sum::<u64>() > rules.all {
                let mut each = HashMap::<&str, u64>::new();
                self.saved.iter().for_each(|s| *each.entry(&s.head.account).or_default() += s.bytes);
                let most = each.into_iter().max_by_key(|e| (e.1, e.0)).unwrap().0;
                let oldest = self.saved.iter().find(|s| s.head.account == most).unwrap().head.id;
                self.remove(|_, id| id == oldest);
            }
        }
        // what's in memory, where the last one always stays
        let last = self.open.back().cloned();
        let goes = |shelf: &Shelf, account: &str| {
            let theirs = || shelf.open.iter().enumerate().filter(|(_, k)| k.account == account && !last.as_ref().is_some_and(|l| Arc::ptr_eq(l, k)));
            // (one that's on the disk too isn't lost)
            theirs().find(|(_, k)| shelf.is_saved(k.id)).or_else(|| theirs().next()).map(|(at, _)| at)
        };
        if let Some(account) = last.as_ref().map(|l| l.account.clone()) {
            while self.open.iter().filter(|k| k.account == account).map(|k| k.size).sum::<usize>() > EACH {
                let Some(at) = goes(self, &account) else { break };
                self.open.remove(at);
            }
        }
        while self.open.iter().map(|k| k.size).sum::<usize>() > TOGETHER && self.open.len() > 1 {
            if let Some(at) = self.open.iter().take(self.open.len() - 1).position(|k| self.is_saved(k.id)) {
                self.open.remove(at);
                continue;
            }
            let mut each = HashMap::<&str, usize>::new();
            self.open.iter().for_each(|k| *each.entry(&k.account).or_default() += k.size);
            let mut most = each.into_iter().collect::<Vec<_>>();
            most.sort_by_key(|e| std::cmp::Reverse((e.1, e.0)));
            let Some(at) = most.iter().find_map(|e| goes(self, e.0)) else { break };
            self.open.remove(at);
        }
    }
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
        let does = |i: usize| {
            let (id, script) = (shown[i], &scripts[game.nodes[shown[i]].code.unwrap()]);
            does::told(&does::does(&script.text, &script.source, Some((&game, &links, id))))
        };
        let does = shown.iter().copied().zip(game::each(shown.len(), does)).filter(|d| d.1 != json!([])).collect();
        // (only as much of it as is needed to show a link)
        scripts.iter_mut().for_each(|s| s.source = Source { tokens: std::mem::take(&mut s.source.tokens), ..Source::default() });
        let size = scripts.iter().map(|s| s.text.len() + s.source.tokens.len() * size_of::<source::Token>()).sum::<usize>()
            + game.codes.iter().map(Vec::len).sum::<usize>()
            + game.nodes.len() * NODE
            + links.uses.len() * size_of::<links::Use>();
        if size > EACH {
            return Err("That game is too big to keep here.".into());
        }
        Ok(Kept { id, account: account.into(), added: now(), game, scripts, shown, copies, links, functions, does, job, size })
    }

    fn text(&self, id: Id) -> &str {
        &self.scripts[self.game.nodes[id].code.unwrap()].text
    }

    // (they're in order)
    fn is_shown(&self, id: Id) -> bool {
        self.shown.binary_search(&id).is_ok()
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

    fn head(&self) -> Head {
        Head { id: self.id, account: self.account.clone(), added: self.added, place: self.game.place, version: self.game.version, time: self.game.time, about: self.about() }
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
                out.push(json!([at, above, n.class, shown(&n.name), is_shown.contains(&at), n.outside, n.context]));
            }
        }
        out.into()
    }

    fn script(&self, id: Id) -> Result<Value, String> {
        let id = self.original(id);
        if !self.is_shown(id) {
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
            "node": id, "path": self.game.path(id), "class": self.game.nodes[id].class, "context": self.game.nodes[id].context, "does": self.does.get(&id).unwrap_or(&json!([])), "text": script.text, "outcome": script.outcome, "links": lines,
            "used": uses.take(HITS).map(|u| json!([u.script, u.line, self.game.path(u.script)])).collect::<Vec<_>>(), "copies": copies.take(50).collect::<Vec<_>>(),
        }))
    }

    fn find(&self, what: &str) -> Value {
        let groups = find::find(&self.game, &self.scripts, &self.links, &self.shown, what);
        // (the text of each script once, not once a line)
        let mut lines = HashMap::<Id, Vec<&str>>::new();
        let mut left = ALL_HITS;
        for g in groups.iter().take(HITS) {
            for h in g.hits.iter().take(HITS.min(left)) {
                lines.entry(h.script).or_insert_with(|| self.text(h.script).lines().collect());
            }
            left -= g.hits.len().min(HITS).min(left);
        }
        let mut left = ALL_HITS;
        let hit = |h: &find::Hit| {
            let line = lines[&h.script].get(h.line).copied().unwrap_or_default().trim();
            json!([h.script, h.line, h.how.title(), self.game.path(h.script), line.chars().take(200).collect::<String>()])
        };
        let group = |g: &find::Group| {
            let node = match &g.thing {
                Some(Thing::Node(id) | Thing::Member(id, _)) => Some(*id),
                _ => None,
            };
            let few = HITS.min(left);
            left -= g.hits.len().min(few);
            json!({
                "title": g.thing.as_ref().map(|t| find::name(&self.game, t)), "class": node.filter(|_| matches!(g.thing, Some(Thing::Node(_)))).map(|n| &self.game.nodes[n].class),
                "node": node.map(|n| self.original(n)).filter(|&n| self.is_shown(n)), "count": g.hits.len(), "hits": g.hits.iter().take(few).map(hit).collect::<Vec<_>>(),
            })
        };
        groups.iter().take(HITS).map(group).collect()
    }

    fn files(&self) -> Result<Value, String> {
        project::files(&self.game, &self.scripts).map(|f| json!(f)).map_err(|e| e.to_string())
    }
}

impl Games {
    /// `dir`: where the last day's games are counted, and where they're kept when that's wanted
    pub fn open(dir: &Path) -> Games {
        let (file, folder) = (dir.join("games-today.json"), dir.join("games"));
        let sent = std::fs::read(&file).ok().and_then(|f| serde_json::from_slice(&f).ok()).unwrap_or_default();
        let shelf = Shelf { saved: Saved::all(&folder), ..Shelf::default() };
        Games { sent: Mutex::new(sent), file: Some(file), folder: Some(folder), shelf: Mutex::new(shelf), ..Games::default() }
    }

    /// `rules`: what a master wants right now, none when nobody can say
    pub fn follow(&self, rules: impl Fn() -> Option<Rules> + Send + Sync + 'static) {
        let _ = self.rules.set(Box::new(rules));
        self.apply();
    }

    fn rules(&self) -> Option<Rules> {
        self.rules.get().and_then(|r| r())
    }

    /// After something about them changed: moves games to the disk or removes them there, and
    /// whatever doesn't fit anymore. Can take a while
    pub fn apply(&self) {
        let _moving = lock(&self.moving);
        let Some(rules) = self.rules() else { return };
        if rules.disk {
            let waiting = lock(&self.shelf).unsaved().cloned().collect::<Vec<_>>();
            for kept in waiting {
                let Some(mut saved) = self.save(&kept) else { continue };
                let mut shelf = lock(&self.shelf);
                // (someone may have removed it meanwhile)
                if shelf.open.iter().any(|k| Arc::ptr_eq(k, &kept)) && !shelf.is_saved(kept.id) && saved.keep().is_ok() {
                    shelf.saved.push(saved);
                    shelf.saved.sort_by_key(|s| s.head.added);
                } else {
                    saved.remove();
                }
            }
        } else {
            let gone = std::mem::take(&mut lock(&self.shelf).saved);
            gone.iter().for_each(Saved::remove);
        }
        lock(&self.shelf).tidy(Some(&rules));
        self.forget_compared();
    }

    // (when it can't, the game stays in memory)
    fn save(&self, kept: &Kept) -> Option<Saved> {
        let folder = self.folder.as_ref()?;
        let write = || {
            std::fs::create_dir_all(folder)?;
            #[cfg(unix)]
            std::fs::set_permissions(folder, std::os::unix::fs::PermissionsExt::from_mode(0o700))?;
            Saved::write(folder, kept.head(), &kept.job, &kept.game, &kept.scripts)
        };
        write().inspect_err(|e| tracing::warn!("a game can't be kept on the disk: {e}")).ok()
    }

    /// How many there are, and what they take on the disk or else in memory
    pub fn used(&self, only: Option<&str>) -> Value {
        let shelf = lock(&self.shelf);
        let mine = |account: &str| only.is_none_or(|o| o == account);
        let saved = shelf.saved.iter().filter(|s| mine(&s.head.account)).map(|s| s.bytes);
        let sizes = saved.chain(shelf.unsaved().filter(|k| mine(&k.account)).map(|k| k.size as u64)).collect::<Vec<_>>();
        json!({ "games": sizes.len(), "bytes": sizes.iter().sum::<u64>() })
    }

    /// How many games someone sent in the last day
    pub fn sent_today(&self, account: &str) -> usize {
        let since = now().saturating_sub(DAY);
        lock(&self.sent).iter().filter(|s| s.0 >= since && s.1 == account).count()
    }

    /// The next piece of a game that's sent bit by bit: the bytecode of its scripts, one after
    /// another. `id`: which game, made up by whoever sends it. `most`: how big it can get
    pub fn piece(self: &Arc<Self>, account: &str, id: &str, part: u32, data: &[u8], most: usize) -> Result<(), String> {
        let mut coming = lock(&self.coming);
        coming.retain(|_, c| c.at.elapsed() < NEXT_PIECE);
        if part == 0 && coming.get(account).is_none_or(|c| c.id != id) {
            if self.busy(account) {
                return Err("Another game of yours is still being decompiled.".into());
            }
            coming.insert(account.into(), Coming { id: id.into(), next: 0, data: Vec::new(), at: Instant::now() });
            // (what someone never finishes doesn't stay around)
            let (games, account, id) = (Arc::downgrade(self), account.to_string(), id.to_string());
            std::thread::spawn(move || {
                loop {
                    std::thread::sleep(NEXT_PIECE);
                    let Some(games) = games.upgrade() else { return };
                    let mut coming = lock(&games.coming);
                    coming.retain(|_, c| c.at.elapsed() < NEXT_PIECE);
                    if coming.get(&account).is_none_or(|c| c.id != id) {
                        return;
                    }
                }
            });
        }
        let all = coming.values().map(|c| c.data.len()).sum::<usize>();
        let c = coming.get_mut(account).filter(|c| c.id == id).ok_or("That took too long, or another game was sent meanwhile.")?;
        c.at = Instant::now();
        // (sent again, because the answer got lost)
        if part + 1 == c.next {
            return Ok(());
        }
        if part != c.next {
            return Err("A piece of that game is missing.".into());
        }
        if c.data.len() + data.len() > most.min(EACH) || all + data.len() > TOGETHER {
            coming.remove(account);
            return Err("That game is too big to keep here.".into());
        }
        c.data.extend_from_slice(data);
        c.next += 1;
        Ok(())
    }

    /// The game those pieces make, with what comes last: everything about it but the bytecode
    pub fn pieces(&self, account: &str, id: &str, part: u32, index: &[u8]) -> Result<Vec<u8>, String> {
        let mut coming = lock(&self.coming);
        if !coming.get(account).is_some_and(|c| c.id == id && c.next == part) {
            return Err("A piece of that game is missing.".into());
        }
        let codes = coming.remove(account).unwrap().data;
        drop(coming);
        Ok([game::whole(index), codes].concat())
    }

    pub fn came(&self, account: &str, id: &str) -> Option<Result<(), String>> {
        lock(&self.came).get(account).filter(|c| c.0 == id).map(|c| c.1.clone())
    }

    pub fn went(&self, account: &str, id: &str, how: Result<(), String>) {
        lock(&self.came).insert(account.into(), (id.into(), how));
    }

    fn busy(&self, account: &str) -> bool {
        lock(&self.working).get(account).is_some_and(|w| lock(&w.failed).is_none())
    }

    /// When each script of an account's games of the last day came
    pub fn today(&self, account: &str) -> Vec<u64> {
        let since = now().saturating_sub(DAY);
        lock(&self.sent).iter().filter(|s| s.0 >= since && s.1 == account).flat_map(|s| std::iter::repeat_n(s.0, s.2)).collect()
    }

    fn remember(&self, account: &str, scripts: usize) {
        let mut sent = lock(&self.sent);
        let since = now().saturating_sub(DAY);
        sent.retain(|s| s.0 >= since);
        sent.push((now(), account.into(), scripts));
        if let Some(file) = &self.file {
            let write = |file: &Path| -> Result<(), std::io::Error> {
                let new = file.with_extension("new");
                std::fs::write(&new, serde_json::to_string(&*sent)?)?;
                std::fs::rename(new, file)
            };
            if let Err(e) = write(file) {
                tracing::warn!("the file that counts games can't be written: {e}");
            }
        }
    }

    /// Starts decompiling a game, in the background: it can take longer than a request may. `went`:
    /// told about each script when they're done
    pub fn add(self: &Arc<Self>, account: &str, data: Vec<u8>, job: Job, workers: Arc<Workers>, counted: impl FnOnce(usize) -> Result<(), String>, went: impl FnOnce(Vec<Went>) + Send + 'static) -> Result<(), String> {
        let work = Arc::new(Work { done: AtomicUsize::new(0), total: AtomicUsize::new(0), failed: Mutex::new(None), dropped: AtomicBool::new(false) });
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
            _ if game.nodes.len() * NODE + data.len() > EACH => Err("That game is too big to keep here.".into()),
            n => counted(n).map(|()| {
                self.remember(account, n);
                game
            }),
        });
        let game = match ready {
            Ok(game) => game,
            Err(why) => {
                self.done(account, &work);
                return Err(why);
            }
        };
        drop(data);
        work.total.store(game.codes.len(), Ordering::Relaxed);
        let (games, account) = (self.clone(), account.to_string());
        std::thread::spawn(move || {
            let running = games.running();
            let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let until = Instant::now() + LONGEST;
                let (text, all) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
                let run = |bytecode: &[u8], job: &Job| {
                    let started = Instant::now();
                    let done = match () {
                        _ if work.dropped.load(Ordering::Relaxed) || text.load(Ordering::Relaxed) > MOST_SOURCE => (String::new(), Outcome::Refused),
                        _ if Instant::now() >= until => ("-- sunberry: this game took too long\n".into(), Outcome::Refused),
                        _ => workers.run(bytecode, job, &account),
                    };
                    text.fetch_add(done.0.len(), Ordering::Relaxed);
                    work.done.fetch_add(1, Ordering::Relaxed);
                    lock(&all).push(Went { name: job.name.clone(), bytes_in: bytecode.len(), bytes_out: done.0.len(), lines: done.0.lines().count(), took: started.elapsed(), outcome: done.1 });
                    done
                };
                let scripts = game::decompile(&game, run, &job);
                if text.into_inner() > MOST_SOURCE {
                    return Err("That game has too much source.".into());
                }
                if !work.dropped.load(Ordering::Relaxed) {
                    went(all.into_inner().unwrap_or_else(|e| e.into_inner()));
                }
                // (counting up would tell how many games others have)
                let id = u64::from_le_bytes(random().map_err(|e| e.to_string())?) >> 16;
                Kept::new(id, &account, game, scripts, job)
            }));
            drop(running);
            match made {
                Ok(Err(why)) => *lock(&work.failed) = Some(why),
                Ok(Ok(kept)) => match games.keep(kept, &work) {
                    Ok(()) => games.done(&account, &work),
                    Err(why) => *lock(&work.failed) = Some(why),
                },
                Err(_) => *lock(&work.failed) = Some("That game broke the decompiler.".into()),
            }
        });
        Ok(())
    }

    fn running(&self) -> Running<'_> {
        let mut running = self.ended.wait_while(lock(&self.running), |r| *r >= AT_ONCE).unwrap_or_else(|e| e.into_inner());
        *running += 1;
        Running(self)
    }

    fn done(&self, account: &str, work: &Arc<Work>) {
        let mut working = lock(&self.working);
        if working.get(account).is_some_and(|w| Arc::ptr_eq(w, work)) {
            working.remove(account);
        }
    }

    fn keep(&self, kept: Kept, work: &Work) -> Result<(), String> {
        let rules = self.rules();
        let mut saved = if rules.as_ref().is_some_and(|r| r.disk) { self.save(&kept) } else { None };
        let mut shelf = lock(&self.shelf);
        // (they may have changed while it was written)
        let rules = self.rules();
        // (looked at with the shelf held, which is what `clear` empties after saying so)
        let gone = work.dropped.load(Ordering::Relaxed) || rules.as_ref().is_some_and(|r| !r.accounts.contains_key(&kept.account));
        let room = rules.as_ref().map_or(0, |r| {
            let own = r.accounts.get(&kept.account).map_or(0, |a| a.bytes);
            let all = if saved.is_some() { r.all } else { 0 };
            if own == 0 || all == 0 { own.max(all) } else { own.min(all) }
        });
        let size = saved.as_ref().map_or(kept.size as u64, |s| s.bytes);
        if gone || room > 0 && size > room {
            saved.iter().for_each(Saved::remove);
            return if gone { Ok(()) } else { Err(format!("That game takes {} here, and there's only room for {}.", amount(size), amount(room))) };
        }
        if !rules.as_ref().is_some_and(|r| r.disk) || saved.as_mut().is_some_and(|s| s.keep().is_err()) {
            saved.take().iter().for_each(Saved::remove);
        }
        shelf.saved.extend(saved);
        shelf.open.push_back(Arc::new(kept));
        shelf.tidy(rules.as_ref());
        drop(shelf);
        self.forget_compared();
        Ok(())
    }

    // the last comparison goes with its games
    fn forget_compared(&self) {
        let shelf = lock(&self.shelf);
        let mut compared = lock(&self.compared);
        if compared.as_ref().is_some_and(|c| !shelf.has(c.old.id) || !shelf.has(c.new.id)) {
            *compared = None;
        }
    }

    fn get(&self, id: u64, only: Option<&str>) -> Result<Arc<Kept>, String> {
        const GONE: &str = "That game isn't kept anymore. Send it again to see it.";
        let here = || {
            let mut shelf = lock(&self.shelf);
            let at = shelf.open.iter().position(|k| k.id == id && only.is_none_or(|o| o == k.account))?;
            let kept = shelf.open.remove(at)?;
            shelf.open.push_back(kept.clone());
            Some(kept)
        };
        let there = || lock(&self.shelf).saved.iter().find(|s| s.head.id == id && only.is_none_or(|o| o == s.head.account)).map(Saved::path);
        if let Some(kept) = here() {
            return Ok(kept);
        }
        there().ok_or(GONE)?;
        let _reading = lock(&self.reading);
        if let Some(kept) = here() {
            return Ok(kept);
        }
        let read = Saved::read(&there().ok_or(GONE)?).map_err(|e| e.to_string()).and_then(|(head, job, game, scripts)| Kept::new(head.id, &head.account, game, scripts, job).map(|k| Kept { added: head.added, ..k }));
        let kept = Arc::new(read.map_err(|e| {
            tracing::warn!("a game on the disk can't be read: {e}");
            format!("That game can't be read from the disk: {e}")
        })?);
        let mut shelf = lock(&self.shelf);
        // (removed while it was read)
        if !shelf.is_saved(id) {
            return Err(GONE.into());
        }
        shelf.open.push_back(kept.clone());
        shelf.tidy(None);
        Ok(kept)
    }

    /// `me`: whose work to tell about
    pub fn list(&self, only: Option<&str>, me: &str) -> Value {
        let mut list = {
            let shelf = lock(&self.shelf);
            let mine = |account: &str| only.is_none_or(|o| o == account);
            let saved = shelf.saved.iter().filter(|s| mine(&s.head.account)).map(|s| (s.head.added, s.head.about.clone(), s.bytes, true));
            saved.chain(shelf.unsaved().filter(|k| mine(&k.account)).map(|k| (k.added, k.about(), k.size as u64, false))).collect::<Vec<_>>()
        };
        // (the newest first, also of two from the same second)
        list.reverse();
        list.sort_by_key(|g| std::cmp::Reverse(g.0));
        let games = list.into_iter().map(|(_, mut about, bytes, saved)| {
            about["bytes"] = bytes.into();
            about["saved_here"] = saved.into();
            about
        });
        let sending = lock(&self.coming).get(me).filter(|c| c.at.elapsed() < NEXT_PIECE).map(|c| c.data.len());
        let mut working = lock(&self.working);
        let failed = working.get(me).and_then(|w| lock(&w.failed).clone());
        // (told once)
        if failed.is_some() {
            working.remove(me);
        }
        let going = working.get(me).map(|w| json!({ "done": w.done.load(Ordering::Relaxed), "total": w.total.load(Ordering::Relaxed) }));
        json!({ "games": games.collect::<Vec<_>>(), "working": going, "failed": failed, "sending": sending })
    }

    pub fn tree(&self, id: u64, only: Option<&str>) -> Result<Value, String> {
        let kept = self.get(id, only)?;
        let others = {
            let shelf = lock(&self.shelf);
            let all = shelf.saved.iter().map(|s| (s.head.id, s.head.place, s.head.version, s.head.time, &s.head.account));
            let all = all.chain(shelf.unsaved().map(|k| (k.id, k.game.place, k.game.version, k.game.time, &k.account)));
            all.filter(|o| o.0 != id && o.1 == kept.game.place && only.is_none_or(|only| only == o.4)).map(|o| json!([o.0, o.2, o.3])).collect::<Vec<_>>()
        };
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
        self.drop_all(|account, k| k == id && only.is_none_or(|o| o == account));
    }

    /// Every game of an account, everyone's when left out
    pub fn clear(&self, account: Option<&str>) {
        // (also what's still being decompiled)
        lock(&self.working).retain(|of, work| {
            let stays = account.is_some_and(|a| a != of);
            if !stays {
                work.dropped.store(true, Ordering::Relaxed);
            }
            stays
        });
        lock(&self.coming).retain(|of, _| account.is_some_and(|a| a != of));
        self.drop_all(|of, _| account.is_none_or(|a| a == of));
    }

    fn drop_all(&self, which: impl Fn(&str, u64) -> bool) {
        lock(&self.shelf).remove(which);
        self.forget_compared();
    }

    // takes a while the first time
    fn compare(&self, old: u64, new: u64, only: Option<&str>, workers: &Workers) -> Result<Arc<Compared>, String> {
        let (old, new) = (self.get(old, only)?, self.get(new, only)?);
        let last = || lock(&self.compared).as_ref().filter(|c| c.old.id == old.id && c.new.id == new.id).cloned();
        if let Some(done) = last() {
            return Ok(done);
        }
        let _comparing = lock(&self.comparing);
        if let Some(done) = last() {
            return Ok(done);
        }
        let until = Instant::now() + COMPARING;
        let run = |bytecode: &[u8], job: &Job| if Instant::now() < until { workers.run(bytecode, job, &new.account) } else { ("-- sunberry: this took too long\n".into(), Outcome::Refused) };
        let read = |kept: &Kept| game::each(kept.scripts.len(), |i| Script::new(kept.scripts[i].text.clone(), kept.scripts[i].outcome));
        let same = old.job.options == new.job.options && old.job.core == new.job.core;
        let before = if same { read(&old) } else { game::decompile(&old.game, run, &Job { encode_key: old.job.encode_key, ..new.job.clone() }) };
        let after = read(&new);
        let changes = changes::changes(&old.game, &before, &new.game, &after, |code, names| game::again(&new.game, code, names, run, &new.job));
        if Instant::now() >= until {
            return Err("Comparing these takes too long.".into());
        }
        let done = Arc::new(Compared { old: old.clone(), new: new.clone(), before: before.into_iter().map(|s| s.text).collect(), changes });
        // (unless one of them was removed meanwhile)
        let shelf = lock(&self.shelf);
        if shelf.has(old.id) && shelf.has(new.id) {
            *lock(&self.compared) = Some(done.clone());
        }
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

    fn folder() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("sunberry-games-{:x}", u64::from_le_bytes(random().unwrap())));
        std::fs::create_dir(&dir).unwrap();
        dir
    }

    fn sent(games: &Arc<Games>, who: &str, data: &[u8]) -> Result<u64, String> {
        games.add(who, data.to_vec(), Job::sample(), Arc::new(Workers::none()), |_| Ok(()), |_| ()).unwrap();
        loop {
            let list = games.list(Some(who), who);
            if let Some(why) = list["failed"].as_str() {
                return Err(why.into());
            }
            if list["working"].is_null() {
                return Ok(list["games"][0]["id"].as_u64().unwrap());
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn rules(disk: bool, all: u64, accounts: &[(&str, usize, u64)]) -> Rules {
        Rules { disk, all, accounts: accounts.iter().map(|a| (a.0.to_string(), Room { games: a.1, bytes: a.2 })).collect() }
    }

    // games whose rules a test can change
    fn ruled(dir: &Path, first: Rules) -> (Arc<Games>, impl Fn(Rules) + use<>) {
        let (games, now) = (Arc::new(Games::open(dir)), Arc::new(Mutex::new(first)));
        let read = now.clone();
        games.follow(move || Some(lock(&read).clone()));
        let to = games.clone();
        (games, move |rules| { *lock(&now) = rules; to.apply() })
    }

    fn ids(games: &Games, who: &str) -> Vec<u64> {
        games.list(Some(who), who)["games"].as_array().unwrap().iter().map(|g| g["id"].as_u64().unwrap()).collect()
    }

    fn files(dir: &Path) -> usize {
        std::fs::read_dir(dir.join("games")).map_or(0, Iterator::count)
    }

    fn small() -> Vec<u8> {
        made(&[(0, "ReplicatedStorage", "ReplicatedStorage", 0), (1, "ModuleScript", "Greeter", 1)], &[SAMPLE])
    }

    #[test]
    fn on_the_disk() {
        let dir = folder();
        let on = rules(true, 0, &[("a", 0, 0), ("b", 0, 0)]);
        let (games, _) = ruled(&dir, on.clone());
        let (one, two) = (sent(&games, "a", &small()).unwrap(), sent(&games, "b", &small()).unwrap());
        assert_eq!(files(&dir), 2);
        let before = (games.tree(one, Some("a")).unwrap(), games.script(one, 1, None).unwrap());
        // the next start has them
        let (games, set) = ruled(&dir, on);
        assert!(lock(&games.shelf).open.is_empty());
        assert!(games.tree(one, Some("b")).is_err());
        assert_eq!((games.tree(one, Some("a")).unwrap(), games.script(one, 1, Some("a")).unwrap()), before);
        assert_eq!(games.changes(one, two, None, &Workers::none()).unwrap()["changed"], json!([]));
        #[cfg(unix)]
        for file in std::fs::read_dir(dir.join("games")).unwrap() {
            assert_eq!(std::os::unix::fs::PermissionsExt::mode(&file.unwrap().metadata().unwrap().permissions()) & 0o777, 0o600);
        }
        games.remove(one, Some("b"));
        assert_eq!(files(&dir), 2);
        games.remove(one, Some("a"));
        assert!(files(&dir) == 1 && games.tree(one, None).is_err());
        // an account that's gone takes its games along
        set(rules(true, 0, &[("a", 0, 0)]));
        assert!(files(&dir) == 0 && ids(&games, "b").is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn to_the_disk_and_back() {
        let dir = folder();
        let who = [("a", 0, 0)];
        let (games, set) = ruled(&dir, rules(false, 0, &who));
        let one = sent(&games, "a", &small()).unwrap();
        assert_eq!(files(&dir), 0);
        set(rules(true, 0, &who));
        assert!(files(&dir) == 1 && ids(&games, "a") == [one]);
        // (still in memory)
        set(rules(false, 0, &who));
        assert!(files(&dir) == 0 && ids(&games, "a") == [one]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_oldest_go_first() {
        for disk in [true, false] {
            let dir = folder();
            let (games, set) = ruled(&dir, rules(disk, 0, &[("a", 2, 0), ("b", 0, 0)]));
            let all = (0..3).map(|_| sent(&games, "a", &small()).unwrap()).collect::<Vec<_>>();
            let other = sent(&games, "b", &small()).unwrap();
            assert_eq!(ids(&games, "a").len(), 2);
            assert!(!ids(&games, "a").contains(&all[0]) && ids(&games, "b") == [other]);
            let each = games.used(Some("b"))["bytes"].as_u64().unwrap();
            set(rules(disk, 0, &[("a", 0, each + each / 2), ("b", 0, 0)]));
            assert!(ids(&games, "a") == [all[2]] && ids(&games, "b") == [other], "{disk}");
            // one that never fits says so and pushes nothing out
            set(rules(disk, 0, &[("a", 0, 0), ("b", 0, 0)]));
            let small_room = rules(disk, 0, &[("a", 0, each + each / 2), ("b", 0, 0)]);
            set(small_room);
            let big = made(&(0..40).map(|i| (0, "ModuleScript", ["A", "B"][i % 2], i + 1)).collect::<Vec<_>>(), &(0..40).map(|_| SAMPLE).collect::<Vec<_>>());
            assert!(sent(&games, "a", &big).is_err_and(|e| e.contains("only room for")));
            assert_eq!(ids(&games, "a"), [all[2]]);
            if disk {
                // everyone's: whoever has the most loses the oldest
                set(rules(disk, 0, &[("a", 0, 0), ("b", 0, 0)]));
                let newer = sent(&games, "a", &small()).unwrap();
                set(rules(disk, each * 5 / 2, &[("a", 0, 0), ("b", 0, 0)]));
                assert!(ids(&games, "a") == [newer] && ids(&games, "b") == [other]);
                assert_eq!(files(&dir), 2);
            }
            std::fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn damaged_files() {
        let dir = folder();
        let on = rules(true, 0, &[("a", 0, 0)]);
        let (games, _) = ruled(&dir, on.clone());
        let id = sent(&games, "a", &small()).unwrap();
        let file = dir.join("games").join(format!("{id}.game"));
        let good = std::fs::read(&file).unwrap();
        std::fs::write(dir.join("games/1.new"), b"half").unwrap();
        for bad in [&good[..good.len() - 9], &good[..20], b""] {
            std::fs::write(&file, bad).unwrap();
            let (games, _) = ruled(&dir, on.clone());
            assert!(games.tree(id, None).is_err());
        }
        assert_eq!(files(&dir), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn in_pieces() {
        let games = Arc::new(Games::default());
        let data = made(&[(0, "ModuleScript", "A", 1), (0, "ModuleScript", "B", 2)], &[SAMPLE, b"other"]);
        let size = u32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
        let (index, codes) = (&data[12..12 + size], &data[12 + size..]);
        let most = 1 << 20;
        for (i, piece) in codes.chunks(100).enumerate() {
            games.piece("a", "x", i as u32, piece, most).unwrap();
            // (sent once more)
            games.piece("a", "x", i as u32, piece, most).unwrap();
        }
        let parts = codes.chunks(100).count() as u32;
        assert_eq!(games.list(None, "a")["sending"], json!(codes.len()));
        assert!(games.piece("a", "x", parts + 1, b"", most).is_err() && games.piece("b", "x", 1, b"", most).is_err());
        assert!(games.pieces("b", "x", parts, index).is_err() && games.pieces("a", "y", parts, index).is_err() && games.pieces("a", "x", parts + 1, index).is_err());
        assert!(games.pieces("a", "x", parts, index).unwrap() == data);
        assert!(games.pieces("a", "x", parts, index).is_err());
        games.piece("a", "z", 0, b"12345", 4).unwrap_err();
        assert!(games.list(None, "a")["sending"].is_null());
    }

    #[test]
    fn whose_games_they_are() {
        let games = Arc::new(Games::default());
        let data = made(&[(0, "ReplicatedStorage", "ReplicatedStorage", 0), (1, "ModuleScript", "Greeter", 1), (1, "RemoteEvent", "Hi", 0)], &[SAMPLE]);
        let workers = Arc::new(Workers::none());
        let add = |who: &str| {
            games.add(who, data.clone(), Job::sample(), workers.clone(), |n| if n == 1 { Ok(()) } else { Err("counted wrong".into()) }, |w| assert_eq!(w.len(), 1)).unwrap();
            while !games.list(Some(who), who)["working"].is_null() {
                std::thread::sleep(Duration::from_millis(5));
            }
            games.list(Some(who), who)["games"][0]["id"].as_u64().unwrap()
        };
        let (first, second, third) = (add("a"), add("a"), add("b"));
        assert_eq!(games.list(Some("a"), "a")["games"].as_array().unwrap().len(), 2);
        assert_eq!(games.list(None, "a")["games"].as_array().unwrap().len(), 3);
        assert!(games.tree(first, Some("b")).is_err() && games.script(first, 1, Some("b")).is_err() && games.changes(first, third, Some("a"), &workers).is_err());
        assert_eq!(games.tree(first, Some("a")).unwrap()["tree"].as_array().unwrap().len(), 3);
        assert!(games.script(first, 0, Some("a")).is_err() && games.script(first, 99, None).is_err());
        assert_eq!(games.changes(first, second, Some("a"), &workers).unwrap()["changed"], json!([]));
        games.remove(first, Some("b"));
        assert!(games.tree(first, Some("a")).is_ok());
        games.clear(Some("a"));
        assert_eq!(games.list(None, "a")["games"].as_array().unwrap().len(), 1);
        assert!(games.add("a", b"nonsense".to_vec(), Job::sample(), workers.clone(), |_| Ok(()), |_| ()).is_err());
        assert!(games.add("a", data.clone(), Job::sample(), workers, |_| Err("not today".into()), |_| ()).is_err_and(|e| e == "not today"));
        assert!(games.list(None, "a")["working"].is_null());
    }

    #[test]
    fn what_is_removed_stays_away() {
        let games = Arc::new(Games::default());
        let tree = (0..200).map(|i| (0, "ModuleScript", "A", i + 1)).collect::<Vec<_>>();
        let data = made(&tree, &[SAMPLE; 200]);
        let workers = Arc::new(Workers::none());
        for who in [None, Some("a")] {
            games.add("a", data.clone(), Job::sample(), workers.clone(), |_| Ok(()), |_| ()).unwrap();
            games.clear(who);
            assert!(games.list(None, "a")["working"].is_null());
            while Arc::strong_count(&games) > 1 {
                std::thread::sleep(Duration::from_millis(5));
            }
            assert_eq!(games.list(None, "a")["games"], json!([]));
        }
    }

    #[test]
    fn counted_after_a_restart() {
        let dir = folder();
        let games = Games::open(&dir);
        games.remember("a", 3);
        games.remember("b", 1);
        games.remember("a", 2);
        assert_eq!(games.today("a").len(), 5);
        assert_eq!(Games::open(&dir).today("a").len(), 5);
        assert!(Games::open(&dir).today("c").is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn nobody_pushes_others_out() {
        let games = Games::default();
        let work = Work { done: AtomicUsize::new(0), total: AtomicUsize::new(0), failed: Mutex::new(None), dropped: AtomicBool::new(false) };
        let keep = |id: u64, who: &str, mb: usize| {
            let game = Game::read(&made(&[(0, "ModuleScript", "A", 1)], &[SAMPLE])).unwrap();
            let kept = Kept::new(id, who, game, vec![Script::new(String::new(), Outcome::Exact)], Job::sample()).unwrap();
            games.keep(Kept { size: mb << 20, ..kept }, &work).unwrap();
        };
        keep(1, "small", 5);
        for (i, who) in ["a", "b", "c", "a", "b", "c"].into_iter().enumerate() {
            keep(i as u64 + 2, who, 90);
        }
        let left = lock(&games.shelf).open.iter().map(|k| (k.id, k.account.clone())).collect::<Vec<_>>();
        assert!(left.contains(&(1, "small".into())) && left.len() == 3, "{left:?}");
    }
}
