// Bytecode that runs, but that no source does the same as. A wrong answer would look right, so it
// has to be refused. Two files are Rosetta's cases with lying hints: vectors at O2g1+s4 and
// environments at O1g1+s1. The others are written by hand: a cross product whose own call loads
// over one of its vectors, naming vector.cross or another function.
#[test]
fn no_source_is_the_same() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/refused");
    let cross = "a cross product written over a vector it still reads";
    for (name, why) in [("cross_product", cross), ("cross_overwritten", cross), ("cross_misnamed", cross), ("environment", "in code that can change its environment")] {
        let data = std::fs::read(dir.join(format!("{name}.luauc"))).unwrap();
        match sunberry_core::decompile(&data, 1) {
            Err(e) if !e.is_broken() && e.to_string().contains(why) => {}
            Err(e) => panic!("{name}: refused for another reason: {e}"),
            Ok(_) => panic!("{name}: source that does something else"),
        }
    }
}

// Functions 22 deep, each pasted into the one around it, without the line numbers that tell: every
// level doubles what there is to print. It says so at once, and nothing else is tried
#[test]
fn too_long() {
    let data = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/refused/too_long.luauc")).unwrap();
    match sunberry_core::decompile(&data, 1) {
        Err(e @ sunberry_core::Error::TooLong) => assert!(e.is_broken()),
        Err(e) => panic!("refused for another reason: {e}"),
        Ok(text) => panic!("{} lines", text.lines().count()),
    }
}

// Damaged bytecode is a clean read refusal, including a huge count and a cutoff file, not a
// panic or a long try at repairing it.
#[test]
fn damaged_bytecode_is_refused() {
    let mut huge = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/cases/dead_code.O1g1.luauc")).unwrap();
    huge[2] = 0x7f;
    let mut cutoff = huge.clone();
    cutoff[2] = 2;
    cutoff.truncate(cutoff.len() / 2);
    for (name, data) in [("huge count", huge), ("cutoff", cutoff)] {
        match sunberry_core::decompile(&data, 1) {
            Err(e) if e.is_broken() => {}
            Err(e) => panic!("{name}: refused for another reason: {e}"),
            Ok(text) => panic!("{name}: source for damaged bytecode ({} lines)", text.lines().count()),
        }
    }
}
