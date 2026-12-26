use core::fmt;
use std::{path::PathBuf, str::FromStr};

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
    #[command(hide = true, hide(true))]
    Completions {
        #[arg(value_enum)]
        shell: clap_complete::Shell,
    },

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

    /// git adds and commits this project recursively
    Commit {
        /// Commit message
        #[arg(short, long, default_value = "automated kaas commit")]
        message: String,

        /// Dry run
        #[arg(long, default_value_t = false)]
        dryrun: bool,
    },

    /// Play music
    ///
    /// By default picks a random song in the current directory and plays it
    /// Songs can also be specified by giving a file path
    ///
    /// You can repeat songs using the repeat flag in which case, after a song ends, if no song was
    /// specified it will pick a new random song. If a song was specified, it will play that song
    /// again.
    ///
    /// The command exits succesfully when ctrl+c is pressed. A song can be skipped using q or
    /// paused/played using space.
    Music {
        /// Keep playing music after the current song ends
        #[arg(long, default_value_t = false)]
        repeat: bool,

        /// Song to play
        ///
        /// If this is a file, this file will attempt to be played.
        /// If this is a folder, it will pick a random file from that folder
        #[arg(value_name = "FILE")]
        file: Option<PathBuf>,
    },

    /// Manages LaTeX and style documents
    Latex {
        #[command(subcommand)]
        action: LaTeXCommands,
    },

    /// Gets the action history
    History {
        /// Show the full history
        #[arg(short, long)]
        all: bool,

        /// Open the history file in your editor
        #[arg(long)]
        edit: bool,

        /// Clear the history
        #[arg(long)]
        clear: bool,
    },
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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LatexSelector {
    Style(String),
    Group(String),
}

impl FromStr for LatexSelector {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if let Some(name) = value
            .strip_prefix("group:")
            .or_else(|| value.strip_prefix("g:"))
        {
            if name.is_empty() {
                return Err("Group name cannot be empty".into());
            }
            Ok(Self::Group(name.to_owned()))
        } else if value.is_empty() {
            Err("Style name cannot be empty".into())
        } else {
            Ok(Self::Style(value.to_owned()))
        }
    }
}

impl fmt::Display for LatexSelector {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Style(name) => write!(f, "style:{name}"),
            Self::Group(name) => write!(f, "group:{name}"),
        }
    }
}

#[derive(Subcommand, Debug)]
pub enum LaTeXCommands {
    /// Show all available styles, groups, and templates
    List,

    /// Show all available style files
    Styles,

    /// Shows all configured style groups
    Groups,

    /// Shows all available template files
    Templates,

    /// Add a style or group to the current directory
    Get {
        /// Style name or group:name (also accepts g:name)
        #[arg(required = true, value_name = "ITEM")]
        items: Vec<LatexSelector>,
    },

    /// Copy a template into the current directory
    ///
    /// Can be with or without the `template-` and/or `.tex`
    Template {
        /// Template name
        template: PathBuf,

        /// Destination filename. Defaults to the configured template name
        filename: Option<PathBuf>,
    },

    /// Initialize a LaTeX project
    ///
    /// Creates the directory if DIRECTORY already exists,
    /// otherwise it adds the files into DIRECTORY
    ///
    /// Automatically generates a folder that contains the blank template
    /// and `mycommands.sty` along with any specified files ITEMS
    Init {
        /// Project directory
        #[arg(default_value = ".", value_name = "DIRECTORY")]
        directory: PathBuf,

        /// Name of the main .tex file
        /// (defaults to the value in configuration.toml)
        #[arg(long, short)]
        name: Option<String>,

        /// Template to use (with or without `template-` / `.tex`)
        /// Defaults to the blank template
        #[arg(long, short)]
        template: Option<String>,

        /// Style names or group:name (also accepts g:name)
        #[arg(value_name = "ITEMS")]
        items: Vec<LatexSelector>,
    },

    // /// Shows all links to Kaas LaTeX files
    // Status,
    /// Open a style file in the configured editor
    Edit {
        /// Style name
        style: String,
    },
}

