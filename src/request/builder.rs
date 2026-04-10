use crate::auth::Auth;
use crate::cli::{Cli, Method};
use crate::request::body::{FileField, RequestBody};
use crate::session::Session;
use anyhow::Result;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use reqwest::{Client, ClientBuilder};
use std::time::Duration;

/// HTTP request builder wrapper
pub struct HttpieRequestBuilder {
    client: Client,
    method: Method,
    url: String,
    headers: HeaderMap,
    body: RequestBody,
    auth: Option<Auth>,
    session: Option<Session>,
    proxy: Option<String>,
    timeout: Duration,
    follow_redirects: bool,
    max_redirects: usize,
    verify_ssl: bool,
}

impl HttpieRequestBuilder {
    /// Create a new request builder from CLI arguments
    pub fn from_cli(cli: &Cli) -> Result<Self> {
        let method = cli.get_effective_method();
        let url = crate::cli::parser::build_url_with_params(&cli.url, &cli.query_params)?;

        // Parse headers
        let mut headers = HeaderMap::new();
        for (key, value) in crate::cli::parser::parse_headers(&cli.headers)? {
            headers.insert(
                HeaderName::try_from(key)?,
                HeaderValue::from_str(&value)?,
            );
        }

        // Parse body
        let body = Self::parse_body(cli)?;

        // Parse auth
        let auth = Self::parse_auth(cli)?;

        // Load session if specified
        let session = if let Some(ref session_name) = cli.session {
            Some(Session::load_or_create(session_name)?)
        } else if let Some(ref session_file) = cli.session_read_only {
            Some(Session::load_from_file(session_file)?)
        } else {
            None
        };

        Ok(HttpieRequestBuilder {
            client: Client::new(),
            method,
            url,
            headers,
            body,
            auth,
            session,
            proxy: cli.proxy.clone(),
            timeout: Duration::from_secs(cli.timeout),
            follow_redirects: cli.follow_redirects,
            max_redirects: cli.max_redirects,
            verify_ssl: cli.verify_ssl && !cli.insecure,
        })
    }

    /// Parse request body from CLI arguments
    fn parse_body(cli: &Cli) -> Result<RequestBody> {
        // Raw data takes precedence
        if let Some(ref raw) = cli.raw_data {
            return Ok(RequestBody::raw(raw.clone()));
        }

        // File uploads (multipart)
        if !cli.file_data.is_empty() {
            let files: Vec<FileField> = crate::cli::parser::parse_file_items(&cli.file_data)?
                .into_iter()
                .map(|(name, path, is_json)| FileField {
                    name,
                    path,
                    content_type: None,
                    is_json,
                })
                .collect();

            let fields = crate::cli::parser::parse_key_value_pairs(&cli.json_data)?;
            return Ok(RequestBody::multipart(fields, files));
        }

        // Form data
        if !cli.form_data.is_empty() {
            let fields = crate::cli::parser::parse_key_value_pairs(&cli.form_data)?;
            return Ok(RequestBody::form(fields));
        }

        // JSON data (default for POST/PUT/PATCH)
        if !cli.json_data.is_empty() {
            let map = crate::cli::parser::parse_json_items(&cli.json_data)?;
            return Ok(RequestBody::json(map));
        }

        Ok(RequestBody::empty())
    }

    /// Parse authentication from CLI arguments
    fn parse_auth(cli: &Cli) -> Result<Option<Auth>> {
        if let Some(ref token) = cli.bearer_token {
            return Ok(Some(Auth::bearer(token.clone())));
        }

        if let Some(ref auth_str) = cli.auth {
            let (user, pass) = crate::cli::parser::parse_auth(auth_str)?;
            return Ok(Some(Auth::basic(user, pass)));
        }

        Ok(None)
    }

    /// Build the HTTP client
    pub fn build_client(&mut self) -> Result<()> {
        let mut builder = ClientBuilder::new()
            .timeout(self.timeout)
            .redirect(if self.follow_redirects {
                reqwest::redirect::Policy::limited(self.max_redirects)
            } else {
                reqwest::redirect::Policy::none()
            });

        // SSL verification
        if !self.verify_ssl {
            builder = builder.danger_accept_invalid_certs(true);
        }

        // Proxy
        if let Some(ref proxy_url) = self.proxy {
            let proxy = if proxy_url.starts_with("socks5://") {
                reqwest::Proxy::all(proxy_url)?
            } else {
                reqwest::Proxy::all(proxy_url)?
            };
            builder = builder.proxy(proxy);
        }

        self.client = builder.build()?;
        Ok(())
    }

    /// Build the request (returns reqwest::RequestBuilder)
    pub async fn build(&self) -> Result<reqwest::RequestBuilder> {
        let mut request = match self.method {
            Method::Get => self.client.get(&self.url),
            Method::Post => self.client.post(&self.url),
            Method::Put => self.client.put(&self.url),
            Method::Delete => self.client.delete(&self.url),
            Method::Patch => self.client.patch(&self.url),
            Method::Head => self.client.head(&self.url),
            Method::Options => self.client.request(reqwest::Method::OPTIONS, &self.url),
            Method::Connect => self.client.request(reqwest::Method::CONNECT, &self.url),
            Method::Trace => self.client.request(reqwest::Method::TRACE, &self.url),
        };

        // Add headers
        request = request.headers(self.headers.clone());

        // Add content-type header if body has one
        if let Some(content_type) = self.body.content_type() {
            if !self.headers.contains_key("content-type") {
                request = request.header("Content-Type", content_type);
            }
        }

        // Add authentication
        if let Some(ref auth) = self.auth {
            request = auth.apply(request);
        }

        // Add session cookies
        if let Some(ref session) = self.session {
            for cookie in session.get_cookies() {
                request = request.header("Cookie", cookie);
            }
        }

        // Add body
        if let RequestBody::Multipart { .. } = &self.body {
            let form = self.body.clone().into_multipart_form()?.unwrap();
            request = request.multipart(form);
        } else if let Some(body) = self.body.clone().into_reqwest_body().await? {
            request = request.body(body);
        }

        Ok(request)
    }

    /// Get the session
    pub fn session(&self) -> Option<&Session> {
        self.session.as_ref()
    }
}