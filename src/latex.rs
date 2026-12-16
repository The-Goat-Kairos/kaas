use anyhow::{Result};

use crate::{AppContext, cli::{LaTeXCommands, LatexSelector}};

pub fn run(context: &AppContext, action: LaTeXCommands) -> Result<()> {
    match action {
        LaTeXCommands::List => {list(context)}
        LaTeXCommands::Styles => {Ok(())}
        LaTeXCommands::Groups => {Ok(())}
        LaTeXCommands::Get { items } => {Ok(())}
        LaTeXCommands::Template { filename } => {Ok(())}
        LaTeXCommands::Init { directory, items } => {Ok(())}
        LaTeXCommands::Status => {Ok(())}
        LaTeXCommands::Edit { style } => {Ok(())}
    }
}

fn list(context: &AppContext) -> Result<()> {


    Ok(())
}

