use crate::config::ConfigValues;
use serde::Deserialize;

pub fn parse_config(contents: &str) -> Result<ConfigValues, toml::de::Error> {
    #[derive(Deserialize)]
    struct Document {
        project: ConfigValues,
        #[serde(default)]
        dependencies: Vec<crate::constants::Dependency>,
    }

    let document: Document = toml::from_str(contents)?;
    let mut config = document.project;
    config.dependencies = document.dependencies;
    Ok(config)
}
