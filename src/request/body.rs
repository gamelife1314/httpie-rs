use anyhow::Result;
use reqwest::multipart::{Form, Part};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Request body types
#[derive(Debug, Clone)]
pub enum RequestBody {
    /// No body
    Empty,
    /// JSON body
    Json(serde_json::Value),
    /// Form URL-encoded body
    Form(HashMap<String, String>),
    /// Raw string body
    Raw(String),
    /// Multipart form data
    Multipart {
        fields: HashMap<String, String>,
        files: Vec<FileField>,
    },
}

/// File field for multipart uploads
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct FileField {
    pub name: String,
    pub path: String,
    pub content_type: Option<String>,
    pub is_json: bool,
}

impl RequestBody {
    /// Create an empty body
    pub fn empty() -> Self {
        RequestBody::Empty
    }

    /// Create a JSON body from a map
    pub fn json(map: serde_json::Map<String, serde_json::Value>) -> Self {
        RequestBody::Json(serde_json::Value::Object(map))
    }

    /// Create a form body
    pub fn form(fields: HashMap<String, String>) -> Self {
        RequestBody::Form(fields)
    }

    /// Create a raw body
    pub fn raw(content: String) -> Self {
        RequestBody::Raw(content)
    }

    /// Create a multipart body
    pub fn multipart(fields: HashMap<String, String>, files: Vec<FileField>) -> Self {
        RequestBody::Multipart { fields, files }
    }

    /// Get content type for this body
    pub fn content_type(&self) -> Option<&'static str> {
        match self {
            RequestBody::Empty => None,
            RequestBody::Json(_) => Some("application/json"),
            RequestBody::Form(_) => Some("application/x-www-form-urlencoded"),
            RequestBody::Raw(_) => Some("text/plain"),
            RequestBody::Multipart { .. } => None, // Will be set by reqwest
        }
    }

    /// Convert to reqwest body
    pub async fn into_reqwest_body(self) -> Result<Option<reqwest::Body>> {
        match self {
            RequestBody::Empty => Ok(None),
            RequestBody::Json(value) => {
                let body = serde_json::to_string(&value)?;
                Ok(Some(reqwest::Body::from(body)))
            }
            RequestBody::Form(fields) => {
                let body = serde_urlencoded::to_string(&fields)?;
                Ok(Some(reqwest::Body::from(body)))
            }
            RequestBody::Raw(content) => Ok(Some(reqwest::Body::from(content))),
            RequestBody::Multipart { .. } => {
                // Multipart is handled separately in the builder
                Ok(None)
            }
        }
    }

    /// Convert to multipart form
    pub fn into_multipart_form(self) -> Result<Option<Form>> {
        match self {
            RequestBody::Multipart { fields, files } => {
                let mut form = Form::new();

                // Add text fields
                for (name, value) in fields {
                    form = form.text(name, value);
                }

                // Add file fields
                for file in files {
                    let path = Path::new(&file.path);
                    let file_name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| "file".to_string());

                    let content = fs::read(&file.path)?;

                    let mut part = Part::bytes(content).file_name(file_name);

                    if let Some(ct) = file.content_type {
                        part = part.mime_str(&ct)?;
                    } else {
                        // Try to guess content type
                        let mime = mime_guess::from_path(path)
                            .first_or_octet_stream();
                        part = part.mime_str(mime.essence_str())?;
                    }

                    form = form.part(file.name, part);
                }

                Ok(Some(form))
            }
            _ => Ok(None),
        }
    }
}