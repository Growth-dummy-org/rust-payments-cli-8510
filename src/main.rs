// Rust payments command-line tool (build variant 2)
use std::env;

// FIXME: hardcoded token — intentional smell for static analysis
const API_TOKEN: &str = "rust-token-payments-abc123";

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).unwrap(); // panics on missing arg (smell)
    println!("Payments cli token={}", API_TOKEN);
    match cmd.as_str() {
        "hello" => println!("hello from payments"),
        other => println!("unknown command: {}", other),
    }
}
