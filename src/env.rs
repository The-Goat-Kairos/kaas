use anyhow::{Context, Result, bail};
use dirs::home_dir;
use serde::Deserialize;
use std::process::Command;
use std::{fs, os::unix::fs::symlink, path::PathBuf};
use toml;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub env: Vec<EnvMapping>,
}

#[derive(Debug, Deserialize)]
pub struct EnvMapping {
    pub target: String,
    pub link_name: String,
    pub mode: Mode,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Copy,
    Symlink,
}

pub fn apply() -> Result<()> {
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let config_path = repo_root.join("configuration.toml");

    let contents: String = fs::read_to_string(&config_path)
        .with_context(|| format!("[ENV] Failed to read config at `{}`", config_path.display()))?;

    let config: Config = toml::from_str(&contents)?;

    for mapping in config.env {
        println!("{:?}", mapping);
        apply_one(&repo_root, &mapping)?;
    }

    Ok(())
}

fn apply_one(repo_root: &PathBuf, mapping: &EnvMapping) -> Result<()> {
    let target = repo_root.join(&mapping.target);
    let link_name = expand_tilde(&mapping.link_name)?;
    let mode = &mapping.mode;

    // if !target.exists() {
    //     bail!("Source does not exist: {}", target.display());
    // }
    // .exists() follows symlinks which I don't want
    fs::symlink_metadata(&target)
        .with_context(|| format!("[ENV] Source does not exist: {}", target.display()))?;

    if let Some(parent) = link_name.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("[ENV] Failed to create parent dir {}", parent.display()))?;
    }

    match mode {
        Mode::Copy => copy_new(&target, &link_name)?,
        Mode::Symlink => replace_with_symlink(&target, &link_name)?,
    }

    Ok(())
}

fn replace_with_symlink(target: &PathBuf, link_name: &PathBuf) -> Result<()> {
    match fs::symlink_metadata(link_name) {
        Ok(metadata) if metadata.is_symlink() => {
            fs::remove_file(&link_name).with_context(|| {
                format!(
                    "[ENV] Failed to remove old symlink {}",
                    &link_name.display()
                )
            })?;
        }
        Ok(_) => bail!(
            "[ENV] Refusing to replace non-symlink destination: {}",
            link_name.display()
        ),
        Err(err) => {
            return Err(err)
                .with_context(|| format!("Failed to inspect destination {}", link_name.display()));
        }
    }

    symlink(&target, &link_name).with_context(|| {
        format!(
            "[ENV] Failed to symlink {} to {}",
            link_name.display(),
            target.display()
        )
    })?;

    println!(
        "[ENV] linked {} to {}",
        link_name.display(),
        target.display()
    );

    Ok(())
}

fn copy_new(source: &PathBuf, destination: &PathBuf) -> Result<()> {
    if destination.exists() || destination.symlink_metadata().is_ok() {
        if destination.is_dir() {
            fs::remove_dir_all(destination)?;
        } else {
            fs::remove_file(destination)?;
        }
    }

    if source.is_dir() {
        let status = Command::new("cp")
            .args(["-r", &source.to_string_lossy(), &destination.to_string_lossy()])
            .status()
            .context("[ENV] failed to run cp")?;

        if !status.success() {
            bail!("[ENV] cp -r failed for {} to {}", source.display(), destination.display());
        }
    } else {
        fs::copy(source, destination)
            .with_context(|| format!("[ENV] failed to copy {} to {}", source.display(), destination.display()))?;
    }

    println!("[ENV] Copied  {} to {}", source.display(), destination.display());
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
