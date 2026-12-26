// Who can use a server with a dashboard: accounts, their API keys, and activation keys to sign up
// with. Kept in one file only its owner can read, which the server and the terminal commands both
// change: each change locks it, reads it again and replaces it whole.
//
// Passwords are kept as Argon2id hashes and activation keys as hashes too. API keys are kept as they
// are: both sides need them to encrypt with (see sealed.rs), so that file is as secret as they are.

use std::{
    fs::{DirBuilder, File, OpenOptions},
    io::{BufRead, Error, ErrorKind, IsTerminal, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::SystemTime,
};

use argon2::{Algorithm, Argon2, Params, Version};
use base64::prelude::*;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::{
    ai::Own,
    options::Options,
    picture::Picture,
    sealed::{Key, now, random, same},
};

const INVITE: &str = "sba_";
const MIN_PASSWORD: usize = 10;
const MAX_LABEL: usize = 60;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// usernames and passwords, with API keys for executors
    Accounts,
    /// a key is all there is: it signs in and decompiles
    Keys,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    pub name: String,
    pub master: bool,
    password: Option<String>,
    pub created: u64,
    /// how they want their scripts decompiled
    #[serde(default)]
    pub options: Options,
    #[serde(default)]
    pub names: NamesFrom,
    /// kept as it is, like API keys: the server has to send it to the provider
    #[serde(default)]
    pub ai: Option<Own>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picture: Option<Picture>,
}

/// Who names the variables that are left
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NamesFrom {
    /// the server's model, when it has one
    #[default]
    Server,
    /// their own provider and key
    Own,
    Nobody,
}

/// What the master decides for everyone
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// write down the scripts' names
    pub log_names: bool,
    /// keep the newest source in memory, to read on the dashboard
    pub keep_source: bool,
    /// keep the history across restarts
    pub history: bool,
    /// how many days of it, 0 for all
    pub keep_days: u32,
    /// the biggest script anyone can send, in MB
    pub max_mb: u32,
    /// how many scripts a day each person can send, 0 for no limit
    pub daily: u32,
    /// only the master can decompile for now
    pub paused: bool,
    /// everyone can use the model the server was started with
    pub share_model: bool,
    /// everyone can set a provider and key of their own
    pub own_ai: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { log_names: true, keep_source: true, history: true, keep_days: 0, max_mb: 64, daily: 0, paused: false, share_model: true, own_ai: true }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ApiKey {
    pub id: String,
    secret: String,
    pub label: String,
    pub account: String,
    pub created: u64,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Invite {
    pub id: String,
    hash: String,
    pub label: String,
    pub created: u64,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Book {
    pub mode: Mode,
    #[serde(default)]
    pub settings: Settings,
    pub accounts: Vec<Account>,
    pub keys: Vec<ApiKey>,
    pub invites: Vec<Invite>,
}

fn wrong(why: impl Into<String>) -> Error {
    Error::new(ErrorKind::InvalidInput, why.into())
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn hash_password(password: &str) -> Result<String, Error> {
    let salt = random::<16>()?;
    let params = Params::default();
    let hash = stretch(password, &salt, &params)?;
    Ok(format!("argon2id${}${}${}${}${}", params.m_cost(), params.t_cost(), params.p_cost(), hex(&salt), hex(&hash)))
}

fn stretch(password: &str, salt: &[u8], params: &Params) -> Result<[u8; 32], Error> {
    let mut out = [0; 32];
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params.clone());
    argon.hash_password_into(password.as_bytes(), salt, &mut out).map_err(|e| Error::other(e.to_string()))?;
    Ok(out)
}

fn check_password(password: &str, kept: &str) -> bool {
    let parts = kept.split('$').collect::<Vec<_>>();
    let ["argon2id", m, t, p, salt, hash] = parts[..] else { return false };
    let (Ok(m), Ok(t), Ok(p)) = (m.parse(), t.parse(), p.parse()) else { return false };
    let Ok(params) = Params::new(m, t, p, None) else { return false };
    let salt = (0..salt.len() / 2).map_while(|i| u8::from_str_radix(salt.get(i * 2..i * 2 + 2)?, 16).ok()).collect::<Vec<_>>();
    stretch(password, &salt, &params).is_ok_and(|h| same(hex(&h).as_bytes(), hash.as_bytes()))
}

fn good_name(name: &str) -> Result<(), Error> {
    let fits = (1..=32).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b));
    if fits { Ok(()) } else { Err(wrong("A username is up to 32 letters, numbers, dots, dashes and underscores.")) }
}

fn good_password(password: &str) -> Result<(), Error> {
    if password.chars().count() < MIN_PASSWORD {
        return Err(wrong(format!("A password needs at least {MIN_PASSWORD} characters.")));
    }
    if password.len() > 1000 { Err(wrong("That password is too long.")) } else { Ok(()) }
}

fn label(text: &str) -> String {
    text.trim().chars().filter(|c| !c.is_control()).take(MAX_LABEL).collect()
}

impl Book {
    pub fn account(&self, id: &str) -> Option<&Account> {
        self.accounts.iter().find(|a| a.id == id)
    }

    fn named(&self, name: &str) -> Option<&Account> {
        self.accounts.iter().find(|a| a.name.eq_ignore_ascii_case(name))
    }

    fn free(&self, name: &str) -> Result<(), Error> {
        if self.named(name).is_some() { Err(wrong("That name is taken.")) } else { Ok(()) }
    }

    /// What a session of theirs rests on: once it changes, the session is over
    pub fn proof(&self, account: &str, key: Option<&str>) -> Option<String> {
        match self.mode {
            Mode::Accounts => self.account(account)?.password.clone(),
            Mode::Keys => self.keys.iter().find(|k| k.account == account && key.is_none_or(|id| k.id == id)).map(|k| k.id.clone()),
        }
    }

    pub fn invited(&self, invite: &str) -> bool {
        let hash = hex(&Sha256::digest(invite.trim()));
        self.invites.iter().any(|i| same(i.hash.as_bytes(), hash.as_bytes()))
    }

    /// The API key with this id and whose it is
    pub fn key(&self, id: &[u8; 8]) -> Option<(Key, &Account)> {
        let id = hex(id);
        let key = self.keys.iter().find(|k| k.id == id)?;
        Some((Key::parse(&key.secret)?, self.account(&key.account)?))
    }

    fn add_account(&mut self, name: &str, master: bool, password: Option<String>) -> Result<String, Error> {
        self.free(name)?;
        let id = hex(&random::<6>()?);
        self.accounts.push(Account { id: id.clone(), name: name.into(), master, password, created: now(), options: Options::default(), names: NamesFrom::default(), ai: None, picture: None });
        Ok(id)
    }

    /// A new API key, only ever shown now
    pub fn add_key(&mut self, account: &str, name: &str) -> Result<String, Error> {
        if self.keys.iter().filter(|k| k.account == account).count() >= 50 {
            return Err(wrong("That's a lot of keys. Remove one first."));
        }
        let key = Key::new()?;
        let secret = key.text();
        self.keys.push(ApiKey { id: hex(&key.id()), secret: secret.clone(), label: label(name), account: account.into(), created: now() });
        Ok(secret)
    }

    /// Lets someone in: an activation key to sign up with, or in "keys" mode the key itself.
    /// Only ever shown now
    pub fn invite(&mut self, name: &str) -> Result<String, Error> {
        let name = label(name);
        match self.mode {
            Mode::Keys => {
                if name.is_empty() {
                    return Err(wrong("Say who the key is for."));
                }
                let id = self.add_account(&name, false, None)?;
                self.add_key(&id, &name)
            }
            Mode::Accounts => {
                let secret = format!("{INVITE}{}", BASE64_URL_SAFE_NO_PAD.encode(random::<24>()?));
                self.invites.push(Invite { id: hex(&random::<6>()?), hash: hex(&Sha256::digest(&secret)), label: name, created: now() });
                Ok(secret)
            }
        }
    }

    /// Signs up with an activation key, which is used up. Gives the new account's id
    pub fn join(&mut self, invite: &str, name: &str, hashed: String) -> Result<String, Error> {
        let hash = hex(&Sha256::digest(invite.trim()));
        let at = self.invites.iter().position(|i| same(i.hash.as_bytes(), hash.as_bytes())).ok_or_else(|| wrong("That activation key doesn't work. It may have been used already."))?;
        let id = self.add_account(name, false, Some(hashed))?;
        self.invites.remove(at);
        Ok(id)
    }

    pub fn remove(&mut self, id: &str) -> Result<(), Error> {
        let account = self.account(id).ok_or_else(|| wrong("There's no such account."))?;
        if account.master {
            return Err(wrong("The master account stays."));
        }
        self.accounts.retain(|a| a.id != id);
        self.keys.retain(|k| k.account != id);
        Ok(())
    }

    pub fn account_mut(&mut self, id: &str) -> Result<&mut Account, Error> {
        self.accounts.iter_mut().find(|a| a.id == id).ok_or_else(|| wrong("There's no such account."))
    }

    pub fn set_password(&mut self, id: &str, hashed: String) -> Result<(), Error> {
        self.account_mut(id)?.password = Some(hashed);
        Ok(())
    }
}

/// What a name and a password have to be before anything is hashed
pub fn new_login(name: &str, password: &str) -> Result<String, Error> {
    good_name(name)?;
    good_password(password)?;
    hash_password(password)
}

pub fn new_password(password: &str) -> Result<String, Error> {
    good_password(password)?;
    hash_password(password)
}

type Seen = Option<(SystemTime, u64)>;

pub struct Accounts {
    pub dir: PathBuf,
    // as last read, and what the file looked like then
    book: Mutex<(Seen, Arc<Book>)>,
    // checked when there's no such account, so that takes as long as when there is
    nobody: String,
}

impl Accounts {
    fn file(dir: &Path) -> PathBuf {
        dir.join("accounts.json")
    }

    fn seen(dir: &Path) -> Seen {
        let meta = std::fs::metadata(Self::file(dir)).ok()?;
        Some((meta.modified().ok()?, meta.len()))
    }

    fn load(dir: &Path) -> Result<(Seen, Arc<Book>), Error> {
        let (seen, file) = (Self::seen(dir), Self::file(dir));
        let named = |e: Error| Error::new(e.kind(), format!("{}: {e}", file.display()));
        let text = std::fs::read_to_string(&file).map_err(named)?;
        let book = serde_json::from_str(&text).map_err(|e| Error::new(ErrorKind::InvalidData, format!("{}: {e}", file.display())))?;
        Ok((seen, Arc::new(book)))
    }

    pub fn open(dir: &Path) -> Result<Accounts, Error> {
        let book = Self::load(dir)?;
        Ok(Accounts { dir: dir.into(), book: Mutex::new(book), nobody: hash_password("nobody has this one")? })
    }

    pub fn exist(dir: &Path) -> bool {
        Self::file(dir).exists()
    }

    fn save(dir: &Path, book: &Book) -> Result<(), Error> {
        let (file, new) = (Self::file(dir), dir.join("accounts.json.new"));
        // (left behind by a crash, with who knows what permissions)
        let _ = std::fs::remove_file(&new);
        let mut out = private(OpenOptions::new().write(true).create_new(true)).open(&new)?;
        out.write_all(serde_json::to_string_pretty(book).map_err(Error::other)?.as_bytes())?;
        out.sync_all()?;
        std::fs::rename(new, file)
    }

    /// How things stand, also after a change made in the terminal
    pub fn book(&self) -> Arc<Book> {
        let mut kept = self.book.lock().unwrap_or_else(|e| e.into_inner());
        if Self::seen(&self.dir) != kept.0 {
            match Self::load(&self.dir) {
                Ok(new) => *kept = new,
                Err(e) => tracing::warn!("the accounts can't be read again, going on with the ones from before: {e}"),
            }
        }
        kept.1.clone()
    }

    pub fn change<T>(&self, change: impl FnOnce(&mut Book) -> Result<T, Error>) -> Result<T, Error> {
        let lock = private(OpenOptions::new().write(true).create(true).truncate(false)).open(self.dir.join("accounts.lock"))?;
        lock.lock()?;
        let mut book = Book::clone(&Self::load(&self.dir)?.1);
        let out = change(&mut book)?;
        Self::save(&self.dir, &book)?;
        *self.book.lock().unwrap_or_else(|e| e.into_inner()) = (Self::seen(&self.dir), Arc::new(book));
        Ok(out)
    }

    /// The account this name and password are for. Slow on purpose
    pub fn sign_in(&self, name: &str, password: &str) -> Option<Account> {
        let book = self.book();
        let account = book.named(name.trim());
        let kept = account.and_then(|a| a.password.as_deref());
        let right = check_password(password, kept.unwrap_or(&self.nobody));
        account.filter(|_| right && kept.is_some()).cloned()
    }

    pub fn right_password(&self, id: &str, password: &str) -> bool {
        self.book().account(id).and_then(|a| a.password.as_deref()).is_some_and(|kept| check_password(password, kept))
    }
}

fn private(options: &mut OpenOptions) -> &mut OpenOptions {
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(options, 0o600);
    options
}

/// Where a server keeps its accounts and history when it isn't told
pub fn default_dir() -> PathBuf {
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = if cfg!(windows) {
        var("APPDATA")
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|h| h.join("Library/Application Support"))
    } else {
        var("XDG_DATA_HOME").or_else(|| var("HOME").map(|h| h.join(".local/share")))
    };
    base.unwrap_or_default().join("sunberry")
}

// ---- in the terminal ----

fn ask(question: &str) -> Result<String, Error> {
    print!("{question}");
    std::io::stdout().flush()?;
    let mut line = String::new();
    if std::io::stdin().lock().read_line(&mut line)? == 0 {
        return Err(Error::new(ErrorKind::UnexpectedEof, "nothing more to read, so nothing was set up"));
    }
    Ok(line.trim().to_string())
}

fn ask_password(question: &str) -> Result<String, Error> {
    loop {
        let password = rpassword::prompt_password(question)?;
        if let Err(e) = good_password(&password) {
            println!("  {e}");
            continue;
        }
        if rpassword::prompt_password("Again: ")? == password {
            return hash_password(&password);
        }
        println!("  Those weren't the same. Once more:");
    }
}

/// Asks how the dashboard should work and makes the master account or key
pub fn setup(dir: &Path) -> Result<(), Error> {
    if Accounts::exist(dir) {
        return Err(wrong(format!("already set up in {} (`sunberry users --help` has the rest)", dir.display())));
    }
    if !std::io::stdin().is_terminal() {
        return Err(wrong("the dashboard isn't set up yet: run `sunberry setup` in a terminal first"));
    }
    println!("\nLet's set up the dashboard. This is only asked once.\n");
    println!("How should people sign in?");
    println!("  1  With a username and a password");
    println!("  2  With just a key\n");
    let mode = loop {
        match ask("1 or 2: ")?.as_str() {
            "1" => break Mode::Accounts,
            "2" => break Mode::Keys,
            _ => println!("  Just 1 or 2."),
        }
    };
    let mut book = Book { mode, settings: Settings::default(), accounts: vec![], keys: vec![], invites: vec![] };
    let mut master = None;
    match mode {
        Mode::Accounts => {
            println!("\nThe master account sees everything and lets other people in.");
            let name = loop {
                let name = ask("Username: ")?;
                match good_name(&name) {
                    Ok(()) => break name,
                    Err(e) => println!("  {e}"),
                }
            };
            let password = ask_password("Password (it won't show): ")?;
            book.add_account(&name, true, Some(password))?;
        }
        Mode::Keys => {
            let id = book.add_account("master", true, None)?;
            master = Some(book.add_key(&id, "master")?);
        }
    }
    println!("\nThe dashboard can remember what was decompiled across restarts: names and numbers, never source.");
    book.settings.history = !ask("Keep it? [Y/n] ")?.to_ascii_lowercase().starts_with('n');
    let mut folder = DirBuilder::new();
    folder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut folder, 0o700);
    folder.create(dir)?;
    Accounts::save(dir, &book)?;
    if let Some(key) = master {
        println!("\nThis is the master key. It sees everything and lets other people in, so keep it somewhere safe.");
        println!("It's only shown now:\n\n  {key}");
    }
    println!("\nAll set. It's kept in {}\n", dir.display());
    Ok(())
}

pub fn invite(dir: &Path, name: &str) -> Result<(), Error> {
    let accounts = Accounts::open(dir)?;
    let secret = accounts.change(|book| book.invite(name))?;
    match accounts.book().mode {
        Mode::Accounts => println!("An activation key, good for signing up once. It's only shown now:\n\n  {secret}\n"),
        Mode::Keys => println!("A key for {}, to sign in and decompile with. It's only shown now:\n\n  {secret}\n", label(name)),
    }
    Ok(())
}

pub fn list(dir: &Path) -> Result<(), Error> {
    let book = Accounts::open(dir)?.book();
    for a in &book.accounts {
        let keys = book.keys.iter().filter(|k| k.account == a.id).count();
        println!("{:<32}  {:<6}  {keys} key{}", a.name, if a.master { "master" } else { "user" }, if keys == 1 { "" } else { "s" });
    }
    for i in &book.invites {
        println!("{:<32}  waiting to sign up", if i.label.is_empty() { "(activation key)" } else { &i.label });
    }
    Ok(())
}

fn find(book: &Book, name: &str) -> Result<Account, Error> {
    book.named(name).cloned().ok_or_else(|| wrong(format!("there's no one called {name}")))
}

pub fn remove(dir: &Path, name: &str) -> Result<(), Error> {
    Accounts::open(dir)?.change(|book| {
        let id = find(book, name)?.id;
        book.remove(&id)
    })?;
    println!("{name} is out, and so are their keys.");
    Ok(())
}

/// A new password, or in "keys" mode a new key instead of the old one
pub fn reset(dir: &Path, name: &str) -> Result<(), Error> {
    let accounts = Accounts::open(dir)?;
    let account = find(&accounts.book(), name)?;
    match accounts.book().mode {
        Mode::Accounts => {
            let hashed = ask_password(&format!("New password for {}: ", account.name))?;
            accounts.change(|book| book.set_password(&account.id, hashed))?;
            println!("Changed.");
        }
        Mode::Keys => {
            let key = accounts.change(|book| {
                book.keys.retain(|k| k.account != account.id);
                book.add_key(&account.id, &account.name)
            })?;
            println!("The old key doesn't work anymore. The new one is only shown now:\n\n  {key}\n");
        }
    }
    Ok(())
}

/// The history file, when it's kept
pub fn history(accounts: &Accounts) -> Option<PathBuf> {
    accounts.book().settings.history.then(|| accounts.dir.join("history.jsonl"))
}

pub fn open_private(path: &Path) -> Result<File, Error> {
    private(OpenOptions::new().create(true).append(true)).open(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book(mode: Mode) -> Book {
        Book { mode, settings: Settings::default(), accounts: vec![], keys: vec![], invites: vec![] }
    }

    fn folder() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("sunberry-accounts-{}", hex(&random::<8>().unwrap())));
        std::fs::create_dir(&dir).unwrap();
        dir
    }

    #[test]
    fn activation_keys_work_once() {
        let mut b = book(Mode::Accounts);
        b.add_account("luna", true, None).unwrap();
        let key = b.invite("a friend").unwrap();
        assert!(b.join("sba_nope", "friend", String::new()).is_err());
        // (a taken name doesn't use it up)
        assert!(b.join(&key, "LUNA", String::new()).is_err());
        let id = b.join(&format!(" {key}\n"), "friend", String::new()).unwrap();
        assert!(!b.account(&id).unwrap().master);
        assert!(b.join(&key, "another", String::new()).is_err());
    }

    #[test]
    fn removing_someone_ends_their_keys() {
        let mut b = book(Mode::Keys);
        let master = b.add_account("master", true, None).unwrap();
        let key = Key::parse(&b.invite("friend").unwrap()).unwrap();
        let id = b.key(&key.id()).unwrap().1.id.clone();
        assert!(b.invite("Friend").is_err() && b.invite(" ").is_err());
        assert!(b.remove(&master).is_err());
        b.remove(&id).unwrap();
        assert!(b.key(&key.id()).is_none());
    }

    #[test]
    fn passwords() {
        let kept = new_login("luna", "correct horse").unwrap();
        assert!(check_password("correct horse", &kept) && !check_password("correct horsf", &kept) && !kept.contains("horse"));
        assert!(new_login("luna", "short").is_err() && new_login("no spaces", "correct horse").is_err() && new_login("", "correct horse").is_err());
        assert!(!check_password("x", "") && !check_password("x", "argon2id$1$1$1$zz$"));
    }

    #[test]
    fn the_file_is_shared_and_private() {
        let dir = folder();
        let mut b = book(Mode::Accounts);
        b.add_account("luna", true, Some(hash_password("correct horse").unwrap())).unwrap();
        Accounts::save(&dir, &b).unwrap();
        #[cfg(unix)]
        assert_eq!(std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(Accounts::file(&dir)).unwrap().permissions()) & 0o777, 0o600);
        let (server, terminal) = (Accounts::open(&dir).unwrap(), Accounts::open(&dir).unwrap());
        assert!(server.sign_in("Luna", "correct horse").is_some_and(|a| a.master));
        assert!(server.sign_in("luna", "wrong horse").is_none() && server.sign_in("nobody", "correct horse").is_none());
        // what one does, the other sees, and neither undoes
        terminal.change(|b| b.invite("one")).unwrap();
        server.change(|b| b.invite("two")).unwrap();
        assert_eq!((server.book().invites.len(), terminal.book().invites.len()), (2, 2));
        assert!(server.change(|b| { b.invites.clear(); Err::<(), _>(wrong("no")) }).is_err());
        assert_eq!(server.book().invites.len(), 2);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
