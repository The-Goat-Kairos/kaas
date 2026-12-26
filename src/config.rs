use serde::Deserialize;
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Deserialize, Debug)]
pub struct Config {
    #[serde(default = "default_editor")]
    pub editor: String,

    #[serde(default = "default_history_file")]
    pub history_file: String,

    #[serde(default)]
    pub latex: LatexConfig,

    #[serde(default)]
    pub env: Vec<EnvMapping>,
}

fn default_editor() -> String {
    "nvim".into()
}

fn default_history_file() -> String {
    "~/.kaashistory".into()
}

#[derive(Debug, Deserialize)]
pub struct LatexConfig {
    #[serde(default = "default_latex_dir")]
    pub directory: PathBuf,

    #[serde(default = "default_tex_name")]
    pub default_tex_name: String,

    #[serde(default)]
    pub groups: HashMap<String, Vec<String>>,
}

fn default_latex_dir() -> PathBuf {
    PathBuf::from("LaTeX")
}
fn default_tex_name() -> String {
    "main.tex".into()
}

impl Default for LatexConfig {
    fn default() -> Self {
        Self {
            directory: default_latex_dir(),
            default_tex_name: default_tex_name(),
            groups: HashMap::new(),
        }
    }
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
