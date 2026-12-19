use crate::context::AppContext;
use crate::runner::Runner;
use anyhow::{Context, Result, bail};
use std::path::Path;
use std::process::Command;

pub fn run(context: &AppContext, runner: &Runner, message: Option<String>) -> Result<()> {
    let msg = message.unwrap_or_else(|| "Automated kaas commit".to_string());
    let root = &context.root;

    println!("Commiting Kaas repository at {}", root.display());

    commit_submodules(runner, root, &msg)?;

    commit_repo(runner, root, &msg)?;

    Ok(())
}

fn commit_submodules(runner: &Runner, root: &Path, message: &str) -> Result<()> {
    let gitmodules = root.join(".gitmodules");
    if !gitmodules.exists() {
        println!("No submodules found.");
        return Ok(());
    }

    let output = Command::new("git")
        .args(["config", "--file", ".gitmodules", "--get-regexp", "path"])
        .current_dir(root)
        .output()
        .context("Failed to list submodules")?;

    if !output.status.success() {
        bail!("Failed to read .gitmodules");
    }

    let stdout = String::from_utf8_lossy(&output.stdout);

    for line in stdout.lines() {
        if let Some(path) = line.split_whitespace().nth(1) {
            let submodule_path = root.join(path);
            println!("Submodule: {}", path);
            commit_repo(runner, &submodule_path, message)?;
        }
    }

    Ok(())
}

fn commit_repo(runner: &Runner, repo_path: &Path, message: &str) -> Result<()> {
    let status = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(repo_path)
        .output()
        .context("Failed to run git status")?;

    if status.stdout.is_empty() {
        println!("  Nothing to commit in {}", repo_path.display());
        return Ok(());
    }

    runner.command_with_folder("git", &["add", "."], &repo_path.to_path_buf())?;

    runner.command_with_folder(
        "git",
        &["commit", "-m", message],
        &repo_path.to_path_buf(),
    )?;

    runner.command_with_folder("git", &["push"], &repo_path.to_path_buf())?;

    println!("  Committed and pushed {}", repo_path.display());
    Ok(())
}
