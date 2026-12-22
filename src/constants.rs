use std::vec;

pub const CONFIG_FILE_NAME : &str = "docked.toml";

pub enum ProjectLanguage {
    Cpp,
    C
}

pub enum Compiler {
    Clang,
    Gcc,
    Msvc,
    Default
}

pub enum Standard {
    S89,
    S90,
    S99,
    S11,
    S14,
    S17,
    S20,
    S23,
    S26
}

pub struct Dependency {
    dependency_name : String,
    git_url : String,
    git_tag : String,
    link_flags : Vec<String>,
    include_dirs : Vec<String>
}