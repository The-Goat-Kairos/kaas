use crate::context::AppContext;
use anyhow::{Context, Result};
use chrono::Local;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

pub fn log_command(ctx: &AppContext, command_summary: &str, success: bool) -> Result<()> {
    let path = expand_history_path(&ctx.config.history_file)?;

    // Make sure parent directory exists
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let status = if success { "OK  " } else { "FAIL" };
    let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S");

    let line = format!("{timestamp}  [{status}]  {command_summary}\n");

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .with_context(|| format!("Could not open history file {}", path.display()))?;

    file.write_all(line.as_bytes())?;
    Ok(())
}

pub fn show(ctx: &AppContext, all: bool, edit: bool, clear: bool) -> Result<()> {
    let path = expand_history_path(&ctx.config.history_file)?;

    if clear {
        std::fs::write(&path, "")?;
        println!("History cleared.");
        return Ok(());
    }

    if edit {
        let editor = &ctx.config.editor;
        std::process::Command::new(editor)
            .arg(&path)
            .status()
            .with_context(|| format!("Failed to open editor '{}'", editor))?;
        return Ok(());
    }

    if !path.exists() {
        println!("No history yet.");
        return Ok(());
    }

    let content = std::fs::read_to_string(&path)?;

    if all {
        print!("{content}");
    } else {
        // Show last 30 lines
        let lines: Vec<&str> = content.lines().collect();
        let start = if lines.len() > 30 { lines.len() - 30 } else { 0 };
        for line in &lines[start..] {
            println!("{line}");
        }
    }

    Ok(())
}

fn expand_history_path(path: &str) -> Result<PathBuf> {
    if path.starts_with("~/") {
        let home = dirs::home_dir().context("Could not find home directory")?;
        Ok(home.join(&path[2..]))
    } else {
        Ok(PathBuf::from(path))
    }
}
