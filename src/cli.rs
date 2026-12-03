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
    Apply,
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
    // kaas latex get <STY FILES> // Defaults to default folder
    // kaas latex getall
    // kaas latex status // Lists all current symlinks of the latex files
    // kaas latex init // Initializes a default tex file and mycommands.sty by default into the
    // current directory. Option for selecting other sty files?
}

