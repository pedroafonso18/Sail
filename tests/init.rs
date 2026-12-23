mod support;

use std::fs;
use support::TempDirectory;

#[test]
fn initializes_cpp_project_with_name() {
    let root = TempDirectory::new();
    let output = root.sail(&["init", ".", "--name", "sample-app"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let project = root.path().join("sample-app");
    let contents = fs::read_to_string(project.join("sail.toml")).unwrap();
    let manifest: toml::Value = toml::from_str(&contents).unwrap();
    assert_eq!(manifest["project"]["name"].as_str(), Some("sample-app"));
    assert_eq!(manifest["project"]["language"].as_str(), Some("C++"));
    assert!(project.join("src/main.cpp").is_file());
    assert!(!project.join("src/main.c").exists());
}

#[test]
fn initializes_c_project_at_given_path() {
    let root = TempDirectory::new();
    let output = root.sail(&["init", "sample-c", "--use-c"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let project = root.path().join("sample-c");
    let contents = fs::read_to_string(project.join("sail.toml")).unwrap();
    let manifest: toml::Value = toml::from_str(&contents).unwrap();
    assert_eq!(manifest["project"]["name"].as_str(), Some("sample-c"));
    assert_eq!(manifest["project"]["language"].as_str(), Some("C"));
    assert!(project.join("src/main.c").is_file());
    assert!(!project.join("src/main.cpp").exists());
    assert!(
        fs::read_to_string(project.join("src/main.c"))
            .unwrap()
            .contains("int main(void)")
    );
}

#[test]
fn rejects_existing_manifest_without_modifying_files() {
    let root = TempDirectory::new();
    fs::write(root.path().join("sail.toml"), "existing manifest").unwrap();
    let output = root.sail(&["init", "."]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Project already exists"));
    assert_eq!(
        fs::read_to_string(root.path().join("sail.toml")).unwrap(),
        "existing manifest"
    );
    assert!(!root.path().join("src").exists());
}

#[test]
fn preserves_existing_source_file() {
    let root = TempDirectory::new();
    fs::create_dir(root.path().join("src")).unwrap();
    fs::write(root.path().join("src/main.cpp"), "existing source").unwrap();
    let output = root.sail(&["init"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::read_to_string(root.path().join("src/main.cpp")).unwrap(),
        "existing source"
    );
}
