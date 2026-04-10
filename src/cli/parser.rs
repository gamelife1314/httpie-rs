use anyhow::{anyhow, Result};
use std::collections::HashMap;

/// Parse key=value pairs from command line arguments
pub fn parse_key_value_pairs(items: &[String]) -> Result<HashMap<String, String>> {
    let mut map = HashMap::new();
    for item in items {
        let parts: Vec<&str> = item.splitn(2, '=').collect();
        if parts.len() == 2 {
            map.insert(parts[0].to_string(), parts[1].to_string());
        } else {
            return Err(anyhow!("Invalid key=value pair: {}", item));
        }
    }
    Ok(map)
}

/// Parse JSON data items with support for := syntax for raw JSON values
pub fn parse_json_items(items: &[String]) -> Result<serde_json::Map<String, serde_json::Value>> {
    let mut map = serde_json::Map::new();
    for item in items {
        // Check for := syntax (raw JSON value)
        if let Some((key, value)) = item.split_once(":=") {
            let json_value: serde_json::Value = serde_json::from_str(value)
                .unwrap_or_else(|_| serde_json::Value::String(value.to_string()));
            map.insert(key.to_string(), json_value);
        } else if let Some((key, value)) = item.split_once('=') {
            map.insert(key.to_string(), serde_json::Value::String(value.to_string()));
        } else {
            return Err(anyhow!("Invalid JSON item: {}", item));
        }
    }
    Ok(map)
}

/// Parse header string (Key: Value or Key=Value)
pub fn parse_headers(headers: &[String]) -> Result<HashMap<String, String>> {
    let mut map = HashMap::new();
    for header in headers {
        // Try colon first (standard HTTP header format)
        if let Some((key, value)) = header.split_once(':') {
            map.insert(key.trim().to_string(), value.trim().to_string());
        }
        // Try equals sign
        else if let Some((key, value)) = header.split_once('=') {
            map.insert(key.trim().to_string(), value.trim().to_string());
        } else {
            return Err(anyhow!("Invalid header format: {}", header));
        }
    }
    Ok(map)
}

/// Parse authentication string (user[:pass])
pub fn parse_auth(auth: &str) -> Result<(String, Option<String>)> {
    let parts: Vec<&str> = auth.splitn(2, ':').collect();
    match parts.len() {
        1 => Ok((parts[0].to_string(), None)),
        2 => Ok((parts[0].to_string(), Some(parts[1].to_string()))),
        _ => Err(anyhow!("Invalid auth format: {}", auth)),
    }
}

/// Parse file data items (name@path or name:=@path for JSON file)
pub fn parse_file_items(items: &[String]) -> Result<Vec<(String, String, bool)>> {
    let mut files = Vec::new();
    for item in items {
        // Check for :=@ syntax (JSON file content)
        if let Some((name, path)) = item.split_once(":=@") {
            files.push((name.to_string(), path.to_string(), true));
        }
        // Check for @ syntax (regular file upload)
        else if let Some((name, path)) = item.split_once('@') {
            files.push((name.to_string(), path.to_string(), false));
        } else {
            return Err(anyhow!("Invalid file item: {}", item));
        }
    }
    Ok(files)
}

/// Parse URL and add query parameters
pub fn build_url_with_params(url: &str, params: &[String]) -> Result<String> {
    let mut url = url::Url::parse(url)
        .map_err(|e| anyhow!("Invalid URL '{}': {}", url, e))?;

    if !params.is_empty() {
        let mut query_pairs = url.query_pairs_mut();
        for param in params {
            if let Some((key, value)) = param.split_once('=') {
                query_pairs.append_pair(key, value);
            } else {
                return Err(anyhow!("Invalid query parameter: {}", param));
            }
        }
    }

    Ok(url.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_key_value_pairs() {
        let items = vec!["name=value".to_string(), "key=val".to_string()];
        let result = parse_key_value_pairs(&items).unwrap();
        assert_eq!(result.get("name"), Some(&"value".to_string()));
        assert_eq!(result.get("key"), Some(&"val".to_string()));
    }

    #[test]
    fn test_parse_json_items() {
        let items = vec!["name=value".to_string(), "count:=42".to_string()];
        let result = parse_json_items(&items).unwrap();
        assert_eq!(result.get("name"), Some(&serde_json::json!("value")));
        assert_eq!(result.get("count"), Some(&serde_json::json!(42)));
    }

    #[test]
    fn test_parse_headers() {
        let headers = vec!["Content-Type: application/json".to_string()];
        let result = parse_headers(&headers).unwrap();
        assert_eq!(
            result.get("Content-Type"),
            Some(&"application/json".to_string())
        );
    }

    #[test]
    fn test_parse_auth() {
        let (user, pass) = parse_auth("user:pass").unwrap();
        assert_eq!(user, "user");
        assert_eq!(pass, Some("pass".to_string()));

        let (user, pass) = parse_auth("user").unwrap();
        assert_eq!(user, "user");
        assert_eq!(pass, None);
    }
}