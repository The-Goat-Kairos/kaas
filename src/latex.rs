use std::{
    collections::HashSet, env, fs, os::unix::{fs::symlink}, path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use colored::{ColoredString, Colorize};

use crate::{
    AppContext, cli::{LaTeXCommands, LatexSelector},
};

pub fn run(context: &AppContext, action: LaTeXCommands) -> Result<()> {
    match action {
        LaTeXCommands::List => list(context),
        LaTeXCommands::Styles => print_styles(context),
        LaTeXCommands::Groups => print_groups(context),
        LaTeXCommands::Templates => print_templates(context),
        LaTeXCommands::Get { items } => get(context, items),
        LaTeXCommands::Template { template, filename } => get_template(context, template, filename),
        LaTeXCommands::Init {
            directory,
            name,
            template,
            items,
        } => init(context, directory, name, template, items),
        // LaTeXCommands::Status => Ok(()),
        LaTeXCommands::Edit { style } => edit(context, style),
    }
}

fn special(str: &str, special: &str) -> ColoredString {
    if str == special {
        return str.bold();
    } else {
        return str.normal();
    }
}

fn list(context: &AppContext) -> Result<()> {
    print_styles(&context)?;
    println!();
    print_groups(&context)?;
    println!();
    print_templates(&context)?;

    Ok(())
}

// This function prints all style files in the LaTeX directory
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

// This function finds all groups and their files as defined in configuration.toml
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

// This function finds all .tex files in the LaTeX directory that start with `template`
fn print_templates(context: &AppContext) -> Result<()> {
    let dir = context.latex_dir();
    let mut styles: Vec<String> = fs::read_dir(&dir)
        .with_context(|| format!("Failed to read LaTeX directory {}", dir.display()))?
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let path = entry.path();
            let name = path.file_name()?.to_str()?;

            if name.starts_with("template-") && path.extension().is_some_and(|ext| ext == "tex") {
                Some(name.to_owned())
            } else {
                None
            }
        })
        .collect();

    styles.sort();

    println!("Templates:");
    if styles.is_empty() {
        println!("  (none found)");
    } else {
        for style in &styles {
            println!("  - {}", special(style, "template-blank.tex"));
        }
    }

    Ok(())
}

fn get(context: &AppContext, items: Vec<LatexSelector>) -> Result<()> {
    let latex_dir = context.latex_dir();
    let current_dir = env::current_dir().context("Could not determine current directory")?;

    let mut styles_to_link: HashSet<String> = HashSet::new();

    for item in items {
        match item {
            LatexSelector::Style(name) => {
                styles_to_link.insert(normalize_style_name(&name));
            }
            LatexSelector::Group(name) => match context.config.latex.groups.get(&name) {
                Some(members) => {
                    for member in members {
                        styles_to_link.insert(normalize_style_name(member));
                    }
                }
                None => {
                    eprintln!(
                        "{} Group '{}' not found",
                        "error".red().bold(),
                        normalize_style_name(&name)
                    );
                }
            },
        }
    }

    if styles_to_link.is_empty() {
        println!("Nothing to do lol");
        return Ok(());
    }

    let mut success = 0;
    let mut failed = 0;

    for style in styles_to_link {
        match link_style(&latex_dir, &current_dir, &style) {
            Ok(true) => success += 1,
            Ok(false) => {}
            Err(e) => {
                eprintln!("{} {}", "error:".red().bold(), e);
                failed += 1;
            }
        }
    }

    println!();
    println!(
        "Linked: {}, Failed: {}",
        success.to_string().green(),
        if failed > 0 {
            failed.to_string().red()
        } else {
            failed.to_string().normal()
        }
    );

    Ok(())
}

fn normalize_style_name(name: &str) -> String {
    if name.ends_with(".sty") {
        name.to_string()
    } else {
        format!("{name}.sty")
    }
}

fn link_style(latex_dir: &Path, dest_dir: &Path, style_name: &str) -> Result<bool> {
    let source = latex_dir.join(style_name);
    let dest = dest_dir.join(style_name);

    if !&source.exists() {
        bail!(
            "Style file `{}` not found",
            source.display().to_string().red()
        );
    }

    if dest.exists() || dest.symlink_metadata().is_ok() {
        if dest.is_symlink() {
            if let Ok(current_target) = fs::read_link(&dest) {
                if current_target == source {
                    println!("{} is already linked", style_name.green());
                    return Ok(false);
                }
            }
        }
    }

    symlink(&source, &dest).with_context(|| {
        format!(
            "Failed to create symlink {} -> {}",
            dest.display().to_string().bold(),
            source.display(),
        )
    })?;

    println!("{} -> {}", style_name.bold(), source.display(),);

    Ok(true)
}

fn get_template(context: &AppContext, template: PathBuf, filename: Option<PathBuf>) -> Result<()> {
    let latex_dir = context.latex_dir();
    let current_dir = env::current_dir().context("Could not determine current directory")?;

    let source = resolve_template_path(&latex_dir, &template)?;
    let destination = resolve_destination(context, &current_dir, filename)?;

    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create directory {}", parent.display()))?;
    }

    fs::copy(&source, &destination).with_context(|| {
        format!(
            "Failed to copy template {} -> {}",
            source.display(),
            destination.display(),
        )
    })?;

    println!(
        "{} -> {}",
        source.file_name().unwrap().to_string_lossy(),
        destination.display(),
    );

    Ok(())
}

fn resolve_template_path(latex_dir: &Path, template: &Path) -> Result<PathBuf> {
    let name = template
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| anyhow::anyhow!("Invalid template name"))?;

    let candidates = [
        name.to_string(),
        format!("{name}.tex"),
        format!("template-{name}"),
        format!("template-{name}.tex"),
    ];

    for candidate in candidates {
        let path = latex_dir.join(&candidate);
        if path.is_file() {
            return Ok(path);
        }
    }

    bail!("Template `{}` not found in {}", name, latex_dir.display(),)
}

fn resolve_destination(
    context: &AppContext,
    current_dir: &Path,
    filename: Option<PathBuf>,
) -> Result<PathBuf> {
    let default_name = &context.config.latex.default_tex_name;

    let path = match filename {
        None => current_dir.join(default_name),
        Some(path) if path.is_absolute() => path,
        Some(path) => current_dir.join(path),
    };

    if path.is_dir() {
        return Ok(path.join(default_name));
    }

    let mut path = path;

    if path.extension().is_none_or(|ext| ext != "tex") {
        path.set_extension("tex");
    }

    Ok(path)
}

fn init(
    context: &AppContext,
    directory: PathBuf,
    name: Option<String>,
    template: Option<String>,
    items: Vec<LatexSelector>,
) -> Result<()> {
    let latex_dir = context.latex_dir();
    let current_dir = env::current_dir().context("Could not determine current directory")?;

    let project_dir = if directory == Path::new(".") {
        current_dir.clone()
    } else if directory.is_absolute() {
        directory
    } else {
        current_dir.join(directory)
    };

    if !project_dir.exists() {
        fs::create_dir_all(&project_dir).with_context(|| {
            format!("Failed to create project directory {}", project_dir.display().to_string().red())
        })?;
        println!("Created directory {}", project_dir.display().to_string().green());
    }

    let tex_name = name.unwrap_or_else(|| context.config.latex.default_tex_name.clone());
    let tex_name = if tex_name.ends_with(".tex") {
        tex_name
    } else {
        format!("{tex_name}.tex")
    };
    let tex_dest = project_dir.join(&tex_name);

    let template_name = template.unwrap_or_else(|| "blank".to_string());
    let source_template = resolve_template_path(&latex_dir, Path::new(&template_name))?;

    fs::copy(&source_template, &tex_dest).with_context(|| {
        format!(
            "Failed to copy template {} -> {}",
            source_template.display(),
            tex_dest.display(),
        )
    })?;

    let mut styles_to_link: HashSet<String> = HashSet::new();
    styles_to_link.insert("mycommands.sty".to_string());

    for item in items {
        match item {
            LatexSelector::Style(name) => {
                styles_to_link.insert(normalize_style_name(&name));
            }
            LatexSelector::Group(name) => match context.config.latex.groups.get(&name) {
                Some(members) => {
                    for member in members {
                        styles_to_link.insert(normalize_style_name(member));
                    }
                }
                None => {
                    eprintln!(
                        "{} Group '{}' not found",
                        "error".red().bold(),
                        normalize_style_name(&name)
                    );
                }
            },
        }
    }


    let mut success = 0;
    let mut failed = 0;

    for style in styles_to_link {
        match link_style(&latex_dir, &project_dir, &style) {
            Ok(true) => success += 1,
            Ok(false) => {}
            Err(e) => {
                eprintln!("{} {}", "error:".red().bold(), e);
                failed += 1;
            }
        }
    }

    println!();
    println!(
        "Project ready in {}",
        project_dir.display().to_string().bold()
    );
    println!(
        "Linked: {}, Failed: {}",
        success.to_string().green(),
        if failed > 0 {
            failed.to_string().red()
        } else {
            failed.to_string().normal()
        }
    );

    Ok(())
}

fn edit(context: &AppContext, name: String) -> Result<()> {
    let latex_dir = context.latex_dir();
    let editor = &context.config.editor;

    let file = resolve_editable_file(&latex_dir, &name)?;

    let status = std::process::Command::new(editor)
        .arg(&file)
        .status()
        .with_context(|| format!("Failed to start editor '{}'", editor))?;

    if !status.success() {
        bail!("Editor exited with a non-zero status");
    }

    Ok(())
}

fn resolve_editable_file(latex_dir: &Path, name: &str) -> Result<PathBuf> {
    let candidates = [
        name.to_string(),
        format!("{name}.sty"),
        format!("{name}.tex"),
        format!("template-{name}"),
        format!("template-{name}.tex"),
    ];

    for candidate in candidates {
        let path = latex_dir.join(&candidate);
        if path.is_file() {
            return Ok(path);
        }
    }

    bail!(
        "Could not find style or template '{}' in {}",
        name,
        latex_dir.display()
    )
}
