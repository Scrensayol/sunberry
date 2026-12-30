// A game as a folder: each script in a file where it sits in the game, and a sourcemap.json that
// tells editors (luau-lsp, the Luau extension of VS Code) what is where, so that a `require` can be
// followed.

use std::{
    collections::{HashMap, HashSet},
    io::Error,
    path::Path,
};

use serde_json::{Value, json};

use super::{Game, Id, Script};

// a file name every system takes
fn file_name(name: &str) -> String {
    let mut out = name.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { '_' } else { c }).take(80).collect::<String>();
    out.truncate(out.trim_end_matches(['.', ' ']).len());
    let stem = out.split('.').next().unwrap_or_default().to_ascii_uppercase();
    let device = ["CON", "PRN", "AUX", "NUL"].contains(&&stem[..]) || stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")) && stem.ends_with(|c: char| c.is_ascii_digit());
    // (`init` is what a script with others inside is saved as)
    if out.trim().is_empty() || out.starts_with('.') || device || out.eq_ignore_ascii_case("init") {
        out.insert(0, '_');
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
            let name = (1..).map(|n| if n == 1 { base.clone() } else { format!("{base} ({n})") }).find(|n| taken.insert(n.to_lowercase())).unwrap();
            let kind = match &node.class[..] {
                "LocalScript" => ".client.luau",
                "Script" => ".server.luau",
                _ => ".luau",
            };
            if script {
                out.insert(id, if holds { format!("{folder}/{name}/init{kind}") } else { format!("{folder}/{name}{kind}") });
            }
            if holds {
                left.push((format!("{folder}/{name}"), node.children.clone()));
            }
        }
    }
    out
}

fn sourcemap(game: &Game, files: &HashMap<Id, String>, copies: &HashMap<Id, Id>) -> Value {
    // (children come after their parents, so going backwards each is done before it's needed)
    let mut done = game.nodes.iter().map(|_| None).collect::<Vec<Option<Value>>>();
    for id in (0..game.nodes.len()).rev() {
        let node = &game.nodes[id];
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
    let tops = game.tops().filter_map(|id| done[id].take()).collect::<Vec<_>>();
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
    for (path, text) in files(game, scripts)? {
        let path = folder.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).and_then(|()| std::fs::write(&path, text)).map_err(|e| Error::new(e.kind(), format!("{}: {e}", path.display())))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::made;

    #[test]
    fn names_that_files_can_have() {
        for (name, file) in [("Shop", "Shop"), ("a/b\\..", "a_b_"), ("..", "_"), ("con.x", "_con.x"), ("init", "_init"), ("", "_"), (".git", "_.git"), ("COM1", "_COM1"), ("Coming", "Coming"), ("Bảng ☀", "Bảng ☀")] {
            assert_eq!(file_name(name), file);
        }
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
