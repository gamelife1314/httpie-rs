use reqwest::RequestBuilder;

/// Authentication types
#[derive(Debug, Clone)]
pub enum Auth {
    /// Basic authentication (username, password)
    Basic { username: String, password: Option<String> },
    /// Bearer token authentication
    Bearer { token: String },
}

impl Auth {
    /// Create basic authentication
    pub fn basic(username: String, password: Option<String>) -> Self {
        Auth::Basic { username, password }
    }

    /// Create bearer token authentication
    pub fn bearer(token: String) -> Self {
        Auth::Bearer { token }
    }

    /// Apply authentication to a request builder
    pub fn apply(&self, request: RequestBuilder) -> RequestBuilder {
        match self {
            Auth::Basic { username, password } => {
                request.basic_auth(username.clone(), password.clone())
            }
            Auth::Bearer { token } => request.bearer_auth(token),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_auth() {
        let auth = Auth::basic("user".to_string(), Some("pass".to_string()));
        match auth {
            Auth::Basic { username, password } => {
                assert_eq!(username, "user");
                assert_eq!(password, Some("pass".to_string()));
            }
            _ => panic!("Expected Basic auth"),
        }
    }

    #[test]
    fn test_bearer_auth() {
        let auth = Auth::bearer("token123".to_string());
        match auth {
            Auth::Bearer { token } => {
                assert_eq!(token, "token123");
            }
            _ => panic!("Expected Bearer auth"),
        }
    }
}