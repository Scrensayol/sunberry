use std::{
    collections::{HashMap, HashSet},
    io::{Error, Read, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use base64::prelude::*;
use serde::{Deserialize, Serialize};

use super::{Core, Renamer, Workers, options::Options, visible};
use crate::game;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    /// from the new core, which refuses what it can't do exactly
    Exact,
    /// from the old core: may not be exact
    Old,
    /// no source: the bytecode is broken
    Refused,
}

pub struct Decompiled {
    pub text: String,
    pub outcome: Outcome,
    /// how many variables a model named
    pub named: usize,
    /// why the model gave no names, when it failed
    pub unnamed: Option<String>,
}

impl Decompiled {
    pub fn new(text: String, outcome: Outcome) -> Decompiled {
        Decompiled { text, outcome, named: 0, unnamed: None }
    }
}

/// One run of a core
#[derive(Clone, Serialize, Deserialize)]
pub struct Job {
    /// what the instructions are encoded with, found out when left out
    #[serde(default)]
    pub encode_key: Option<u8>,
    pub lua51: bool,
    pub name: Option<String>,
    pub core: Core,
    pub options: Options,
    /// what to call the locals that have no name
    pub names: Option<HashMap<String, String>>,
}

impl Job {
    pub fn sample() -> Job {
        Job { encode_key: Some(1), lua51: false, name: Some("Greeter".into()), core: Core::Next, options: Options::default(), names: None }
    }
}

/// `renamer`: what to name placeholders with; when that fails, the script comes out without it and
/// a line at the top says why. `run`: does the work, here or in another process
pub fn decompile_no_io(bytecode: impl Into<Vec<u8>>, mut job: Job, renamer: Option<&Renamer>, run: impl Fn(&[u8], &Job) -> (String, Outcome)) -> Decompiled {
    let bytecode = plain(bytecode.into());

    let started = Instant::now();
    let (text, outcome) = run(&bytecode, &job);
    let mut done = Decompiled::new(text, outcome);
    if let Some(renamer) = renamer.filter(|_| outcome == Outcome::Exact) {
        match rename(&bytecode, &mut job, &done.text, renamer, run) {
            Ok((text, named)) => (done.text, done.named) = (text, named),
            Err(e) => {
                let why = visible(&e.to_string()).collect::<String>();
                done.text = format!("-- sunberry: no new names, {why}\n{}", done.text);
                done.unnamed = Some(why);
            }
        }
    }
    if job.options.header && done.outcome != Outcome::Refused {
        done.text = header(job.name.as_deref(), done.outcome == Outcome::Exact, started) + &done.text;
    }
    done
}

fn header(name: Option<&str>, exact: bool, started: Instant) -> String {
    let name = name.map(|n| visible(n).collect::<String>() + ", ").unwrap_or_default();
    let result = if exact { "exact" } else { "old core, may not be exact" };
    format!("-- {name}{result}, {:.1} ms, sunberry {}\n", started.elapsed().as_secs_f64() * 1000.0, env!("CARGO_PKG_VERSION"))
}

/// Roblox's, which nearly everything has
pub const ROBLOX: u8 = 203;

fn key(bytecode: &[u8], given: Option<u8>) -> u8 {
    given.or_else(|| sunberry_core::key_of(bytecode)).unwrap_or(ROBLOX)
}

/// What a file that isn't Luau bytecode is instead, when that's easy to tell
fn instead(data: &[u8]) -> Option<&'static str> {
    // (what Luau's compiler gives for source that doesn't compile starts with a 0)
    let text = |data: &[u8]| std::str::from_utf8(data).is_ok_and(|t| !t.chars().any(|c| c.is_control() && !c.is_whitespace()));
    match data {
        [] => Some("this file is empty"),
        [0x1b, b'L', b'u', b'a', 0x51, ..] => Some("this is Lua 5.1 bytecode, which needs --lua51"),
        [0x1b, b'L', b'u', b'a', ..] => Some("this is bytecode of another Lua, not Luau or 5.1"),
        // (the first byte is the version, and the newest ones are in the teens)
        [3..=30 | 100, ..] | [0, ..] => None,
        _ if text(data) => Some("this isn't bytecode, it's text"),
        _ => Some("this isn't Luau bytecode"),
    }
}

// what to say about bytecode that can't be read
fn broken(bytecode: &[u8], given: Option<u8>, why: String) -> String {
    let right = || sunberry_core::key_of(bytecode).filter(|&k| Some(k) != given && sunberry_core::check(bytecode, k).is_ok());
    match (instead(bytecode), given) {
        (Some(what), _) => what.into(),
        (None, Some(given)) => right().map_or(why, |k| format!("the encode key is {k}, not {given}")),
        _ => why,
    }
}

/// `refused`: told why the new core refused a script, before the old one gets it
pub fn run(bytecode: &[u8], job: &Job, refused: &mut dyn FnMut(&str)) -> (String, Outcome) {
    let encode_key = if job.lua51 { ROBLOX } else { key(bytecode, job.encode_key) };
    let old = || luau_lifter::decompile_script(bytecode, encode_key, job.name.as_deref());
    match job.core {
        _ if job.lua51 => (lua51_lifter::decompile_bytecode(bytecode), Outcome::Old),
        Core::Old => (old(), Outcome::Old),
        Core::Next => match next(bytecode, encode_key, job) {
            Ok(text) => (text, Outcome::Exact),
            Err((why, true)) => (format!("-- sunberry: {}\n", broken(bytecode, job.encode_key, why)), Outcome::Refused),
            Err((why, false)) if !job.options.fallback => (format!("-- sunberry: the new core refused this script ({why})\n"), Outcome::Refused),
            // the new core refuses what it can't do exactly; the old one still gives something
            // to read, marked so nobody mistakes it for an exact decompile
            Err((why, false)) => {
                refused(&why);
                let text = format!("-- sunberry: the new core refused this script ({why})\n-- below is the old core's output, which may not be exact\n\n{}", old());
                (text, Outcome::Old)
            }
        },
    }
}

// the same script again, with a renamer's names for the locals that had none
fn rename(bytecode: &[u8], job: &mut Job, text: &str, renamer: &Renamer, run: impl Fn(&[u8], &Job) -> (String, Outcome)) -> Result<(String, usize), Error> {
    let names = renamer.suggest(text)?;
    if names.is_empty() {
        return Ok((text.to_string(), 0));
    }
    job.names = Some(names);
    let (renamed, outcome) = run(bytecode, job);
    if outcome != Outcome::Exact {
        return Err(Error::other(renamed.trim_start_matches("-- sunberry: ").trim().to_string()));
    }
    // (some suggestions can't be used, like a keyword)
    let count = job.names.iter().flat_map(HashMap::keys).filter(|old| !mentions(&renamed, old)).count();
    let s = if count == 1 { " was" } else { "s were" };
    let model = visible(renamer.model()).collect::<String>();
    Ok((format!("-- {count} variable name{s} guessed by an AI model ({model})\n{renamed}"), count))
}

fn mentions(text: &str, name: &str) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').any(|word| word == name)
}

// a refusal says why, and whether the bytecode itself is broken (then any source would be made up)
fn next(bytecode: &[u8], encode_key: u8, job: &Job) -> Result<String, (String, bool)> {
    match std::panic::catch_unwind(|| sunberry_core::decompile_with(bytecode, encode_key, naming(job))) {
        Ok(Ok(text)) => Ok(text),
        // (a compile error is whatever text the bytecode has there)
        Ok(Err(e)) => Err((visible(&e.to_string()).collect(), e.is_broken())),
        Err(_) => Err(("it panicked".to_string(), false)),
    }
}

fn naming(job: &Job) -> sunberry_core::Naming<'_> {
    sunberry_core::Naming { script: job.name.as_deref(), renames: job.names.as_ref(), style: job.options.style() }
}

// (scripts get saved as they are or as base64)
fn plain(bytecode: Vec<u8>) -> Vec<u8> {
    // (bytecode itself starts with a small number, which isn't a letter of either)
    if !bytecode.first().is_some_and(|&b| b.is_ascii_graphic() || b.is_ascii_whitespace()) {
        return bytecode;
    }
    let decoded = BASE64_STANDARD.decode(bytecode.trim_ascii()).or_else(|_| BASE64_STANDARD.decode(bytecode.iter().copied().filter(|b| !b.is_ascii_whitespace()).collect::<Vec<_>>()));
    decoded.ok().filter(|b| !b.is_empty()).unwrap_or(bytecode)
}

fn named(path: &Path, e: Error) -> Error {
    Error::new(e.kind(), format!("{}: {e}", path.display()))
}

// `-` is whatever comes in
fn read(input: &Path) -> Result<Vec<u8>, Error> {
    if input == Path::new("-") {
        let mut all = Vec::new();
        std::io::stdin().lock().read_to_end(&mut all)?;
        return Ok(all);
    }
    std::fs::read(input).map_err(|e| named(input, e))
}

/// `sunberry decompile`
#[derive(Debug, clap::Args)]
pub struct Ask {
    /// The bytecode: files, or whole folders of them. `-` reads it from another program
    #[arg(value_name = "INPUT", required_unless_present = "input", conflicts_with = "input")]
    files: Vec<PathBuf>,

    /// The same, for one
    #[arg(short, long, value_name = "INPUT")]
    input: Option<PathBuf>,

    /// Where the source goes, `-` prints it. Left out, `Thing.luauc` becomes `Thing.lua` next to it,
    /// and the folder `Things` becomes `Things-decompiled`
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// What encode key the bytecode uses (shuffles instructions). Found out when left out
    #[arg(short, long)]
    encode_key: Option<u8>,

    /// Indicate the bytecode is Lua 5.1, assumes Luau by default
    #[arg(short, long, default_value_t = false)]
    lua51: bool,

    /// The name of the script, used to name the table a module returns. Defaults to
    /// the input file's name
    #[arg(short, long)]
    name: Option<String>,

    /// Which decompiler core to use for Luau
    #[arg(long, value_enum, default_value_t = Core::Next)]
    core: Core,

    /// With the new core: when it refuses a script, print why and exit with status 3
    /// instead of falling back to the old core's output (what test suites like Rosetta
    /// want: a refusal isn't a wrong decompile)
    #[arg(long, default_value_t = false)]
    strict: bool,

    /// How to write the source, a JSON file (the dashboard's Options page can save one)
    #[arg(long, value_name = "FILE")]
    options: Option<PathBuf>,

    #[command(flatten)]
    renamer: Renamer,
}

pub fn decompile(ask: Ask) -> Result<(), Error> {
    let Ask { files, input, output, encode_key, lua51, name, core, strict, options, renamer } = ask;
    let options = options.as_deref().map(Options::read).transpose()?.unwrap_or_default();
    if renamer.active() && (lua51 || matches!(core, Core::Old)) {
        return Err(Error::other("--rename and --ai only work with the new core"));
    }
    renamer.ai.check()?;
    let renamer = renamer.active().then_some(&renamer);
    let job = Job { encode_key, lua51, name, core, options, names: None };
    let inputs = if files.is_empty() { input.into_iter().collect() } else { files };
    match &inputs[..] {
        [input] if !input.is_dir() => one(input, output.as_deref(), job, strict, renamer),
        _ => many(&inputs, output.as_deref(), job, strict, renamer),
    }
}

fn write(output: &Path, text: &str) -> Result<(), Error> {
    if output == Path::new("-") {
        return match std::io::stdout().lock().write_all(text.as_bytes()) {
            // (`| head` is allowed to have enough)
            Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => Err(e),
            _ => Ok(()),
        };
    }
    std::fs::write(output, text).map_err(|e| named(output, e))
}

fn one(input: &Path, output: Option<&Path>, mut job: Job, strict: bool, renamer: Option<&Renamer>) -> Result<(), Error> {
    let bytecode = plain(read(input)?);
    let output = match output {
        Some(folder) if folder.is_dir() => folder.join(source_name(input)),
        Some(output) => output.to_path_buf(),
        None if input == Path::new("-") => input.into(),
        // (what's there may be the source it was compiled from)
        None => match beside(input) {
            there if there.exists() && instead(&bytecode).is_none_or(|_| job.lua51) => return Err(Error::other(format!("{0} is there already. To replace it: -o {0}", there.display()))),
            new => new,
        },
    };
    // scripts are usually dumped as <ScriptName>.luauc
    job.name = job.name.or_else(|| Some(input.file_stem()?.to_string_lossy().into_owned())).filter(|n| n != "-");
    if !job.lua51 && matches!(job.core, Core::Next) {
        let (given, encode_key) = (job.encode_key, key(&bytecode, job.encode_key));
        if strict {
            // (a panic is left to crash the process: that's a bug, not a refusal)
            let started = Instant::now();
            return match sunberry_core::decompile_with(&bytecode, encode_key, naming(&job)) {
                Ok(text) => {
                    let here = |bytecode: &[u8], job: &Job| run(bytecode, job, &mut |_| ());
                    let text = renamer.map_or(Ok(text.clone()), |r| rename(&bytecode, &mut job, &text, r, here).map(|r| r.0))?;
                    let header = if job.options.header { header(job.name.as_deref(), true, started) } else { String::new() };
                    write(&output, &(header + &text))
                }
                Err(e) => {
                    let why = if e.is_broken() { broken(&bytecode, given, e.to_string()) } else { e.to_string() };
                    eprintln!("unsupported: {why}");
                    std::process::exit(3);
                }
            };
        }
        if let Err(e) = sunberry_core::check(&bytecode, encode_key) {
            let from = if input == Path::new("-") { "the input".into() } else { input.display().to_string() };
            eprintln!("{from}: {}", broken(&bytecode, given, e.to_string()));
            std::process::exit(3);
        }
    }
    job.core = job.options.core().unwrap_or(job.core);
    let done = decompile_no_io(bytecode, job, renamer, |bytecode, job| run(bytecode, job, &mut |_| ()));
    write(&output, &done.text)
}

// where a file's source goes when nobody says. (Some save bytecode as .lua too)
fn beside(input: &Path) -> PathBuf {
    let itself = input.extension().is_some_and(|e| e.eq_ignore_ascii_case("lua"));
    input.with_extension(if itself { "decompiled.lua" } else { "lua" })
}

fn source_name(input: &Path) -> PathBuf {
    Path::new(input.file_name().unwrap_or("script".as_ref())).with_extension("lua")
}

// every file in a folder and the ones inside, in the same order everywhere
fn inside(folder: &Path, out: &mut Vec<PathBuf>) -> Result<(), Error> {
    let mut all = std::fs::read_dir(folder).and_then(Iterator::collect::<Result<Vec<_>, _>>).map_err(|e| named(folder, e))?;
    all.sort_by_key(|f| f.file_name());
    for file in all {
        // (not through links, which can lead back)
        let kind = file.file_type()?;
        if kind.is_dir() {
            inside(&file.path(), out)?;
        } else if kind.is_file() {
            out.push(file.path());
        }
    }
    Ok(())
}

fn many(inputs: &[PathBuf], output: Option<&Path>, mut job: Job, strict: bool, renamer: Option<&Renamer>) -> Result<(), Error> {
    if job.name.is_some() {
        return Err(Error::other("--name is for one script"));
    }
    if output == Some(Path::new("-")) || inputs.iter().any(|i| i == Path::new("-")) {
        return Err(Error::other("only one script at a time can be read from or printed to the terminal"));
    }
    if let Some(output) = output.filter(|o| o.exists() && !o.is_dir()) {
        return Err(Error::other(format!("{} is a file, and this needs a folder for more than one script", output.display())));
    }
    // each with where its source goes, and whether someone asked for that very file
    let (mut work, mut folders) = (Vec::new(), Vec::new());
    for input in inputs {
        if !input.is_dir() {
            let to = output.map_or_else(|| beside(input), |o| o.join(source_name(input)));
            work.push((input.clone(), to, true));
            continue;
        }
        let to = match output {
            Some(output) if inputs.len() == 1 => output.to_path_buf(),
            _ => {
                // (`.` and `..` have no name of their own)
                let whole = if input.file_name().is_some() { input.clone() } else { input.canonicalize()? };
                let name = whole.file_name().unwrap_or("scripts".as_ref()).to_string_lossy().into_owned();
                match output {
                    Some(output) => output.join(name),
                    None => whole.with_file_name(format!("{name}-decompiled")),
                }
            }
        };
        let mut files = Vec::new();
        inside(input, &mut files)?;
        let skip = to.canonicalize().ok();
        // (what an earlier run left there isn't bytecode)
        files.retain(|f| skip.as_ref().is_none_or(|s| s == &input.canonicalize().unwrap_or_default() || !f.canonicalize().is_ok_and(|f| f.starts_with(s))));
        work.extend(files.into_iter().map(|f| { let at = to.join(f.strip_prefix(input).unwrap_or(&f)).with_extension("lua"); (f, at, false) }));
        folders.push(to);
    }
    // (A.luauc and A.bin would both be A.lua)
    let mut taken = HashSet::new();
    for (from, to, _) in &mut work {
        if !taken.insert(to.clone()) {
            let name = from.file_name().unwrap_or_default().to_string_lossy();
            *to = to.with_file_name(format!("{name}.lua"));
            taken.insert(to.clone());
        }
    }
    job.core = job.options.core().unwrap_or(job.core);
    job.options.fallback &= !strict;
    let workers = Workers::new(Duration::from_secs(60), None)?;
    enum Did {
        Skipped,
        Not(String),
        Done(Outcome),
    }
    let each = |i: usize| -> Did {
        let (from, to, asked) = &work[i];
        let bytecode = match read(from) {
            Ok(bytecode) => plain(bytecode),
            Err(e) => return Did::Not(e.to_string()),
        };
        let other = if job.lua51 { !bytecode.starts_with(b"\x1bLua") } else { instead(&bytecode).is_some() };
        if other && !asked {
            return Did::Skipped;
        }
        // (in a folder that was asked about, nothing of its own is written over)
        if to.exists() && !folders.iter().any(|f| to.starts_with(f)) && output.is_none() || to == from {
            return Did::Not(format!("{} is there already", to.display()));
        }
        let job = Job { name: from.file_stem().map(|n| n.to_string_lossy().into_owned()), ..job.clone() };
        let done = decompile_no_io(bytecode, job, renamer, |bytecode, job| workers.run(bytecode, job, ""));
        if done.outcome == Outcome::Refused {
            let why = done.text.lines().next().unwrap_or_default().trim_start_matches("-- sunberry: ").to_string();
            return Did::Not(format!("{}: {why}", from.display()));
        }
        match to.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::write(to, done.text)) {
            Ok(()) => Did::Done(done.outcome),
            Err(e) => Did::Not(format!("{}: {e}", to.display())),
        }
    };
    // (a model takes every core for itself)
    let done = if renamer.is_some() { (0..work.len()).map(each).collect() } else { game::each(work.len(), each) };
    let count = |want: Outcome| done.iter().filter(|d| matches!(d, Did::Done(o) if *o == want)).count();
    let (exact, old, skipped) = (count(Outcome::Exact), count(Outcome::Old), done.iter().filter(|d| matches!(d, Did::Skipped)).count());
    let not = done.iter().filter_map(|d| if let Did::Not(why) = d { Some(&why[..]) } else { None }).collect::<Vec<_>>();
    let scripts = |n: usize| format!("{n} script{}", if n == 1 { "" } else { "s" });
    let to = folders.first().map(PathBuf::as_path).filter(|_| folders.len() == 1 && inputs.len() == 1).or(output);
    println!("{}{}", scripts(exact + old), to.map(|o| format!(" in {}", o.display())).unwrap_or_default());
    if old > 0 {
        println!("{old} came from the old core and may not be exact, they say so at the top");
    }
    if skipped > 0 {
        println!("{skipped} other file{}, left out", if skipped == 1 { " isn't bytecode" } else { "s aren't bytecode" });
    }
    if !not.is_empty() {
        eprintln!("{} not decompiled:\n  {}", scripts(not.len()), not.join("\n  "));
        std::process::exit(3);
    }
    if exact + old == 0 {
        return Err(Error::other("there's no bytecode in there"));
    }
    Ok(())
}

pub fn disasm(input: &Path, encode_key: Option<u8>) -> Result<(), Error> {
    let bytecode = plain(read(input)?);
    match sunberry_core::disassemble(&bytecode, key(&bytecode, encode_key)) {
        Ok(text) => write(Path::new("-"), &text),
        Err(e) => Err(Error::other(broken(&bytecode, encode_key, e.to_string()))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::dashboard::SAMPLE;

    #[test]
    fn finds_the_key() {
        let auto = |bytecode: &[u8], encode_key| run(bytecode, &Job { encode_key, ..Job::sample() }, &mut |_| ());
        let right = auto(SAMPLE, Some(1));
        assert_eq!(right.1, Outcome::Exact);
        assert!(auto(SAMPLE, None) == right);
        assert_eq!(auto(SAMPLE, Some(203)).0, "-- sunberry: the encode key is 1, not 203\n");
    }

    #[test]
    fn says_what_it_is() {
        assert!(instead(SAMPLE).is_none() && instead(b"\0:1: oops").is_none());
        for (data, what) in [(&b"print('hi')\n"[..], "text"), (b"", "empty"), (b"\x1bLua\x51", "--lua51"), (b"\x1bLua\x54", "another Lua"), (b"\xff\xd8\xff", "isn't Luau")] {
            assert!(instead(data).is_some_and(|w| w.contains(what)), "{what}");
        }
    }

    #[test]
    fn base64_with_line_breaks() {
        let text = BASE64_STANDARD.encode(SAMPLE);
        let wrapped = text.as_bytes().chunks(76).flat_map(|l| [l, b"\r\n"].concat()).collect::<Vec<_>>();
        assert!(plain(text.into_bytes()) == SAMPLE && plain(wrapped) == SAMPLE && plain(SAMPLE.to_vec()) == SAMPLE);
    }

    #[test]
    fn folders() {
        let dir = std::env::temp_dir().join(format!("sunberry-folder-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("in/sub")).unwrap();
        for (name, data) in [("A.luauc", SAMPLE), ("sub/B.lua", b"print()"), ("sub/C.txt", BASE64_STANDARD.encode(SAMPLE).as_bytes())] {
            std::fs::write(dir.join("in").join(name), data).unwrap();
        }
        let mut files = Vec::new();
        inside(&dir.join("in"), &mut files).unwrap();
        assert_eq!(files.iter().map(|f| f.strip_prefix(&dir).unwrap().to_str().unwrap().replace('\\', "/")).collect::<Vec<_>>(), ["in/A.luauc", "in/sub/B.lua", "in/sub/C.txt"]);
        // (its source would be written over the bytecode)
        assert_eq!(beside(Path::new("x/B.lua")), Path::new("x/B.decompiled.lua"));
        assert_eq!(beside(Path::new("x/B.luauc")), Path::new("x/B.lua"));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
