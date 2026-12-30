// For measuring `proven_types`: what the bytecode's type info says each parameter is, as tags.
// (Compile with it on, then see what sunberry makes of the same source compiled without.)
fn main() {
    let key = 1;
    for file in std::env::args().skip(1) {
        let Ok(chunk) = sunberry_core::bytecode::read(&std::fs::read(&file).unwrap(), key) else { continue };
        for (id, p) in chunk.protos.iter().enumerate() {
            for (i, tag) in p.types(chunk.types_version).params.iter().enumerate() {
                println!("{file}\t{id}\t{i}\t{}\t{tag}", p.line_defined);
            }
        }
    }
}
