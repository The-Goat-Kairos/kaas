mod cli;
mod env;
mod init;
mod runner;
mod latex;
mod config;
mod context;
mod commit;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands, EnvCommands, NetCommands};

use crate::{runner::Runner};
use crate::{context::AppContext};

fn main() -> Result<()> {
    let cli = Cli::parse();
    let context = AppContext::load()?;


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

            init::run(&context, &runner, dirs, installs, package_manager, submodules)?;
        }

        Commands::Env { action } => match action {
            EnvCommands::Apply { dryrun } => {
                let runner = Runner { dryrun: dryrun };
                env::apply(&context, &runner)?;
            }
            EnvCommands::Status => {
                println!("kaas env status");
            }
            EnvCommands::Commit => {
                println!("kaas env commit");
            }
        },

        Commands::Commit { message, dryrun } => {
            let runner = Runner { dryrun };
            commit::run(&context, &runner, Some(message))?;
        },

        Commands::Music { action } => _ = action,

        Commands::Net { action } => match action {
            NetCommands::Status => {}
            NetCommands::Check => {}
            NetCommands::Routes => {}
        },

        Commands::Latex { action } => {
            latex::run(&context, action).expect("Problem running latex run");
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
