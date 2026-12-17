use clap::CommandFactory;
use std::{env, fs, path::PathBuf};

#[path = "src/cli.rs"]
mod cli;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let man1_dir = manifest_dir.join("target/man/man1");

    fs::create_dir_all(&man1_dir)?;

    let command = cli::Cli::command();
    clap_mangen::generate_to(command, &man1_dir)?;

    println!("cargo:rerun-if-changed=src/cli.rs");
    Ok(())
}
