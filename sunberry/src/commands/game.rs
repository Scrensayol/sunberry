// `sunberry game`, `sunberry changes` and `sunberry find`: whole games, saved with scripts/dump.luau

use std::{fmt::Write, io::Error, path::Path, time::Duration};

use super::{Core, Job, Outcome, Workers, options::Options};
use crate::game::{self, Game, Id, Script, changes, find, links, project};

struct Open {
    game: Game,
    scripts: Vec<Script>,
    job: Job,
    workers: Workers,
}

fn open(path: &Path, encode_key: Option<u8>, options: Option<&Path>) -> Result<Open, Error> {
    let options = options.map(Options::read).transpose()?.unwrap_or_default();
    let job = Job { encode_key, lua51: false, name: None, core: options.core().unwrap_or(Core::Next), options, names: None };
    let game = Game::open(path)?;
    let workers = Workers::new(Duration::from_secs(60), None)?;
    let scripts = game::decompile(&game, |bytecode, job| workers.run(bytecode, job, ""), &job);
    Ok(Open { game, scripts, job, workers })
}

fn many(count: usize, what: &str) -> String {
    format!("{count} {what}{}", if count == 1 { "" } else { "s" })
}

pub fn game(input: &Path, output: &Path, encode_key: Option<u8>, options: Option<&Path>) -> Result<(), Error> {
    let Open { game, scripts, .. } = open(input, encode_key, options)?;
    project::write(&game, &scripts, output)?;
    let (shown, copies) = game.scripts();
    let links = links::links(&game, &scripts, &shown);
    println!("{} (version {}): {} in {}", game.title, game.version, many(shown.len(), "script"), output.display());
    if !copies.is_empty() {
        println!("{} more are copies of those, see copies.txt", copies.len());
    }
    println!("{} of {} found", links.found, many(links.requires, "require"));
    for (outcome, what) in [(Outcome::Old, "came from the old core and may not be exact"), (Outcome::Refused, "couldn't be decompiled, the files say why")] {
        let ids = shown.iter().filter(|&&id| scripts[game.nodes[id].code.unwrap()].outcome == outcome).map(|&id| game.path(id)).collect::<Vec<_>>();
        if !ids.is_empty() {
            println!("{} {what}:\n  {}", many(ids.len(), "script"), ids.join("\n  "));
        }
    }
    Ok(())
}

fn listed(out: &mut String, title: &str, game: &Game, ids: &[Id]) {
    if !ids.is_empty() {
        let _ = writeln!(out, "\n{title}:");
        *out += &ids.iter().map(|&id| format!("  {}\n", game.path(id))).collect::<String>();
    }
}

pub fn changes(old: &Path, new: &Path, output: Option<&Path>, encode_key: Option<u8>, options: Option<&Path>) -> Result<(), Error> {
    let before = open(old, encode_key, options)?;
    let after = open(new, encode_key, options)?;
    if before.game.place != after.game.place {
        println!("(these are two different places: {} and {})", before.game.place, after.game.place);
    }
    let again = |code: usize, names| game::again(&after.game, code, names, |bytecode, job| after.workers.run(bytecode, job, ""), &after.job);
    let c = changes::changes(&before.game, &before.scripts, &after.game, &after.scripts, again);

    let mut out = format!("{}, version {} to {}\n", after.game.title, before.game.version, after.game.version);
    listed(&mut out, "New scripts", &after.game, &c.new);
    listed(&mut out, "Gone scripts", &before.game, &c.gone);
    if !c.moved.is_empty() {
        out += "\nMoved scripts:\n";
        out += &c.moved.iter().map(|&(from, to)| format!("  {} -> {}\n", before.game.path(from), after.game.path(to))).collect::<String>();
    }
    listed(&mut out, "New remotes", &after.game, &c.new_remotes);
    listed(&mut out, "Gone remotes", &before.game, &c.gone_remotes);
    if !c.changed.is_empty() {
        out += "\nChanged scripts:\n";
    }
    for script in &c.changed {
        let count = |want: fn(&changes::Line) -> bool| script.lines.iter().filter(|l| want(l)).count();
        let (more, less) = (count(|l| matches!(l, changes::Line::New(_))), count(|l| matches!(l, changes::Line::Gone(_))));
        let from = before.game.path(script.old);
        let to = after.game.path(script.new);
        let _ = writeln!(out, "  {to} (+{more} -{less}){}", if from == to { String::new() } else { format!(", was {from}") });
        for (title, names) in [("new", &script.functions.new), ("gone", &script.functions.gone), ("changed", &script.functions.changed)] {
            if !names.is_empty() {
                let shown = names.iter().take(12).cloned().collect::<Vec<_>>().join(", ");
                let more = if names.len() > 12 { format!(" and {} more", names.len() - 12) } else { String::new() };
                let _ = writeln!(out, "    {title}: {shown}{more}");
            }
        }
    }
    if c.new.is_empty() && c.gone.is_empty() && c.moved.is_empty() && c.changed.is_empty() && c.new_remotes.is_empty() && c.gone_remotes.is_empty() {
        out += "\nNothing changed that a player's side of the game can see.\n";
    }
    if c.same > 0 {
        let _ = writeln!(out, "\n{} compiled differently, but the same as before", many(c.same, "script"));
    }
    print!("{out}");
    if let Some(output) = output {
        let mut text = String::new();
        for s in &c.changed {
            let old = &before.scripts[before.game.nodes[s.old].code.unwrap()].text;
            text += &changes::patch(&format!("old/{}", before.game.path(s.old)), &format!("new/{}", after.game.path(s.new)), old, &s.text, &s.lines);
        }
        for (ids, game, scripts, new) in [(&c.new, &after.game, &after.scripts, true), (&c.gone, &before.game, &before.scripts, false)] {
            for &id in ids {
                let code = &scripts[game.nodes[id].code.unwrap()].text;
                let lines = (0..code.lines().count()).map(|i| if new { changes::Line::New(i) } else { changes::Line::Gone(i) }).collect::<Vec<_>>();
                let path = game.path(id);
                text += &if new { changes::patch("/dev/null", &format!("new/{path}"), "", code, &lines) } else { changes::patch(&format!("old/{path}"), "/dev/null", code, "", &lines) };
            }
        }
        std::fs::write(output, text).map_err(|e| Error::new(e.kind(), format!("{}: {e}", output.display())))?;
        println!("\nThe changed lines are in {}", output.display());
    }
    Ok(())
}

pub fn find(input: &Path, what: &str, encode_key: Option<u8>, options: Option<&Path>) -> Result<(), Error> {
    let Open { game, scripts, .. } = open(input, encode_key, options)?;
    let shown = game.scripts().0;
    let links = links::links(&game, &scripts, &shown);
    let found = find::find(&game, &scripts, &links, &shown, what);
    if found.is_empty() {
        println!("nothing in this game says {what}");
    }
    for (i, group) in found.iter().enumerate() {
        if i > 0 {
            println!();
        }
        match &group.thing {
            Some(links::Thing::Node(id)) => println!("{} ({})", game.path(*id), game.nodes[*id].class),
            Some(thing) => println!("{}", find::name(&game, thing)),
            None => println!("Lines that say it"),
        }
        if group.hits.is_empty() {
            println!("  no script here uses it in a way that can be followed");
        }
        let mut how = None;
        for hit in &group.hits {
            if group.thing.is_some() && how != Some(hit.how) {
                println!("  {}:", hit.how.title());
                how = Some(hit.how);
            }
            let text = &scripts[game.nodes[hit.script].code.unwrap()].text;
            let line = text.lines().nth(hit.line).unwrap_or_default().trim();
            let short = line.chars().take(120).collect::<String>();
            println!("    {}:{}: {short}{}", game.path(hit.script), hit.line + 1, if short.len() < line.len() { "…" } else { "" });
        }
    }
    Ok(())
}
