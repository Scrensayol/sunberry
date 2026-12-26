// What the server does for people from outside, when it's reached through a Cloudflare Tunnel: who
// they are (to this machine everyone comes from the tunnel), how much they can ask for, and a captcha
// before a password is looked at. Requests from the network at home come here directly and stay as
// they were.

use std::{
    collections::HashMap,
    io::Error,
    net::{IpAddr, SocketAddr},
    path::Path,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use axum::{
    body::{Body, to_bytes},
    extract::{ConnectInfo, Request, State},
    http::{HeaderMap, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use serde_json::Value;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use super::session::network;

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
// bodies being read, from everyone together
const READING: usize = 32;
// scripts of one account being decompiled, and how many more can wait
const RUNNING: usize = 2;
const WAITING: usize = 64;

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
}

impl Seen {
    fn new() -> Seen {
        Seen { since: Instant::now(), requests: 0, sign_ins: 0, now: Arc::new(Semaphore::new(AT_ONCE)) }
    }
}

struct Turns {
    running: Arc<Semaphore>,
    places: Arc<Semaphore>,
}

pub struct Front {
    // whether to believe who the tunnel says it is
    tunnel: bool,
    pub captcha: Option<Captcha>,
    seen: Mutex<HashMap<IpAddr, Seen>>,
    turns: Mutex<HashMap<String, Turns>>,
    reading: Semaphore,
    checking: Semaphore,
}

impl Front {
    pub fn new(tunnel: bool, captcha: Option<&Path>) -> Result<Front, Error> {
        Ok(Front {
            tunnel,
            captcha: captcha.map(Captcha::read).transpose()?,
            seen: Mutex::default(),
            turns: Mutex::default(),
            reading: Semaphore::new(READING),
            checking: Semaphore::new(8),
        })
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
        let mut seen = self.seen.lock().unwrap_or_else(|e| e.into_inner());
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

    /// This account's turn to decompile something. It waits for the ones before it, unless there are
    /// too many already
    pub async fn turn(&self, account: &str) -> Option<OwnedSemaphorePermit> {
        let (running, places) = {
            let mut turns = self.turns.lock().unwrap_or_else(|e| e.into_inner());
            let t = turns.entry(account.into()).or_insert_with(|| Turns { running: Arc::new(Semaphore::new(RUNNING)), places: Arc::new(Semaphore::new(RUNNING + WAITING)) });
            (t.running.clone(), t.places.clone())
        };
        let _place = places.try_acquire_owned().ok()?;
        running.acquire_owned().await.ok()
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
        Some(false) if !said["error-codes"].as_array().is_some_and(|e| e.iter().any(ours)) => Ok(false),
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
    if !visitor.outside || path.starts_with("/dashboard") {
        return next.run(request).await;
    }
    let Some(_place) = front.admit(visitor.ip, path == "/api/sign-in") else {
        return no(StatusCode::TOO_MANY_REQUESTS, "Too many requests. Wait a minute.");
    };
    // the whole body before anything is done with it, so a slow one holds nothing else up
    let (parts, body) = request.into_parts();
    let bytes = {
        let Ok(_reading) = front.reading.acquire().await else { return no(StatusCode::SERVICE_UNAVAILABLE, "stopping") };
        match tokio::time::timeout(BODY_TIME, to_bytes(body, MAX_BODY)).await {
            Ok(Ok(bytes)) => bytes,
            Ok(Err(_)) => return no(StatusCode::PAYLOAD_TOO_LARGE, "That's too big, or it was cut off."),
            Err(_) => return no(StatusCode::REQUEST_TIMEOUT, "That took too long to arrive."),
        }
    };
    next.run(Request::from_parts(parts, Body::from(bytes))).await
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
            let (a, _b) = (front.turn("a").await.unwrap(), front.turn("a").await.unwrap());
            assert!(tokio::time::timeout(soon, front.turn("a")).await.is_err());
            assert!(tokio::time::timeout(soon, front.turn("b")).await.is_ok());
            drop(a);
            assert!(tokio::time::timeout(soon, front.turn("a")).await.is_ok_and(|t| t.is_some()));
        });
    }

    #[test]
    fn captcha_files() {
        let (site, secret) = ("1x00000000000000000000AA", "1x0000000000000000000000000000000AA");
        assert!(Captcha::parse(&format!("{site}\n{secret}\n")).is_some_and(|c| c.site == site && c.secret == secret));
        assert!([site, "", &format!("{site}\n{secret}\nmore"), &format!("{site}\n\"{secret}\"")].iter().all(|t| Captcha::parse(t).is_none()));
    }
}
