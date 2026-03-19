use crate::error::ApigenError;
use crate::model::auth::Credential;
use std::collections::HashMap;
use std::path::PathBuf;

fn credentials_path() -> Result<PathBuf, ApigenError> {
    let home = dirs::home_dir().ok_or_else(|| ApigenError::StoreError("cannot find home directory".into()))?;
    let dir = home.join(".apigen");
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join("credentials.json"))
}

type CredentialStore = HashMap<String, Vec<Credential>>;

fn load_store() -> Result<CredentialStore, ApigenError> {
    let path = credentials_path()?;
    if !path.exists() {
        return Ok(HashMap::new());
    }
    let content = std::fs::read_to_string(path)?;
    let store: CredentialStore = serde_json::from_str(&content)?;
    Ok(store)
}

fn save_store(store: &CredentialStore) -> Result<(), ApigenError> {
    let path = credentials_path()?;
    let json = serde_json::to_string_pretty(store)?;
    std::fs::write(path, json)?;
    Ok(())
}

pub fn set_credential(api_name: &str, scheme_name: &str, value: &str) -> Result<(), ApigenError> {
    let mut store = load_store()?;
    let creds = store.entry(api_name.to_string()).or_default();

    if let Some(existing) = creds.iter_mut().find(|c| c.scheme_name == scheme_name) {
        existing.value = value.to_string();
    } else {
        creds.push(Credential {
            scheme_name: scheme_name.to_string(),
            value: value.to_string(),
        });
    }

    save_store(&store)
}

pub fn get_credentials(api_name: &str) -> Result<Vec<Credential>, ApigenError> {
    let store = load_store()?;
    Ok(store.get(api_name).cloned().unwrap_or_default())
}
