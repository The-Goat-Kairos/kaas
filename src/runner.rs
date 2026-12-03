use anyhow::{Context, Result, bail};
use std::fs::{self, File};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Runner {
    pub dryrun: bool,
}

impl Runner {
    pub fn command(&self, cmd: &str, args: &[&str]) -> Result<()> {
        println!("[RUN] `{} {}`", cmd, args.join(" "));

        if self.dryrun {
            println!("[RUN] Dry run: Would run `{} {}`", cmd, args.join(" "));
            return Ok(());
        }

        let status = Command::new(cmd)
            .args(args)
            .status()
            .with_context(|| format!("[RUN] Failed to execute `{cmd}`"))?;

        if !status.success() {
            bail!("[RUN] `{cmd}` failed with status {status}");
        }

        Ok(())
    }

    pub fn command_with_folder(&self, cmd: &str, args: &[&str], dir: &PathBuf) -> Result<()> {
        println!("[RUN] `{} {}`", cmd, args.join(" "));

        if self.dryrun {
            println!("[RUN] Dry run: Would run `{} {}`", cmd, args.join(" "));
            return Ok(());
        }

        let status = Command::new(cmd)
            .args(args)
            .current_dir(dir)
            .status()
            .with_context(|| format!("[RUN] Failed to execute `{cmd}`"))?;

        if !status.success() {
            bail!("[RUN] `{cmd}` failed with status {status}");
        }

        Ok(())
    }

    pub fn symlink(&self, target: &Path, link: &Path) -> Result<()> {
        if link.exists() {
            println!("[SYMLINK] Symlink already exists: `{}`", link.display());
            return Ok(());
        }

        if self.dryrun {
            println!(
                "[SYMLINK] Dry run: would create symlink `{}` -> `{}`",
                link.display(),
                target.display()
            );

            return Ok(());
        }

        if let Some(parent) = link.parent() {
            fs::create_dir_all(parent)?;
        }

        symlink(target, link).with_context(|| {
            format!(
                "Failed to create symlink `{}` -> `{}`",
                link.display(),
                target.display()
            )
        })
    }

    pub fn create_dir_all(&self, dir: &PathBuf) -> Result<()> {
        if self.dryrun {
            println!("[DIRECTORIES] Dryrun enabled: Created `{}`", dir.display());
            return Ok(());
        }

        fs::create_dir_all(dir).with_context(|| format!("Failed to create `{}`", dir.display()))?;
        println!("[DIRECTORIES] Created `{}`", dir.display());

        Ok(())
    }

    pub fn create_file(&self, path: &PathBuf) -> Result<()> {
        if self.dryrun {
            println!("[FILE] Dry run: would create file `{}`", path.display());
            return Ok(());
        }

        File::create(path).with_context(|| format!("Failed to create `{}`", path.display()))?;

        Ok(())
    }
}
