use crate::{constants, parser};
use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Deserialize)]
pub struct ConfigValues {
    #[serde(rename = "name")]
    pub project_name: String,
    #[serde(rename = "version")]
    pub project_version: f32,
    #[serde(rename = "language")]
    pub project_language: constants::ProjectLanguage,
    #[serde(default)]
    pub compiler: constants::Compiler,
    #[serde(default)]
    pub standard: constants::Standard,
    #[serde(default)]
    pub link_flags: Vec<String>,
    #[serde(default)]
    pub include_dirs: Vec<String>,
    #[serde(default)]
    pub dependencies: Vec<constants::Dependency>,
}

pub fn get_values() -> Result<ConfigValues, Box<dyn std::error::Error>> {
    load_config_from_path(constants::CONFIG_FILE_NAME)
}

pub fn load_config_from_path(
    path: impl AsRef<Path>,
) -> Result<ConfigValues, Box<dyn std::error::Error>> {
    let contents = std::fs::read_to_string(path)?;
    Ok(parser::parse_config(&contents)?)
}
