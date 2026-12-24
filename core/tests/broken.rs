// Bytecode Luau couldn't run is refused as broken, whatever is wrong with it. Each file in
// tests/broken is one of the snapshot cases with the one thing its name says changed.
#[test]
fn broken_bytecode_is_refused() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/broken");
    let mut files = std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()).collect::<Vec<_>>();
    files.sort();
    assert!(files.len() > 30);
    for file in files {
        let data = std::fs::read(&file).unwrap();
        match sunberry_core::decompile(&data, 1) {
            Err(e) if e.is_broken() => {}
            Err(e) => panic!("{}: refused, but not as broken: {e}", file.display()),
            Ok(_) => panic!("{}: source for bytecode that can't run", file.display()),
        }
    }
}
