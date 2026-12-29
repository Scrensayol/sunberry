use std::{collections::HashMap, io::Error, path::Path, time::Instant};

use base64::prelude::*;
use serde::{Deserialize, Serialize};

use super::{Core, Renamer, options::Options, visible};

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
    pub encode_key: u8,
    pub lua51: bool,
    pub name: Option<String>,
    pub core: Core,
    pub options: Options,
    /// what to call the locals that have no name
    pub names: Option<HashMap<String, String>>,
}

impl Job {
    pub fn sample() -> Job {
        Job { encode_key: 1, lua51: false, name: Some("Greeter".into()), core: Core::Next, options: Options::default(), names: None }
    }
}

/// `renamer`: what to name placeholders with; when that fails, the script comes out without it and
/// a line at the top says why. `run`: does the work, here or in another process
pub fn decompile_no_io(bytecode: impl Into<Vec<u8>>, mut job: Job, renamer: Option<&Renamer>, run: impl Fn(&[u8], &Job) -> (String, Outcome)) -> Decompiled {
    let mut bytecode = bytecode.into();
    if let Ok(decoded) = BASE64_STANDARD.decode(&bytecode) {
        bytecode = decoded;
    }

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

/// `refused`: told why the new core refused a script, before the old one gets it
pub fn run(bytecode: &[u8], job: &Job, refused: &mut dyn FnMut(&str)) -> (String, Outcome) {
    let old = || luau_lifter::decompile_script(bytecode, job.encode_key, job.name.as_deref());
    match job.core {
        _ if job.lua51 => (lua51_lifter::decompile_bytecode(bytecode), Outcome::Old),
        Core::Old => (old(), Outcome::Old),
        Core::Next => match next(bytecode, job) {
            Ok(text) => (text, Outcome::Exact),
            Err((why, true)) => (format!("-- sunberry: {why}\n"), Outcome::Refused),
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
fn next(bytecode: &[u8], job: &Job) -> Result<String, (String, bool)> {
    match std::panic::catch_unwind(|| sunberry_core::decompile_with(bytecode, job.encode_key, naming(job))) {
        Ok(Ok(text)) => Ok(text),
        // (a compile error is whatever text the bytecode has there)
        Ok(Err(e)) => Err((visible(&e.to_string()).collect(), e.is_broken())),
        Err(_) => Err(("it panicked".to_string(), false)),
    }
}

fn naming(job: &Job) -> sunberry_core::Naming<'_> {
    sunberry_core::Naming { script: job.name.as_deref(), renames: job.names.as_ref(), style: job.options.style() }
}

fn read_bytecode(input: &Path) -> Result<Vec<u8>, Error> {
    let bytecode = std::fs::read(input)?;
    Ok(BASE64_STANDARD.decode(&bytecode).unwrap_or(bytecode))
}

#[allow(clippy::too_many_arguments)]
pub fn decompile(
    input: &Path,
    output: &Path,
    encode_key: u8,
    lua51: bool,
    name: Option<String>,
    core: Core,
    strict: bool,
    options: Option<&Path>,
    renamer: &Renamer,
) -> Result<(), Error> {
    let options = options.map(Options::read).transpose()?.unwrap_or_default();
    if renamer.active() && (lua51 || matches!(core, Core::Old)) {
        return Err(Error::other("--rename and --ai only work with the new core"));
    }
    renamer.ai.check()?;
    let renamer = renamer.active().then_some(renamer);
    let bytecode = std::fs::read(input)?;
    // scripts are usually dumped as <ScriptName>.luauc
    let name = name.or_else(|| Some(input.file_stem()?.to_string_lossy().into_owned()));
    let mut job = Job { encode_key, lua51, name, core, options, names: None };
    if strict && !lua51 && matches!(core, Core::Next) {
        let bytecode = BASE64_STANDARD.decode(&bytecode).unwrap_or(bytecode);
        // (a panic is left to crash the process: that's a bug, not a refusal)
        let started = Instant::now();
        return match sunberry_core::decompile_with(&bytecode, encode_key, naming(&job)) {
            Ok(text) => {
                let here = |bytecode: &[u8], job: &Job| run(bytecode, job, &mut |_| ());
                let text = renamer.map_or(Ok(text.clone()), |r| rename(&bytecode, &mut job, &text, r, here).map(|r| r.0))?;
                let header = if job.options.header { header(job.name.as_deref(), true, started) } else { String::new() };
                std::fs::write(output, header + &text)
            }
            Err(e) => {
                eprintln!("unsupported: {e}");
                std::process::exit(3);
            }
        };
    }
    if !lua51 && matches!(core, Core::Next) {
        let bytecode = BASE64_STANDARD.decode(&bytecode).unwrap_or_else(|_| bytecode.clone());
        if let Err(e) = sunberry_core::check(&bytecode, encode_key) {
            eprintln!("{e}");
            std::process::exit(3);
        }
    }
    job.core = job.options.core().unwrap_or(core);
    let out = decompile_no_io(bytecode, job, renamer, |bytecode, job| run(bytecode, job, &mut |_| ()));
    std::fs::write(output, out.text)
}

pub fn disasm(input: &Path, encode_key: u8) -> Result<(), Error> {
    match sunberry_core::disassemble(&read_bytecode(input)?, encode_key) {
        Ok(text) => print!("{text}"),
        Err(e) => eprintln!("{e}"),
    }
    Ok(())
}
