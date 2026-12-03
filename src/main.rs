mod cli;
mod runner;
mod env;
mod init;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands, EnvCommands, NetCommands};

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init {
            dirs,
            installs,
            package_manager,
            submodules,
            dryrun,
        } => {
            println!(
                "kaas init: dirs={}, installs={}, package_manager={:?}, submodules={}, dryrun={}",
                dirs, installs, package_manager, submodules, dryrun
            );

            init::run(dirs, installs, package_manager, submodules, dryrun)?;
        }

        Commands::Env { action } => match action {
            EnvCommands::Apply => {
                env::apply()?;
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
            NetCommands::Check  => {}
            NetCommands::Routes => {}
        },

        Commands::Latex { action } => _ = action,

        Commands::History {} => {}
    }

    Ok(())
}
