use crate::constants;
use std::vec;

pub struct ConfigValues {
    pub project_name : String,
    pub project_version : f32,
    pub project_language : constants::ProjectLanguage,
    pub compiler : constants::Compiler,
    pub standard : constants::Standard,
    pub link_flags : Vec<String>,
    pub include_dirs : Vec<String>,
    pub dependencies : Vec<constants::Dependency>
}