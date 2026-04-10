use anyhow::{anyhow, Result};
use indicatif::{ProgressBar, ProgressStyle};
use reqwest::Response;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use futures_util::StreamExt;

/// Download handler
pub struct Downloader {
    output_path: Option<PathBuf>,
    resume: bool,
    show_progress: bool,
}

impl Downloader {
    /// Create a new downloader
    pub fn new(output_path: Option<PathBuf>, resume: bool, show_progress: bool) -> Self {
        Downloader {
            output_path,
            resume,
            show_progress,
        }
    }

    /// Download response body to file
    pub async fn download(&self, response: Response) -> Result<PathBuf> {
        // Determine output path
        let path = self.determine_output_path(&response)?;

        // Get content length for progress bar
        let content_length = response.content_length();

        // Create progress bar
        let progress_bar = if self.show_progress {
            Some(self.create_progress_bar(content_length))
        } else {
            None
        };

        // Open file for writing
        let mut file = self.open_file(&path)?;

        // Download with progress
        let mut downloaded = 0u64;
        let mut stream = response.bytes_stream();

        while let Some(chunk) = stream.next().await {
            let chunk = chunk?;
            file.write_all(&chunk)?;
            downloaded += chunk.len() as u64;

            if let Some(ref pb) = progress_bar {
                pb.set_position(downloaded);
            }
        }

        // Finish progress bar
        if let Some(pb) = progress_bar {
            pb.finish_with_message(format!("Downloaded to {}", path.display()));
        }

        Ok(path)
    }

    /// Determine the output file path
    fn determine_output_path(&self, response: &Response) -> Result<PathBuf> {
        if let Some(ref path) = self.output_path {
            return Ok(path.clone());
        }

        // Try to get filename from Content-Disposition header
        if let Some(content_disposition) = response.headers().get("content-disposition") {
            if let Ok(cd_str) = content_disposition.to_str() {
                if let Some(filename) = Self::parse_content_disposition_filename(cd_str) {
                    return Ok(PathBuf::from(filename));
                }
            }
        }

        // Use filename from URL
        let url = response.url();
        if let Some(segment) = url.path_segments().and_then(|s| s.last()) {
            if !segment.is_empty() {
                return Ok(PathBuf::from(segment));
            }
        }

        // Default filename
        Ok(PathBuf::from("download"))
    }

    /// Parse filename from Content-Disposition header
    fn parse_content_disposition_filename(header: &str) -> Option<String> {
        for part in header.split(';') {
            let part = part.trim();
            if part.starts_with("filename=") {
                let filename = part.strip_prefix("filename=")?;
                // Remove quotes if present
                let filename = filename.trim_matches('"');
                return Some(filename.to_string());
            }
            if part.starts_with("filename*=") {
                // Handle RFC 5987 encoded filename
                let filename = part.strip_prefix("filename*=")?;
                if let Some(decoded) = Self::decode_rfc5987_filename(filename) {
                    return Some(decoded);
                }
            }
        }
        None
    }

    /// Decode RFC 5987 encoded filename
    fn decode_rfc5987_filename(encoded: &str) -> Option<String> {
        // Format: charset'language'value
        let parts: Vec<&str> = encoded.splitn(3, '\'').collect();
        if parts.len() == 3 {
            // We only support UTF-8
            if parts[0].to_lowercase() == "utf-8" {
                return Some(urlencoding_decode(parts[2]));
            }
        }
        None
    }

    /// Open file for writing (with optional resume support)
    fn open_file(&self, path: &PathBuf) -> Result<File> {
        if self.resume && path.exists() {
            OpenOptions::new()
                .append(true)
                .open(path)
                .map_err(|e| anyhow!("Failed to open file for appending: {}", e))
        } else {
            File::create(path).map_err(|e| anyhow!("Failed to create file: {}", e))
        }
    }

    /// Create a progress bar
    fn create_progress_bar(&self, length: Option<u64>) -> ProgressBar {
        let pb = match length {
            Some(len) => ProgressBar::new(len),
            None => ProgressBar::new_spinner(),
        };

        pb.set_style(
            ProgressStyle::default_bar()
                .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta})")
                .unwrap()
                .progress_chars("#>-"),
        );

        pb
    }
}

/// Simple URL decoding (for RFC 5987)
fn urlencoding_decode(s: &str) -> String {
    let mut result = String::new();
    let mut chars = s.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '%' {
            let hex: String = chars.by_ref().take(2).collect();
            if let Ok(byte) = u8::from_str_radix(&hex, 16) {
                result.push(byte as char);
            } else {
                result.push('%');
                result.push_str(&hex);
            }
        } else {
            result.push(c);
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_content_disposition_filename() {
        let header = "attachment; filename=\"example.txt\"";
        let filename = Downloader::parse_content_disposition_filename(header);
        assert_eq!(filename, Some("example.txt".to_string()));

        let header = "attachment; filename=example.txt";
        let filename = Downloader::parse_content_disposition_filename(header);
        assert_eq!(filename, Some("example.txt".to_string()));
    }

    #[test]
    fn test_urlencoding_decode() {
        assert_eq!(urlencoding_decode("hello%20world"), "hello world");
        assert_eq!(urlencoding_decode("test%2Ffile.txt"), "test/file.txt");
    }
}