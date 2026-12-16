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


    pub fn remove_file(&self, path: &Path) -> Result<()> {
        if self.dryrun {
            println!("[DRY-RUN] Would remove file {}", path.display());
            return Ok(());
        }
        fs::remove_file(path).with_context(|| format!("removing {}", path.display()))
    }

    pub fn remove_dir_all(&self, path: &Path) -> Result<()> {
        if self.dryrun {
            println!("[DRY-RUN] Would remove directory {}", path.display());
            return Ok(());
        }
        fs::remove_dir_all(path).with_context(|| format!("removing dir {}", path.display()))
    }

    pub fn copy(&self, from: &Path, to: &Path) -> Result<()> {
        if self.dryrun {
            println!("[DRY-RUN] Would copy {} → {}", from.display(), to.display());
            return Ok(());
        }
        fs::copy(from, to)?;
        Ok(())
    }


    pub fn replace_with_symlink(&self, target: &Path, link_name: &Path) -> Result<()> {
    // target    = original file (like /home/kairos/Documents/Projects/Kaas/LaTeX/mycommands.sty
    // link_name = new file location (like ~/Documents/Semantics-and-Rewriting/.)
    match fs::symlink_metadata(link_name) {
        Ok(metadata) if metadata.is_symlink() => {
            if self.dryrun {
                println!(
                    "[ENV] [DRY-RUN] Would remove old symlink {}",
                    link_name.display()
                );
            } else {
                fs::remove_file(&link_name).with_context(|| {
                    format!(
                        "[ENV] Failed to remove old symlink {}",
                        &link_name.display()
                    )
                })?;
            }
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

    if self.dryrun {
        println!(
            "[ENV] [DRY-RUN] Would symlink {} -> {}",
            target.display(),
            link_name.display()
        )
    } else {
        symlink(&target, &link_name).with_context(|| {
            format!(
                "[ENV] Failed to symlink {} to {}",
                link_name.display(),
                target.display()
            )
        })?;
    }

    println!(
        "[ENV] linked {} to {}",
        link_name.display(),
        target.display()
    );

    Ok(())
}

}
