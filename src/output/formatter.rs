use reqwest::Response;
use serde_json::json;
use std::collections::HashMap;

pub async fn format_response(response: Response, raw: bool) -> String {
    let status = response.status().as_u16();
    let headers: HashMap<String, String> = response
        .headers()
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
        .collect();

    let body_text = response.text().await.unwrap_or_default();

    if raw {
        return body_text;
    }

    // Try to parse body as JSON for nicer output
    let body_value = serde_json::from_str::<serde_json::Value>(&body_text)
        .unwrap_or_else(|_| json!(body_text));

    let envelope = json!({
        "status": status,
        "headers": headers,
        "body": body_value,
    });

    serde_json::to_string_pretty(&envelope).unwrap_or(body_text)
}
