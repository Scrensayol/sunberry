use std::{path::Path, time::Instant};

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

// `renamer`: what to name placeholders with; when that fails, the script comes out without it and
// a line at the top says why
pub fn decompile_no_io<T>(bytecode: T, encode_key: u8, lua51: bool, name: Option<&str>, core: Core, options: &Options, renamer: Option<&Renamer>) -> Decompiled
where
    T: Into<Vec<u8>>,
{
    let mut bytecode = bytecode.into();
    if let Ok(decoded) = BASE64_STANDARD.decode(&bytecode) {
        bytecode = decoded;
    }

    let started = Instant::now();
    let mut done = decompile_as(bytecode, encode_key, lua51, name, core, options, renamer);
    if options.header && done.outcome != Outcome::Refused {
        done.text = header(name, done.outcome == Outcome::Exact, started) + &done.text;
    }
    done
}

fn header(name: Option<&str>, exact: bool, started: Instant) -> String {
    let name = name.map(|n| visible(n).collect::<String>() + ", ").unwrap_or_default();
    let result = if exact { "exact" } else { "old core, may not be exact" };
    format!("-- {name}{result}, {:.1} ms, sunberry {}\n", started.elapsed().as_secs_f64() * 1000.0, env!("CARGO_PKG_VERSION"))
}

fn decompile_as(bytecode: Vec<u8>, encode_key: u8, lua51: bool, name: Option<&str>, core: Core, options: &Options, renamer: Option<&Renamer>) -> Decompiled {
    if lua51 {
        return Decompiled::new(lua51_lifter::decompile_bytecode(&bytecode), Outcome::Old);
    }
    match core {
        Core::Old => Decompiled::new(luau_lifter::decompile_script(&bytecode, encode_key, name), Outcome::Old),
        Core::Next => match next(&bytecode, encode_key, name, options) {
            Ok(text) => match renamer.map(|r| rename(&bytecode, encode_key, name, &text, options, r)) {
                None => Decompiled::new(text, Outcome::Exact),
                Some(Ok((renamed, named))) => Decompiled { named, ..Decompiled::new(renamed, Outcome::Exact) },
                Some(Err(e)) => Decompiled { unnamed: Some(e.to_string()), ..Decompiled::new(format!("-- sunberry: no new names, {}\n{text}", visible(&e.to_string()).collect::<String>()), Outcome::Exact) },
            },
            Err((why, true)) => Decompiled::new(format!("-- sunberry: {why}\n"), Outcome::Refused),
            Err((why, false)) if !options.fallback => Decompiled::new(format!("-- sunberry: the new core refused this script ({why})\n"), Outcome::Refused),
            // the new core refuses what it can't do exactly; the old one still gives something
            // to read, marked so nobody mistakes it for an exact decompile
            Err((why, false)) => {
                let old = luau_lifter::decompile_script(&bytecode, encode_key, name);
                let text = format!("-- sunberry: the new core refused this script ({why})\n-- below is the old core's output, which may not be exact\n\n{old}");
                Decompiled::new(text, Outcome::Old)
            }
        },
    }
}

// the same script again, with a renamer's names for the locals that had none
fn rename(bytecode: &[u8], encode_key: u8, name: Option<&str>, text: &str, options: &Options, renamer: &Renamer) -> Result<(String, usize), std::io::Error> {
    let names = renamer.suggest(text)?;
    if names.is_empty() {
        return Ok((text.to_string(), 0));
    }
    let naming = sunberry_core::Naming { script: name, renames: Some(&names), style: options.style() };
    let renamed = sunberry_core::decompile_with(bytecode, encode_key, naming).map_err(|e| std::io::Error::other(e.to_string()))?;
    // (some suggestions can't be used, like a keyword)
    let count = names.keys().filter(|old| !mentions(&renamed, old)).count();
    let s = if count == 1 { " was" } else { "s were" };
    Ok((format!("-- {count} variable name{s} guessed by an AI model ({})\n{renamed}", renamer.model()), count))
}

fn mentions(text: &str, name: &str) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').any(|word| word == name)
}

// a refusal says why, and whether the bytecode itself is broken (then any source would be made up)
fn next(bytecode: &[u8], encode_key: u8, name: Option<&str>, options: &Options) -> Result<String, (String, bool)> {
    match std::panic::catch_unwind(|| sunberry_core::decompile_with(bytecode, encode_key, naming(name, options))) {
        Ok(Ok(text)) => Ok(text),
        Ok(Err(e)) => Err((e.to_string(), e.is_broken())),
        Err(_) => Err(("it panicked".to_string(), false)),
    }
}

fn naming<'a>(script: Option<&'a str>, options: &Options) -> sunberry_core::Naming<'a> {
    sunberry_core::Naming { script, renames: None, style: options.style() }
}

fn read_bytecode(input: &Path) -> Result<Vec<u8>, std::io::Error> {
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
) -> Result<(), std::io::Error> {
    let options = options.map(Options::read).transpose()?.unwrap_or_default();
    if renamer.active() && (lua51 || matches!(core, Core::Old)) {
        return Err(std::io::Error::other("--rename and --ai only work with the new core"));
    }
    renamer.ai.check()?;
    let renamer = renamer.active().then_some(renamer);
    let bytecode = std::fs::read(input)?;
    // scripts are usually dumped as <ScriptName>.luauc
    let name = name.or_else(|| Some(input.file_stem()?.to_string_lossy().into_owned()));
    if strict && !lua51 && matches!(core, Core::Next) {
        let bytecode = BASE64_STANDARD.decode(&bytecode).unwrap_or(bytecode);
        // (a panic is left to crash the process: that's a bug, not a refusal)
        let started = Instant::now();
        return match sunberry_core::decompile_with(&bytecode, encode_key, naming(name.as_deref(), &options)) {
            Ok(text) => {
                let text = renamer.map_or(Ok(text.clone()), |r| rename(&bytecode, encode_key, name.as_deref(), &text, &options, r).map(|r| r.0))?;
                let header = if options.header { header(name.as_deref(), true, started) } else { String::new() };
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
    let out = decompile_no_io(bytecode, encode_key, lua51, name.as_deref(), options.core().unwrap_or(core), &options, renamer);
    std::fs::write(output, out.text)
}

pub fn disasm(input: &Path, encode_key: u8) -> Result<(), std::io::Error> {
    match sunberry_core::disassemble(&read_bytecode(input)?, encode_key) {
        Ok(text) => print!("{text}"),
        Err(e) => eprintln!("{e}"),
    }
    Ok(())
}
