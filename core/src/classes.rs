// The types of Roblox's objects. The compiler notes that a parameter was annotated with a type of
// Roblox's (`player: Player`), but not which. What the script does with it can tell: only an
// InputObject has a UserInputType. A type is only given where nothing else would do, as every type
// with all of those members is that one or extends it; and for what an event hands to its handler.

use std::sync::OnceLock;

use crate::{
    about::{Facts, Member, Source, Var},
    map::{HashMap, HashSet},
};

// (written by core/tools/classes.py, which says what's in it)
struct Classes {
    names: Vec<&'static str>,
    parents: Vec<Option<usize>>,
    ids: HashMap<&'static str, usize>,
    // the lines of the other parts, sorted
    members: Vec<&'static str>,
    events: Vec<&'static str>,
}

fn classes() -> &'static Classes {
    static CLASSES: OnceLock<Classes> = OnceLock::new();
    CLASSES.get_or_init(|| {
        let mut parts = include_str!("classes.txt").split("\n\n");
        let mut part = || parts.next().unwrap().lines().collect::<Vec<_>>();
        let types = part().into_iter().map(|l| l.split_once(' ').unwrap_or((l, ""))).collect::<Vec<_>>();
        let ids = types.iter().enumerate().map(|(i, t)| (t.0, i)).collect::<HashMap<_, _>>();
        Classes { names: types.iter().map(|t| t.0).collect(), parents: types.iter().map(|t| ids.get(t.1).copied()).collect(), ids, members: part(), events: part() }
    })
}

// the lines that start with a word, without it
fn lines<'a>(sorted: &'a [&'static str], word: &'a str) -> impl Iterator<Item = &'static str> + 'a {
    let rest = move |l: &&'static str| l.split_once(' ').filter(|l| l.0 == word).map(|l| l.1);
    // (by the first word alone: a space sorts before every letter)
    let first = sorted.partition_point(|l| l.split(' ').next().unwrap() < word);
    sorted[first..].iter().map_while(rest)
}

impl Classes {
    // the type and what it extends
    fn up(&self, id: usize) -> impl Iterator<Item = usize> + '_ {
        std::iter::successors(Some(id), |&i| self.parents[i])
    }

    fn with(&self, members: &HashSet<Member>, asked_for: Option<&HashSet<Vec<u8>>>) -> Option<&'static str> {
        // (an EnumItem has an IsA too)
        let class = |name: &Vec<u8>| std::str::from_utf8(name).ok().and_then(|n| self.ids.get(n)).is_some_and(|&c| self.up(c).any(|u| u == self.ids["Instance"]));
        if asked_for.is_some_and(|names| !names.iter().all(class)) {
            return None;
        }
        let known = |m: &Member| std::str::from_utf8(&m.0).ok().and_then(|n| lines(&self.members, n).next()).map(|l| l.split(' ').map(|t| self.ids[t]).collect::<Vec<_>>());
        // (a method of nobody's: the object isn't Roblox's after all)
        if members.iter().any(|m| m.1 && known(m).is_none()) {
            return None;
        }
        // (after asking what it is, a script can use members only some of them have)
        let (object, instance) = (self.ids["Object"], self.ids["Instance"]);
        let asked = members.iter().any(|m| matches!(&m.0[..], b"IsA" | b"isA" | b"ClassName" | b"className"));
        let mut lists = members.iter().filter_map(known).collect::<Vec<_>>();
        if asked {
            lists.retain(|l| l.contains(&object) || l.contains(&instance));
        }
        if lists.is_empty() {
            return None;
        }
        let all = (0..self.names.len()).filter(|&i| (!asked || self.up(i).any(|u| u == instance)) && lists.iter().all(|l| self.up(i).any(|u| l.contains(&u)))).collect::<Vec<_>>();
        // (the others come from it, or there's no saying which it is. A bare Object is nothing
        // anyone writes)
        let top = *all.iter().find(|&&t| all.iter().all(|&i| self.up(i).any(|u| u == t)))?;
        (top != object).then(|| self.names[top])
    }

    // what an event of a type hands over, where that's an object
    fn event(&self, class: &str, event: &[u8]) -> Option<Vec<Option<&'static str>>> {
        let event = std::str::from_utf8(event).ok()?;
        self.up(*self.ids.get(class)?).find_map(|c| {
            let given = lines(&self.events, event).filter_map(|l| l.split_once(' ')).find(|l| l.0 == self.names[c])?.1;
            Some(given.split(' ').map(|t| (t != "-").then_some(t)).collect())
        })
    }
}

// The only type of Roblox's an object with these members can be
pub fn only(members: &HashSet<Member>) -> Option<&'static str> {
    classes().with(members, None)
}

// Methods only Roblox's objects have: people don't call their own that
const OWN: [&[u8]; 24] = [
    b"IsA", b"GetChildren", b"GetDescendants", b"FindFirstChild", b"WaitForChild", b"FindFirstChildOfClass", b"FindFirstChildWhichIsA", b"FindFirstAncestor", b"FindFirstAncestorOfClass", b"FindFirstAncestorWhichIsA",
    b"GetAttribute", b"SetAttribute", b"GetAttributeChangedSignal", b"GetPropertyChangedSignal", b"IsDescendantOf", b"IsAncestorOf", b"ClearAllChildren", b"PivotTo", b"GetPivot", b"TakeDamage", b"LoadAnimation",
    b"SetPrimaryPartCFrame", b"GetFullName", b"IsInGroup",
];

// The same for variables the bytecode says nothing about, which could just as well hold a table of
// the script's own: only where an event hands them over, or where it calls a method like that
pub fn proven(facts: &Facts, asked: &HashSet<Var>, params: &dyn Fn(usize) -> Vec<u32>) -> HashMap<Var, &'static str> {
    let handed = facts.handlers.iter().filter_map(|h| h.2.map_or_else(|v| facts.functions.get(&v).copied(), Some)).collect::<HashSet<_>>();
    let mut out = types(facts, asked, params);
    out.retain(|var, _| handed.contains(&var.0) || facts.members.get(var).is_some_and(|m| m.iter().any(|m| m.1 && OWN.contains(&&m.0[..]))));
    out
}

// The types of the variables asked about that can be told. `params`: those of each function
pub fn types(facts: &Facts, asked: &HashSet<Var>, params: &dyn Fn(usize) -> Vec<u32>) -> HashMap<Var, &'static str> {
    let classes = classes();
    let mut out = asked.iter().filter_map(|v| Some((*v, classes.with(facts.members.get(v)?, facts.asked.get(v))?))).collect::<HashMap<_, _>>();
    // (a player's CharacterAdded, in the handler of PlayerAdded: each round can tell more)
    // (a variable given something else later says nothing about either)
    // (nor does a handler that is called with something else too)
    let mut others = HashSet::default();
    for (var, args) in &facts.calls {
        if let Some(&proto) = facts.functions.get(var) {
            let n = args.len();
            others.extend(params(proto).into_iter().enumerate().filter(|&(i, _)| args.get(i).copied().unwrap_or(n > 0 && args[n - 1])).map(|(_, p)| (proto, p)));
        }
    }
    let steady = |v: &&Var| facts.of(**v).1.is_empty();
    for _ in 0..4 {
        let mut new = HashMap::default();
        for (source, event, handler) in &facts.handlers {
            let class = match source {
                Source::Service(name) => std::str::from_utf8(name).ok(),
                Source::Var(v) => facts.services.get(v).filter(|_| steady(&v)).map(|s| std::str::from_utf8(s).unwrap_or_default()).or(out.get(v).copied()),
            };
            let Some(proto) = handler.as_ref().map_or_else(|v| Some(v).filter(steady).and_then(|v| facts.functions.get(v).copied()), |&p| Some(p)) else { continue };
            let Some(types) = class.and_then(|c| classes.event(c, event)) else { continue };
            for (p, t) in params(proto).into_iter().zip(types) {
                let var = (proto, p);
                if let Some(t) = t
                    && asked.contains(&var)
                    && !others.contains(&var)
                {
                    // (one handler for events that hand over different things)
                    new.entry(var).and_modify(|n| *n = Some(t).filter(|_| *n == Some(t))).or_insert(Some(t));
                }
            }
        }
        let before = out.clone();
        for (var, t) in new {
            match t {
                Some(t) => out.insert(var, t),
                None => out.remove(&var),
            };
        }
        if out == before {
            break;
        }
    }
    out
}
