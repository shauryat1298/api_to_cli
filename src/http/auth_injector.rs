use crate::cli::dispatcher::ResolvedRequest;
use crate::model::auth::{Credential, SecuritySchemeInfo, SecuritySchemeType};

pub fn inject_auth(
    request: &mut ResolvedRequest,
    schemes: &[SecuritySchemeInfo],
    credentials: &[Credential],
) {
    for cred in credentials {
        if let Some(scheme) = schemes.iter().find(|s| s.name == cred.scheme_name) {
            match &scheme.scheme_type {
                SecuritySchemeType::ApiKey { field_name, location } => {
                    match location {
                        crate::model::auth::ApiKeyLocation::Header => {
                            request.header_params.insert(field_name.clone(), cred.value.clone());
                        }
                        crate::model::auth::ApiKeyLocation::Query => {
                            request.query_params.insert(field_name.clone(), cred.value.clone());
                        }
                        crate::model::auth::ApiKeyLocation::Cookie => {
                            // Not implemented yet
                        }
                    }
                }
                SecuritySchemeType::Http { scheme } => {
                    let header_value = if scheme.to_lowercase() == "basic" {
                        format!("Basic {}", cred.value)
                    } else {
                        cred.value.clone()
                    };
                    request.header_params.insert("Authorization".to_string(), header_value);
                }
                SecuritySchemeType::Bearer => {
                    request.header_params.insert(
                        "Authorization".to_string(),
                        format!("Bearer {}", cred.value),
                    );
                }
            }
        }
    }
}
