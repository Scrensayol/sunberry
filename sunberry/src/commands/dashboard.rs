// The dashboard of `serve --dashboard`: a page that shows what the server has decompiled.
//
// The page itself holds nothing private and anyone can load it. What it shows is only sent
// encrypted, to someone who signed in (see session.rs).

use std::{
    collections::VecDeque,
    fs::File,
    io::{BufRead, BufReader, BufWriter, Error, Write},
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use axum::{
    body::Bytes,
    http::{StatusCode, header},
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tracing::warn;

use super::{
    Decompiled, Outcome,
    accounts::{Settings, open_private},
    options::Options,
    rename::placeholder,
    sealed::random,
};

// how many decompiles are remembered, and how much of their source
const MAX_ENTRIES: usize = 20_000;
const MAX_SOURCE: usize = 32 << 20;
const MAX_NAME: usize = 200;
// what remembering a script takes besides its text, more or less
const EXTRA: usize = 256;

#[derive(Clone, Serialize, Deserialize)]
struct Entry {
    #[serde(skip)]
    id: u64,
    // seconds since 1970
    time: u64,
    name: String,
    lines: usize,
    bytes_in: usize,
    bytes_out: usize,
    ms: f64,
    outcome: Outcome,
    // variables a model named
    named: usize,
    // sent from the dashboard itself
    #[serde(default)]
    here: bool,
    // whose it is
    #[serde(default)]
    account: String,
    // one of a whole game's: its source is with the game
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    game: bool,
}

/// How one script of a whole game went
pub struct Went {
    pub name: Option<String>,
    pub bytes_in: usize,
    pub bytes_out: usize,
    pub lines: usize,
    pub took: Duration,
    pub outcome: Outcome,
}

/// What a script was decompiled from, to do it again with names
#[derive(Clone)]
pub struct Sent {
    pub body: Bytes,
    pub encode_key: Option<u8>,
    pub name: Option<String>,
    pub options: Options,
}

struct Source {
    id: u64,
    text: String,
    // when there's still something to name in it
    sent: Option<Sent>,
}

impl Source {
    fn size(&self) -> usize {
        EXTRA + self.text.len() + self.sent.as_ref().map_or(0, |s| s.body.len())
    }
}

#[derive(Default)]
struct State {
    next: u64,
    entries: VecDeque<Entry>,
    // the newest ones' source, oldest first
    sources: VecDeque<Source>,
    kept: usize,
    file: Option<(PathBuf, File)>,
    // how many of the entries are from games
    games: usize,
    // lines that were added to it since it was last written as a whole
    added: usize,
    // tells a page that has some of it already that it has to start over
    boot: u64,
    pruned: u64,
}

pub struct History {
    state: Mutex<State>,
    active: AtomicUsize,
    started: u64,
}

/// What the log adds up to
#[derive(Default, Serialize)]
pub struct Totals {
    pub active: usize,
    /// how long the server has been running, in seconds
    pub up: u64,
    pub minute: usize,
    pub day: usize,
    pub week: usize,
    /// everything the log still has, and its lines
    pub logged: usize,
    pub lines: usize,
    /// of the last day's
    pub exact: usize,
    pub old: usize,
    pub refused: usize,
    pub typical_ms: Option<f64>,
    /// the last 24 hours, the oldest first
    pub hours: Vec<usize>,
    pub last: Option<u64>,
}

// a decompile that's running, for as long as this is around
pub struct Running<'a>(&'a AtomicUsize);

impl Drop for Running<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

impl History {
    /// `file`: where to keep it across restarts, one line of JSON for each decompile. Names and
    /// numbers only, never source
    pub fn new(file: Option<&Path>) -> Result<History, Error> {
        let mut state = State::default();
        if let Some(path) = file {
            let failed = |e: Error| Error::new(e.kind(), format!("{}: {e}", path.display()));
            if path.exists() {
                for line in BufReader::new(File::open(path).map_err(failed)?).lines() {
                    // (a line cut short by a power cut is no reason to lose the rest)
                    let Ok(entry) = serde_json::from_str::<Entry>(&line.map_err(failed)?) else { continue };
                    state.add(entry);
                }
            }
            state.file = Some((path.into(), open_private(path).map_err(failed)?));
        }
        state.start_over()?;
        Ok(History { state: Mutex::new(state), active: AtomicUsize::new(0), started: now() })
    }

    /// Goes by new settings, also for what's there already. `path`: the file, when it's to be kept
    pub fn apply(&self, settings: &Settings, path: &Path) -> Result<(), Error> {
        let mut state = self.lock();
        if !settings.keep_source {
            state.sources.clear();
            state.kept = 0;
        }
        state.pruned = 0;
        state.prune(settings.keep_days)?;
        if settings.history && state.file.is_none() {
            state.write(path)?;
        } else if !settings.history && state.file.take().is_some() {
            std::fs::remove_file(path)?;
        }
        Ok(())
    }

    pub fn clear(&self) -> Result<(), Error> {
        let mut state = self.lock();
        state.entries.clear();
        state.games = 0;
        state.sources.clear();
        state.kept = 0;
        state.start_over()?;
        state.rewrite()
    }

    /// When someone sent their scripts of the last day, without those of games (see `Games::today`)
    pub fn today(&self, account: &str) -> VecDeque<u64> {
        let since = now().saturating_sub(86400);
        self.lock().entries.iter().skip_while(|e| e.time < since).filter(|e| e.account == account && !e.game).map(|e| e.time).collect()
    }

    pub fn running(&self) -> Running<'_> {
        self.active.fetch_add(1, Ordering::Relaxed);
        Running(&self.active)
    }

    /// `sent`: when someone may want its variables named later
    #[allow(clippy::too_many_arguments)]
    pub fn record(&self, name: Option<&str>, bytes_in: usize, took: Duration, done: &Decompiled, account: &str, here: bool, settings: &Settings, sent: Option<Sent>) {
        let entry = Entry {
            id: 0,
            time: now(),
            name: name.filter(|_| settings.log_names).map(super::visible).into_iter().flatten().take(MAX_NAME).collect(),
            lines: done.text.lines().count(),
            bytes_in,
            bytes_out: done.text.len(),
            ms: (took.as_secs_f64() * 1e5).round() / 100.0,
            outcome: done.outcome,
            named: done.named,
            here,
            account: account.into(),
            game: false,
        };
        let mut state = self.lock();
        let id = state.log(vec![entry], settings);
        if !settings.keep_source {
            return;
        }
        let sent = sent.filter(|_| done.outcome == Outcome::Exact && done.named == 0 && unnamed(&done.text));
        let source = Source { id, text: done.text.clone(), sent };
        state.kept += source.size();
        state.sources.push_back(source);
        state.drop_oldest();
    }

    /// All the scripts of a game, once they're done
    pub fn record_game(&self, scripts: Vec<Went>, account: &str, here: bool, settings: &Settings) {
        let entry = |s: Went| Entry {
            id: 0,
            time: now(),
            name: s.name.as_deref().filter(|_| settings.log_names).map(super::visible).into_iter().flatten().take(MAX_NAME).collect(),
            lines: s.lines,
            bytes_in: s.bytes_in,
            bytes_out: s.bytes_out,
            ms: (s.took.as_secs_f64() * 1e5).round() / 100.0,
            outcome: s.outcome,
            named: 0,
            here,
            account: account.into(),
            game: true,
        };
        self.lock().log(scripts.into_iter().map(entry).collect(), settings);
    }

    /// Someone's script and what it was made from, if it can still be named
    pub fn sent(&self, id: u64, only: Option<&str>) -> Option<(Sent, usize)> {
        let state = self.lock();
        let entry = state.entries.iter().find(|e| e.id == id && only.is_none_or(|o| o == e.account))?;
        let source = state.sources.iter().find(|s| s.id == id)?;
        Some((source.sent.clone()?, entry.lines))
    }

    /// The same script, now with names. (It may be gone by now)
    pub fn renamed(&self, id: u64, done: Decompiled) {
        let mut state = self.lock();
        let state = &mut *state;
        let (Some(entry), Some(source)) = (state.entries.iter_mut().find(|e| e.id == id), state.sources.iter_mut().find(|s| s.id == id)) else { return };
        (entry.lines, entry.bytes_out, entry.named) = (done.text.lines().count(), done.text.len(), done.named);
        state.kept -= source.size();
        *source = Source { id, text: done.text, sent: None };
        state.kept += source.size();
        state.drop_oldest();
    }

    /// Everything after the decompile `after`, for a page that already has the rest. `only`: one
    /// account's, everyone's when left out
    pub fn data(&self, after: Option<u64>, only: Option<&str>, server: serde_json::Value) -> serde_json::Value {
        let state = self.lock();
        let after = after.unwrap_or(0);
        let entries = state.entries.iter().skip_while(|e| e.id <= after).filter(|e| only.is_none_or(|o| o == e.account)).map(|e| {
            json!([e.id, e.time, e.name, e.lines, e.bytes_in, e.bytes_out, e.ms, e.outcome, e.named, e.here, e.account, e.game])
        });
        json!({
            "boot": state.boot,
            "now": now(),
            "started": self.started,
            "active": self.active.load(Ordering::Relaxed),
            // the oldest one there's still source for
            "source_from": state.sources.front().map(|s| s.id),
            "entries": entries.collect::<Vec<_>>(),
            "server": server,
        })
    }

    /// A script's source, and how many of its variables a model named
    pub fn source(&self, id: u64, only: Option<&str>) -> Option<(String, usize)> {
        let state = self.lock();
        let entry = state.entries.iter().find(|e| e.id == id && only.is_none_or(|o| o == e.account))?;
        state.sources.iter().find(|s| s.id == id).map(|s| (s.text.clone(), entry.named))
    }

    pub fn has_source(&self, id: u64, only: Option<&str>) -> bool {
        let state = self.lock();
        state.entries.iter().any(|e| e.id == id && only.is_none_or(|o| o == e.account)) && state.sources.iter().any(|s| s.id == id)
    }

    /// Everyone's together, without a name in it: for the standby screen and /api/stats
    pub fn totals(&self) -> Totals {
        let (state, now) = (self.lock(), now());
        let mut t = Totals { active: self.active.load(Ordering::Relaxed), up: now.saturating_sub(self.started), hours: vec![0; 24], ..Totals::default() };
        let mut took = vec![];
        for e in state.entries.iter().rev() {
            let ago = now.saturating_sub(e.time);
            t.logged += 1;
            t.lines += e.lines;
            t.week += usize::from(ago < 7 * 86400);
            t.minute += usize::from(ago < 60);
            if ago < 86400 {
                t.day += 1;
                t.hours[23 - (ago / 3600) as usize] += 1;
                took.push(e.ms);
                match e.outcome {
                    Outcome::Exact => t.exact += 1,
                    Outcome::Old => t.old += 1,
                    Outcome::Refused => t.refused += 1,
                }
            }
        }
        took.sort_by(f64::total_cmp);
        t.typical_ms = took.get(took.len() / 2).copied();
        t.last = state.entries.back().map(|e| e.time);
        t
    }

    pub fn on_disk(&self) -> bool {
        self.lock().file.is_some()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}

// whether there's a variable sunberry found no name for
fn unnamed(text: &str) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').any(placeholder)
}

impl State {
    // adds them to the file too. Gives the last one's id
    fn log(&mut self, entries: Vec<Entry>, settings: &Settings) -> u64 {
        if let Err(e) = self.prune(settings.keep_days) {
            warn!("old history can't be removed from its file: {e}");
        }
        if let Some((_, file)) = &mut self.file {
            let lines = entries.iter().filter_map(|e| serde_json::to_string(e).ok()).map(|l| l + "\n").collect::<String>();
            if let Err(e) = file.write_all(lines.as_bytes()) {
                warn!("the history file can't be written, not keeping it from here on: {e}");
                self.file = None;
            }
            self.added += entries.len();
        }
        for entry in entries {
            self.add(entry);
        }
        // (what isn't remembered anymore doesn't stay in the file either)
        if self.added > MAX_ENTRIES
            && let Err(e) = self.rewrite()
        {
            warn!("the history file can't be written again: {e}");
        }
        self.next
    }

    fn drop_oldest(&mut self) {
        while self.kept > MAX_SOURCE {
            let Some(old) = self.sources.pop_front() else { break };
            self.kept -= old.size();
        }
        // (nor what isn't in the list anymore)
        let first = self.entries.front().map_or(u64::MAX, |e| e.id);
        while let Some(old) = self.sources.pop_front_if(|s| s.id < first) {
            self.kept -= old.size();
        }
    }

    fn start_over(&mut self) -> Result<(), Error> {
        let boot = random::<6>()?;
        self.boot = boot.iter().fold(0, |n, &b| n << 8 | b as u64);
        Ok(())
    }

    // removes what's older than this many days, once an hour at most unless it's more than that
    fn prune(&mut self, days: u32) -> Result<(), Error> {
        let since = now().saturating_sub(u64::from(days) * 86400);
        let old = self.entries.iter().take_while(|e| e.time < since).count();
        if days == 0 || old == 0 || (old < 1000 && now() < self.pruned + 3600) {
            return Ok(());
        }
        self.games -= self.entries.drain(..old).filter(|e| e.game).count();
        self.drop_oldest();
        self.pruned = now();
        self.start_over()?;
        self.rewrite()
    }

    fn rewrite(&mut self) -> Result<(), Error> {
        match self.file.take() {
            Some((path, _)) => self.write(&path),
            None => Ok(()),
        }
    }

    // the whole file again, replaced in one go
    fn write(&mut self, path: &Path) -> Result<(), Error> {
        let new = path.with_extension("new");
        let _ = std::fs::remove_file(&new);
        let mut out = BufWriter::new(open_private(&new)?);
        for entry in &self.entries {
            serde_json::to_writer(&mut out, entry)?;
            out.write_all(b"\n")?;
        }
        out.flush()?;
        drop(out);
        std::fs::rename(new, path)?;
        self.file = Some((path.into(), open_private(path)?));
        self.added = 0;
        Ok(())
    }

    fn add(&mut self, mut entry: Entry) -> u64 {
        self.next += 1;
        entry.id = self.next;
        self.games += usize::from(entry.game);
        self.entries.push_back(entry);
        if self.entries.len() > MAX_ENTRIES {
            // (a few big games don't push out everything else)
            let at = if self.games > MAX_ENTRIES / 2 { self.entries.iter().position(|e| e.game) } else { None };
            let gone = self.entries.remove(at.unwrap_or(0));
            self.games -= usize::from(gone.is_some_and(|e| e.game));
        }
        self.next
    }
}

/// A script that shows what the options do
pub const SAMPLE: &[u8] = include_bytes!("../dashboard/sample.luauc");

const PAGES: [&str; 10] = ["games", "scripts", "decompile", "options", "people", "settings", "account", "server", "appearance", "overview"];

type File_ = (StatusCode, [(header::HeaderName, &'static str); 5], &'static [u8]);

/// The page and what it loads. `captcha`: whether the sign-in page shows one of Cloudflare's
pub fn page(path: &str, captcha: bool) -> File_ {
    // (pages of the dashboard have addresses of their own, and are all the same file)
    let path = if PAGES.contains(&path) || path.starts_with("script/") || path.starts_with("game/") { "" } else { path };
    macro_rules! files {
        ($($name:literal => $file:literal, $kind:literal;)*) => {
            match path {
                $($name => (StatusCode::OK, $kind, &include_bytes!(concat!("../dashboard/", $file))[..]),)*
                _ => (StatusCode::NOT_FOUND, "text/plain", &b"nothing here\n"[..]),
            }
        };
    }
    let (status, kind, bytes) = files! {
        "" => "index.html", "text/html; charset=utf-8";
        "app.css" => "app.css", "text/css; charset=utf-8";
        "app.js" => "app.js", "text/javascript; charset=utf-8";
        "theme.js" => "theme.js", "text/javascript; charset=utf-8";
        "standby" => "standby.html", "text/html; charset=utf-8";
        "standby.js" => "standby.js", "text/javascript; charset=utf-8";
        "standby.css" => "standby.css", "text/css; charset=utf-8";
        "charts.js" => "charts.js", "text/javascript; charset=utf-8";
        "games.js" => "games.js", "text/javascript; charset=utf-8";
        "games.css" => "games.css", "text/css; charset=utf-8";
        "luau.js" => "luau.js", "text/javascript; charset=utf-8";
        "sealed.js" => "sealed.js", "text/javascript; charset=utf-8";
        "ml-kem.js" => "ml-kem.js", "text/javascript; charset=utf-8";
        "client.luau" => "../../../scripts/client.luau", "text/plain; charset=utf-8";
        "dump.luau" => "../../../scripts/dump.luau", "text/plain; charset=utf-8";
        "sunberry.svg" => "sunberry.svg", "image/svg+xml";
        "plex-sans-300.woff2" => "fonts/plex-sans-300.woff2", "font/woff2";
        "plex-sans-400.woff2" => "fonts/plex-sans-400.woff2", "font/woff2";
        "plex-sans-600.woff2" => "fonts/plex-sans-600.woff2", "font/woff2";
        "plex-mono-400.woff2" => "fonts/plex-mono-400.woff2", "font/woff2";
    };
    // (script names come from whoever sent them: nothing from outside this page can run in it)
    let policy = "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; font-src 'self'; img-src 'self' data:; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";
    let with_captcha = "default-src 'none'; script-src 'self' https://challenges.cloudflare.com; frame-src https://challenges.cloudflare.com; style-src 'self' 'unsafe-inline'; font-src 'self'; img-src 'self' data:; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";
    let policy = if captcha { with_captcha } else { policy };
    let headers = [
        (header::CONTENT_TYPE, kind),
        (header::CONTENT_SECURITY_POLICY, policy),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::REFERRER_POLICY, "no-referrer"),
        // (a new version of sunberry brings a new page)
        (header::CACHE_CONTROL, "no-cache"),
    ];
    (status, headers, bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn done(text: &str) -> Decompiled {
        Decompiled::new(text.into(), Outcome::Exact)
    }

    #[test]
    fn both_scripts_encrypt_the_same() {
        let part = |text: &'static str| text.split_once("the same as in").and_then(|t| t.1.split_once('\n')).and_then(|t| t.1.split_once("-- (to here)")).unwrap().0;
        let (client, dump) = (include_str!("../../../scripts/client.luau"), include_str!("../../../scripts/dump.luau"));
        assert!(part(client).len() > 5000 && part(client) == part(dump));
        // (what the dashboard fills in)
        for text in [client, dump] {
            assert!(text.matches("http://localhost:3000").count() == 1 && text.matches("\"sb1_...\"").count() == 1);
        }
    }

    #[test]
    fn games_count_too() {
        let path = std::env::temp_dir().join(format!("sunberry-log-{:x}", u64::from_le_bytes(random().unwrap())));
        let settings = Settings::default();
        let went = |n: usize| (0..n).map(|i| Went { name: Some(format!("s{i}")), bytes_in: 5, bytes_out: 9, lines: 3, took: Duration::from_millis(2), outcome: if i == 0 { Outcome::Refused } else { Outcome::Exact } }).collect::<Vec<_>>();
        let history = History::new(Some(&path)).unwrap();
        history.record(Some("alone"), 1, Duration::ZERO, &done("x"), "a", false, &settings, None);
        history.record_game(went(4), "a", false, &settings);
        for history in [&history, &History::new(Some(&path)).unwrap()] {
            let t = history.totals();
            assert_eq!((t.day, t.lines, t.exact, t.refused), (5, 13, 4, 1));
            // (a game's are counted for the limits where games are)
            assert_eq!(history.today("a").len(), 1);
        }
        // what was sent alone stays when there are many games
        for _ in 0..5 {
            history.record_game(went(MAX_ENTRIES / 2), "a", false, &settings);
        }
        let state = history.lock();
        assert!(state.entries.len() == MAX_ENTRIES && state.entries[0].name == "alone");
        assert_eq!(state.games, state.entries.iter().filter(|e| e.game).count());
        drop(state);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn keeps_the_newest_source() {
        let history = History::new(None).unwrap();
        let big = "x".repeat(MAX_SOURCE / 2);
        for _ in 0..3 {
            history.record(Some("a"), 1, Duration::ZERO, &done(&big), "", false, &Settings::default(), None);
        }
        assert!(history.source(1, None).is_none());
        assert_eq!(history.source(3, None).unwrap().0.len(), big.len());
        // (one too big to keep at all doesn't stop the rest)
        history.record(None, 1, Duration::ZERO, &done(&"x".repeat(MAX_SOURCE + 1)), "", false, &Settings::default(), None);
        history.record(None, 1, Duration::ZERO, &done("small"), "", false, &Settings::default(), None);
        assert!(history.source(4, None).is_none());
        assert_eq!(history.source(5, None).unwrap().0, "small");
        assert_eq!(history.lock().kept, EXTRA + 5);
    }

    #[test]
    fn it_doesnt_grow_forever() {
        let mut id = [0; 8];
        getrandom::fill(&mut id).unwrap();
        let path = std::env::temp_dir().join(format!("sunberry-long-{:016x}", u64::from_le_bytes(id)));
        let history = History::new(Some(&path)).unwrap();
        for _ in 0..MAX_ENTRIES + 10 {
            history.record(None, 1, Duration::ZERO, &done(""), "", false, &Settings::default(), None);
        }
        {
            let state = history.lock();
            assert_eq!((state.entries.len(), state.sources.len(), state.kept), (MAX_ENTRIES, MAX_ENTRIES, MAX_ENTRIES * EXTRA));
        }
        assert!(!history.has_source(10, None) && history.has_source(11, None));
        assert_eq!(std::fs::read_to_string(&path).unwrap().lines().count(), MAX_ENTRIES + 9);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn a_file_survives_a_restart() {
        let mut id = [0; 8];
        getrandom::fill(&mut id).unwrap();
        let path = std::env::temp_dir().join(format!("sunberry-history-{:016x}", u64::from_le_bytes(id)));
        for _ in 0..2 {
            let history = History::new(Some(&path)).unwrap();
            history.record(Some("odd \" name\n"), 9, Duration::from_millis(3), &done("a\nb"), "me", true, &Settings::default(), None);
        }
        std::fs::OpenOptions::new().append(true).open(&path).unwrap().write_all(b"{\"time\": 1").unwrap();
        let history = History::new(Some(&path)).unwrap();
        let entries: Vec<_> = history.lock().entries.iter().map(|e| (e.id, e.name.clone(), e.lines, e.here)).collect();
        assert_eq!(entries, [(1, "odd \" name".into(), 2, true), (2, "odd \" name".into(), 2, true)]);
        assert!(!std::fs::read_to_string(&path).unwrap().contains("a\\nb"));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn settings_apply_to_whats_there() {
        let dir = std::env::temp_dir().join(format!("sunberry-settings-{:016x}", u64::from_le_bytes(random().unwrap())));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("history.jsonl");
        let history = History::new(None).unwrap();
        let mut settings = Settings { log_names: false, history: false, ..Settings::default() };
        history.record(Some("secret"), 1, Duration::ZERO, &done("x"), "a", false, &settings, None);
        assert_eq!(history.lock().entries[0].name, "");
        assert_eq!((history.today("a").len(), history.today("b").len(), path.exists()), (1, 0, false));
        // on: what's there is written too, and what comes after
        settings.history = true;
        history.apply(&settings, &path).unwrap();
        history.record(None, 1, Duration::ZERO, &done("x"), "a", false, &settings, None);
        assert_eq!(std::fs::read_to_string(&path).unwrap().lines().count(), 2);
        // an old one goes, from the file too
        history.lock().entries[0].time -= 8 * 86400;
        let boot = history.lock().boot;
        settings.keep_days = 7;
        settings.keep_source = false;
        history.apply(&settings, &path).unwrap();
        assert_eq!(history.lock().entries.len(), 1);
        assert_eq!(std::fs::read_to_string(&path).unwrap().lines().count(), 1);
        assert_ne!(history.lock().boot, boot);
        assert!(history.source(2, None).is_none());
        history.clear().unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "");
        settings.history = false;
        history.apply(&settings, &path).unwrap();
        assert!(!path.exists() && !history.on_disk());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn names_come_later() {
        let history = History::new(None).unwrap();
        let sent = || Some(Sent { body: Bytes::from_static(b"12345"), encode_key: Some(1), name: None, options: Options::default() });
        for text in ["local v1 = 1\nprint(v1)", "local health = 1"] {
            history.record(None, 5, Duration::ZERO, &done(text), "a", false, &Settings::default(), sent());
        }
        // (only while there's something left to name, and only for whoever sent it)
        assert!(history.sent(1, Some("b")).is_none() && history.sent(2, None).is_none());
        assert_eq!(history.sent(1, Some("a")).unwrap().1, 2);
        assert_eq!(history.lock().kept, 22 + 5 + 16 + 2 * EXTRA);
        history.renamed(1, Decompiled { named: 1, ..done("-- named\nlocal n = 1\nprint(n)") });
        history.renamed(9, done("gone"));
        assert!(history.sent(1, None).is_none());
        assert_eq!(history.source(1, Some("a")).unwrap(), ("-- named\nlocal n = 1\nprint(n)".into(), 1));
        let state = history.lock();
        assert_eq!((state.entries[0].lines, state.kept), (3, 29 + 16 + 2 * EXTRA));
    }

    #[test]
    fn totals_name_nobody() {
        let history = History::new(None).unwrap();
        assert!(history.totals().typical_ms.is_none());
        for (i, text) in ["a", "a\nb", "a\nb\nc"].iter().enumerate() {
            history.record(Some("secret"), 1, Duration::from_millis(i as u64 + 1), &done(text), "luna", false, &Settings::default(), None);
        }
        for (entry, ago) in history.lock().entries.iter_mut().zip([8 * 86400, 2 * 3600 + 5, 0]) {
            entry.time -= ago;
        }
        let t = history.totals();
        assert_eq!((t.minute, t.day, t.week, t.logged, t.lines, t.exact, t.typical_ms), (1, 2, 2, 3, 6, 2, Some(3.0)));
        assert_eq!((t.hours[21], t.hours[23], t.hours.iter().sum::<usize>()), (1, 1, 2));
        let text = serde_json::to_string(&t).unwrap();
        assert!(!text.contains("secret") && !text.contains("luna"));
    }

    #[test]
    fn every_page_has_an_address() {
        let index = page("", false);
        assert!(PAGES.iter().chain(&["script/12"]).all(|p| page(p, false) == index) && index.0 == StatusCode::OK);
        assert_eq!(page("nothing", false).0, StatusCode::NOT_FOUND);
        assert_ne!(page("standby", false).2, index.2);
    }

    #[test]
    fn everyone_sees_their_own() {
        let history = History::new(None).unwrap();
        for who in ["a", "b", "a"] {
            history.record(None, 1, Duration::ZERO, &done(who), who, false, &Settings::default(), None);
        }
        let seen = |only| history.data(None, only, json!({}))["entries"].as_array().unwrap().len();
        assert_eq!((seen(None), seen(Some("a")), seen(Some("b")), seen(Some(""))), (3, 2, 1, 0));
        assert!(history.source(2, Some("a")).is_none() && history.source(2, Some("b")).is_some() && history.source(2, None).is_some());
    }
}
