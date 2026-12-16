use crate::{context::AppContext, runner::Runner};
use anyhow::{Context, Result};
use dirs::home_dir;
use std::{fs, path::Path, path::PathBuf};

pub fn apply(context: &AppContext, runner: &Runner) -> Result<()> {
    for mapping in &context.config.env {
        println!("{:?}", mapping);
        apply_one(context, runner, mapping)?;
    }

    Ok(())
}

fn apply_one(
    context: &AppContext,
    runner: &Runner,
    mapping: &crate::config::EnvMapping,
) -> Result<()> {
    let target = context.root.join(&mapping.target);
    let link_name = expand_tilde(&mapping.link_name)?;

    // if !target.exists() {
    //     bail!("Source does not exist: {}", target.display());
    // }
    // .exists() follows symlinks which I don't want
    fs::symlink_metadata(&target)
        .with_context(|| format!("[ENV] Source does not exist: {}", target.display()))?;

    if let Some(parent) = link_name.parent() {
        runner.create_dir_all(&parent.to_path_buf())?;
    }

    match mapping.mode {
        crate::config::Mode::Copy => copy_new(runner, &target, &link_name)?,
        crate::config::Mode::Symlink => runner.replace_with_symlink(&target, &link_name)?,
    }

    Ok(())
}

fn copy_new(runner: &Runner, source: &Path, destination: &Path) -> Result<()> {
    if destination.exists() || destination.symlink_metadata().is_ok() {
        if destination.is_dir() {
            runner.remove_dir_all(destination)?;
        } else {
            runner.remove_file(destination)?;
        }
    }

    if source.is_dir() {
        runner.command(
            "cp",
            &[
                "-r",
                &source.to_string_lossy(),
                &destination.to_string_lossy(),
            ],
        )?;
    } else {
        runner.copy(source, destination)?;
    }

    println!(
        "[ENV] Copied  {} to {}",
        source.display(),
        destination.display()
    );
    Ok(())
}

fn expand_tilde(path: &str) -> Result<PathBuf> {
    if path.starts_with("~/") || path == "~" {
        let home = home_dir().context("[ENV] Could not determine home directory")?;
        if path == "~" {
            Ok(home)
        } else {
            Ok(home.join(&path[2..]))
        }
    } else {
        Ok(PathBuf::from(path))
    }
}
