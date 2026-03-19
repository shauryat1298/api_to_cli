use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecuritySchemeInfo {
    pub name: String,
    pub scheme_type: SecuritySchemeType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SecuritySchemeType {
    ApiKey {
        field_name: String,
        location: ApiKeyLocation,
    },
    Http {
        scheme: String,
    },
    Bearer,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ApiKeyLocation {
    Header,
    Query,
    Cookie,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Credential {
    pub scheme_name: String,
    pub value: String,
}
