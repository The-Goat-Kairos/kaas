mod cli;
mod env;
mod music;
mod init;
mod runner;
mod latex;
mod config;
mod context;
mod commit;

use anyhow::Result;
use std::io;
use clap::{CommandFactory, Parser};
use clap_complete::generate;
use cli::{Cli, Commands, EnvCommands, NetCommands};

use crate::{runner::Runner};
use crate::{context::AppContext};

fn main() -> Result<()> {
    let cli = Cli::parse();
    let context = AppContext::load()?;


    match cli.command {
        Commands::Completions { shell } => {
            let mut cmd = cli::Cli::command();
            generate(shell, &mut cmd, "kaas", &mut io::stdout());
        },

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
                eprintln!("`kaas env status` has not been implemented yet.");
            }
        },

        Commands::Commit { message, dryrun } => {
            let runner = Runner { dryrun };
            commit::run(&context, &runner, Some(message))?;
        },

        Commands::Music { repeat, file } => {
            music::run(&context, repeat, file).expect("Problem running latex music");
        },

        Commands::Net { action } => match action {
            NetCommands::Status => eprintln!("`kaas net status` has not been implemented yet."),
            NetCommands::Check => eprintln!("`kaas net check` has not been implemented yet."),
            NetCommands::Routes => eprintln!("`kaas net routes` has not been implemented yet."),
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

        Commands::History {} => {
            eprintln!("`kaas history` has not been implemented yet.");
        }
    }

    Ok(())
}
