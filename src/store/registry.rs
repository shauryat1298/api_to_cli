use crate::error::ApigenError;
use crate::model::api::ApiSpec;
use std::path::PathBuf;

fn apigen_dir() -> Result<PathBuf, ApigenError> {
    let home = dirs::home_dir().ok_or_else(|| ApigenError::StoreError("cannot find home directory".into()))?;
    let dir = home.join(".apigen").join("apis");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn spec_path(name: &str) -> Result<PathBuf, ApigenError> {
    Ok(apigen_dir()?.join(format!("{}.json", name)))
}

pub fn save_spec(spec: &ApiSpec) -> Result<(), ApigenError> {
    let path = spec_path(&spec.name)?;
    let json = serde_json::to_string_pretty(spec)?;
    std::fs::write(path, json)?;
    Ok(())
}

pub fn load_spec(name: &str) -> Result<ApiSpec, ApigenError> {
    let path = spec_path(name)?;
    if !path.exists() {
        return Err(ApigenError::SpecNotFound(format!("API '{}' not registered", name)));
    }
    let content = std::fs::read_to_string(path)?;
    let spec: ApiSpec = serde_json::from_str(&content)?;
    Ok(spec)
}

pub fn list_specs() -> Result<Vec<String>, ApigenError> {
    let dir = apigen_dir()?;
    let mut names = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("json") {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                names.push(stem.to_string());
            }
        }
    }
    names.sort();
    Ok(names)
}

pub fn remove_spec(name: &str) -> Result<(), ApigenError> {
    let path = spec_path(name)?;
    if !path.exists() {
        return Err(ApigenError::SpecNotFound(format!("API '{}' not registered", name)));
    }
    std::fs::remove_file(path)?;
    Ok(())
}
