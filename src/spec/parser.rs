use crate::error::ApigenError;
use openapiv3::OpenAPI;

pub fn parse_openapi(content: &str) -> Result<OpenAPI, ApigenError> {
    // Try JSON first, then YAML
    serde_json::from_str::<OpenAPI>(content)
        .or_else(|_| serde_yaml::from_str::<OpenAPI>(content).map_err(|e| {
            ApigenError::ParseError(format!("failed to parse as JSON or YAML: {}", e))
        }))
        .map_err(|e| ApigenError::ParseError(e.to_string()))
}
