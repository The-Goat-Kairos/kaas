use clap::{ArgAction, Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(
    name = "kaas",
    about = "Kairos' Awesome Automated System!",
    after_help = "Display help for individual commands with `kaas help <COMMAND>`"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Initializes your system
    Init {
        /// Create directories ~/projects, ~/opt, ~/testing, ~/.local/bin and ~/.config
        #[arg(short, long, action = ArgAction::Set, default_value_t = true)]
        dirs: bool,

        /// Install the default applications:
        ///
        /// (curl, wget, build-essential, jq, fzf, libx11-dev, bat,
        /// firefox, discord, tmux, spotify, clangd, cmake, mpv, gdb,
        /// ripgrep, and neovim)
        #[arg(short, long, action = ArgAction::Set, default_value_t = true)]
        installs: bool,

        /// Set the package manager
        #[arg(long, default_value = "apt")]
        package_manager: PackageManager,

        /// Update and initialize git submodules:
        ///
        /// git submodule update --init --recursive
        #[arg(long, default_value_t = true)]
        submodules: bool,

        /// Do a dryrun (e.g. do not actually install anything)
        #[arg(long, default_value_t = false)]
        dryrun: bool,
    },

    /// Manages your environment according to the configuration
    Env {
        #[command(subcommand)]
        action: EnvCommands,
    },

    /// Plays music
    Music {
        #[command(subcommand)]
        action: MusicCommands,
    },

    /// Manages network information
    Net {
        #[command(subcommand)]
        action: NetCommands,
    },

    /// Manages LaTeX and style documents
    Latex {
        #[command(subcommand)]
        action: LaTeXCommands,
    },

    /// Gets the action history of `kaas`
    History

    // There are more commands here later
}

#[derive(Debug, Clone, ValueEnum)]
pub enum PackageManager {
    Apt,
}

#[derive(Subcommand)]
pub enum EnvCommands {
    /// Apply environment changes according to the configuration
    Apply {
        #[arg(long, default_value_t = false)]
        dryrun: bool,
    },
    /// Show the status of environment changes
    Status,
    /// Automatically commit all environment changes
    Commit,
}

#[derive(Subcommand)]
pub enum MusicCommands {
    // kaas music

}

#[derive(Subcommand)]
pub enum NetCommands {
    Status,
    Routes,
    Check,
}

#[derive(Subcommand)]
pub enum LaTeXCommands {
// kaas latex list                    // Show all available style files and templates
// kaas latex styles                  // Show all available style files
// kaas latex groups                  // Show all groups
//
// kaas latex get <name>              // symlink one .sty file into current directory
// kaas latex get mycommands          // example
// kaas latex get semantics prooftree // another example
//
// kaas latex template [filename]     // Drops a template .tex (default: main.tex)
// kaas latex template notes.tex      // Drops a template .tex (named notes.tex)
//
// kaas latex init [project-name]     // Create folder + main.tex + mycommands.sty
// kaas latex init .                  // Initialize main.tex and mycommands.sty in current directory
// kaas latex init homework --group semantics
// kaas latex init . --styles semantics prooftree hoare semantics
// kaas latex init homework --name hw01.tex --group semantics
//
// kaas latex add <style>             // Add more styles to the current directory
// kaas latex status                  // Get all links pointing to the Kaas/LaTeX
// kaas latex edit <style>            // Open a style file in the default editor
//
// Hold options and LaTeX and all other configuration things in configuration.toml
// Also store things like default editor in there (so you can change the editor from say nvim to code
// I should also start keeping proper track of the Kaas folder instead of defaulting to always
// saying it's in ~/Kaas

}
