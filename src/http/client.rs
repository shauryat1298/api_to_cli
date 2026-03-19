use crate::cli::dispatcher::ResolvedRequest;
use crate::error::ApigenError;
use crate::model::api::HttpMethod;
use reqwest::{Client, Response};

pub async fn execute(request: &ResolvedRequest) -> Result<Response, ApigenError> {
    let client = Client::new();

    // Build URL: substitute path params
    let mut path = request.endpoint.path.clone();
    for (name, value) in &request.path_params {
        path = path.replace(&format!("{{{}}}", name), value);
    }

    let base = request.base_url.trim_end_matches('/');
    let url = format!("{}{}", base, path);

    let mut req_builder = match request.endpoint.method {
        HttpMethod::Get => client.get(&url),
        HttpMethod::Post => client.post(&url),
        HttpMethod::Put => client.put(&url),
        HttpMethod::Patch => client.patch(&url),
        HttpMethod::Delete => client.delete(&url),
        HttpMethod::Head => client.head(&url),
        HttpMethod::Options => client.request(reqwest::Method::OPTIONS, &url),
    };

    // Add query params
    for (name, value) in &request.query_params {
        req_builder = req_builder.query(&[(name.as_str(), value.as_str())]);
    }

    // Add header params
    for (name, value) in &request.header_params {
        req_builder = req_builder.header(name.as_str(), value.as_str());
    }

    // Add body
    if let Some(body) = &request.body {
        req_builder = req_builder
            .header("Content-Type", "application/json")
            .body(body.clone());
    }

    let response = req_builder.send().await?;
    Ok(response)
}
