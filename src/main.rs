// templates (haleson6): Run tests locally before making changes.
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("args: {}", args.len());
}
