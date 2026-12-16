mod cli;
mod env;
mod init;
mod runner;
mod latex;

use std::{env as std_env, fs, path::PathBuf};

use anyhow::{Context, Result};
use clap::Parser;
use cli::{Cli, Commands, EnvCommands, NetCommands};
use serde::Deserialize;

use crate::{runner::Runner};

#[derive(Debug, Deserialize, Default)]
struct Config {
    #[serde(default)]
    latex: LatexConfig,
}

#[derive(Debug, Deserialize)]
#[serde(default)]
struct LatexConfig {
    directory: PathBuf,
    default_tex_name: String,
    #[serde(default)]
    groups: std::collections::HashMap<String, Vec<String>>,
}

impl Default for LatexConfig {
    fn default() -> Self {
        Self {
            directory: PathBuf::from("LaTeX"),
            default_tex_name: "main_tex".to_owned(),
            groups: Default::default()
        }
    }
}

#[derive(Debug)]
pub struct AppContext {
    pub root: PathBuf,
    pub config: Config,
}

impl AppContext {
    fn load() -> Result<Self> {
        let root = find_kaas_root()?;
        let config_path = root.join("configuration.toml");

        let config_text = fs::read_to_string(&config_path)
            .with_context(|| format!("reading configuration at {}", config_path.display()))?;
        let config: Config = toml::from_str(&config_text)
            .with_context(|| format!("parsing configuration at {}", config_path.display()))?;

        Ok(Self { root, config })
    }
}

fn find_kaas_root() -> Result<PathBuf> {
    // Explicit override is useful for testing or nonstandard installations.
    if let Some(root) = std_env::var_os("KAAS_ROOT") {
        let root = PathBuf::from(root)
            .canonicalize()
            .context("resolving KAAS_ROOT")?;
        return Ok(root);
    }

    let home = dirs::home_dir().context("could not determine the home directory")?;
    let root = home.join("Kaas");

    if !root.is_dir() {
        anyhow::bail!(
            "Kaas root not found at {}; set KAAS_ROOT to its location",
            root.display()
        );
    }

    root.canonicalize()
        .with_context(|| format!("resolving Kaas root at {}", root.display()))
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let context = match &cli.command {
        Commands::Latex { .. } => Some(AppContext::load()?),
        _ => None,
    };

    match cli.command {
        Commands::Init {
            dirs,
            installs,
            package_manager,
            submodules,
            dryrun,
        } => {
            let runner = Runner { dryrun: dryrun };
            println!(
                "kaas init: dirs={}, installs={}, package_manager={:?}, submodules={}, dryrun={}",
                dirs, installs, package_manager, submodules, dryrun
            );

            init::run(dirs, installs, package_manager, submodules, &runner)?;
        }

        Commands::Env { action } => match action {
            EnvCommands::Apply { dryrun } => {
                let runner = Runner { dryrun: dryrun };
                env::apply(&runner)?;
            }
            EnvCommands::Status => {
                println!("kaas env status");
            }
            EnvCommands::Commit => {
                println!("kaas env commit");
            }
        },

        Commands::Music { action } => _ = action,

        Commands::Net { action } => match action {
            NetCommands::Status => {}
            NetCommands::Check => {}
            NetCommands::Routes => {}
        },

        Commands::Latex { action } => {
            latex::run(action, context.expect("aaa"))?;
            // LaTeXCommands::List => {}
            // LaTeXCommands::Styles => {}
            // LaTeXCommands::Groups => {}
            // LaTeXCommands::Get { items } => { }
            // LaTeXCommands::Template { filename } => {}
            // LaTeXCommands::Init { directory, items } => {}
            // LaTeXCommands::Status => {}
            // LaTeXCommands::Edit { style } => {}
        },

        Commands::History {} => {}
    }

    Ok(())
}
