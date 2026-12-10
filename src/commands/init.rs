use std::{
    env::current_dir,
    fs::{self, OpenOptions},
    io::{self, Error, Write},
    path::Path,
};

const DEFAULT_CONFIG: &str = r#"schema_version = 1

[project]
project_name = "bugprint"

[collection]
collect_git = true
collect_dependencies = true
collect_logs = true
collect_system = true

[privacy]
redact_secrets = true

[limits]
max_bundle_size = "50MB"

[exclusions]
directories = [
    "node_modules",
    "target",
    "vendor"
]

files = [
    ".env",
    ".env.*"
]
"#;

const DEFAULT_GITIGNORE: &str = r#"# Generated diagnostic reports
/reports/

# Temporary Bugprint data
/cache/
"#;

pub fn run() -> Result<(), String> {
    let base_dir = current_dir().map_err(|e| format!("Failed to get current directory: {e}"))?;
    let bugprint_dir = base_dir.join(".bugprint");

    fs::create_dir_all(&bugprint_dir)
        .map_err(|e| format!("Failed to create directory {}: {e}", bugprint_dir.display()))?;

    write_in_file(&bugprint_dir.join("config.toml"), DEFAULT_CONFIG).map_err(|e| e.to_string())?;
    write_in_file(&bugprint_dir.join(".gitignore"), DEFAULT_GITIGNORE)
        .map_err(|e| e.to_string())?;

    println!("Initialized Bugprint at {}", bugprint_dir.display());
    Ok(())
}

fn write_in_file(target: &Path, content: &str) -> Result<(), Error> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(target)
        .map_err(|err| {
            if err.kind() == io::ErrorKind::AlreadyExists {
                Error::new(
                    io::ErrorKind::AlreadyExists,
                    format!("File already exists: {}", target.display()),
                )
            } else {
                err
            }
        })?;

    file.write_all(content.as_bytes())?;
    Ok(())
}
