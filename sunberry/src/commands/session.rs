// Signing in to the dashboard. A browser that only has a password has nothing to encrypt with yet, so
// first both sides agree on a key with ML-KEM-768, which a quantum computer isn't known to break. The
// password is sent under that key, and so is everything after it until the session ends.
//
//   hello:   the server's public key, new every ten minutes: what was said under an old one stays
//            unreadable even to someone who later takes over the server
//   sign in: which public key (8), ciphertext (1088), which API key (8, or zeros), a sealed request
//
// The session's key depends on all of that and on the API key when there is one, so whoever answers
// has to have the API key too. A password can't vouch for the server like that: over plain http,
// someone who can change what's on the way could send a page of their own instead of this one.
// Only https stops that.

use std::{
    collections::HashMap,
    io::Error,
    net::IpAddr,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use aws_lc_rs::kem::{AlgorithmId, Ciphertext, DecapsulationKey, ML_KEM_768};
use hmac::Mac;
use sha2::{Digest, Sha256};

use super::sealed::{Id, Key, hmac};

const FRESH: Duration = Duration::from_secs(600);
const CIPHERTEXT: usize = 1088;
// how long a session lasts without being used, and with "stay signed in"
const IDLE: Duration = Duration::from_secs(12 * 3600);
const STAY: Duration = Duration::from_secs(30 * 86400);
// how many one account can have
const EACH: usize = 100;
// wrong tries from one address before it has to wait
const TRIES: u32 = 10;
const WAIT: Duration = Duration::from_secs(300);

struct Pair {
    secret: DecapsulationKey<AlgorithmId>,
    public: Vec<u8>,
    made: Instant,
}

impl Pair {
    fn new() -> Result<Pair, Error> {
        let failed = |_| Error::other("couldn't make a key to sign in with");
        let secret = DecapsulationKey::generate(&ML_KEM_768).map_err(failed)?;
        let public = secret.encapsulation_key().and_then(|k| k.key_bytes().map(|b| b.as_ref().to_vec())).map_err(failed)?;
        Ok(Pair { secret, public, made: Instant::now() })
    }

    fn id(&self) -> [u8; 8] {
        Sha256::digest(&self.public)[..8].try_into().unwrap()
    }
}

struct Session {
    key: Key,
    account: String,
    // see Book::proof
    proof: String,
    stay: bool,
    used: Instant,
}

#[derive(Default)]
pub struct Sessions {
    // the newest last
    pairs: Mutex<Vec<Arc<Pair>>>,
    open: Mutex<HashMap<Id, Session>>,
    tries: Mutex<HashMap<IpAddr, (u32, Instant)>>,
}

impl Sessions {
    pub fn hello(&self) -> Result<Vec<u8>, Error> {
        let mut pairs = self.pairs.lock().unwrap_or_else(|e| e.into_inner());
        if pairs.last().is_none_or(|p| p.made.elapsed() > FRESH) {
            pairs.push(Arc::new(Pair::new()?));
        }
        // (the one before it, for a page that asked just before it changed)
        pairs.retain(|p| p.made.elapsed() < FRESH * 2);
        Ok(pairs.last().unwrap().public.clone())
    }

    /// The key a sign-in is sealed with, and the sealed request itself
    pub fn agree<'a>(&self, message: &'a [u8], api_key: impl FnOnce(&Id) -> Option<Key>) -> Option<(Key, Option<Id>, &'a [u8])> {
        let (which, rest) = message.split_first_chunk::<8>()?;
        let (ciphertext, rest) = rest.split_first_chunk::<CIPHERTEXT>()?;
        let (id, sealed) = rest.split_first_chunk::<8>()?;
        let pair = self.pairs.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|p| p.id() == *which && p.made.elapsed() < FRESH * 2)?.clone();
        let shared = pair.secret.decapsulate(Ciphertext::from(&ciphertext[..])).ok()?;
        let (id, with) = if *id == [0; 8] { (None, [0; 32]) } else { (Some(*id), *api_key(id)?.bytes()) };
        let said = Sha256::new().chain_update(&pair.public).chain_update(ciphertext).chain_update(id.unwrap_or_default()).finalize();
        let key = hmac(&with, &[b"sunberry 1 session", shared.as_ref(), &said]).finalize().into_bytes();
        Some((Key::from(key.into()), id, sealed))
    }

    pub fn start(&self, key: Key, account: &str, proof: String, stay: bool) {
        let mut open = self.open.lock().unwrap_or_else(|e| e.into_inner());
        open.retain(|_, s| !s.over());
        // (someone signing in all the time ends their own oldest)
        while open.values().filter(|s| s.account == account).count() >= EACH {
            let Some(oldest) = open.iter().filter(|(_, s)| s.account == account).min_by_key(|(_, s)| s.used).map(|(id, _)| *id) else { break };
            open.remove(&oldest);
        }
        open.insert(key.id(), Session { key, account: account.into(), proof, stay, used: Instant::now() });
    }

    /// The session's key, whose it is, and what it rests on
    pub fn find(&self, id: &Id) -> Option<(Key, String, String)> {
        let open = self.open.lock().unwrap_or_else(|e| e.into_inner());
        let session = open.get(id).filter(|s| !s.over())?;
        Some((session.key.clone(), session.account.clone(), session.proof.clone()))
    }

    /// Called once a request turned out to be real, so nobody else keeps a session going
    pub fn used(&self, id: &Id) {
        if let Some(s) = self.open.lock().unwrap_or_else(|e| e.into_inner()).get_mut(id) {
            s.used = Instant::now();
        }
    }

    pub fn end(&self, id: &Id) {
        self.open.lock().unwrap_or_else(|e| e.into_inner()).remove(id);
    }

    /// Keeps this session going after its own password change, which ends the others
    pub fn renew(&self, id: &Id, proof: String) {
        if let Some(s) = self.open.lock().unwrap_or_else(|e| e.into_inner()).get_mut(id) {
            s.proof = proof;
        }
    }

    /// Whether this address may try a password now. Counted before it's checked, so sending many at
    /// once doesn't help
    pub fn may_try(&self, from: IpAddr) -> bool {
        let from = network(from);
        let mut tries = self.tries.lock().unwrap_or_else(|e| e.into_inner());
        tries.retain(|_, (_, since)| since.elapsed() < WAIT);
        let try_ = tries.entry(from).or_insert((0, Instant::now()));
        if try_.0 >= TRIES {
            return false;
        }
        *try_ = (try_.0 + 1, Instant::now());
        true
    }

    /// It was right: that one doesn't count. (The wrong ones before it do, or having an account would
    /// be a way to keep guessing at another)
    pub fn was_right(&self, from: IpAddr) {
        if let Some(t) = self.tries.lock().unwrap_or_else(|e| e.into_inner()).get_mut(&network(from)) {
            t.0 = t.0.saturating_sub(1);
        }
    }
}

// (one IPv6 connection has 2^64 addresses to try from)
pub fn network(from: IpAddr) -> IpAddr {
    match from.to_canonical() {
        IpAddr::V6(v6) => IpAddr::V6((u128::from(v6) & !(u64::MAX as u128)).into()),
        v4 => v4,
    }
}

impl Session {
    fn over(&self) -> bool {
        self.used.elapsed() > if self.stay { STAY } else { IDLE }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aws_lc_rs::kem::EncapsulationKey;

    fn sign_in(public: &[u8], api_key: Option<&Key>) -> (Vec<u8>, Vec<u8>) {
        let (ciphertext, shared) = EncapsulationKey::new(&ML_KEM_768, public).unwrap().encapsulate().unwrap();
        let id = api_key.map_or([0; 8], Key::id);
        let said = Sha256::new().chain_update(public).chain_update(ciphertext.as_ref()).chain_update(id).finalize();
        let with = api_key.map_or([0; 32], |k| *k.bytes());
        let key = hmac(&with, &[b"sunberry 1 session", shared.as_ref(), &said]).finalize().into_bytes();
        ([&Sha256::digest(public)[..8], ciphertext.as_ref(), &id, b"rest"].concat(), key.to_vec())
    }

    #[test]
    fn both_sides_agree() {
        let sessions = Sessions::default();
        let public = sessions.hello().unwrap();
        assert_eq!(public, sessions.hello().unwrap());
        let (message, key) = sign_in(&public, None);
        let (agreed, id, rest) = sessions.agree(&message, |_| None).unwrap();
        assert_eq!((&agreed.bytes()[..], id, rest), (&key[..], None, &b"rest"[..]));
        // with an API key the server has, and one it doesn't
        let api = Key::from([3; 32]);
        let (message, key) = sign_in(&public, Some(&api));
        assert_eq!(&sessions.agree(&message, |id| (*id == api.id()).then(|| api.clone())).unwrap().0.bytes()[..], &key[..]);
        assert!(sessions.agree(&message, |_| None).is_none());
        // anything changed gives another key, or none
        for at in [0, 8, 500, 1095] {
            let mut bad = message.clone();
            bad[at] ^= 1;
            assert!(sessions.agree(&bad, |_| Some(api.clone())).is_none_or(|a| a.0.bytes()[..] != key[..]), "byte {at}");
        }
        assert!(sessions.agree(&message[..900], |_| Some(api.clone())).is_none());
    }

    #[test]
    fn sessions_end() {
        let sessions = Sessions::default();
        let keys = [1, 2].map(|n| Key::from([n; 32]));
        for (key, who) in keys.iter().zip(["a", "b"]) {
            sessions.start(key.clone(), who, "old".into(), false);
        }
        sessions.end(&keys[0].id());
        sessions.renew(&keys[1].id(), "new".into());
        assert_eq!(keys.map(|k| sessions.find(&k.id()).map(|f| (f.1, f.2))), [None, Some(("b".into(), "new".into()))]);
    }

    #[test]
    fn guessing_has_to_wait() {
        let sessions = Sessions::default();
        let (here, there) = ([10, 0, 0, 1].into(), [10, 0, 0, 2].into());
        for _ in 0..TRIES {
            assert!(sessions.may_try(here));
        }
        assert!(!sessions.may_try(here) && sessions.may_try(there));
        // (being right once gives back that one try, not the ten before)
        sessions.was_right(here);
        assert!(sessions.may_try(here) && !sessions.may_try(here));
    }
}
