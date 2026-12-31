// What the server does for people from outside, when it's reached through a Cloudflare Tunnel: who
// they are (to this machine everyone comes from the tunnel), how much they can ask for, and a captcha
// before a password is looked at. Requests from the network at home come here directly and stay as
// they were.

use std::{
    collections::{HashMap, VecDeque},
    io::Error,
    net::{IpAddr, SocketAddr},
    path::Path,
    sync::{
        Arc, Mutex, MutexGuard, OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

use axum::{
    body::Body,
    extract::{ConnectInfo, Request, State},
    http::{HeaderMap, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use http_body_util::BodyExt;
use serde_json::Value;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use super::{
    sealed::{Id, now, written_with},
    session::network,
};

// (bytecode of a few MB is already a big script)
const MAX_BODY: usize = 16 << 20;
const BODY_TIME: Duration = Duration::from_secs(30);
const MINUTE: Duration = Duration::from_secs(60);
// what one address can ask for: a page that's open asks up to once a second, an executor saving a
// whole game many times that
const REQUESTS: u32 = 1200;
const AT_ONCE: usize = 32;
// people behind one address signing in, right or wrong
const SIGN_INS: u32 = 12;
// every other request fits in this. A bigger one has to be made with a key that's known here, and
// takes one of these places while it comes in: all there are, and one address's
const SMALL: usize = 64 << 10;
/// What the dashboard asks for. A picture is the most of it
pub const MAX_ASK: usize = 1 << 20;
const READING: usize = 16;
const READING_EACH: usize = 3;
// how many more of one account's scripts can wait, and how much they can be together
const WAITING: usize = 64;
const WAITING_BYTES: usize = 32 << 20;
const DAY: u64 = 86400;
// how many of a day's scripts are counted
const COUNTED: usize = 100_000;

/// Who a request is from
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Visitor {
    pub ip: IpAddr,
    /// through the tunnel
    pub outside: bool,
}

pub struct Captcha {
    pub site: String,
    secret: String,
}

struct Seen {
    since: Instant,
    requests: u32,
    sign_ins: u32,
    now: Arc<Semaphore>,
    reading: Arc<Semaphore>,
}

impl Seen {
    fn new() -> Seen {
        Seen { since: Instant::now(), requests: 0, sign_ins: 0, now: Arc::new(Semaphore::new(AT_ONCE)), reading: Arc::new(Semaphore::new(READING_EACH)) }
    }
}

/// What one account can send. 0 is no limit
#[derive(Clone, Copy, Default)]
pub struct Most {
    pub at_once: u32,
    pub per_minute: u32,
    pub daily: u32,
}

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(|e| e.into_inner())
}

struct Turns {
    at_once: usize,
    running: Arc<Semaphore>,
    // how many more are running than a new limit allows
    over: Arc<Mutex<usize>>,
    places: Arc<Semaphore>,
    // what the waiting ones are together
    bytes: Arc<AtomicUsize>,
    // when the last minute's scripts came, and the last day's
    came: VecDeque<Instant>,
    day: VecDeque<u64>,
}

impl Turns {
    fn new(day: VecDeque<u64>) -> Turns {
        Turns { at_once: 0, running: Arc::new(Semaphore::new(0)), over: Arc::default(), places: Arc::new(Semaphore::new(WAITING)), bytes: Arc::default(), came: VecDeque::new(), day }
    }

    // (after a lower limit, the ones that are done make no place until it fits)
    fn allow(&mut self, at_once: usize) {
        if at_once < self.at_once {
            let fewer = self.at_once - at_once;
            *lock(&self.over) += fewer - self.running.forget_permits(fewer);
        } else {
            let more = at_once - self.at_once;
            let mut over = lock(&self.over);
            let owed = more.min(*over);
            *over -= owed;
            self.running.add_permits(more - owed);
        }
        self.at_once = at_once;
    }

    fn forget_old(&mut self) {
        let since = now().saturating_sub(DAY);
        while self.day.front().is_some_and(|&t| t < since) || self.day.len() > COUNTED {
            self.day.pop_front();
        }
    }

    // counts one more script, unless that's too many
    fn count(&mut self, most: Most) -> Result<(), Busy> {
        self.forget_old();
        if most.daily > 0 && self.day.len() >= (most.daily as usize).min(COUNTED) {
            return Err(Busy::Daily(most.daily));
        }
        while self.came.front().is_some_and(|c| c.elapsed() >= MINUTE) {
            self.came.pop_front();
        }
        if most.per_minute > 0 {
            if self.came.len() >= most.per_minute as usize {
                let next = self.came[self.came.len() - most.per_minute as usize];
                return Err(Busy::Wait(MINUTE.saturating_sub(next.elapsed()).as_secs() + 1));
            }
            self.came.push_back(Instant::now());
        }
        self.day.push_back(now());
        Ok(())
    }
}

/// Someone's place among the scripts that are running, for as long as this is around
#[derive(Debug)]
pub struct Turn {
    place: Option<OwnedSemaphorePermit>,
    over: Arc<Mutex<usize>>,
}

impl Drop for Turn {
    fn drop(&mut self) {
        let mut over = lock(&self.over);
        if let Some(place) = self.place.take()
            && *over > 0
        {
            *over -= 1;
            place.forget();
        }
    }
}

/// Why a script isn't decompiled now
#[derive(Debug, PartialEq)]
pub enum Busy {
    /// too many are waiting already
    Full,
    /// that was enough for this minute: how many seconds until the next one
    Wait(u64),
    /// or for today: how many that is
    Daily(u32),
}

impl std::fmt::Display for Busy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Busy::Full => write!(f, "you're sending too many scripts at once. Try this one again in a moment"),
            Busy::Wait(seconds) => write!(f, "that's enough scripts for this minute. Try this one again in {seconds} s"),
            Busy::Daily(n) => write!(f, "that's your {n} scripts for today"),
        }
    }
}

/// Counts something for as long as this is around
pub struct Counted<'a>(&'a AtomicUsize);

impl Counted<'_> {
    pub fn one(count: &AtomicUsize) -> Counted<'_> {
        count.fetch_add(1, Ordering::Relaxed);
        Counted(count)
    }
}

impl Drop for Counted<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

struct Held(Arc<AtomicUsize>, usize);

impl Drop for Held {
    fn drop(&mut self) {
        self.0.fetch_sub(self.1, Ordering::Relaxed);
    }
}

pub struct Front {
    /// scripts waiting for their account's turn, and requests that were turned away
    pub waiting: AtomicUsize,
    pub refused: AtomicUsize,
    // whether to believe who the tunnel says it is
    tunnel: bool,
    pub captcha: Option<Captcha>,
    seen: Mutex<HashMap<IpAddr, Seen>>,
    turns: Mutex<HashMap<String, Turns>>,
    reading: Arc<Semaphore>,
    checking: Semaphore,
    // whether there's such a key
    known: OnceLock<Box<dyn Fn(&Id) -> bool + Send + Sync>>,
}

impl Front {
    pub fn new(tunnel: bool, captcha: Option<&Path>) -> Result<Front, Error> {
        Ok(Front {
            waiting: AtomicUsize::new(0),
            refused: AtomicUsize::new(0),
            tunnel,
            captcha: captcha.map(Captcha::read).transpose()?,
            seen: Mutex::default(),
            turns: Mutex::default(),
            reading: Arc::new(Semaphore::new(READING)),
            checking: Semaphore::new(8),
            known: OnceLock::new(),
        })
    }

    pub fn knows(&self, known: impl Fn(&Id) -> bool + Send + Sync + 'static) {
        let _ = self.known.set(Box::new(known));
    }

    // Cloudflare puts the visitor's address in this header itself, whatever they sent. Anyone could
    // send it to the port directly, so it only counts from a tunnel on this machine
    fn visitor(&self, from: IpAddr, headers: &HeaderMap) -> Option<Visitor> {
        match headers.get("cf-connecting-ip").filter(|_| self.tunnel && from.to_canonical().is_loopback()) {
            Some(ip) => Some(Visitor { ip: ip.to_str().ok()?.trim().parse().ok()?, outside: true }),
            None => Some(Visitor { ip: from, outside: false }),
        }
    }

    // counts a request; None when it's one too many
    fn admit(&self, ip: IpAddr, sign_in: bool) -> Option<OwnedSemaphorePermit> {
        let mut seen = lock(&self.seen);
        // (those still being answered stay, so waiting a minute doesn't give more at once)
        seen.retain(|_, s| s.since.elapsed() < MINUTE || s.now.available_permits() < AT_ONCE);
        let s = seen.entry(network(ip)).or_insert_with(Seen::new);
        if s.since.elapsed() >= MINUTE {
            (s.since, s.requests, s.sign_ins) = (Instant::now(), 0, 0);
        }
        s.requests += 1;
        s.sign_ins += u32::from(sign_in);
        if s.requests > REQUESTS || sign_in && s.sign_ins > SIGN_INS {
            return None;
        }
        s.now.clone().try_acquire_owned().ok()
    }

    // how it stands for an account. `today`: when they sent the last day's, before this was running
    fn turns<T>(&self, account: &str, today: impl FnOnce() -> VecDeque<u64>, with: impl FnOnce(&mut Turns) -> Result<T, Busy>) -> Result<T, Busy> {
        let mut turns = lock(&self.turns);
        let done = with(turns.entry(account.into()).or_insert_with(|| Turns::new(today())));
        if done.is_err() {
            self.refused.fetch_add(1, Ordering::Relaxed);
        }
        done
    }

    /// Counts something as one of this account's scripts that doesn't take a turn
    pub fn count(&self, account: &str, most: Most, today: impl FnOnce() -> VecDeque<u64>) -> Result<(), Busy> {
        self.turns(account, today, |t| t.count(most))
    }

    /// The same for all the scripts of a game. How many a minute doesn't matter there: a game is sent
    /// once, and decompiled one after another. None yet (0): only whether there are any left today
    pub fn count_game(&self, account: &str, scripts: usize, most: Most, today: impl FnOnce() -> VecDeque<u64>) -> Result<(), Busy> {
        self.turns(account, today, |t| {
            let most = Most { per_minute: 0, ..most };
            t.forget_old();
            if most.daily > 0 && t.day.len() + scripts.max(1) > most.daily as usize {
                return Err(Busy::Daily(most.daily));
            }
            (0..scripts).try_for_each(|_| t.count(most))
        })
    }

    /// This account's turn to decompile something that's this big. It waits for the ones before it,
    /// unless there are too many already
    pub async fn turn(&self, account: &str, most: Most, size: usize, today: impl FnOnce() -> VecDeque<u64>) -> Result<Turn, Busy> {
        let at_once = if most.at_once == 0 { Semaphore::MAX_PERMITS / 2 } else { most.at_once as usize };
        let (running, over, waits) = self.turns(account, today, |t| {
            if t.at_once != at_once {
                t.allow(at_once);
            }
            if let Ok(place) = t.running.clone().try_acquire_owned() {
                let turn = Turn { place: Some(place), over: t.over.clone() };
                return t.count(most).map(|()| (Err(turn), t.over.clone(), None));
            }
            let before = t.bytes.load(Ordering::Relaxed);
            let place = t.places.clone().try_acquire_owned().ok().filter(|_| before == 0 || before + size <= WAITING_BYTES).ok_or(Busy::Full)?;
            t.count(most)?;
            t.bytes.fetch_add(size, Ordering::Relaxed);
            Ok((Ok(t.running.clone()), t.over.clone(), Some((place, Held(t.bytes.clone(), size)))))
        })?;
        let running = match running {
            Ok(running) => running,
            Err(turn) => return Ok(turn),
        };
        let _waiting = (Counted::one(&self.waiting), waits);
        Ok(Turn { place: Some(running.acquire_owned().await.map_err(|_| Busy::Full)?), over })
    }

    /// Whether whoever is signing in may go on
    pub async fn human(&self, answer: Option<String>, who: Visitor) -> Result<(), String> {
        let Some(captcha) = self.captcha.as_ref().filter(|_| who.outside) else { return Ok(()) };
        let answer = answer.filter(|a| !a.is_empty() && a.len() <= 2048).ok_or("Finish the captcha first.")?;
        let _turn = self.checking.acquire().await.map_err(|e| e.to_string())?;
        let secret = captcha.secret.clone();
        match tokio::task::spawn_blocking(move || check(&secret, &answer, who.ip)).await {
            Ok(Ok(true)) => Ok(()),
            Ok(Ok(false)) => Err("The captcha didn't work. Try it again.".into()),
            // (without an answer nobody gets in, or taking Cloudflare's away would open the door)
            Ok(Err(e)) => {
                tracing::warn!("couldn't check a captcha: {e}");
                Err("The captcha can't be checked right now. Try again in a moment.".into())
            }
            Err(e) => Err(e.to_string()),
        }
    }
}

impl Captcha {
    // the file: the site key, a line break, the secret key
    fn read(path: &Path) -> Result<Captcha, Error> {
        let text = std::fs::read_to_string(path).map_err(|e| Error::new(e.kind(), format!("{}: {e}", path.display())))?;
        Captcha::parse(&text).ok_or_else(|| Error::other(format!("{} needs the captcha's site key on its first line and the secret key on its second", path.display())))
    }

    fn parse(text: &str) -> Option<Captcha> {
        let lines = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>();
        let [site, secret] = lines[..] else { return None };
        let key = |k: &str| k.len() >= 20 && k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
        (key(site) && key(secret)).then(|| Captcha { site: site.into(), secret: secret.into() })
    }
}

// (an answer works once, for five minutes, and only for the address its site key was made for)
fn check(secret: &str, answer: &str, ip: IpAddr) -> Result<bool, String> {
    let ip = ip.to_string();
    let mut response = super::ai::agent(Duration::from_secs(10))
        .post("https://challenges.cloudflare.com/turnstile/v0/siteverify")
        .send_form([("secret", secret), ("response", answer), ("remoteip", &ip)])
        .map_err(|e| e.to_string())?;
    let text = response.body_mut().read_to_string().map_err(|e| e.to_string())?;
    let said: Value = serde_json::from_str(&text).map_err(|_| format!("status {}", response.status()))?;
    let ours = |e: &Value| matches!(e.as_str(), Some("missing-input-secret" | "invalid-input-secret" | "internal-error"));
    match said["success"].as_bool() {
        Some(true) => Ok(true),
        Some(false) if !said["error-codes"].as_array().is_some_and(|e| e.iter().any(ours)) => {
            tracing::info!("a captcha was refused: {}", said["error-codes"]);
            Ok(false)
        }
        _ => Err(format!("it said {}", said["error-codes"])),
    }
}

/// Every request comes through here first
pub async fn guard(State(front): State<Arc<Front>>, ConnectInfo(from): ConnectInfo<SocketAddr>, mut request: Request, next: Next) -> Response {
    let no = |status: StatusCode, why: &str| (status, format!("-- sunberry: {why}\n")).into_response();
    let Some(visitor) = front.visitor(from.ip(), request.headers()) else { return no(StatusCode::BAD_REQUEST, "who is this from?") };
    request.extensions_mut().insert(visitor);
    let path = request.uri().path();
    // (the page and its files are the same few bytes for everyone, and Cloudflare serves those)
    if !visitor.outside || path.starts_with("/dashboard") || matches!(path, "/login" | "/join" | "/standby") {
        return finish(next.run(request)).await;
    }
    let Some(place) = front.admit(visitor.ip, path == "/api/sign-in") else {
        front.refused.fetch_add(1, Ordering::Relaxed);
        return no(StatusCode::TOO_MANY_REQUESTS, "Too many requests. Wait a minute.");
    };
    // the whole body before anything is done with it, so a slow one holds nothing else up
    let most = match path {
        "/api/decompile" | "/api/game" => MAX_BODY,
        "/api/dashboard" => MAX_ASK,
        _ => SMALL,
    };
    let (mut parts, body) = request.into_parts();
    match tokio::time::timeout(BODY_TIME, front.read(body, visitor.ip, most)).await {
        Ok(Ok((bytes, reading))) => {
            finish(async move {
                let _place = place;
                if let Some(reading) = reading {
                    parts.extensions.insert(reading);
                }
                next.run(Request::from_parts(parts, Body::from(bytes))).await
            })
            .await
        }
        Ok(Err((status, why))) => no(status, why),
        Err(_) => no(StatusCode::REQUEST_TIMEOUT, "That took too long to arrive."),
    }
}

/// A big request's place among those that are read. It keeps it until it's decrypted, or a lot of
/// them could still be in memory at once
#[derive(Clone)]
pub struct Reading(#[expect(dead_code, reason = "held")] Arc<(Option<OwnedSemaphorePermit>, OwnedSemaphorePermit)>);

// Someone who hangs up doesn't stop what they asked for halfway, so it also keeps its place and is
// counted until it's done
async fn finish(work: impl Future<Output = Response> + Send + 'static) -> Response {
    tokio::spawn(work).await.unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

impl Front {
    async fn read(&self, mut body: Body, from: IpAddr, most: usize) -> Result<(Vec<u8>, Option<Reading>), (StatusCode, &'static str)> {
        const TOO_BIG: (StatusCode, &str) = (StatusCode::PAYLOAD_TOO_LARGE, "That's too big, or it was cut off.");
        let (mut bytes, mut places) = (Vec::new(), None);
        while let Some(frame) = body.frame().await {
            let Ok(data) = frame.map_err(|_| TOO_BIG)?.into_data() else { continue };
            if bytes.len() + data.len() > most {
                return Err(TOO_BIG);
            }
            bytes.extend_from_slice(&data);
            if bytes.len() > SMALL && places.is_none() {
                if !self.known.get().is_none_or(|known| written_with(&bytes).is_some_and(|id| known(&id))) {
                    return Err((StatusCode::UNAUTHORIZED, "wrong key"));
                }
                let stopping = |_| (StatusCode::SERVICE_UNAVAILABLE, "stopping");
                let each = lock(&self.seen).get(&network(from)).map(|s| s.reading.clone());
                let each = match each {
                    Some(each) => Some(each.acquire_owned().await.map_err(stopping)?),
                    None => None,
                };
                places = Some(Reading(Arc::new((each, self.reading.clone().acquire_owned().await.map_err(stopping)?))));
            }
        }
        Ok((bytes, places))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn front(tunnel: bool) -> Front {
        Front::new(tunnel, None).unwrap()
    }

    #[test]
    fn only_the_tunnel_says_who_it_is() {
        let mut headers = HeaderMap::new();
        let (tunnel, home) = (IpAddr::from([127, 0, 0, 1]), IpAddr::from([192, 168, 1, 9]));
        assert_eq!(front(true).visitor(tunnel, &headers), Some(Visitor { ip: tunnel, outside: false }));
        headers.insert("cf-connecting-ip", "203.0.113.7".parse().unwrap());
        let them = Visitor { ip: [203, 0, 113, 7].into(), outside: true };
        assert_eq!(front(true).visitor(tunnel, &headers), Some(them));
        assert_eq!(front(true).visitor("::ffff:127.0.0.1".parse().unwrap(), &headers), Some(them));
        // from anywhere else it's something they made up
        assert_eq!(front(true).visitor(home, &headers), Some(Visitor { ip: home, outside: false }));
        assert_eq!(front(false).visitor(tunnel, &headers), Some(Visitor { ip: tunnel, outside: false }));
        headers.insert("cf-connecting-ip", "nobody".parse().unwrap());
        assert_eq!(front(true).visitor(tunnel, &headers), None);
    }

    #[test]
    fn asking_too_much() {
        let front = front(true);
        let (one, two) = ("2001:db8::1".parse().unwrap(), IpAddr::from([203, 0, 113, 7]));
        for _ in 0..SIGN_INS {
            assert!(front.admit(one, true).is_some());
        }
        // (the same connection has all of 2001:db8::/64)
        assert!(front.admit("2001:db8::2".parse().unwrap(), true).is_none());
        assert!(front.admit(one, false).is_some() && front.admit(two, true).is_some());
        let held = (0..AT_ONCE).map(|_| front.admit(two, false).unwrap()).collect::<Vec<_>>();
        assert!(front.admit(two, false).is_none());
        drop(held);
        assert!(front.admit(two, false).is_some());
        for _ in 0..REQUESTS {
            front.admit(two, false);
        }
        assert!(front.admit(two, false).is_none() && front.admit(one, false).is_some());
    }

    #[test]
    fn one_account_waits_for_itself() {
        tokio::runtime::Builder::new_multi_thread().enable_time().build().unwrap().block_on(async {
            let front = front(true);
            let soon = Duration::from_millis(50);
            let most = |at_once, per_minute, daily| Most { at_once, per_minute, daily };
            let take = |who: &'static str, most| front.turn(who, most, 1, VecDeque::new);
            let turn = |who| take(who, most(2, 0, 0));
            let (a, b) = (turn("a").await.unwrap(), turn("a").await.unwrap());
            assert!(tokio::time::timeout(soon, turn("a")).await.is_err());
            assert_eq!(front.waiting.load(Ordering::Relaxed), 0);
            assert!(tokio::time::timeout(soon, turn("b")).await.is_ok());
            drop(a);
            assert!(tokio::time::timeout(soon, turn("a")).await.is_ok_and(|t| t.is_ok()));
            // a new limit counts the ones that are running already
            let more = (take("a", most(3, 0, 0)).await.unwrap(), take("a", most(3, 0, 0)).await.unwrap());
            assert!(tokio::time::timeout(soon, take("a", most(3, 0, 0))).await.is_err());
            assert!(tokio::time::timeout(soon, take("a", most(1, 0, 0))).await.is_err());
            drop(more);
            assert!(tokio::time::timeout(soon, take("a", most(1, 0, 0))).await.is_err());
            drop(b);
            assert!(tokio::time::timeout(soon, take("a", most(1, 0, 0))).await.is_ok());
            assert!(tokio::time::timeout(soon, take("a", most(0, 0, 0))).await.is_ok());
            // and so many a minute
            for _ in 0..3 {
                assert!(take("c", most(2, 3, 0)).await.is_ok());
            }
            assert!(matches!(take("c", most(2, 3, 0)).await, Err(Busy::Wait(1..=60))));
            assert!(take("c", most(2, 4, 0)).await.is_ok() && take("d", most(2, 3, 0)).await.is_ok());
            // or a day, with the ones that aren't done yet and the ones from before a restart
            let before = || VecDeque::from([now() - DAY - 5, now() - 60]);
            let _running = front.turn("e", most(0, 0, 3), 1, before).await.unwrap();
            assert!(front.count("e", most(0, 0, 3), before).is_ok());
            assert_eq!(take("e", most(0, 0, 3)).await.unwrap_err(), Busy::Daily(3));
        });
    }

    #[test]
    fn what_waits_fits_in_memory() {
        tokio::runtime::Builder::new_multi_thread().enable_time().build().unwrap().block_on(async {
            let front = Arc::new(front(true));
            let one = Most { at_once: 1, ..Most::default() };
            let running = front.turn("a", one, 1, VecDeque::new).await.unwrap();
            let waits = |size| {
                let front = front.clone();
                tokio::spawn(async move { front.turn("a", one, size, VecDeque::new).await.map(drop) })
            };
            let (first, full) = (waits(WAITING_BYTES * 2), Duration::from_millis(50));
            tokio::time::sleep(full).await;
            assert_eq!(waits(1).await.unwrap(), Err(Busy::Full));
            drop(running);
            assert_eq!(first.await.unwrap(), Ok(()));
        });
    }

    #[test]
    fn big_bodies_need_a_key() {
        tokio::runtime::Builder::new_multi_thread().enable_time().build().unwrap().block_on(async {
            let front = front(true);
            front.knows(|id| *id == [7; 8]);
            let sent = |id: u8, size: usize| {
                let mut message = vec![1];
                message.extend([id; 8]);
                message.resize(size, 0);
                Body::from(base64::Engine::encode(&base64::prelude::BASE64_STANDARD, message))
            };
            let from = IpAddr::from([203, 0, 113, 7]);
            assert!(front.read(sent(9, 1000), from, MAX_BODY).await.is_ok());
            assert_eq!(front.read(sent(9, SMALL), from, MAX_BODY).await.err().unwrap().0, StatusCode::UNAUTHORIZED);
            assert!(front.read(sent(7, SMALL), from, MAX_BODY).await.is_ok());
            assert_eq!(front.read(sent(7, SMALL), from, SMALL).await.err().unwrap().0, StatusCode::PAYLOAD_TOO_LARGE);
            assert_eq!(front.read(sent(7, MAX_BODY), from, MAX_BODY).await.err().unwrap().0, StatusCode::PAYLOAD_TOO_LARGE);
        });
    }

    #[test]
    fn captcha_files() {
        let (site, secret) = ("1x00000000000000000000AA", "1x0000000000000000000000000000000AA");
        assert!(Captcha::parse(&format!("{site}\n{secret}\n")).is_some_and(|c| c.site == site && c.secret == secret));
        assert!([site, "", &format!("{site}\n{secret}\nmore"), &format!("{site}\n\"{secret}\"")].iter().all(|t| Captcha::parse(t).is_none()));
    }
}
