use crate::runner::Runner;
use anyhow::{Context, Result};
use dirs::home_dir;
use std::fs;
use std::path::{Path, PathBuf};

use crate::cli::PackageManager;

pub fn run(
    dirs: bool,
    installs: bool,
    package_manager: PackageManager,
    submodules: bool,
    dryrun: bool,
) -> Result<()> {
    println!("Starting `kaas init`");

    let runner = Runner { dryrun: dryrun };

    if dirs {
        create_directories(&runner)?;
    }

    if submodules {
        update_submodules(&runner)?;
    }

    if installs {
        println!("[INSTALLS] Installing packages");
        match package_manager {
            PackageManager::Apt => {
                println!("[INSTALLS] Using `apt` package manager");
                install_apt_packages(&runner)?
            }
        }

        // This is necessary on some older debian/ubuntu versions
        setup_bat_symlink(&runner)?;
        install_gf(&runner)?;

        change_shell(&runner)?;
        println!("[INSTALLS] Finished installing packages");
    }

    println!("`kaas init` finished succesfully.");
    Ok(())
}

fn home() -> Result<PathBuf> {
    home_dir().context("[HOME] Could not determine home directory somehow?")
}

fn create_directories(runner: &Runner) -> Result<()> {
    println!("[DIRECTORIES] Creating directories.");

    let home = home()?;

    // Create todo.txt
    runner.create_file(&home.join("todo.txt"))?;

    // ~/projects, ~/opt, ~/testing, ~/.local/bin and ~/.config
    let dirs = [
        home.join("projects"),
        home.join("opt"),
        home.join("testing"),
        home.join(".local/bin"),
        home.join(".config"),
    ];

    // Create directories
    for dir in &dirs {
        if !dir.exists() {
            runner.create_dir_all(dir)?;
        } else {
            println!("[DIRECTORIES] Directory `{}` already exists", dir.display());
        }
    }

    println!("[DIRECTORIES] Created directories succesfully.");
    Ok(())
}

fn update_submodules(runner: &Runner) -> Result<()> {
    println!("[SUBMODULES] Updating `git` submodules");

    // git submodule update --init --recursive
    runner.command("git", &["submodule", "update", "--init", "--recursive"])?;

    println!("[SUBMODULES] Finished updating `git` submodules");

    Ok(())
}

fn install_apt_packages(runner: &Runner) -> Result<()> {
    println!("[APT] Installing `apt` packages");

    // - Download curl, wget, build-essential, jq, fzf, libx11-dev, firefox, discord, tmux, clangd, cmake, mpv, gdb
    let packages = [
        "curl",
        "wget",
        "build-essential",
        "jq",
        "ripgrep",
        "fzf",
        "libx11-dev",
        "firefox",
        "tmux",
        "clangd",
        "cmake",
        "mpv",
        "gdb",
        "bat",
        "lua5.1",
        "neovim",
        "zsh",
    ];

    runner.command("sudo", &["apt", "update"])?;

    let mut args = vec!["apt", "install"];
    args.extend(packages.iter().copied());
    runner.command("sudo", &args)?;

    // Installing Discord & Spotify
    // These use .deb files so I need apt so I can't put them with the otherssssssssss

    install_discord(&runner)?;
    install_spotify(&runner)?;

    println!("[APT] Finished installing `apt` packages");
    Ok(())
}

fn install_discord(runner: &Runner) -> Result<()> {
    println!("[DISCORD] Installing `Discord`");

    let deb = "/tmp/discord.deb";
    runner.command(
        "wget",
        &[
            "-",
            deb,
            "https://discord.com/api/download?platform=linux&format=deb",
        ],
    )?;

    runner.command("sudo", &["apt", "install", "-y", deb])?;
    if !runner.dryrun {
        let _ = fs::remove_file(deb);
    }

    println!("[DISCORD] Finished installing `Discord`");
    Ok(())
}

fn install_spotify(runner: &Runner) -> Result<()> {
    // TODO: Make this a scraper to get the link automatically
    _ = runner;
    println!(
        "[SPOTIFY] Look, bud, you're gonna have to install spotify yourself. They change the download link every day. I just can't do it anymore"
    );
    Ok(())
}

fn setup_bat_symlink(runner: &Runner) -> Result<()> {
    println!("[BAT] Setting up batcat symlink");

    let home = home()?;
    let link = home.join(".local/bin/bat");
    let target = Path::new("/usr/bin/batcat");

    runner.symlink(target, &link)?;

    println!("[BAT] Set up `batcat` symlink");
    Ok(())
}

fn install_gf(runner: &Runner) -> Result<()> {
    println!("[GF2] Installing `gf`");

    let home = home()?;
    let opt = home.join("opt");
    let gf_dir = opt.join("gf");

    if gf_dir.exists() {
        println!("[GF] `gf` already cloned at `{}`", gf_dir.display());
    } else {
        runner.command(
            "git",
            &[
                "clone",
                "https://github.com/nakst/gf.git",
                gf_dir.to_str().unwrap(),
            ],
        )?;
    }

    println!("[GF] Building `gf`");
    runner.command_with_folder("./build.sh", &[""], &gf_dir)?;

    // Optionally put gf2 on PATH later (you can symlink it to ~/.local/bin)
    let gf2 = gf_dir.join("gf2");
    let link = home.join(".local/bin/gf");
    if gf2.exists() && !link.exists() {
        runner.symlink(&gf2, &link)?;
        println!(
            "[GF] Created symlink `{}` -> `{}`",
            link.display(),
            gf2.display()
        );
    }

    println!("[GF2] Finished installing `gf`");
    Ok(())
}

fn change_shell(runner: &Runner) -> Result<()> {
    println!("[SHELL] Setting `zsh` to be default shell");

    let zsh_path = "/usr/bin/zsh"; // TODO: Change this to `which zsh`
    runner.command("chsh", &["-s", zsh_path])?;

    println!("[SHELL] Changed shell");

    Ok(())
}
