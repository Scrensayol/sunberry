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
