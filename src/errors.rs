use std::fmt;

#[derive(Debug, Clone)]
pub struct NoAvailableCompiler;

#[derive(Debug, Clone)]
pub struct NoNinjaFileCreated;

#[derive(Debug, Clone)]
pub struct ProjectAlreadyExists;

impl fmt::Display for NoAvailableCompiler {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "No available compiler for usage.")
    }
}

impl fmt::Display for NoNinjaFileCreated {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "No ninja file created.")
    }
}

impl fmt::Display for ProjectAlreadyExists {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Project already exists")
    }
}

impl std::error::Error for ProjectAlreadyExists {}

impl std::error::Error for NoNinjaFileCreated {}

impl std::error::Error for NoAvailableCompiler {}