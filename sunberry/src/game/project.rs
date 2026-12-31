// A game as a folder: each script in a file where it sits in the game, and a sourcemap.json that
// tells editors (luau-lsp, the Luau extension of VS Code) what is where, so that a `require` can be
// followed.

use std::{
    collections::{HashMap, HashSet},
    io::Error,
    path::Path,
};

use serde_json::{Value, json};

use super::{Context, Game, Id, Script};

/// How long the way to a file can be (Windows takes 260 with the folder all of it is in)
const LONGEST: usize = 160;
/// With more than this in a game, its sourcemap only has what scripts look for
const MOST_MAPPED: usize = 100_000;

// a file name every system takes, and that Rojo reads as what it is
fn file_name(name: &str) -> String {
    let mut out = name.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { '_' } else { c }).take(100).collect::<String>();
    while out.len() > 160 {
        out.pop();
    }
    out.truncate(out.trim_end_matches(['.', ' ']).len());
    let stem = out.split('.').next().unwrap_or_default().to_ascii_uppercase();
    let device = ["CON", "PRN", "AUX", "NUL"].contains(&&stem[..]) || stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")) && stem.ends_with(|c: char| c.is_ascii_digit());
    // (`Shop.server` is a script called Shop to Rojo)
    if let Some((_, end)) = out.rsplit_once('.')
        && ["server", "client", "local", "legacy", "plugin"].iter().any(|e| end.eq_ignore_ascii_case(e))
    {
        out.replace_range(out.len() - end.len() - 1..out.len() - end.len(), "_");
    }
    // (`init` is what a script with others inside is saved as)
    if out.trim().is_empty() || out.starts_with('.') || device || out.eq_ignore_ascii_case("init") {
        out.insert(0, '_');
    }
    out
}

// what's the same for systems that don't tell upper from lower case, or an accent of its own from
// one that's part of the letter
fn alike(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        match c as u32 {
            0x300..=0x36f | 0x1ab0..=0x1aff | 0x1dc0..=0x1dff | 0x20d0..=0x20ff | 0x3099 | 0x309a => {
                if out.pop().is_some_and(|c| c != '\u{fffd}') {
                    out.push('\u{fffd}');
                }
            }
            // (which letter with an accent is left open)
            0xc0..=0x24f | 0x1e00..=0x1fff => out.push('\u{fffd}'),
            _ if "άέήίόύώϊϋйёїў".contains(c) => out.push('\u{fffd}'),
            _ => out.extend(c.to_uppercase().flat_map(char::to_lowercase)),
        }
    }
    out
}

/// Where each script's file goes, with `/` between folders
pub fn layout(game: &Game, shown: &[Id]) -> HashMap<Id, String> {
    // what has a script somewhere inside
    let mut holds = HashSet::new();
    for &id in shown {
        for above in game.way(id).into_iter().rev().skip(1) {
            if !holds.insert(above) {
                break;
            }
        }
    }
    let shown = shown.iter().copied().collect::<HashSet<_>>();
    let mut out = HashMap::new();
    let outside = (0..game.nodes.len()).filter(|&i| game.nodes[i].parent.is_none() && game.nodes[i].outside).collect::<Vec<_>>();
    let mut left = vec![("src".to_string(), game.tops().collect::<Vec<_>>()), ("src/(outside the game)".to_string(), outside)];
    let mut far = 0;
    while let Some((folder, ids)) = left.pop() {
        // (on Windows and macOS `Shop` and `shop` are one file)
        let mut taken = HashSet::new();
        for id in ids {
            let node = &game.nodes[id];
            let (script, holds) = (shown.contains(&id), holds.contains(&id));
            if !script && !holds {
                continue;
            }
            let base = file_name(&node.name);
            let kind = match &node.class[..] {
                "LocalScript" => ".client.luau",
                "Script" => match node.context {
                    Some(Context::Client) => ".client.luau",
                    Some(Context::Plugin) => ".plugin.luau",
                    Some(Context::Server) | None => ".server.luau",
                },
                _ => ".luau",
            };
            // (a folder can be called `Shop.luau` too)
            let free = |n: &String| !taken.contains(&alike(n)) && !taken.contains(&alike(&format!("{n}{kind}")));
            let name = (1..).map(|n| if n == 1 { base.clone() } else { format!("{base} ({n})") }).find(free).unwrap();
            taken.extend([alike(&name), alike(&format!("{name}{kind}"))]);
            if script {
                out.insert(id, if holds { format!("{folder}/{name}/init{kind}") } else { format!("{folder}/{name}{kind}") });
            }
            if holds {
                // (what's further down gets a folder of its own; the sourcemap still has it in its place)
                let inside = format!("{folder}/{name}");
                left.push((if inside.len() > LONGEST { far += 1; format!("src/(further down)/{far}") } else { inside }, node.children.clone()));
            }
        }
    }
    out
}

fn sourcemap(game: &Game, files: &HashMap<Id, String>, copies: &HashMap<Id, Id>) -> Value {
    // (children come after their parents, so going backwards each is done before it's needed)
    let mut done = game.nodes.iter().map(|_| None).collect::<Vec<Option<Value>>>();
    let mut wanted = vec![game.nodes.len() <= MOST_MAPPED; game.nodes.len()];
    for id in (0..game.nodes.len()).rev() {
        let node = &game.nodes[id];
        if !wanted[id] && !node.is_script() && !node.is_remote() && !node.is_bindable() {
            continue;
        }
        if let Some(above) = node.parent {
            wanted[above] = true;
        }
        let children = node.children.iter().filter_map(|&c| done[c].take()).collect::<Vec<_>>();
        let mut value = json!({ "name": node.name, "className": node.class });
        if let Some(file) = files.get(copies.get(&id).unwrap_or(&id)) {
            value["filePaths"] = json!([file]);
        }
        if !children.is_empty() {
            value["children"] = children.into();
        }
        done[id] = Some(value);
    }
    let mut tops = game.tops().filter_map(|id| done[id].take()).collect::<Vec<_>>();
    let outside = (0..game.nodes.len()).filter(|&i| game.nodes[i].parent.is_none() && game.nodes[i].outside).filter_map(|id| done[id].take()).collect::<Vec<_>>();
    if !outside.is_empty() {
        tops.push(json!({ "name": "(outside the game)", "className": "Folder", "children": outside }));
    }
    json!({ "name": game.title, "className": "DataModel", "children": tops })
}

/// Every file of the folder: where it goes, and what's in it
pub fn files(game: &Game, scripts: &[Script]) -> Result<Vec<(String, String)>, Error> {
    let (shown, copies) = game.scripts();
    let places = layout(game, &shown);
    let mut out = places.iter().map(|(id, file)| (file.clone(), scripts[game.nodes[*id].code.unwrap()].text.clone())).collect::<Vec<_>>();
    out.sort_unstable();
    let mut same = copies.iter().map(|(&copy, of)| format!("{}\n    is the same as {}\n", game.path(copy), places[of])).collect::<Vec<_>>();
    same.sort_unstable();
    if !same.is_empty() {
        out.push(("copies.txt".into(), format!("These scripts are in the game more than once, so they have no file of their own.\n\n{}", same.concat())));
    }
    out.push(("sourcemap.json".into(), serde_json::to_string(&sourcemap(game, &places, &copies))?));
    // (otherwise luau-lsp asks Rojo for a sourcemap, over this one)
    let settings = json!({ "luau-lsp.sourcemap.enabled": true, "luau-lsp.sourcemap.autogenerate": false, "luau-lsp.platform.type": "roblox", "files.associations": { "*.luau": "luau" } });
    out.push((".vscode/settings.json".into(), serde_json::to_string_pretty(&settings)? + "\n"));
    out.push((".vscode/extensions.json".into(), "{\n  \"recommendations\": [\"JohnnyMorganz.luau-lsp\"]\n}\n".into()));
    Ok(out)
}

pub fn write(game: &Game, scripts: &[Script], folder: &Path) -> Result<(), Error> {
    if std::fs::read_dir(folder).is_ok_and(|mut f| f.next().is_some()) {
        return Err(Error::other(format!("{} already has files in it: pick a new folder", folder.display())));
    }
    let files = files(game, scripts)?;
    let made = files.iter().try_for_each(|(path, text)| {
        let path = folder.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).and_then(|()| std::fs::write(&path, text)).map_err(|e| Error::new(e.kind(), format!("{}: {e}", path.display())))
    });
    if made.is_err() {
        // (half of a game is no use, and in the way of trying again; the folder was empty before)
        for (path, _) in &files {
            let mut path = Path::new(path);
            let _ = std::fs::remove_file(folder.join(path));
            while let Some(above) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
                if std::fs::remove_dir(folder.join(above)).is_err() {
                    break;
                }
                path = above;
            }
        }
    }
    made
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::made;

    #[test]
    fn names_that_files_can_have() {
        for (name, file) in [("Shop", "Shop"), ("a/b\\..", "a_b_"), ("..", "_"), ("con.x", "_con.x"), ("init", "_init"), ("", "_"), (".git", "_.git"), ("COM1", "_COM1"), ("Coming", "Coming"), ("a.server", "a_server"), ("init.Client", "init_Client"), ("v1.2", "v1.2"), ("Bảng ☀", "Bảng ☀")] {
            assert_eq!(file_name(name), file);
        }
    }

    #[test]
    fn nothing_lands_on_something_else() {
        let long = "x".repeat(100);
        let mut tree = vec![
            (0, "Workspace", "Workspace", 0),
            (1, "Script", "foo", 1),
            (2, "ModuleScript", "init.server", 2),
            (1, "ModuleScript", "A", 1),
            (1, "Folder", "A.luau", 0),
            (5, "ModuleScript", "B", 1),
            (1, "ModuleScript", "é", 1),
            (1, "ModuleScript", "e\u{301}", 1),
            (1, "ModuleScript", "Σ", 1),
            (1, "ModuleScript", "ς", 1),
        ];
        for i in 0..20 {
            tree.push((if i == 0 { 1 } else { tree.len() as i64 }, "Folder", &long, 0));
        }
        tree.push((tree.len() as i64, "ModuleScript", "deep", 1));
        let game = Game::read(&made(&tree, &[b"1", b"2"])).unwrap();
        let files = layout(&game, &game.scripts().0);
        assert_eq!(files.len(), 9);
        assert!(files[&6] == "src/Workspace/é.luau" && files[&7].ends_with(" (2).luau") && files[&9].ends_with(" (2).luau"), "{files:?}");
        let all = files.values().map(|f| alike(f)).collect::<HashSet<_>>();
        assert_eq!(all.len(), 9);
        assert!(files.values().all(|f| f.len() < 340 && !files.values().any(|g| g.starts_with(&format!("{f}/")))), "{files:?}");
        assert_eq!(files[&2], "src/Workspace/foo/init_server.luau");
        let map = sourcemap(&game, &files, &HashMap::new()).to_string();
        assert!(files.values().all(|f| map.contains(f)));
    }

    #[test]
    fn where_files_go() {
        let tree = [
            (0, "ReplicatedStorage", "ReplicatedStorage", 0),
            (1, "ModuleScript", "Shop", 1),
            (2, "ModuleScript", "Prices", 2),
            (1, "ModuleScript", "shop", 3),
            (1, "Folder", "empty", 0),
            (0, "StarterGui", "StarterGui", 0),
            (6, "LocalScript", "../../x", 4),
        ];
        let game = Game::read(&made(&tree, &[b"1", b"2", b"3", b"4"])).unwrap();
        let files = layout(&game, &game.scripts().0);
        let mut files = files.values().map(|s| &s[..]).collect::<Vec<_>>();
        files.sort_unstable();
        assert_eq!(files, ["src/ReplicatedStorage/Shop/Prices.luau", "src/ReplicatedStorage/Shop/init.luau", "src/ReplicatedStorage/shop (2).luau", "src/StarterGui/_.._.._x.client.luau"].map(|s| s.replace("_.._.._x", &file_name("../../x"))));
    }
}
