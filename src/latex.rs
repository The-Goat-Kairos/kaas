use std::fs;

use anyhow::{Context, Result};
use colored::{ColoredString, Colorize};

use crate::{AppContext, cli::{LaTeXCommands}};

pub fn run(context: &AppContext, action: LaTeXCommands) -> Result<()> {
    match action {
        LaTeXCommands::List => {list(context)}
        LaTeXCommands::Styles => {Ok(())}
        LaTeXCommands::Groups => {Ok(())}
        LaTeXCommands::Get { items } => {_ = items; Ok(())}
        LaTeXCommands::Template { filename } => {_ = filename; Ok(())}
        LaTeXCommands::Init { directory, items } => {_ = directory; _ = items; Ok(())}
        LaTeXCommands::Status => {Ok(())}
        LaTeXCommands::Edit { style } => {_ = style; Ok(())}
    }
}

fn list(context: &AppContext) -> Result<()> {
    println!("Action: List");
    println!("Default Editor: {:?}", context.config.editor);
    println!("Directory: {:?}", context.latex_dir());
    println!("Default Template Name: {:?}", context.config.latex.default_tex_name);
    println!("Groups: {:?}", context.config.latex.groups);

    print_styles(&context)?;
    println!();
    print_groups(&context)?;

    Ok(())
}

fn special(str: &str, special: &str) -> ColoredString {
   if str == special {
        return str.bold();
   } else {
        return str.normal();
   }
}

fn print_styles(context: &AppContext) -> Result<()> {
    let dir = context.latex_dir();
    let mut styles: Vec<String> = fs::read_dir(&dir)
        .with_context(|| format!("Failed to read LaTeX directory {}", dir.display()))?
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let path = entry.path();

            if path.extension().map(|e| e == "sty").unwrap_or(false) {
                path.file_name()
                    .and_then(|n| n.to_str())
                    .map(|s| s.to_string())
            } else {
                None
            }
        })
    .collect();

    styles.sort();

    println!("Styles:");
    if styles.is_empty() {
        println!("  (none found)");
    } else {
        for style in &styles {
            println!("  - {}", special(style, "mycommands.sty"));
        }
    }

    Ok(())
}

fn print_groups(context: &AppContext) -> Result<()> {
    let groups = &context.config.latex.groups;

    println!("Configured groups:");

    if groups.is_empty() {
        println!("  (no groups defined)");
        return Ok(());
    }

    let mut names: Vec<_> = groups.keys().collect();
    names.sort();

    for name in names {
        let members = &groups[name];
        println!("  - {}", name);
        for member in members {
            println!("      - {}", special(member, "mycommands.sty"));
        }
    }

    Ok(())
}
