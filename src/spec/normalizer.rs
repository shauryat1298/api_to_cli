use crate::error::ApigenError;
use crate::model::api::*;
use crate::model::auth::*;
use crate::model::param::*;
use openapiv3::{self as oa, ReferenceOr, SecurityScheme as OASecurityScheme};
use std::collections::BTreeMap;

pub fn normalize(api: &oa::OpenAPI, name: &str) -> Result<ApiSpec, ApigenError> {
    let base_url = extract_base_url(api);
    let security_schemes = extract_security_schemes(api);
    let resources = extract_resources(api)?;

    Ok(ApiSpec {
        name: name.to_string(),
        title: api.info.title.clone(),
        version: api.info.version.clone(),
        base_url,
        resources,
        security_schemes,
    })
}

fn extract_base_url(api: &oa::OpenAPI) -> String {
    let url = api
        .servers
        .first()
        .map(|s| s.url.clone())
        .unwrap_or_else(|| "http://localhost".to_string());

    // If URL is relative (starts with /), it's not usable standalone.
    // Try to construct a reasonable default.
    if url.starts_with('/') {
        format!("http://localhost{}", url)
    } else {
        url
    }
}

fn extract_security_schemes(api: &oa::OpenAPI) -> Vec<SecuritySchemeInfo> {
    let mut schemes = Vec::new();
    if let Some(components) = &api.components {
        for (name, scheme_ref) in &components.security_schemes {
            if let ReferenceOr::Item(scheme) = scheme_ref {
                if let Some(info) = convert_security_scheme(name, scheme) {
                    schemes.push(info);
                }
            }
        }
    }
    schemes
}

fn convert_security_scheme(name: &str, scheme: &OASecurityScheme) -> Option<SecuritySchemeInfo> {
    let scheme_type = match scheme {
        OASecurityScheme::APIKey { location, name: field_name, .. } => {
            let loc = match location {
                oa::APIKeyLocation::Header => ApiKeyLocation::Header,
                oa::APIKeyLocation::Query => ApiKeyLocation::Query,
                oa::APIKeyLocation::Cookie => ApiKeyLocation::Cookie,
            };
            SecuritySchemeType::ApiKey {
                field_name: field_name.clone(),
                location: loc,
            }
        }
        OASecurityScheme::HTTP { scheme, .. } => {
            if scheme.to_lowercase() == "bearer" {
                SecuritySchemeType::Bearer
            } else {
                SecuritySchemeType::Http {
                    scheme: scheme.clone(),
                }
            }
        }
        _ => return None,
    };

    Some(SecuritySchemeInfo {
        name: name.to_string(),
        scheme_type,
    })
}

fn extract_resources(api: &oa::OpenAPI) -> Result<Vec<Resource>, ApigenError> {
    let mut tag_endpoints: BTreeMap<String, Vec<Endpoint>> = BTreeMap::new();

    for (path, path_item_ref) in api.paths.iter() {
        let path_item = match path_item_ref {
            ReferenceOr::Item(item) => item,
            ReferenceOr::Reference { .. } => continue,
        };

        let ops = [
            ("get", &path_item.get, HttpMethod::Get),
            ("post", &path_item.post, HttpMethod::Post),
            ("put", &path_item.put, HttpMethod::Put),
            ("patch", &path_item.patch, HttpMethod::Patch),
            ("delete", &path_item.delete, HttpMethod::Delete),
            ("head", &path_item.head, HttpMethod::Head),
            ("options", &path_item.options, HttpMethod::Options),
        ];

        // Collect path-level parameters
        let path_level_params: Vec<Parameter> = path_item
            .parameters
            .iter()
            .filter_map(|p| resolve_parameter(p, api))
            .collect();

        for (_method_str, op_opt, method) in ops {
            if let Some(op) = op_opt {
                let tag = op
                    .tags
                    .first()
                    .cloned()
                    .unwrap_or_else(|| tag_from_path(path));

                let tag_key = to_kebab_case(&tag);

                let endpoint = build_endpoint(op, method, path, &path_level_params, api);
                tag_endpoints.entry(tag_key).or_default().push(endpoint);
            }
        }
    }

    Ok(tag_endpoints
        .into_iter()
        .map(|(name, endpoints)| Resource {
            name,
            description: None,
            endpoints,
        })
        .collect())
}

fn build_endpoint(
    op: &oa::Operation,
    method: HttpMethod,
    path: &str,
    path_level_params: &[Parameter],
    api: &oa::OpenAPI,
) -> Endpoint {
    let name = op
        .operation_id
        .as_ref()
        .map(|id| to_kebab_case(id))
        .unwrap_or_else(|| {
            let method_str = format!("{}", method).to_lowercase();
            let path_part = path.replace('/', "-").trim_matches('-').to_string();
            format!("{}-{}", method_str, path_part)
        });

    let mut parameters: Vec<Parameter> = path_level_params.to_vec();
    for p in &op.parameters {
        if let Some(param) = resolve_parameter(p, api) {
            // Override path-level param if same name
            if let Some(existing) = parameters.iter_mut().find(|ep| ep.name == param.name) {
                *existing = param;
            } else {
                parameters.push(param);
            }
        }
    }

    let request_body = op.request_body.as_ref().and_then(|rb| {
        match rb {
            ReferenceOr::Item(body) => {
                let content_type = body
                    .content
                    .keys()
                    .next()
                    .cloned()
                    .unwrap_or_else(|| "application/json".to_string());
                Some(RequestBodySpec {
                    required: body.required,
                    content_type,
                    description: body.description.clone(),
                })
            }
            _ => None,
        }
    });

    let security: Vec<String> = op
        .security
        .as_ref()
        .map(|reqs| {
            reqs.iter()
                .flat_map(|r| r.keys().cloned())
                .collect()
        })
        .unwrap_or_default();

    Endpoint {
        name,
        operation_id: op.operation_id.clone(),
        summary: op.summary.clone(),
        description: op.description.clone(),
        method,
        path: path.to_string(),
        parameters,
        request_body,
        security,
    }
}

fn resolve_parameter(param_ref: &ReferenceOr<oa::Parameter>, api: &oa::OpenAPI) -> Option<Parameter> {
    let param = match param_ref {
        ReferenceOr::Item(p) => p,
        ReferenceOr::Reference { reference } => {
            // Try to resolve from components
            let name = reference.strip_prefix("#/components/parameters/")?;
            if let Some(components) = &api.components {
                match components.parameters.get(name)? {
                    ReferenceOr::Item(p) => p,
                    _ => return None,
                }
            } else {
                return None;
            }
        }
    };

    let param_data = match param {
        oa::Parameter::Query { parameter_data, .. } => (parameter_data, ParamLocation::Query),
        oa::Parameter::Header { parameter_data, .. } => (parameter_data, ParamLocation::Header),
        oa::Parameter::Path { parameter_data, .. } => (parameter_data, ParamLocation::Path),
        oa::Parameter::Cookie { parameter_data, .. } => (parameter_data, ParamLocation::Cookie),
    };

    let (data, location) = param_data;
    let param_type = extract_param_type(&data.format);

    Some(Parameter {
        name: data.name.clone(),
        cli_name: to_kebab_case(&data.name),
        description: data.description.clone(),
        required: data.required,
        location,
        param_type,
    })
}

fn extract_param_type(format: &oa::ParameterSchemaOrContent) -> ParamType {
    match format {
        oa::ParameterSchemaOrContent::Schema(schema_ref) => {
            if let ReferenceOr::Item(schema) = schema_ref {
                match &schema.schema_kind {
                    oa::SchemaKind::Type(oa::Type::Integer(_)) => ParamType::Integer,
                    oa::SchemaKind::Type(oa::Type::Number(_)) => ParamType::Number,
                    oa::SchemaKind::Type(oa::Type::Boolean(_)) => ParamType::Boolean,
                    oa::SchemaKind::Type(oa::Type::Array(_)) => ParamType::Array,
                    _ => ParamType::String,
                }
            } else {
                ParamType::String
            }
        }
        _ => ParamType::String,
    }
}

fn tag_from_path(path: &str) -> String {
    path.split('/')
        .find(|s| !s.is_empty() && !s.starts_with('{'))
        .unwrap_or("default")
        .to_string()
}

fn to_kebab_case(s: &str) -> String {
    let mut result = String::new();
    for (i, c) in s.chars().enumerate() {
        if c == '_' || c == ' ' {
            result.push('-');
        } else if c.is_uppercase() {
            if i > 0 {
                let prev = s.chars().nth(i - 1).unwrap_or('_');
                if prev.is_lowercase() || prev.is_ascii_digit() {
                    result.push('-');
                }
            }
            result.push(c.to_lowercase().next().unwrap());
        } else {
            result.push(c);
        }
    }
    result
}
