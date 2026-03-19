use crate::error::ApigenError;
use std::path::Path;

pub fn load_spec_from_file(path: &str) -> Result<String, ApigenError> {
    let path = Path::new(path);
    if !path.exists() {
        return Err(ApigenError::SpecNotFound(format!(
            "file not found: {}",
            path.display()
        )));
    }
    std::fs::read_to_string(path).map_err(ApigenError::Io)
}
