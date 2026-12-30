// Looking for something in a whole game: who fires a remote, who loads a module, who calls a
// function of it, and every line that says a word.

use std::collections::{BTreeMap, HashSet};

use super::{
    Game, Id, Script,
    links::{How, Links, Thing},
};

pub struct Hit {
    pub script: Id,
    /// from 0
    pub line: usize,
    pub how: How,
}

pub struct Group {
    /// what it's about; None for the lines that only say the word
    pub thing: Option<Thing>,
    pub hits: Vec<Hit>,
}

impl How {
    pub fn title(self) -> &'static str {
        match self {
            How::Requires => "loaded by",
            How::Fires => "fired by",
            How::Listens => "listened to by",
            How::Calls => "called by",
            How::Mentions => "also in",
        }
    }
}

pub fn name(game: &Game, thing: &Thing) -> String {
    match thing {
        Thing::Game => "game".into(),
        Thing::Node(id) | Thing::Module(id) => game.path(*id),
        Thing::Member(id, member) => format!("{}.{member}", game.path(*id)),
    }
}

/// `what`: a name, the end of a path (`Remotes/Buy`), a module's function (`Shop.Buy`), or any text.
/// Upper and lower case are the same
pub fn find(game: &Game, scripts: &[Script], links: &Links, shown: &[Id], what: &str) -> Vec<Group> {
    let what = what.trim().to_lowercase();
    if what.is_empty() {
        return Vec::new();
    }
    let ends = |path: &str| {
        let path = path.to_lowercase();
        path == what || path.strip_suffix(&what).is_some_and(|rest| rest.ends_with('/'))
    };
    let matches = |thing: &Thing| match thing {
        Thing::Member(id, member) => {
            let (module, member) = (game.nodes[*id].name.to_lowercase(), member.to_lowercase());
            what == member || what.strip_suffix(&member).and_then(|m| m.strip_suffix(['.', ':'])).is_some_and(|m| m == module || ends(m))
        }
        Thing::Node(id) => ends(&game.path(*id)),
        _ => false,
    };
    let mut groups = BTreeMap::<String, Group>::new();
    // (something nobody uses is still there)
    let is_shown = shown.iter().copied().collect::<HashSet<_>>();
    for id in 0..game.nodes.len() {
        let node = &game.nodes[id];
        if !(node.is_remote() || node.is_bindable() || is_shown.contains(&id)) {
            continue;
        }
        let path = game.path(id);
        if ends(&path) {
            groups.insert(format!("0{path}{id}"), Group { thing: Some(Thing::Node(id)), hits: Vec::new() });
        }
    }
    let mut said = HashSet::new();
    for u in &links.uses {
        if !matches(&u.thing) {
            continue;
        }
        let (order, id) = match &u.thing {
            Thing::Node(id) => (0, *id),
            Thing::Member(id, _) => (1, *id),
            _ => continue,
        };
        let group = groups.entry(format!("{order}{}{id}", name(game, &u.thing))).or_insert_with(|| Group { thing: Some(u.thing.clone()), hits: Vec::new() });
        said.insert((u.script, u.line));
        group.hits.push(Hit { script: u.script, line: u.line, how: u.how });
    }
    for group in groups.values_mut() {
        group.hits.sort_by_key(|h| (h.how, h.script, h.line));
        group.hits.dedup_by_key(|h| (h.how, h.script, h.line));
    }
    let mut out = groups.into_values().collect::<Vec<_>>();
    let mut words = Vec::new();
    for &id in shown {
        for (line, text) in scripts[game.nodes[id].code.unwrap()].text.lines().enumerate() {
            if text.to_lowercase().contains(&what) && !said.contains(&(id, line)) {
                words.push(Hit { script: id, line, how: How::Mentions });
            }
        }
    }
    if !words.is_empty() {
        out.push(Group { thing: None, hits: words });
    }
    out
}
