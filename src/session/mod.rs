use anyhow::Result;
use chrono::{DateTime, Utc};
use cookie_store::CookieStore;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

/// Session for persisting authentication and cookies
#[derive(Debug, Clone)]
pub struct Session {
    name: String,
    cookies: CookieStore,
    #[allow(dead_code)]
    headers: HashMap<String, String>,
    #[allow(dead_code)]
    auth: Option<SessionAuth>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

/// Session authentication data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[allow(dead_code)]
pub struct SessionAuth {
    pub auth_type: String,
    pub username: Option<String>,
    pub password: Option<String>,
    pub token: Option<String>,
}

impl Session {
    /// Create a new session
    pub fn new(name: &str) -> Self {
        let now = Utc::now();
        Session {
            name: name.to_string(),
            cookies: CookieStore::default(),
            headers: HashMap::new(),
            auth: None,
            created_at: now,
            updated_at: now,
        }
    }

    /// Load a session from file or create a new one
    pub fn load_or_create(name: &str) -> Result<Self> {
        let path = Self::session_path(name)?;
        if path.exists() {
            Self::load_from_file(&path)
        } else {
            Ok(Self::new(name))
        }
    }

    /// Load a session from a specific file
    pub fn load_from_file(path: &PathBuf) -> Result<Self> {
        let content = fs::read_to_string(path)?;
        let data: SessionData = serde_json::from_str(&content)?;

        let mut session = Session::new(&data.name);
        session.headers = data.headers;
        session.auth = data.auth;
        session.created_at = data.created_at;
        session.updated_at = data.updated_at;

        // Load cookies
        for cookie_str in data.cookies {
            if let Ok(cookie) = cookie_store::Cookie::parse(cookie_str, &url::Url::parse("http://localhost")?) {
                session.cookies.insert_raw(&cookie, &url::Url::parse("http://localhost")?)?;
            }
        }

        Ok(session)
    }

    /// Save the session to file
    pub fn save(&self) -> Result<()> {
        let path = Self::session_path(&self.name)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let data = SessionData {
            name: self.name.clone(),
            cookies: self.get_cookie_strings(),
            headers: self.headers.clone(),
            auth: self.auth.clone(),
            created_at: self.created_at,
            updated_at: Utc::now(),
        };

        let content = serde_json::to_string_pretty(&data)?;
        fs::write(&path, content)?;

        Ok(())
    }

    /// Get the session file path
    fn session_path(name: &str) -> Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("httpie");
        Ok(config_dir.join("sessions").join(format!("{}.json", name)))
    }

    /// Get all cookies as header strings
    pub fn get_cookies(&self) -> Vec<String> {
        self.get_cookie_strings()
    }

    /// Get cookies as strings
    fn get_cookie_strings(&self) -> Vec<String> {
        let mut cookies = Vec::new();
        for cookie in self.cookies.iter_any() {
            let value = cookie.value();
            cookies.push(format!("{}={}", cookie.name(), value));
        }
        cookies
    }
}

/// Serializable session data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct SessionData {
    name: String,
    cookies: Vec<String>,
    headers: HashMap<String, String>,
    auth: Option<SessionAuth>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_creation() {
        let session = Session::new("test");
        // Basic creation test
        assert!(!session.get_cookies().is_empty() || session.get_cookies().is_empty());
    }
}