use std::{
    collections::{HashMap, VecDeque},
    net::SocketAddr,
    path::PathBuf,
    sync::{Arc, Mutex, atomic::Ordering},
    time::{Duration, Instant},
};

use axum::{
    Extension, Router,
    body::Bytes,
    extract::{DefaultBodyLimit, Path, Query, Request, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use base64::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::{net::TcpListener, sync::Semaphore};
use tower_http::compression::CompressionLayer;
use tracing::info;

use crate::game::{self, does, source};
use crate::commands::{
    Core, Decompiled, Outcome, Renamer,
    accounts::{self, Account, Accounts, Limits, Mode, NamesFrom, Settings, hex},
    ai::{Own, Provider},
    dashboard::{self, History, Sent},
    decompile::{self, Job, decompile_no_io},
    front::{self, Front, Most, Visitor},
    games::{Games, Rules},
    machine::Machine,
    options::Options as Wanted,
    picture::{self, Picture},
    sealed::{Id, Key, Lock, Opened, Refused},
    session::Sessions,
    worker::Workers,
};

// the biggest scripts are a few MB, and base64 adds a third
const MAX_BODY: usize = 64 << 20;

pub struct Options {
    pub port: u16,
    pub luau: bool,
    pub lua51: bool,
    pub core: Core,
    pub key_file: Option<PathBuf>,
    pub dashboard: bool,
    pub data: Option<PathBuf>,
    pub cloudflare: bool,
    pub captcha: Option<PathBuf>,
    pub rename_when_asked: Option<usize>,
    pub longest: u64,
    pub most_memory: Option<u64>,
    pub in_process: bool,
    pub renamer: Renamer,
}

// who gets an answer
enum Access {
    Anyone,
    /// whoever has the key of `--key-file`
    Key(Key),
    /// whoever has an account
    Accounts(Box<Accounts>),
}

struct Caller {
    // none with `--key-file`, where everyone is the same
    account: Option<Account>,
    // set when it's a browser that signed in, and not just an API key
    session: Option<Id>,
}

struct Server {
    luau: bool,
    lua51: bool,
    core: Core,
    access: Access,
    lock: Lock,
    sessions: Sessions,
    // passwords take 19 MB each to check, so only so many at a time
    checking: Semaphore,
    renamer: Renamer,
    // its model only names what someone asks for, in scripts up to this many lines
    when_asked: Option<usize>,
    // what's being named because of that, by the script's number on the dashboard
    naming: Mutex<HashMap<u64, Naming>>,
    workers: Arc<Workers>,
    // how many scripts can be named at a time
    renaming: Semaphore,
    // the same for people's own providers
    asking: Semaphore,
    // what the dashboard shows, when there is one
    history: Option<Arc<History>>,
    games: Arc<Games>,
    // whose games are being looked through: each account's own places, and everyone's
    looking: (Mutex<HashMap<String, Arc<Semaphore>>>, Semaphore),
    // how the computer is doing, for the same
    machine: Option<Arc<Machine>>,
    front: Arc<Front>,
}

// a script that waits for names, or is getting them, or didn't
struct Naming {
    account: String,
    at: At,
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
enum At {
    Waiting,
    Running,
    Failed(String),
}

type Answer = (StatusCode, String);

pub async fn serve(options: Options) -> Result<(), std::io::Error> {
    let Options { port, luau, lua51, core, key_file, dashboard, data, cloudflare, captcha, rename_when_asked, longest, most_memory, in_process, mut renamer } = options;
    renamer.most_lines = rename_when_asked;
    let front = Arc::new(Front::new(cloudflare, captcha.as_deref())?);
    if renamer.rename.is_some() {
        super::rename::sweep(&std::env::temp_dir(), super::rename::LEFT_BEHIND);
    }
    renamer.ai.check()?;
    let access = if dashboard {
        let dir = data.unwrap_or_else(accounts::default_dir);
        if !Accounts::exist(&dir) {
            accounts::setup(&dir)?;
        }
        Access::Accounts(Box::new(Accounts::open(&dir)?))
    } else if let Some(path) = key_file {
        Access::Key(Key::read(&path)?)
    } else {
        Access::Anyone
    };
    if renamer.ai.ai.is_some() && matches!(access, Access::Anyone) {
        return Err(std::io::Error::other("--ai needs --key-file or --dashboard too: without one, anyone who can reach the server spends your API credits"));
    }
    // (a model on this machine uses every core it gets, a provider's doesn't)
    let turns = if renamer.ai.ai.is_some() { 4 } else { 1 };
    let history = match &access {
        Access::Accounts(accounts) => {
            let history = History::new(accounts::history(accounts).as_deref())?;
            history.apply(&accounts.book().settings, &accounts.dir.join("history.jsonl"))?;
            Some(Arc::new(history))
        }
        _ => None,
    };
    let whose = match access {
        Access::Anyone => "",
        Access::Key(_) => ", for requests made with the key",
        Access::Accounts(_) => ", for people with an account",
    };
    let workers = Arc::new(if in_process { Workers::none() } else { Workers::new(Duration::from_secs(longest), most_memory)? });
    let games = Arc::new(match &access {
        Access::Accounts(accounts) => Games::open(&accounts.dir),
        _ => Games::default(),
    });
    let server = Arc::new(Server {
        luau,
        lua51,
        core,
        access,
        lock: Lock::default(),
        sessions: Sessions::default(),
        checking: Semaphore::new(2),
        renamer,
        when_asked: rename_when_asked,
        naming: Mutex::default(),
        workers,
        renaming: Semaphore::new(turns),
        asking: Semaphore::new(8),
        machine: history.is_some().then(Machine::watch),
        games,
        looking: (Mutex::default(), Semaphore::new(4)),
        history,
        front: front.clone(),
    });
    let ruled = Arc::downgrade(&server);
    server.games.follow(move || match ruled.upgrade().as_ref().map(|s| &s.access) {
        Some(Access::Accounts(accounts)) => Some(Rules::of(&accounts.book())),
        _ => None,
    });
    let knows = Arc::downgrade(&server);
    front.knows(move |id| knows.upgrade().is_some_and(|s| matches!(s.access, Access::Anyone) || s.caller(id).is_some()));

    // Build our application with a route
    let mut app = Router::new().route("/", get(ok)).route("/api/decompile", post(decompile_api));
    // where decompiling was before /api, for the scripts people already have
    if luau {
        app = app.route("/luau/decompile", post(decompile_luau));
    }
    if lua51 {
        app = app.route("/lua51/decompile", post(decompile_lua51));
    }
    if dashboard {
        app = app
            .route("/dashboard", get(|State(server): State<Arc<Server>>, Extension(who): Extension<Visitor>| async move { dashboard::page("", server.asks(who)) }))
            .route("/dashboard/", get(|| async { Redirect::permanent("/dashboard") }))
            .route("/dashboard/{file}", get(|Path(file): Path<String>, State(server): State<Arc<Server>>, Extension(who): Extension<Visitor>| async move { dashboard::page(&file, server.asks(who)) }))
            .route("/dashboard/game/{*rest}", get(|State(server): State<Arc<Server>>, Extension(who): Extension<Visitor>| async move { dashboard::page("", server.asks(who)) }))
            .route("/api/game", post(send_game))
            .route("/dashboard/script/{id}", get(|State(server): State<Arc<Server>>, Extension(who): Extension<Visitor>| async move { dashboard::page("", server.asks(who)) }))
            .route("/login", get(|State(server): State<Arc<Server>>, Extension(who): Extension<Visitor>| async move { dashboard::page("", server.asks(who)) }))
            .route("/join", get(|State(server): State<Arc<Server>>, Extension(who): Extension<Visitor>| async move { dashboard::page("", server.asks(who)) }))
            .route("/standby", get(|| async { dashboard::page("standby", false) }))
            .route("/api/standby", post(standby))
            .route("/api/stats", get(stats))
            .route("/api/hello", get(hello))
            .route("/api/sign-in", post(sign_in).layer(DefaultBodyLimit::max(16 << 10)))
            .route("/api/dashboard", post(ask).layer(DefaultBodyLimit::max(front::MAX_ASK)));
    }
    let app = app.with_state(server);

    // output is a few MB of text that gzips ~7x, and clients that don't ask for it
    // (no Accept-Encoding) still get it plain
    let app = app.layer(middleware::from_fn_with_state(front, front::guard)).layer(middleware::from_fn(unstored)).layer(CompressionLayer::new()).layer(DefaultBodyLimit::max(MAX_BODY));

    // Run the web server
    let listener = TcpListener::bind(format!("0.0.0.0:{port}")).await?;
    info!("🚀 Listening on {}{whose}", listener.local_addr()?);
    if dashboard {
        info!("dashboard at http://localhost:{port}/dashboard");
    }
    axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>()).await
}

// (a browser is sent on to the dashboard, everything else gets what it always got)
async fn ok(State(server): State<Arc<Server>>, headers: HeaderMap) -> Response {
    let browser = headers.get(header::ACCEPT).and_then(|a| a.to_str().ok()).is_some_and(|a| a.contains("text/html"));
    if browser && server.history.is_some() { Redirect::temporary("/dashboard").into_response() } else { "yep web-server is on".into_response() }
}

#[derive(Deserialize)]
struct LuauQuery {
    /// found out when left out
    encode_key: Option<u8>,
    /// the script's name, so a module's returned table can be named after it
    name: Option<String>,
    /// `old` or `next`, overriding the server's `--core` for this request
    core: Option<String>,
    /// whether to name variables with the server's model (it does when it has one)
    rename: Option<bool>,
    /// Lua 5.1 bytecode (on /api/decompile)
    #[serde(default)]
    lua51: bool,
}

// a game comes whole, or in pieces: the bytecode first and what's where in the game last
#[derive(Deserialize)]
struct GameQuery {
    encode_key: Option<u8>,
    /// which game this is a piece of, made up by whoever sends it
    send: Option<String>,
    #[serde(default)]
    part: u32,
    #[serde(default)]
    last: bool,
}

// answers of the API are for whoever asked, now
async fn unstored(request: Request, next: Next) -> Response {
    let api = request.uri().path().starts_with("/api/");
    let mut answer = next.run(request).await;
    if api {
        answer.headers_mut().entry(header::CACHE_CONTROL).or_insert(HeaderValue::from_static("no-store"));
    }
    answer
}

fn no(status: StatusCode, why: &str) -> Answer {
    // (every answer is Lua, so an executor that saves it shows why there's no source)
    (status, format!("-- sunberry: {why}\n"))
}

fn locked() -> Answer {
    no(StatusCode::UNAUTHORIZED, "this server only answers requests made with a key (see scripts/client.luau)")
}

async fn decompile_luau(State(server): State<Arc<Server>>, Query(query): Query<LuauQuery>, body: Bytes) -> Answer {
    if !matches!(server.access, Access::Anyone) {
        return locked();
    }
    (StatusCode::OK, server.luau(query, body, &Caller::anyone()).await)
}

async fn decompile_lua51(State(server): State<Arc<Server>>, body: Bytes) -> Answer {
    if !matches!(server.access, Access::Anyone) {
        return locked();
    }
    (StatusCode::OK, server.decompile(body, None, true, None, Core::Old, None, &Caller::anyone()).await)
}

// Bytecode with its options in the URL, when anyone can use the server. Otherwise the same encrypted
// both ways (see `sealed.rs`): the options as in a URL's query, a line break, then the bytecode.
// Base64 outside, since not every executor sends or reads raw bytes.
async fn decompile_api(State(server): State<Arc<Server>>, reading: Option<Extension<front::Reading>>, Query(query): Query<LuauQuery>, body: Bytes) -> Answer {
    if matches!(server.access, Access::Anyone) {
        return (StatusCode::OK, server.either(query, body, &Caller::anyone()).await);
    }
    let opened = match server.open(&body) {
        Ok(opened) => opened,
        Err(answer) => return answer,
    };
    // (it's in there twice now, and may have to wait)
    drop((body, reading));
    let text = server.request(&opened.text, &opened.who).await;
    seal(&opened.key, &opened.salt, &text)
}

// A whole game, from the dashboard or with an API key from scripts/dump.luau. Looking at it takes
// signing in
async fn send_game(State(server): State<Arc<Server>>, reading: Option<Extension<front::Reading>>, body: Bytes) -> Answer {
    let opened = match server.open(&body) {
        Ok(opened) => opened,
        Err(answer) => return answer,
    };
    drop((body, reading));
    let answer = server.game(&opened.text, &opened.who).await;
    seal(&opened.key, &opened.salt, &reply(answer))
}

fn seal(key: &Key, salt: &[u8; 16], text: &str) -> Answer {
    match key.answer(salt, text.as_bytes()) {
        Ok(answer) => (StatusCode::OK, BASE64_STANDARD.encode(answer)),
        Err(e) => no(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

// How to sign in, and the public key to do it with
async fn hello(State(server): State<Arc<Server>>, Extension(who): Extension<Visitor>) -> Answer {
    let Access::Accounts(accounts) = &server.access else { return no(StatusCode::NOT_FOUND, "nothing to sign in to") };
    match server.sessions.hello() {
        Ok(public) => {
            let captcha = server.front.captcha.as_ref().filter(|_| who.outside).map(|c| &c.site);
            (StatusCode::OK, json!({ "mode": accounts.book().mode, "key": BASE64_STANDARD.encode(public), "captcha": captcha }).to_string())
        }
        Err(e) => no(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

// in a sign-in, sealed with the key it agreed on
#[derive(Deserialize)]
struct SignIn {
    #[serde(default)]
    captcha: Option<String>,
    #[serde(flatten)]
    enter: Enter,
}

#[derive(Deserialize)]
#[serde(tag = "with", rename_all = "lowercase")]
enum Enter {
    /// the key it came with
    Key { stay: bool },
    Password { name: String, password: String, stay: bool },
    /// a new account, with an activation key
    Invite { invite: String, name: String, password: String, stay: bool },
}

async fn sign_in(State(server): State<Arc<Server>>, Extension(from): Extension<Visitor>, body: Bytes) -> Answer {
    let Access::Accounts(accounts) = &server.access else { return no(StatusCode::NOT_FOUND, "nothing to sign in to") };
    let refused = || no(StatusCode::UNAUTHORIZED, "That key doesn't work here.");
    let Ok(message) = BASE64_STANDARD.decode(body.trim_ascii()) else { return refused() };
    let book = accounts.book();
    // (with accounts, API keys are for decompiling: they end up in scripts, which get shared)
    let agreed = server.sessions.agree(&message, |id| book.key(id).filter(|_| book.mode == Mode::Keys).map(|k| k.0));
    let Some((key, api_key, sealed)) = agreed else { return refused() };
    let opened = match server.lock.open(sealed, |id| (*id == key.id()).then(|| (key.clone(), ()))) {
        Ok(opened) => opened,
        Err(Refused::Stale(key, salt, why)) => return seal(&key, &salt, &json!({ "error": why }).to_string()),
        Err(Refused::Forged) => return refused(),
    };
    let entered = match serde_json::from_slice(&opened.text) {
        Ok(SignIn { captcha, enter }) => match server.front.human(captcha, from).await {
            Ok(()) => server.clone().enter(enter, key, api_key, from).await,
            Err(why) => Err(why),
        },
        Err(_) => Err("That sign-in doesn't read.".into()),
    };
    seal(&opened.key, &opened.salt, &reply(entered))
}

// What a screen on the wall shows. Its key is good for this and nothing else
async fn standby(State(server): State<Arc<Server>>, body: Bytes) -> Answer {
    let refused = || no(StatusCode::UNAUTHORIZED, "This screen's link doesn't work anymore.");
    let (Access::Accounts(accounts), Ok(message)) = (&server.access, BASE64_STANDARD.decode(body.trim_ascii())) else { return refused() };
    let book = accounts.book();
    match server.lock.open(&message, |id| Some((book.screen(id)?, ()))) {
        Ok(opened) => seal(&opened.key, &opened.salt, &reply(server.screen())),
        Err(Refused::Stale(key, salt, why)) => seal(&key, &salt, &json!({ "error": why }).to_string()),
        Err(Refused::Forged) => refused(),
    }
}

// The totals, for anyone, when a master turned that on: numbers only, never whose or which scripts
async fn stats(State(server): State<Arc<Server>>) -> Response {
    let (Access::Accounts(accounts), Some(history)) = (&server.access, &server.history) else { return no(StatusCode::NOT_FOUND, "nothing here").into_response() };
    if !accounts.book().settings.public_stats {
        return no(StatusCode::NOT_FOUND, "nothing here").into_response();
    }
    let t = history.totals();
    let share = (t.day > 0).then(|| (t.exact as f64 / t.day as f64 * 1000.0).round() / 1000.0);
    let body = json!({
        "version": env!("CARGO_PKG_VERSION"), "up_seconds": t.up, "running": t.active,
        "scripts": { "day": t.day, "week": t.week, "logged": t.logged }, "lines_logged": t.lines, "exact_share_day": share, "typical_ms_day": t.typical_ms,
    });
    let headers = [(header::CONTENT_TYPE, "application/json"), (header::ACCESS_CONTROL_ALLOW_ORIGIN, "*"), (header::CACHE_CONTROL, "public, max-age=30")];
    (headers, body.to_string()).into_response()
}

fn reply(answer: Result<Value, String>) -> String {
    match answer {
        Ok(value) => json!({ "ok": value }),
        Err(why) => json!({ "error": why }),
    }
    .to_string()
}

// what the dashboard asks for, as a sealed request
#[derive(Deserialize)]
#[serde(tag = "ask", rename_all = "lowercase")]
enum Ask {
    /// what was decompiled after the one with this id
    Data { after: u64 },
    Source { id: u64 },
    /// names for a script's leftover variables, and how that's going
    Name { id: u64 },
    Naming { id: u64 },
    /// whole games: which there are, what's in one, and looking through it
    Games,
    Game { id: u64 },
    GameScript { id: u64, node: usize },
    GameFind { id: u64, what: String },
    GameFiles { id: u64 },
    GameChanges { old: u64, new: u64 },
    GameDiff { old: u64, new: u64, node: usize },
    DropGame { id: u64 },
    Keys,
    NewKey { label: String },
    DropKey { id: String },
    Password { old: String, new: String },
    SignOut,
    /// someone's profile picture, and a new one (or none) for whoever asks
    Picture { id: String },
    SetPicture { png: Option<String> },
    /// how someone wants their scripts, and who names what's left
    Options,
    SetOptions { options: Wanted },
    SetNames { from: NamesFrom },
    SetAi { provider: Provider, model: String, key: Option<String>, url: Option<String> },
    DropAi,
    TryAi,
    // only for masters:
    People,
    Invite { label: String, #[serde(default)] master: bool },
    SetMaster { id: String, master: bool },
    SetLimits { id: String, limits: Limits },
    /// how the server and its computer are doing
    Machine,
    /// what a standby screen shows, and the links for those
    Standby,
    Screens,
    NewScreen { label: String },
    DropScreen { id: String },
    Uninvite { id: String },
    Remove { id: String },
    Settings,
    SetSettings { settings: Settings },
    Clear,
}

async fn ask(State(server): State<Arc<Server>>, Extension(from): Extension<Visitor>, body: Bytes) -> Answer {
    let opened = match server.open(&body) {
        Ok(opened) => opened,
        Err(answer) => return answer,
    };
    let answer = match (opened.who.session, &opened.who.account, serde_json::from_slice(&opened.text)) {
        (Some(session), Some(_), Ok(ask)) => server.clone().asked(ask, session, from).await,
        (_, _, Err(_)) => Err("That request doesn't read.".into()),
        _ => Err("Sign in first.".into()),
    };
    seal(&opened.key, &opened.salt, &reply(answer))
}

fn most(account: &Account, settings: &Settings) -> Most {
    let own = account.limits;
    Most { at_once: own.at_once.unwrap_or(settings.at_once), per_minute: own.per_minute.unwrap_or(settings.per_minute), daily: own.daily.unwrap_or(settings.daily) }
}

fn too_big(script: &[u8], settings: &Settings) -> Option<String> {
    (script.len() > (settings.max_mb as usize) << 20).then(|| format!("-- sunberry: that script is over {} MB\n", settings.max_mb))
}

impl Caller {
    fn anyone() -> Caller {
        Caller { account: None, session: None }
    }
}

impl Server {
    fn caller(&self, id: &Id) -> Option<(Key, Caller)> {
        match &self.access {
            Access::Anyone => None,
            Access::Key(key) => (*id == key.id()).then(|| (key.clone(), Caller::anyone())),
            Access::Accounts(accounts) => {
                let book = accounts.book();
                if let Some((key, account, proof)) = self.sessions.find(id) {
                    // (over as soon as the account, its password or its key is gone)
                    let account = book.account(&account).filter(|a| book.proof(&a.id, Some(&proof)).as_ref() == Some(&proof))?;
                    return Some((key, Caller { account: Some(account.clone()), session: Some(*id) }));
                }
                let (key, account) = book.key(id)?;
                Some((key, Caller { account: Some(account.clone()), session: None }))
            }
        }
    }

    fn open(&self, body: &[u8]) -> Result<Opened<Caller>, Answer> {
        let opened = BASE64_STANDARD.decode(body.trim_ascii()).map_err(|_| Refused::Forged).and_then(|b| self.lock.open(&b, |id| self.caller(id)));
        match opened {
            Ok(mut opened) => {
                // (once more: opening a big one takes a moment, and they may have been removed since)
                let Some((_, who)) = self.caller(&opened.key.id()) else { return Err(no(StatusCode::UNAUTHORIZED, "wrong key")) };
                opened.who = who;
                if let Some(session) = &opened.who.session {
                    self.sessions.used(session);
                }
                Ok(opened)
            }
            Err(Refused::Stale(key, salt, why)) => Err(seal(&key, &salt, &format!("-- sunberry: {why}\n"))),
            Err(Refused::Forged) => Err(no(StatusCode::UNAUTHORIZED, "wrong key")),
        }
    }

    async fn request(&self, request: &[u8], who: &Caller) -> String {
        let Some(at) = request.iter().position(|&b| b == b'\n') else { return "-- sunberry: a request without bytecode\n".into() };
        let uri = std::str::from_utf8(&request[..at]).ok().and_then(|q| format!("/?{q}").parse().ok());
        let query = uri.and_then(|uri| Query::<LuauQuery>::try_from_uri(&uri).ok());
        let Some(Query(query)) = query else { return "-- sunberry: options that don't read\n".into() };
        let bytecode = Bytes::copy_from_slice(&request[at + 1..]);
        // (whoever runs the server doesn't wait behind themselves)
        let _turn = match (who.account.as_ref().filter(|a| !a.master), &self.access) {
            (Some(account), Access::Accounts(accounts)) => {
                let settings = &accounts.book().settings;
                if settings.paused {
                    return "-- sunberry: this server is paused\n".into();
                }
                if let Some(why) = too_big(&bytecode, settings) {
                    return why;
                }
                match self.front.turn(&account.id, most(account, settings), bytecode.len(), || self.today(account)).await {
                    Ok(turn) => Some(turn),
                    Err(busy) => return format!("-- sunberry: {busy}\n"),
                }
            }
            _ => None,
        };
        self.either(query, bytecode, who).await
    }

    async fn game(&self, request: &[u8], who: &Caller) -> Result<Value, String> {
        let (Access::Accounts(accounts), Some(me)) = (&self.access, &who.account) else { return Err("Sign in first.".into()) };
        let at = request.iter().position(|&b| b == b'\n').ok_or("That request doesn't read.")?;
        let uri = std::str::from_utf8(&request[..at]).ok().and_then(|q| format!("/?{q}").parse().ok());
        let Query(query) = uri.and_then(|uri| Query::<GameQuery>::try_from_uri(&uri).ok()).ok_or("That request doesn't read.")?;
        let (book, data) = (accounts.book(), &request[at + 1..]);
        if !book.settings.keep_source {
            return Err("This server doesn't keep any source, so it can't show games.".into());
        }
        if !me.master && book.settings.paused {
            return Err("This server is paused.".into());
        }
        if !me.master && data.len() > (book.settings.max_mb as usize) << 20 {
            return Err(format!("That's over {} MB.", book.settings.max_mb));
        }
        // (asked again, because the answer got lost)
        if let Some(went) = query.send.as_ref().filter(|_| query.last).and_then(|id| self.games.came(&me.id, id)) {
            return went.map(|()| json!({}));
        }
        let daily = me.limits.games_daily.unwrap_or(book.settings.games_daily);
        if !me.master && daily > 0 && query.part == 0 && self.games.sent_today(&me.id) >= daily as usize {
            return Err(format!("Not now: that's your {daily} game{} for today.", if daily == 1 { "" } else { "s" }));
        }
        let data = match &query.send {
            Some(id) if id.len() > 64 => return Err("That request doesn't read.".into()),
            Some(id) if !query.last => {
                let biggest = if me.master { usize::MAX } else { (book.settings.max_mb as usize) << 20 };
                if query.part == 0 && !me.master {
                    self.front.count_game(&me.id, 0, most(me, &book.settings), || self.today(me)).map_err(|busy| format!("Not now: {busy}."))?;
                }
                return self.games.piece(&me.id, id, query.part, data, biggest).map(|()| json!({}));
            }
            Some(id) => self.games.pieces(&me.id, id, query.part, data)?,
            None => data.to_vec(),
        };
        let core = me.options.core().unwrap_or(self.core);
        let job = Job { encode_key: query.encode_key, lua51: false, name: None, core, options: me.options.clone(), names: None };
        let limits = (!me.master).then(|| most(me, &book.settings));
        let today = limits.map(|_| self.today(me)).unwrap_or_default();
        let (history, account, here, settings) = (self.history.clone(), me.id.clone(), who.session.is_some(), book.settings.clone());
        let went = move |scripts| {
            if let Some(history) = history {
                history.record_game(scripts, &account, here, &settings);
            }
        };
        let (games, workers, front, id) = (self.games.clone(), self.workers.clone(), self.front.clone(), me.id.clone());
        let add = move || {
            // (reading it takes a while too)
            if let Some(most) = limits {
                let today = today.clone();
                front.count_game(&id, 0, most, || today).map_err(|busy| format!("Not now: {busy}."))?;
            }
            let counted = |scripts| limits.map_or(Ok(()), |most| front.count_game(&id, scripts, most, || today).map_err(|busy| format!("This game has {scripts} scripts, and {busy}.")));
            games.add(&id, data, job, workers, counted, went)
        };
        let went = tokio::task::spawn_blocking(add).await.map_err(|e| e.to_string())?;
        if let Some(id) = &query.send {
            self.games.went(&me.id, id, went.clone());
        }
        went.map(|()| json!({}))
    }

    // (what a script fires and loads, with the deep stack that reading source can take)
    async fn does(&self, text: &str) -> Result<Value, String> {
        const MOST: usize = 4 << 20;
        if text.len() > MOST {
            return Ok(json!([]));
        }
        let _turn = self.looking.1.acquire().await.map_err(|e| e.to_string())?;
        let text = text.to_string();
        let look = move || game::each(1, |_| does::told(&does::does(&text, &source::read(&text), None))).remove(0);
        tokio::task::spawn_blocking(look).await.map_err(|e| e.to_string())
    }

    // (moving them to the disk or removing them takes a moment)
    async fn games_changed(&self) -> Result<(), String> {
        let games = self.games.clone();
        tokio::task::spawn_blocking(move || games.apply()).await.map_err(|e| e.to_string())
    }

    fn today(&self, account: &Account) -> VecDeque<u64> {
        let mut all = self.history.as_ref().map(|h| h.today(&account.id)).unwrap_or_default();
        all.extend(self.games.today(&account.id));
        all.make_contiguous().sort_unstable();
        all
    }

    fn screen(&self) -> Result<Value, String> {
        let (Some(history), Some(machine)) = (&self.history, &self.machine) else { return Err("There's no dashboard here.".into()) };
        Ok(json!({ "version": env!("CARGO_PKG_VERSION"), "now": super::sealed::now(), "totals": history.totals(), "machine": machine.now(self.workers.memory()), "waiting": self.waiting() }))
    }

    fn waiting(&self) -> usize {
        self.front.waiting.load(Ordering::Relaxed)
    }

    // whether this visitor gets a captcha on the sign-in page
    fn asks(&self, who: Visitor) -> bool {
        who.outside && self.front.captcha.is_some()
    }

    async fn either(&self, query: LuauQuery, body: Bytes, who: &Caller) -> String {
        match query.lua51 {
            true if self.lua51 => self.decompile(body, None, true, query.name, Core::Old, None, who).await,
            false if self.luau => self.luau(query, body, who).await,
            _ => "-- sunberry: this server doesn't decompile that\n".into(),
        }
    }

    // Runs something that hashes a password, away from the async workers
    async fn hashing<T: Send + 'static>(self: &Arc<Self>, work: impl FnOnce(&Accounts) -> T + Send + 'static) -> Result<T, String> {
        let _turn = self.checking.acquire().await.map_err(|e| e.to_string())?;
        let server = self.clone();
        tokio::task::spawn_blocking(move || match &server.access {
            Access::Accounts(accounts) => Ok(work(accounts)),
            _ => Err("There are no accounts here.".to_string()),
        })
        .await
        .map_err(|e| e.to_string())?
    }

    async fn enter(self: Arc<Self>, enter: Enter, key: Key, api_key: Option<Id>, Visitor { ip: from, .. }: Visitor) -> Result<Value, String> {
        const WAIT: &str = "Too many tries. Wait five minutes.";
        let Access::Accounts(accounts) = &self.access else { return Err("There are no accounts here.".into()) };
        let mode = accounts.book().mode;
        let (id, stay, rests_on) = match enter {
            Enter::Key { stay } => {
                let id = api_key.ok_or("That needs a key.")?;
                (accounts.book().key(&id).ok_or("That key doesn't work here.")?.1.id.clone(), stay, None)
            }
            _ if mode != Mode::Accounts => return Err("This server only takes keys.".into()),
            Enter::Password { name, password, stay } => {
                if !self.sessions.may_try(from) {
                    return Err(WAIT.into());
                }
                let (account, password) = self.hashing(move |a| a.sign_in(&name, &password)).await?.ok_or("Wrong username or password.")?;
                self.sessions.was_right(from);
                (account.id, stay, Some(password))
            }
            Enter::Invite { invite, name, password, stay } => {
                if !self.sessions.may_try(from) {
                    return Err(WAIT.into());
                }
                // (before hashing anything, which is work a stranger could ask for)
                if !accounts.book().invited(&invite) {
                    return Err("That activation key doesn't work. It may have been used already.".into());
                }
                self.sessions.was_right(from);
                let joined = move |a: &Accounts| {
                    let hashed = accounts::new_login(&name, &password)?;
                    a.change(|book| book.join(&invite, &name, hashed))
                };
                (self.hashing(joined).await?.map_err(|e| e.to_string())?, stay, None)
            }
        };
        let book = accounts.book();
        let used = api_key.map(|k| hex(&k));
        let proof = rests_on.or_else(|| book.proof(&id, used.as_deref())).ok_or("That account is gone.")?;
        self.sessions.start(key, &id, proof, stay);
        Ok(json!({}))
    }

    // Changes the accounts for someone, if they still may: they could have been removed, signed out or
    // demoted since they asked
    fn change<T>(&self, accounts: &Accounts, session: &Id, master: bool, change: impl FnOnce(&mut accounts::Book) -> Result<T, std::io::Error>) -> Result<T, std::io::Error> {
        accounts.change(|book| {
            let still = self.sessions.find(session).is_some_and(|(_, account, proof)| {
                book.proof(&account, Some(&proof)).as_ref() == Some(&proof) && book.account(&account).is_some_and(|a| a.master || !master)
            });
            if still { change(book) } else { Err(std::io::Error::other("You can't do that anymore.")) }
        })
    }

    async fn asked(self: Arc<Self>, ask: Ask, session: Id, Visitor { ip: from, .. }: Visitor) -> Result<Value, String> {
        let (Access::Accounts(accounts), Some(history)) = (&self.access, &self.history) else { return Err("There's no dashboard here.".into()) };
        // (who they are by now: opening a big request takes a moment)
        let Some((_, Caller { account: Some(me), .. })) = self.caller(&session) else { return Err("Sign in first.".into()) };
        let (me, book) = (&me, accounts.book());
        let only = (!me.master).then_some(me.id.as_str());
        let failed = |e: std::io::Error| e.to_string();
        let master_only = matches!(
            ask,
            Ask::People | Ask::Invite { .. } | Ask::Uninvite { .. } | Ask::Remove { .. } | Ask::SetMaster { .. } | Ask::SetLimits { .. } | Ask::Settings | Ask::SetSettings { .. } | Ask::Clear
                | Ask::Machine | Ask::Standby | Ask::Screens | Ask::NewScreen { .. } | Ask::DropScreen { .. }
        );
        if master_only && !me.master {
            return Err("Only masters can do that.".into());
        }
        if book.mode == Mode::Keys && matches!(ask, Ask::Keys | Ask::NewKey { .. } | Ask::DropKey { .. } | Ask::Password { .. }) {
            return Err("There's one key for each person here.".into());
        }
        match ask {
            Ask::Data { after } => {
                let core = if matches!(self.core, Core::Old) { "old" } else { "next" };
                let model = self.names(&book.settings, me).map(|n| n.0.model().to_string());
                let people = book.accounts.iter().filter(|a| me.master || a.id == me.id).map(|a| (a.id.clone(), json!(a.name))).collect::<serde_json::Map<_, _>>();
                let pictures = book.accounts.iter().filter(|a| me.master || a.id == me.id).filter_map(|a| Some((a.id.clone(), json!(a.picture.as_ref()?.version)))).collect::<serde_json::Map<_, _>>();
                let server = json!({
                    "version": env!("CARGO_PKG_VERSION"), "asked_model": self.asked_model(&book.settings, me).map(|r| r.model().to_string()), "core": core, "luau": self.luau, "lua51": self.lua51, "model": model,
                    "kept": history.on_disk(), "mode": book.mode, "me": { "id": me.id, "name": me.name, "master": me.master }, "people": people, "pictures": pictures,
                });
                Ok(history.data(Some(after), only, server))
            }
            Ask::Source { id } => {
                let (text, named) = history.source(id, only).ok_or("Its source isn't kept anymore.")?;
                let can = self.asked_model(&book.settings, me).is_some() && history.sent(id, only).is_some_and(|(_, lines)| self.when_asked.is_some_and(|most| lines <= most));
                let does = self.does(&text).await?;
                Ok(json!({ "text": text, "does": does, "named": named, "can_name": can, "naming": self.naming_of(id) }))
            }
            Ask::Name { id } => {
                if book.settings.paused && !me.master {
                    return Err("This server is paused.".into());
                }
                let renamer = self.asked_model(&book.settings, me).ok_or("There's no model for that here.")?;
                let (sent, lines) = history.sent(id, only).ok_or("There's nothing left to name in it, or it isn't kept anymore.")?;
                if let Some(limit) = self.when_asked.filter(|&limit| lines > limit) {
                    return Err(format!("Only scripts up to {limit} lines get names here."));
                }
                {
                    let mut naming = self.naming.lock().unwrap_or_else(|e| e.into_inner());
                    let going = |n: &Naming| !matches!(n.at, At::Failed(_));
                    if naming.get(&id).is_some_and(going) {
                        return Ok(json!({}));
                    }
                    if !me.master && naming.values().any(|n| n.account == me.id && going(n)) {
                        return Err("Another script of yours is still getting names.".into());
                    }
                    if !me.master {
                        self.front.count(&me.id, most(me, &book.settings), || self.today(me)).map_err(|busy| format!("Not now: {busy}."))?;
                    }
                    naming.retain(|_, n| n.account != me.id || going(n));
                    naming.insert(id, Naming { account: me.id.clone(), at: At::Waiting });
                }
                tokio::spawn(self.clone().name(id, me.id.clone(), sent, renamer, history.clone()));
                Ok(json!({}))
            }
            Ask::Naming { id } => {
                if !history.has_source(id, only) {
                    return Err("Its source isn't kept anymore.".into());
                }
                Ok(json!(self.naming_of(id)))
            }
            Ask::Games => {
                let mut list = self.games.list(only, &me.id);
                let (all, own) = (&book.settings, me.limits);
                if !me.master {
                    let limits = json!({ "daily": own.games_daily.unwrap_or(all.games_daily), "kept": own.games_kept.unwrap_or(all.games_kept), "mb": own.games_mb.unwrap_or(all.games_mb) });
                    list["room"] = json!({ "limits": limits, "today": self.games.sent_today(&me.id) });
                }
                Ok(list)
            }
            Ask::DropGame { id } => {
                self.games.remove(id, only);
                Ok(json!({}))
            }
            Ask::Game { .. } | Ask::GameScript { .. } | Ask::GameFind { .. } | Ask::GameFiles { .. } | Ask::GameChanges { .. } | Ask::GameDiff { .. } => {
                let comparing = matches!(ask, Ask::GameChanges { .. } | Ask::GameDiff { .. });
                if comparing && book.settings.paused && !me.master {
                    return Err("This server is paused.".into());
                }
                // (big games take a moment: nobody gets to have many looked through at once)
                let own = self.looking.0.lock().unwrap_or_else(|e| e.into_inner()).entry(me.id.clone()).or_insert_with(|| Arc::new(Semaphore::new(2))).clone();
                let _own = own.acquire().await.map_err(|e| e.to_string())?;
                let _all = if comparing { None } else { Some(self.looking.1.acquire().await.map_err(|e| e.to_string())?) };
                let (server, only) = (self.clone(), only.map(str::to_string));
                let look = move || {
                    let (games, only) = (&server.games, only.as_deref());
                    match ask {
                        Ask::Game { id } => games.tree(id, only),
                        Ask::GameScript { id, node } => games.script(id, node, only),
                        Ask::GameFind { id, what } => games.find(id, &what, only),
                        Ask::GameFiles { id } => games.files(id, only),
                        Ask::GameChanges { old, new } => games.changes(old, new, only, &server.workers),
                        Ask::GameDiff { old, new, node } => games.diff(old, new, node, only, &server.workers),
                        _ => unreachable!(),
                    }
                };
                tokio::task::spawn_blocking(look).await.map_err(|e| e.to_string())?
            }
            Ask::Keys => Ok(book.keys.iter().filter(|k| k.account == me.id).map(|k| json!({ "id": k.id, "label": k.label, "created": k.created })).collect()),
            Ask::NewKey { label } => self.change(accounts, &session, master_only, |b| b.add_key(&me.id, &label)).map(Value::from).map_err(failed),
            Ask::DropKey { id } => {
                self.change(accounts, &session, master_only, |b| { b.keys.retain(|k| k.id != id || k.account != me.id); Ok(()) }).map_err(failed)?;
                Ok(json!({}))
            }
            Ask::Password { old, new } => {
                if !self.sessions.may_try(from) {
                    return Err("Too many tries. Wait five minutes.".into());
                }
                let id = me.id.clone();
                let right = self.hashing(move |a| a.right_password(&id, &old)).await?;
                if !right {
                    return Err("That isn't your password.".into());
                }
                self.sessions.was_right(from);
                let hashed = self.hashing(move |_| accounts::new_password(&new)).await?.map_err(failed)?;
                self.change(accounts, &session, master_only, |b| b.set_password(&me.id, hashed.clone())).map_err(failed)?;
                self.sessions.renew(&session, hashed);
                Ok(json!({}))
            }
            Ask::Picture { id } => {
                let of = book.account(&id).filter(|a| me.master || a.id == me.id);
                of.and_then(|a| a.picture.as_ref()).map(|p| json!(p.png)).ok_or_else(|| "There's no picture.".into())
            }
            Ask::SetPicture { png } => {
                let picture = png.map(|p| Picture::read(&p).ok_or(format!("A picture has to be a PNG, {0} by {0}.", picture::SIDE))).transpose()?;
                self.change(accounts, &session, master_only, |b| { b.account_mut(&me.id)?.picture = picture; Ok(()) }).map_err(failed)?;
                Ok(json!({}))
            }
            Ask::Options => Ok(self.options_of(&book.settings, me)),
            Ask::SetOptions { options } => {
                self.change(accounts, &session, master_only, |b| { b.account_mut(&me.id)?.options = options; Ok(()) }).map_err(failed)?;
                self.options_now(accounts, me)
            }
            Ask::SetNames { from } => {
                self.change(accounts, &session, master_only, |b| { b.account_mut(&me.id)?.names = from; Ok(()) }).map_err(failed)?;
                self.options_now(accounts, me)
            }
            Ask::SetAi { provider, model, key, url } => {
                if !book.settings.own_ai && !me.master {
                    return Err("That's turned off here.".into());
                }
                let url = url.map(|u| u.trim().to_string()).filter(|u| !u.is_empty());
                if url.is_some() && !me.master {
                    return Err("Only masters can set another address.".into());
                }
                // (a key that's there already is only kept for where it was meant for)
                let kept = me.ai.as_ref().filter(|a| a.provider == provider && a.url == url).map(|a| a.key.clone());
                let key = key.map(|k| k.trim().to_string()).filter(|k| !k.is_empty()).or(kept).unwrap_or_default();
                if key.len() > 1000 || url.as_ref().is_some_and(|u| u.len() > 1000) {
                    return Err("That's too long for a key or an address.".into());
                }
                let master_only = url.is_some();
                let own = Own { provider, model: model.trim().chars().take(200).collect(), key, url };
                own.ai().check().map_err(|e| if own.key.is_empty() { "It needs an API key.".into() } else { e.to_string() })?;
                self.change(accounts, &session, master_only, |b| { let a = b.account_mut(&me.id)?; a.ai = Some(own); a.names = NamesFrom::Own; Ok(()) }).map_err(failed)?;
                self.options_now(accounts, me)
            }
            Ask::DropAi => {
                self.change(accounts, &session, master_only, |b| { let a = b.account_mut(&me.id)?; a.ai = None; a.names = NamesFrom::default(); Ok(()) }).map_err(failed)?;
                self.options_now(accounts, me)
            }
            Ask::TryAi => {
                if !book.settings.own_ai && !me.master {
                    return Err("That's turned off here.".into());
                }
                let ai = me.ai.as_ref().ok_or("There's no key to try.")?.ai();
                let _turn = self.asking.acquire().await.map_err(|e| e.to_string())?;
                let work = move || ai.suggest("local function f(p1)\n\treturn p1:FindFirstChildOfClass(\"Humanoid\")\nend\n", &["p1"]);
                let names = tokio::task::spawn_blocking(work).await.map_err(|e| e.to_string())?.map_err(failed)?;
                Ok(json!({ "name": names.get("p1") }))
            }
            Ask::Settings => Ok(json!({ "settings": book.settings, "games": self.games.used(None), "model": self.renamer.active().then(|| self.renamer.model()) })),
            Ask::SetSettings { mut settings } => {
                settings.max_mb = settings.max_mb.clamp(1, 64);
                settings.keep_days = settings.keep_days.min(3650);
                let kept = settings.clone();
                self.change(accounts, &session, master_only, |b| { b.settings = settings; Ok(()) }).map_err(failed)?;
                history.apply(&kept, &accounts.dir.join("history.jsonl")).map_err(failed)?;
                if !kept.keep_source {
                    self.games.clear(None);
                }
                self.games_changed().await?;
                Ok(json!({ "settings": kept, "games": self.games.used(None), "model": self.renamer.active().then(|| self.renamer.model()) }))
            }
            Ask::Clear => {
                self.change(accounts, &session, master_only, |_| Ok(())).map_err(failed)?;
                history.clear().map_err(failed)?;
                self.games.clear(None);
                Ok(json!({}))
            }
            Ask::SignOut => {
                self.sessions.end(&session);
                Ok(json!({}))
            }
            Ask::People => {
                let people = book.accounts.iter().map(|a| {
                    let keys = book.keys.iter().filter(|k| k.account == a.id).count();
                    json!({ "id": a.id, "name": a.name, "master": a.master, "created": a.created, "keys": keys, "limits": a.limits })
                });
                let invites = book.invites.iter().map(|i| json!({ "id": i.id, "label": i.label, "created": i.created, "master": i.master }));
                Ok(json!({ "people": people.collect::<Vec<_>>(), "invites": invites.collect::<Vec<_>>(), "settings": book.settings }))
            }
            Ask::Invite { label, master } => self.change(accounts, &session, master_only, |b| b.invite(&label, master, Some(&me.id))).map(Value::from).map_err(failed),
            Ask::SetMaster { id, master } => {
                self.change(accounts, &session, master_only, |b| b.set_master(&id, master)).map_err(failed)?;
                Ok(json!({}))
            }
            Ask::SetLimits { id, limits } => {
                self.change(accounts, &session, master_only, |b| { b.account_mut(&id)?.limits = limits; Ok(()) }).map_err(failed)?;
                self.games_changed().await?;
                Ok(json!({}))
            }
            Ask::Machine => {
                let machine = self.machine.as_ref().ok_or("There's no dashboard here.")?;
                Ok(json!({ "machine": machine.now(self.workers.memory()), "readings": machine.readings(), "totals": history.totals(), "waiting": self.waiting(), "turned_away": self.front.refused.load(Ordering::Relaxed) }))
            }
            Ask::Standby => self.screen(),
            Ask::Screens => Ok(book.screens.iter().map(|s| json!({ "id": s.id, "label": s.label, "created": s.created })).collect()),
            Ask::NewScreen { label } => self.change(accounts, &session, master_only, |b| b.add_screen(&label)).map(Value::from).map_err(failed),
            Ask::DropScreen { id } => {
                self.change(accounts, &session, master_only, |b| { b.screens.retain(|s| s.id != id); Ok(()) }).map_err(failed)?;
                Ok(json!({}))
            }
            Ask::Uninvite { id } => {
                self.change(accounts, &session, master_only, |b| { b.invites.retain(|i| i.id != id); Ok(()) }).map_err(failed)?;
                Ok(json!({}))
            }
            Ask::Remove { id } => {
                self.change(accounts, &session, master_only, |b| b.remove(&id)).map_err(failed)?;
                self.games.clear(Some(&id));
                Ok(json!({}))
            }
        }
    }

    async fn luau(&self, query: LuauQuery, body: Bytes, who: &Caller) -> String {
        let core = match query.core.as_deref() {
            None => who.account.as_ref().and_then(|a| a.options.core()).unwrap_or(self.core),
            Some(name) => match <Core as clap::ValueEnum>::from_str(name, true) {
                Ok(core) => core,
                Err(_) => return format!("-- unknown core {name:?}, expected old or next\n"),
            },
        };
        let asked = query.rename == Some(true);
        let names = match (&who.account, &self.access) {
            _ if query.rename == Some(false) => None,
            (Some(account), Access::Accounts(accounts)) => {
                let settings = &accounts.book().settings;
                self.names(settings, account).or_else(|| Some((self.asked_model(settings, account).filter(|_| asked)?, false)))
            }
            _ => (self.renamer.active() && (asked || self.when_asked.is_none())).then(|| (self.renamer.clone(), false)),
        };
        if asked && names.is_none() {
            return "-- sunberry: there's no model to name variables with (serve --rename or --ai, or your own key on the dashboard)\n".into();
        }
        self.decompile(body, query.encode_key, false, query.name, core, names, who).await
    }

    // who names what's left for someone, and whether they pay for it themselves
    fn names(&self, settings: &Settings, who: &Account) -> Option<(Renamer, bool)> {
        match (who.names, &who.ai) {
            (NamesFrom::Own, Some(own)) if settings.own_ai || who.master => Some((Renamer { rename: None, ai: own.ai(), most_lines: None, ..self.renamer.clone() }, true)),
            (NamesFrom::Server, _) if self.renamer.active() && self.when_asked.is_none() && (settings.share_model || who.master) => Some((self.renamer.clone(), false)),
            _ => None,
        }
    }

    // the model that only names what someone asks for, if they can use it
    fn asked_model(&self, settings: &Settings, who: &Account) -> Option<Renamer> {
        (self.renamer.active() && self.when_asked.is_some() && (settings.share_model || who.master)).then(|| self.renamer.clone())
    }

    fn naming_of(&self, id: u64) -> Option<At> {
        self.naming.lock().unwrap_or_else(|e| e.into_inner()).get(&id).map(|n| n.at.clone())
    }

    // Decompiles a script again, now with names. In the background: it can take longer than a
    // tunnel lets a request take
    async fn name(self: Arc<Self>, id: u64, account: String, sent: Sent, renamer: Renamer, history: Arc<History>) {
        let _turn = self.renaming.acquire().await.ok();
        let now = |at: Option<At>| {
            let mut naming = self.naming.lock().unwrap_or_else(|e| e.into_inner());
            match at {
                Some(at) => naming.entry(id).and_modify(|n| n.at = at),
                None => return drop(naming.remove(&id)),
            };
        };
        now(Some(At::Running));
        let model = renamer.model().to_string();
        let job = Job { encode_key: sent.encode_key, lua51: false, name: sent.name, core: Core::Next, options: sent.options, names: None };
        let done = self.decompile_blocking(sent.body, job, Some(renamer), &account).await;
        now(match &done {
            Decompiled { unnamed: Some(why), .. } => {
                tracing::warn!("a script got no names: {why}");
                Some(At::Failed(format!("No names this time: {why}")))
            }
            Decompiled { named: 0, .. } => Some(At::Failed(format!("{model} wasn't sure enough about any of them."))),
            _ => {
                history.renamed(id, done);
                None
            }
        });
    }

    fn options_now(&self, accounts: &Accounts, me: &Account) -> Result<Value, String> {
        let book = accounts.book();
        Ok(self.options_of(&book.settings, book.account(&me.id).ok_or("That account is gone.")?))
    }

    // (someone's provider key stays here: only its end is shown, to tell which one it is)
    fn options_of(&self, settings: &Settings, me: &Account) -> Value {
        let ai = me.ai.as_ref().map(|a| {
            let end = if a.key.len() >= 16 { &a.key[a.key.len() - 4..] } else { "" };
            json!({ "provider": a.provider, "model": a.model, "url": a.url, "end": end })
        });
        let sample = decompile::run(dashboard::SAMPLE, &Job { options: me.options.clone(), ..Job::sample() }, &mut |_| ()).0;
        json!({
            "options": me.options, "defaults": Wanted::default(), "names": me.names, "ai": ai, "own_ai": settings.own_ai || me.master,
            "model": (self.renamer.active() && self.when_asked.is_none() && (settings.share_model || me.master)).then(|| self.renamer.model()), "sample": sample,
        })
    }

    #[allow(clippy::too_many_arguments)]
    async fn decompile(&self, body: Bytes, encode_key: Option<u8>, lua51: bool, name: Option<String>, core: Core, names: Option<(Renamer, bool)>, who: &Caller) -> String {
        let options = who.account.as_ref().map(|a| a.options.clone()).unwrap_or_default();
        let job = Job { encode_key, lua51, name, core, options, names: None };
        let (Some(history), Access::Accounts(accounts), Some(account)) = (self.history.clone(), &self.access, &who.account) else {
            let _turn = if names.is_some() { self.renaming.acquire().await.ok() } else { None };
            return self.decompile_blocking(body, job, names.map(|n| n.0), "").await.text;
        };
        let settings = accounts.book().settings.clone();
        if let Some(why) = too_big(&body, &settings) {
            return why;
        }
        let turns = names.as_ref().map(|n| if n.1 { &self.asking } else { &self.renaming });
        let _turn = match turns {
            Some(turns) => turns.acquire().await.ok(),
            None => None,
        };
        let (started, size) = (Instant::now(), body.len());
        let _running = history.running();
        let sent = (self.when_asked.is_some() && !lua51).then(|| Sent { body: body.clone(), encode_key, name: job.name.clone(), options: job.options.clone() });
        let name = job.name.clone();
        let done = self.decompile_blocking(body, job, names.map(|n| n.0), &account.id).await;
        history.record(name.as_deref(), size, started.elapsed(), &done, &account.id, who.session.is_some(), &settings, sent);
        done.text
    }

    /// Big scripts take seconds, so keep them off the async workers
    async fn decompile_blocking(&self, body: Bytes, job: Job, renamer: Option<Renamer>, who: &str) -> Decompiled {
        let (workers, who) = (self.workers.clone(), who.to_string());
        tokio::task::spawn_blocking(move || decompile_no_io(body, job, renamer.as_ref(), |bytecode, job| workers.run(bytecode, job, &who)))
            .await
            .unwrap_or_else(|_| Decompiled::new("-- sunberry: this script broke the decompiler\n".to_string(), Outcome::Refused))
    }
}
