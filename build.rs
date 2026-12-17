use clap::CommandFactory;
use std::env;
use std::fs;
use std::path::PathBuf;

#[path = "src/cli.rs"]
mod cli;

fn main() -> std::io::Result<()> {
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());

    let man_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("target/man");
    fs::create_dir_all(&man_dir)?;

    let cmd = cli::Cli::command();

    clap_mangen::generate_to(cmd, &man_dir)?;

    for entry in fs::read_dir(&man_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().map(|e| e == "1").unwrap_or(false) {
            let file_name = path.file_name().unwrap();
            fs::copy(&path, out_dir.join(file_name))?;
        }
    }

    println!("cargo:warning=Man pages generated in target/man/");
    Ok(())
}
