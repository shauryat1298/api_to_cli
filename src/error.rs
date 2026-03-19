use thiserror::Error;

#[derive(Error, Debug)]
pub enum ApigenError {
    #[error("spec not found: {0}")]
    SpecNotFound(String),

    #[error("parse error: {0}")]
    ParseError(String),

    #[error("invalid spec: {0}")]
    InvalidSpec(String),

    #[error("store error: {0}")]
    StoreError(String),

    #[error("http error: {0}")]
    HttpError(String),

    #[error("auth error: {0}")]
    AuthError(String),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("reqwest error: {0}")]
    Reqwest(#[from] reqwest::Error),
}
