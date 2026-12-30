// cargo run -p sunberry-core --example dis -- <file.luauc> [key]: the disassembly alone
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let key = args.get(1).and_then(|k| k.parse().ok()).unwrap_or(1);
    print!("{}", sunberry_core::disassemble(&std::fs::read(&args[0]).unwrap(), key).unwrap());
}
