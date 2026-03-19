use clap::ArgMatches;
use crate::error::ApigenError;
use crate::model::api::{ApiSpec, Endpoint};
use crate::model::param::ParamLocation;
use std::collections::HashMap;

pub struct ResolvedRequest {
    pub endpoint: Endpoint,
    pub base_url: String,
    pub path_params: HashMap<String, String>,
    pub query_params: HashMap<String, String>,
    pub header_params: HashMap<String, String>,
    pub body: Option<String>,
    pub raw_output: bool,
}

pub fn resolve(
    spec: &ApiSpec,
    resource_name: &str,
    endpoint_name: &str,
    matches: &ArgMatches,
) -> Result<ResolvedRequest, ApigenError> {
    let resource = spec
        .resources
        .iter()
        .find(|r| r.name == resource_name)
        .ok_or_else(|| ApigenError::InvalidSpec(format!("resource '{}' not found", resource_name)))?;

    let endpoint = resource
        .endpoints
        .iter()
        .find(|e| e.name == endpoint_name)
        .ok_or_else(|| ApigenError::InvalidSpec(format!("endpoint '{}' not found", endpoint_name)))?;

    let mut path_params = HashMap::new();
    let mut query_params = HashMap::new();
    let mut header_params = HashMap::new();

    for param in &endpoint.parameters {
        if let Some(value) = matches.get_one::<String>(&param.cli_name) {
            match param.location {
                ParamLocation::Path => { path_params.insert(param.name.clone(), value.clone()); }
                ParamLocation::Query => { query_params.insert(param.name.clone(), value.clone()); }
                ParamLocation::Header => { header_params.insert(param.name.clone(), value.clone()); }
                ParamLocation::Cookie => {} // cookies not yet supported
            }
        }
    }

    let body = if endpoint.request_body.is_some() {
        matches.get_one::<String>("body").cloned()
    } else {
        None
    };
    let raw_output = matches.get_flag("raw");

    Ok(ResolvedRequest {
        endpoint: endpoint.clone(),
        base_url: spec.base_url.clone(),
        path_params,
        query_params,
        header_params,
        body,
        raw_output,
    })
}
