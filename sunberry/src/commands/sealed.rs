// Requests and answers only someone with a key of the server's can make or read.
//
// A key is 32 random bytes both sides already have and never send. (A browser that signed in with a
// password doesn't have one: it gets one from the exchange in session.rs.) Each message is encrypted
// with ChaCha20 and then signed with HMAC-SHA256, under keys derived from it and from random
// bytes of the message's own. There is no key exchange to record now and break later: that, and
// public-key signatures, is what a quantum computer would undo. Against a 256-bit key shared
// beforehand the best it's known to do still takes 2^128 steps.
//
//   request:  1, which key (8), time (seconds since 1970, u64 LE), salt (16), text..., signature (32)
//   answer:   1, salt (16), text..., signature (32)       (its keys also depend on the request's salt)

use std::{
    collections::HashMap,
    io::{Error, ErrorKind, Write},
    path::Path,
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

use base64::prelude::*;
use chacha20::{
    ChaCha20,
    cipher::{KeyIvInit, StreamCipher},
};
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};

const VERSION: u8 = 1;
const PREFIX: &str = "sb1_";
const SALT: usize = 16;
const TAG: usize = 32;
// how far apart the two clocks can be, and how long a request's salt is remembered
const WINDOW: u64 = 300;

#[derive(Clone)]
pub struct Key([u8; 32]);

pub type Id = [u8; 8];

pub fn hmac(key: &[u8], parts: &[&[u8]]) -> Hmac<Sha256> {
    let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(key).expect("HMAC takes a key of any length");
    parts.iter().for_each(|p| mac.update(p));
    mac
}

/// Compared in constant time
pub fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0, |d, (x, y)| d | std::hint::black_box(x ^ y)) == 0
}

pub fn random<const N: usize>() -> Result<[u8; N], Error> {
    let mut out = [0; N];
    getrandom::fill(&mut out).map_err(|e| Error::other(e.to_string()))?;
    Ok(out)
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

impl Key {
    pub fn new() -> Result<Key, Error> {
        Ok(Key(random()?))
    }

    pub fn from(bytes: [u8; 32]) -> Key {
        Key(bytes)
    }

    pub fn bytes(&self) -> &[u8; 32] {
        &self.0
    }

    pub fn text(&self) -> String {
        format!("{PREFIX}{}", BASE64_URL_SAFE_NO_PAD.encode(self.0))
    }

    /// Says which key a message is under, and nothing about the key
    pub fn id(&self) -> Id {
        let hash = Sha256::new().chain_update(b"sunberry 1 key").chain_update(self.0).finalize();
        hash[..8].try_into().unwrap()
    }

    pub fn parse(text: &str) -> Option<Key> {
        let bytes = BASE64_URL_SAFE_NO_PAD.decode(text.trim().strip_prefix(PREFIX)?).ok()?;
        Some(Key(bytes.try_into().ok()?))
    }

    pub fn read(path: &Path) -> Result<Key, Error> {
        let text = std::fs::read_to_string(path).map_err(|e| Error::new(e.kind(), format!("{}: {e}", path.display())))?;
        Key::parse(&text).ok_or_else(|| Error::new(ErrorKind::InvalidData, format!("{}: not a sunberry key (make one with `sunberry key`)", path.display())))
    }

    // what encrypts and what signs one message
    fn derive(&self, way: &str, salts: &[&[u8]]) -> ([u8; 32], [u8; 32]) {
        let one = |what: &str| {
            let label = format!("sunberry 1 {way} {what}");
            let mut mac = hmac(&self.0, &[label.as_bytes()]);
            salts.iter().for_each(|s| mac.update(s));
            mac.finalize().into_bytes().into()
        };
        (one("encrypt"), one("sign"))
    }

    fn seal(&self, way: &str, header: &[u8], salts: &[&[u8]], text: &[u8]) -> Vec<u8> {
        let (encrypt, sign) = self.derive(way, salts);
        let mut out = header.to_vec();
        out.extend_from_slice(text);
        // (a key is used for one message, so the nonce can stay zero)
        ChaCha20::new(&encrypt.into(), &[0; 12].into()).apply_keystream(&mut out[header.len()..]);
        let tag = hmac(&sign, &[&out]).finalize().into_bytes();
        out.extend_from_slice(&tag);
        out
    }

    fn open(&self, way: &str, header: usize, salts: &[&[u8]], sealed: &[u8]) -> Option<Vec<u8>> {
        let (encrypt, sign) = self.derive(way, salts);
        let (message, tag) = sealed.split_at_checked(sealed.len().checked_sub(TAG)?)?;
        // (compared in constant time, before anything is decrypted)
        hmac(&sign, &[message]).verify_slice(tag).ok()?;
        let mut text = message.get(header..)?.to_vec();
        ChaCha20::new(&encrypt.into(), &[0; 12].into()).apply_keystream(&mut text);
        Some(text)
    }

    pub fn answer(&self, request_salt: &[u8; SALT], text: &[u8]) -> Result<Vec<u8>, Error> {
        let salt = random::<SALT>()?;
        let mut header = vec![VERSION];
        header.extend_from_slice(&salt);
        Ok(self.seal("answer", &header, &[request_salt, &salt], text))
    }
}

/// Which key the start of a request says it's made with
pub fn written_with(sent: &[u8]) -> Option<Id> {
    let start = BASE64_STANDARD.decode(sent.trim_ascii_start().get(..12)?).ok()?;
    start.strip_prefix(&[VERSION])?.try_into().ok()
}

pub enum Refused {
    // not made with this key, or changed on the way
    Forged,
    // made with it, but not to be answered: why
    Stale(Key, [u8; SALT], &'static str),
}

// a request that opened: whose it is, and what to seal the answer with
pub struct Opened<T> {
    pub salt: [u8; SALT],
    pub text: Vec<u8>,
    pub key: Key,
    pub who: T,
}

// the requests seen lately: one can't be sent again
#[derive(Default)]
pub struct Lock {
    seen: Mutex<HashMap<[u8; SALT], u64>>,
}

impl Lock {
    /// `find`: the key with an id, and whose it is
    pub fn open<T>(&self, sealed: &[u8], find: impl FnOnce(&Id) -> Option<(Key, T)>) -> Result<Opened<T>, Refused> {
        self.open_at(sealed, now(), find)
    }

    fn open_at<T>(&self, sealed: &[u8], now: u64, find: impl FnOnce(&Id) -> Option<(Key, T)>) -> Result<Opened<T>, Refused> {
        const HEADER: usize = 1 + 8 + 8 + SALT;
        let header = sealed.get(..HEADER).filter(|h| h[0] == VERSION).ok_or(Refused::Forged)?;
        let (key, who) = find(header[1..9].try_into().unwrap()).ok_or(Refused::Forged)?;
        let time = u64::from_le_bytes(header[9..17].try_into().unwrap());
        let salt: [u8; SALT] = header[17..].try_into().unwrap();
        let text = key.open("request", HEADER, &[&salt], sealed).ok_or(Refused::Forged)?;
        if time.abs_diff(now) > WINDOW {
            return Err(Refused::Stale(key, salt, "the clocks here and on the server are more than 5 minutes apart"));
        }
        let mut seen = self.seen.lock().unwrap_or_else(|e| e.into_inner());
        // (until it's too old to be accepted anyway: a clock ahead of this one counts too)
        seen.retain(|_, until| *until >= now);
        if seen.insert(salt, time.max(now) + WINDOW).is_some() {
            return Err(Refused::Stale(key, salt, "this request was already answered once"));
        }
        Ok(Opened { salt, text, key, who })
    }
}

/// Makes a key, printed or written to a new file only its owner can read
pub fn new_key(output: Option<&Path>) -> Result<(), Error> {
    let key = Key::new()?.text() + "\n";
    let Some(path) = output else {
        return std::io::stdout().write_all(key.as_bytes());
    };
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(path).map_err(|e| Error::new(e.kind(), format!("{}: {e}", path.display())))?;
    file.write_all(key.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(key: &Key, time: u64, salt: [u8; SALT], text: &[u8]) -> Vec<u8> {
        let mut header = vec![VERSION];
        header.extend_from_slice(&key.id());
        header.extend_from_slice(&time.to_le_bytes());
        header.extend_from_slice(&salt);
        key.seal("request", &header, &[&salt], text)
    }

    #[test]
    fn keys_read_back() {
        let bytes = random::<32>().unwrap();
        let text = format!("{PREFIX}{}\n", BASE64_URL_SAFE_NO_PAD.encode(bytes));
        assert_eq!(Key::parse(&text).unwrap().0, bytes);
        assert!(Key::parse("sb1_short").is_none());
        assert!(Key::parse(&text[4..]).is_none());
        assert!(Key::parse("").is_none());
    }

    fn open(lock: &Lock, key: &Key, sealed: &[u8], now: u64) -> Result<Opened<()>, Refused> {
        lock.open_at(sealed, now, |id| (*id == key.id()).then(|| (key.clone(), ())))
    }

    #[test]
    fn a_request_opens_once_and_only_as_it_was_sealed() {
        let (lock, key) = (Lock::default(), Key([7; 32]));
        let sealed = request(&key, 1000, [1; SALT], b"hello");
        // any bit changed, or anything cut off or added
        for at in 0..sealed.len() {
            let mut bad = sealed.clone();
            bad[at] ^= 1;
            assert!(matches!(open(&lock, &key, &bad, 1000), Err(Refused::Forged)), "byte {at}");
            // (also when the id in it is taken at its word)
            assert!(matches!(lock.open_at(&bad, 1000, |_| Some((key.clone(), ()))), Err(Refused::Forged)), "byte {at}");
        }
        for len in 0..sealed.len() {
            assert!(matches!(open(&lock, &key, &sealed[..len], 1000), Err(Refused::Forged)));
        }
        assert!(matches!(open(&lock, &key, &[&sealed[..], b"x"].concat(), 1000), Err(Refused::Forged)));
        // another key
        assert!(matches!(open(&lock, &Key([8; 32]), &sealed, 1000), Err(Refused::Forged)));
        assert!(matches!(lock.open_at(&sealed, 1000, |_| Some((Key([8; 32]), ()))), Err(Refused::Forged)));
        let opened = open(&lock, &key, &sealed, 1000).ok().unwrap();
        assert_eq!((opened.salt, &opened.text[..]), ([1; SALT], &b"hello"[..]));
        assert!(matches!(open(&lock, &key, &sealed, 1001), Err(Refused::Stale(..))));
    }

    #[test]
    fn old_requests_stay_refused() {
        let (lock, key) = (Lock::default(), Key([7; 32]));
        // from a clock ahead: remembered for as long as it could be accepted
        let ahead = request(&key, 1200, [2; SALT], b"x");
        assert!(open(&lock, &key, &ahead, 1000).is_ok());
        for now in [1001, 1300, 1400, 1500, 1501, 2000] {
            assert!(matches!(open(&lock, &key, &ahead, now), Err(Refused::Stale(..))), "at {now}");
        }
        assert!(matches!(open(&lock, &key, &request(&key, 1000, [3; SALT], b"x"), 1301), Err(Refused::Stale(..))));
        assert!(matches!(open(&lock, &key, &request(&key, u64::MAX, [4; SALT], b"x"), 1000), Err(Refused::Stale(..))));
    }

    #[test]
    fn an_answer_belongs_to_its_request() {
        let key = Key([7; 32]);
        let sealed = key.answer(&[1; SALT], b"source").unwrap();
        let salt: [u8; SALT] = sealed[1..1 + SALT].try_into().unwrap();
        assert_eq!(key.open("answer", 1 + SALT, &[&[1; SALT], &salt], &sealed).unwrap(), b"source");
        assert!(key.open("answer", 1 + SALT, &[&[2; SALT], &salt], &sealed).is_none());
        assert!(key.open("request", 1 + SALT, &[&[1; SALT], &salt], &sealed).is_none());
    }
}
