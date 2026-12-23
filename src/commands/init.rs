use crate::{constants, errors::ProjectAlreadyExists};
use std::error::Error;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};

pub fn execute_init_command(
    project_path: &str,
    project_name: Option<&str>,
    use_c: bool,
) -> Result<(), Box<dyn Error>> {
    let directory = project_directory(project_path, project_name)?;
    let manifest_path = directory.join(constants::CONFIG_FILE_NAME);

    if manifest_path.try_exists()? {
        return Err(ProjectAlreadyExists.into());
    }

    fs::create_dir_all(&directory)?;
    let name = resolve_project_name(&directory, project_name)?;
    create_manifest(&manifest_path, &name, use_c)?;
    create_main_file(&directory, use_c)?;

    Ok(())
}

fn project_directory(
    project_path: &str,
    project_name: Option<&str>,
) -> Result<PathBuf, Box<dyn Error>> {
    let mut directory = PathBuf::from(project_path);
    if let Some(name) = project_name {
        let mut components = Path::new(name).components();
        if !matches!(components.next(), Some(Component::Normal(_))) || components.next().is_some() {
            return Err("Project name must be a single directory name.".into());
        }
        directory.push(name);
    }
    Ok(directory)
}

fn resolve_project_name(
    directory: &Path,
    project_name: Option<&str>,
) -> Result<String, Box<dyn Error>> {
    if let Some(name) = project_name {
        return Ok(name.to_owned());
    }

    let absolute_directory = fs::canonicalize(directory)?;
    let name = absolute_directory
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("Cannot determine project name; provide --name.")?;
    Ok(name.to_owned())
}

fn create_manifest(path: &Path, project_name: &str, use_c: bool) -> Result<(), Box<dyn Error>> {
    let language = if use_c { "C" } else { "C++" };
    let name = toml::Value::String(project_name.to_owned());
    let contents = format!(
        "[project]\nname = {name}\nversion = 1.0\nlanguage = \"{language}\"\ncompiler = \"default\"\nstandard = 17\n"
    );

    let mut file = match OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            return Err(ProjectAlreadyExists.into());
        }
        Err(error) => return Err(error.into()),
    };
    file.write_all(contents.as_bytes())?;
    Ok(())
}

fn create_main_file(directory: &Path, use_c: bool) -> io::Result<()> {
    let source_dir = directory.join("src");
    fs::create_dir_all(&source_dir)?;

    let source_path = source_dir.join(if use_c { "main.c" } else { "main.cpp" });
    match OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(source_path)
    {
        Ok(mut file) => {
            let signature = if use_c {
                "int main(void)"
            } else {
                "int main()"
            };
            writeln!(file, "{signature} {{\n    return 0;\n}}")
        }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(error),
    }
}
