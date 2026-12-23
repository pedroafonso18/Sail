use serde::Deserialize;

pub const CONFIG_FILE_NAME: &str = "docked.toml";

#[derive(Debug, Deserialize)]
pub enum ProjectLanguage {
    #[serde(rename = "C")]
    C,
    #[serde(rename = "C++")]
    Cpp,
}

#[derive(Debug, Deserialize, Default)]
pub enum Compiler {
    #[serde(rename = "GCC")]
    Gcc,
    #[serde(rename = "G++")]
    Gpp,
    #[serde(rename = "MSVC")]
    Msvc,
    #[serde(rename = "CLANG")]
    Clang,
    #[default]
    #[serde(rename = "default")]
    Default,
}

#[derive(Debug, Deserialize, Default)]
#[serde(try_from = "u16")]
pub enum Standard {
    S89,
    S90,
    S99,
    S11,
    S14,
    S17,
    S20,
    S23,
    #[default]
    S26,
}

impl TryFrom<u16> for Standard {
    type Error = String;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        match value {
            89 => Ok(Self::S89),
            90 => Ok(Self::S90),
            99 => Ok(Self::S99),
            11 => Ok(Self::S11),
            14 => Ok(Self::S14),
            17 => Ok(Self::S17),
            20 => Ok(Self::S20),
            23 => Ok(Self::S23),
            26 => Ok(Self::S26),
            _ => Err(format!("unsupported language standard: {value}")),
        }
    }
}

#[derive(Debug, Deserialize, Default)]
pub struct Dependency {
    #[serde(rename = "name")]
    pub dependency_name: String,
    pub git_url: String,
    pub git_tag: String,
    #[serde(default)]
    pub link_flags: Vec<String>,
    #[serde(default)]
    pub include_dirs: Vec<String>,
}
