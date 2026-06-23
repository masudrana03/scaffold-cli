use std::path::Path;
use crate::write_file;

pub fn generate(path: &Path) {
    write_file(path.join("Cargo.toml"), CARGO_TOML);
    write_file(path.join("src/main.rs"), MAIN_RS);
    write_file(path.join("tests/integration_test.rs"), INTEGRATION_TEST);
}

const CARGO_TOML: &str = r#"[package]
name = "scaffold-cli-app"
version = "0.1.0"
edition = "2021"

[dependencies]
clap = { version = "4", features = ["derive"] }

[[bin]]
name = "app"
path = "src/main.rs""#;

const MAIN_RS: &str = r#"use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "app", about = "Scaffolded Rust CLI")]
struct Cli {
    #[arg(short, long)]
    name: Option<String>,
}

fn main() {
    let cli = Cli::parse();

    println!("🚀 Scaffold Rust CLI");
    if let Some(name) = cli.name {
        println!("Hello, {}!", name);
    }
}"#;

const INTEGRATION_TEST: &str = r#"#[test]
fn test_integration() {
    assert!(true);
}"#;
