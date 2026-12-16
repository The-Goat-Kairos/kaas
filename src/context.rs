use crate::config::Config;
use anyhow::{Context, Result};
use std::env;
use std::fs;
use std::path::PathBuf;

#[derive(Debug)]
pub struct AppContext {
    pub root: PathBuf,
    pub config: Config,
}

impl AppContext {
    pub fn load() -> Result<Self> {
        let root = find_kaas_root()?;
        let config_path = root.join("configuration.toml");

        let text = fs::read_to_string(&config_path)
            .with_context(|| format!("Failed to read {}", config_path.display()))?;

        let config: Config = toml::from_str(&text)
            .with_context(|| format!("Failed to parse {}", config_path.display()))?;

        Ok(Self { root, config })
    }

    pub fn latex_dir(&self) -> PathBuf {
        self.root.join(&self.config.latex.directory)
    }
}

fn find_kaas_root() -> Result<PathBuf> {
    // 1. Explicit override
    if let Ok(root) = env::var("KAAS_ROOT") {
        let root = PathBuf::from(root);
        if root.is_dir() {
            return root.canonicalize().context("canonicalizing KAAS_ROOT");
        }
    }

    // 2. Walk upwards from current directory looking for configuration.toml
    let mut dir = env::current_dir()?;
    loop {
        let candidate = dir.join("configuration.toml");
        if candidate.is_file() {
            return dir.canonicalize().context("canonicalizing kaas root");
        }
        if !dir.pop() {
            break;
        }
    }

    // 3. Fallback to ~/Kaas
    let home = dirs::home_dir().context("could not find home directory")?;
    let fallback = home.join("Kaas");
    if fallback.is_dir() {
        return fallback.canonicalize().context("canonicalizing ~/Kaas");
    }

    anyhow::bail!(
        "Could not find Kaas root. Set KAAS_ROOT or run from inside the repository."
    )
}
