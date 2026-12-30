// The options for how source is written, on programs of the snapshot tests: each is source Luau reads
// the same way, which target/tools/prove checks on real scripts. This only pins what they look like.

use sunberry_core::{Casing, Naming, Style, decompile_with};

fn case(name: &str, style: Style) -> String {
    let bytecode = std::fs::read(format!("{}/tests/cases/{name}.luauc", env!("CARGO_MANIFEST_DIR"))).unwrap();
    decompile_with(&bytecode, 1, Naming { style, ..Default::default() }).unwrap()
}

#[test]
fn casing() {
    let words = ["fooBar", "FooBar", "foo_bar", "HTTPService", "x", "leaderstats", "item2"];
    let all = |c: Casing| words.map(|w| c.apply(w));
    assert_eq!(all(Casing::Camel), ["fooBar", "fooBar", "fooBar", "httpService", "x", "leaderstats", "item2"]);
    assert_eq!(all(Casing::Pascal), ["FooBar", "FooBar", "FooBar", "HttpService", "X", "Leaderstats", "Item2"]);
    assert_eq!(all(Casing::Snake), ["foo_bar", "foo_bar", "foo_bar", "http_service", "x", "leaderstats", "item2"]);
    // not a name anymore, or one Luau already uses
    assert_eq!(["End", "String", "_", "Self"].map(|w| Casing::Camel.apply(w)), ["End", "String", "_", "Self"]);
}

#[test]
fn function_comments() {
    let text = case("upvalue_comments.O2g2", Style { function_comments: true, ..Style::default() });
    let comments = text.lines().map(str::trim).filter(|l| l.starts_with("-- ")).collect::<Vec<_>>();
    assert_eq!(comments[..10], [
        "-- line 6, proto 1",
        "-- upvalue 1: count, starts as 0, changed here, by line 18 and by reset",
        "-- line 10, proto 2",
        "-- upvalue 1: cache, a table",
        "-- upvalue 2: count, starts as 0, changed by nextId, by line 18 and by reset",
        "-- also uses nextId, which the compiler pasted in",
        "-- line 13, proto 1",
        "-- upvalue 1: joined from setup, starts as 0, changed here and by line 18",
        "-- upvalue 2: connection from setup",
        "-- upvalue 3: cache, a table",
    ]);
    for line in ["-- upvalue 1: limit, nil, then 5", "-- upvalue 1: mode, starts as 0, changed by full (line 30)"] {
        assert!(comments.contains(&line), "{line} in {comments:#?}");
    }
}

#[test]
fn line_comments() {
    let source = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../luau-lifter/tests/cases/control_flow.luau")).unwrap();
    let line = |n: &str| source.lines().nth(n.parse::<usize>().unwrap() - 1).unwrap().trim().to_string();
    let text = case("control_flow.O2g2", Style { line_comments: true, ..Style::default() });
    let mut seen = 0;
    // (with its local names, most statements are as they were)
    for l in text.lines().filter_map(|l| l.trim().rsplit_once(" -- ")).filter(|(code, _)| code.starts_with("if ") || code.starts_with("elseif ") || code.starts_with("return ")) {
        seen += usize::from(line(l.1) == l.0);
    }
    assert!(seen > 8, "{seen} in {text}");
}

#[test]
fn width_tables_and_hex() {
    let source = |style| case("loop_exits.O1g1", style);
    let longest = |t: &str| t.lines().map(|l| l.replace('\t', "    ").len()).max().unwrap();
    let (usual, narrow) = (source(Style::default()), source(Style { width: 50, ..Style::default() }));
    assert!(longest(&narrow) < longest(&usual) && narrow.lines().count() > usual.lines().count());
    assert!(source(Style { short_tables: true, ..Style::default() }).lines().count() < usual.lines().count());
    let hex = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../sunberry/src/dashboard/sample.luauc")).unwrap();
    let hex = decompile_with(&hex, 1, Naming { style: Style { hex: true, ..Style::default() }, ..Default::default() }).unwrap();
    assert!(hex.contains("Color = 0xFFBF00,") && hex.contains("Size = 24,"), "{hex}");
}

#[test]
fn every_case_in_every_style() {
    let plain = Style::default();
    let styles = [
        Style { guess_names: false, underscore_unused: false, ..plain },
        Style { casing: Casing::Snake, compound: false, interpolation: false, ..plain },
        Style { methods: false, types: false, unicode: false, single_quotes: true, ..plain },
        Style { indent: 4, blank_lines: true, function_comments: true, ..plain },
        Style { loose_types: true, ..plain },
        Style { width: 60, hex: true, ..plain },
        Style { short_tables: true, ..plain },
        Style { line_comments: true, ..plain },
    ];
    let mut cases = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/cases")).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).filter_map(|f| f.strip_suffix(".luauc").map(String::from)).collect::<Vec<_>>();
    cases.sort();
    let mut changed = [0; 8];
    for name in &cases {
        let before = std::panic::catch_unwind(|| case(name, plain));
        let Ok(before) = before else { continue };
        for (style, changed) in styles.iter().zip(&mut changed) {
            let text = case(name, *style);
            *changed += usize::from(text != before);
        }
        let laid_out = case(name, styles[3]);
        assert!(!laid_out.contains('\t'), "{name}");
        // only comments, blank lines and indentation differ
        let code = |t: &str| t.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("-- ")).map(String::from).collect::<Vec<_>>();
        assert_eq!(code(&laid_out), code(&before), "{name}");
        // (nothing but the comments: no string in the cases ends like one)
        let without = |t: &str| t.lines().map(|l| l.rsplit_once(" -- ").filter(|(_, n)| n.parse::<u32>().is_ok()).map_or(l, |(code, _)| code)).collect::<Vec<_>>().join("\n");
        assert_eq!(without(&case(name, styles[7])), without(&before), "{name}");
        // broken in other places, but the same words
        let words = |t: &str| t.split_whitespace().collect::<String>().replace(",}", "}");
        assert_eq!(words(&case(name, styles[6])), words(&before), "{name}");
        assert_eq!(words(&case(name, Style { width: 60, ..plain })), words(&before), "{name}");
        assert!(case(name, styles[2]).is_ascii(), "{name}");
    }
    // (few cases are compiled with types)
    assert!(changed[..4].iter().all(|&n| n > 5) && changed[4..].iter().all(|&n| n > 0), "{changed:?} of {}", cases.len());
}

// (what a function does with its parameters has to leave one type)
#[test]
fn proven_types() {
    let text = case("proven_types.O1g1", Style { proven_types: true, ..Style::default() });
    for head in ["wait(seconds: number, callback)", "shout(p1: string?)", "either(p2)", "paint(instance: Instance)", "swap(p3, p4, p5)"] {
        assert!(text.contains(head), "{head} in\n{text}");
    }
    assert!(!case("proven_types.O1g1", Style::default()).contains("number"));
}
