use clap::{ArgGroup, Parser, ValueEnum};
use std::path::PathBuf;

/// HTTPie - A user-friendly HTTP client written in Rust
#[derive(Parser, Debug, Clone)]
#[command(name = "httpie", author, version, about, long_about = None)]
#[command(group(
    ArgGroup::new("request_items")
        .args(&["json_data", "form_data", "raw_data", "file_data"])
))]
pub struct Cli {
    /// The URL to request
    #[arg(value_name = "URL", index = 1)]
    pub url: String,

    /// HTTP method to use (GET, POST, PUT, DELETE, PATCH, HEAD, OPTIONS)
    /// If not specified, defaults to GET for empty requests, POST for requests with data
    #[arg(value_name = "METHOD", index = 2, value_enum)]
    pub method: Option<Method>,

    /// JSON data key=value pairs (default for POST/PUT/PATCH)
    /// Example: name=value or name:=json_value
    #[arg(value_name = "JSON_DATA", short = 'j', long = "json")]
    pub json_data: Vec<String>,

    /// Form data key=value pairs
    /// Example: name=value
    #[arg(value_name = "FORM_DATA", short = 'f', long = "form")]
    pub form_data: Vec<String>,

    /// Raw request body data
    #[arg(value_name = "RAW_DATA", short = 'r', long = "raw")]
    pub raw_data: Option<String>,

    /// File to upload (multipart/form-data)
    /// Example: file@/path/to/file
    #[arg(value_name = "FILE_DATA", long = "file")]
    pub file_data: Vec<String>,

    /// Add request header (can be used multiple times)
    /// Example: -H "Content-Type: application/json"
    #[arg(short = 'H', long = "header", value_name = "HEADER")]
    pub headers: Vec<String>,

    /// Query parameter (can be used multiple times)
    /// Example: -q "key=value"
    #[arg(short = 'q', long = "query", value_name = "PARAM")]
    pub query_params: Vec<String>,

    /// Username for Basic authentication
    #[arg(short = 'a', long = "auth", value_name = "USER[:PASS]")]
    pub auth: Option<String>,

    /// Token for Bearer authentication
    #[arg(short = 'b', long = "bearer", value_name = "TOKEN")]
    pub bearer_token: Option<String>,

    /// Use session for authentication persistence
    #[arg(long = "session", value_name = "SESSION_NAME")]
    pub session: Option<String>,

    /// Read session from file
    #[arg(long = "session-read-only", value_name = "SESSION_FILE")]
    pub session_read_only: Option<PathBuf>,

    /// Proxy URL (HTTP or SOCKS5)
    /// Example: --proxy http://localhost:8080
    #[arg(long = "proxy", value_name = "URL")]
    pub proxy: Option<String>,

    /// Follow redirects (default: true)
    #[arg(long = "follow", default_value = "true")]
    pub follow_redirects: bool,

    /// Maximum number of redirects to follow
    #[arg(long = "max-redirects", default_value = "30")]
    pub max_redirects: usize,

    /// Request timeout in seconds
    #[arg(short = 't', long = "timeout", default_value = "30")]
    pub timeout: u64,

    /// Download mode - save response body to file
    #[arg(short = 'd', long = "download")]
    pub download: bool,

    /// Output file path for download mode
    #[arg(short = 'o', long = "output", value_name = "FILE")]
    pub output: Option<PathBuf>,

    /// Continue interrupted download
    #[arg(short = 'c', long = "continue")]
    pub continue_download: bool,

    /// Print request headers
    #[arg(long = "print-request", short = 'p')]
    pub print_request: bool,

    /// Print response headers
    #[arg(long = "print-response", short = 'P')]
    pub print_response: bool,

    /// Print both request and response (default)
    #[arg(long = "print-all", short = 'A')]
    pub print_all: bool,

    /// Verbose output
    #[arg(short = 'v', long = "verbose")]
    pub verbose: bool,

    /// Quiet mode - only print response body
    #[arg(short = 's', long = "silent")]
    pub silent: bool,

    /// Output format
    #[arg(long = "output-format", value_enum, default_value = "auto")]
    pub output_format: OutputFormat,

    /// Verify SSL certificate (default: true)
    #[arg(long = "verify", default_value = "true")]
    pub verify_ssl: bool,

    /// Disable colors in output
    #[arg(long = "no-color")]
    pub no_color: bool,

    /// Show progress bar for downloads
    #[arg(long = "progress")]
    pub show_progress: bool,

    /// Allow insecure SSL connections
    #[arg(long = "insecure")]
    pub insecure: bool,
}

/// HTTP methods
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Method {
    Get,
    Post,
    Put,
    Delete,
    Patch,
    Head,
    Options,
    Connect,
    Trace,
}

impl std::fmt::Display for Method {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Method::Get => write!(f, "GET"),
            Method::Post => write!(f, "POST"),
            Method::Put => write!(f, "PUT"),
            Method::Delete => write!(f, "DELETE"),
            Method::Patch => write!(f, "PATCH"),
            Method::Head => write!(f, "HEAD"),
            Method::Options => write!(f, "OPTIONS"),
            Method::Connect => write!(f, "CONNECT"),
            Method::Trace => write!(f, "TRACE"),
        }
    }
}

/// Output format options
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum OutputFormat {
    /// Auto-detect based on content type
    Auto,
    /// JSON format with syntax highlighting
    Json,
    /// HTML/XML format with syntax highlighting
    Html,
    /// Plain text (no highlighting)
    Text,
}

impl Cli {
    /// Determine if we should print request
    pub fn should_print_request(&self) -> bool {
        self.print_request || self.print_all || self.verbose
    }

    /// Determine if we should print response
    pub fn should_print_response(&self) -> bool {
        self.print_response || self.print_all || !self.silent
    }

    /// Get the effective method (default based on data presence)
    pub fn get_effective_method(&self) -> Method {
        if let Some(method) = self.method {
            return method;
        }

        // Default method based on data presence
        if !self.json_data.is_empty()
            || !self.form_data.is_empty()
            || self.raw_data.is_some()
            || !self.file_data.is_empty()
        {
            Method::Post
        } else {
            Method::Get
        }
    }
}