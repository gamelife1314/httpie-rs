use crate::response::Highlighter;
use colored::Colorize;
use reqwest::header::HeaderMap;
use reqwest::{Request, Response, StatusCode, Version};

/// Response printer
pub struct ResponsePrinter {
    highlighter: Highlighter,
    print_headers: bool,
    print_body: bool,
}

impl ResponsePrinter {
    /// Create a new response printer
    pub fn new(print_headers: bool, print_body: bool, color: bool) -> Self {
        ResponsePrinter {
            highlighter: Highlighter::new(color),
            print_headers,
            print_body,
        }
    }

    /// Print the full response
    pub async fn print_response(&self, response: Response) -> anyhow::Result<()> {
        if self.print_headers {
            self.print_status_line(&response);
            self.print_headers_map(response.headers());
            println!();
        }

        if self.print_body {
            self.print_body(response).await?;
        }

        Ok(())
    }

    /// Print the request
    pub fn print_request(&self, request: &Request) {
        println!(
            "{} {} {:?}",
            ">>>".bright_blue(),
            request.method().to_string().green(),
            request.url().to_string().cyan()
        );

        if !request.headers().is_empty() {
            println!("{}", "Headers:".bright_black());
            for (name, value) in request.headers() {
                println!(
                    "  {}: {}",
                    name.to_string().yellow(),
                    value.to_str().unwrap_or("<binary>").white()
                );
            }
        }
        println!();
    }

    /// Print the status line
    fn print_status_line(&self, response: &Response) {
        let status = response.status();
        let status_text = self.format_status(status);

        let version = match response.version() {
            Version::HTTP_09 => "HTTP/0.9",
            Version::HTTP_10 => "HTTP/1.0",
            Version::HTTP_11 => "HTTP/1.1",
            Version::HTTP_2 => "HTTP/2",
            Version::HTTP_3 => "HTTP/3",
            _ => "HTTP/1.1",
        };

        println!("{} {} {}", version.bright_black(), status_text, status.canonical_reason().unwrap_or(""));
    }

    /// Format status code with color
    fn format_status(&self, status: StatusCode) -> String {
        let code = status.as_u16();
        if code >= 200 && code < 300 {
            format!("{}", code).green().to_string()
        } else if code >= 300 && code < 400 {
            format!("{}", code).yellow().to_string()
        } else if code >= 400 && code < 500 {
            format!("{}", code).red().to_string()
        } else if code >= 500 {
            format!("{}", code).bright_red().to_string()
        } else {
            format!("{}", code).white().to_string()
        }
    }

    /// Print headers
    fn print_headers_map(&self, headers: &HeaderMap) {
        for (name, value) in headers {
            println!(
                "{}: {}",
                name.to_string().yellow(),
                value.to_str().unwrap_or("<binary>").white()
            );
        }
    }

    /// Print response body
    async fn print_body(&self, response: Response) -> anyhow::Result<()> {
        let content_type = response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string());

        let body = response.text().await?;

        if body.is_empty() {
            return Ok(());
        }

        let highlighted = self.highlighter.highlight(
            &body,
            content_type.as_deref(),
        );

        println!("{}", highlighted);

        Ok(())
    }
}

/// Print a separator line
pub fn print_separator() {
    println!("{}", "─".repeat(80).bright_black());
}