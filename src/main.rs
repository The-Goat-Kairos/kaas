mod cli;
mod env;
mod music;
mod init;
mod runner;
mod latex;
mod config;
mod context;
mod commit;
mod history;

use anyhow::{Result};
use std::io;
use clap::{CommandFactory, Parser};
use clap_complete::generate;
use cli::{Cli, Commands, EnvCommands};

use crate::{runner::Runner};
use crate::{context::AppContext};

fn main() -> Result<()> {
    let cli = Cli::parse();
    let context = AppContext::load()?;

    let summary = summarize_command(&cli);

    let result = match cli.command {
        Commands::Completions { shell } => {
            let mut cmd = cli::Cli::command();
            generate(shell, &mut cmd, "kaas", &mut io::stdout());
            Ok(())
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

            init::run(&context, &runner, dirs, installs, package_manager, submodules)
        }

        Commands::Env { action } => match action {
            EnvCommands::Apply { dryrun } => {
                let runner = Runner { dryrun: dryrun };
                env::apply(&context, &runner)
            }
            EnvCommands::Status => {
                eprintln!("`kaas env status` has not been implemented yet.");
                Ok(())
            }
        },

        Commands::Commit { message, dryrun } => {
            let runner = Runner { dryrun };
            commit::run(&context, &runner, Some(message))
        },

        Commands::Music { repeat, file } => {
            music::run(&context, repeat, file)
        },

        Commands::Latex { action } => {
            latex::run(&context, action)
            // LaTeXCommands::List => {}
            // LaTeXCommands::Styles => {}
            // LaTeXCommands::Groups => {}
            // LaTeXCommands::Get { items } => { }
            // LaTeXCommands::Template { filename } => {}
            // LaTeXCommands::Init { directory, items } => {}
            // LaTeXCommands::Status => {}
            // LaTeXCommands::Edit { style } => {}
        },

        Commands::History { all, edit, clear } => {
            history::show(&context, all, edit, clear)
        },
    };

    let _ = history::log_command(&context, &summary, result.is_ok());

    result
}

fn summarize_command(cli: &Cli) -> String {
    match &cli.command {
        Commands::Completions { shell } => format!("completions {shell}"),

        Commands::Init { dryrun, .. } => {
            if *dryrun {
                "init --dryrun".into()
            } else {
                "init".into()
            }
        }

        Commands::Env { action } => match action {
            EnvCommands::Apply { dryrun } => {
                if *dryrun { "env apply --dryrun".into() } else { "env apply".into() }
            }
            EnvCommands::Status => "env status".into(),
        },

        Commands::Commit { message, dryrun } => {
            if *dryrun {
                format!("commit --dryrun -m \"{message}\"")
            } else {
                format!("commit -m \"{message}\"")
            }
        }

        Commands::Music { repeat, file } => {
            let mut s = String::from("music");
            if *repeat {
                s.push_str(" --repeat");
            }
            if let Some(f) = file {
                s.push_str(&format!(" {}", f.display()));
            }
            s
        }

        Commands::Latex { action } => format!("latex {:?}", action),

        Commands::History { all, edit, clear } => {
            let mut parts = vec!["history".to_string()];
            if *all { parts.push("--all".into()); }
            if *edit { parts.push("--edit".into()); }
            if *clear { parts.push("--clear".into()); }
            parts.join(" ")
        }
    }
}
