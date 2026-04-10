use syntect::easy::HighlightLines;
use syntect::highlighting::{Style, ThemeSet};
use syntect::parsing::SyntaxSet;
use syntect::util::{as_24_bit_terminal_escaped, LinesWithEndings};

/// Syntax highlighter for HTTP responses
pub struct Highlighter {
    syntax_set: SyntaxSet,
    theme_set: ThemeSet,
    enabled: bool,
}

impl Highlighter {
    /// Create a new highlighter
    pub fn new(enabled: bool) -> Self {
        Highlighter {
            syntax_set: SyntaxSet::load_defaults_newlines(),
            theme_set: ThemeSet::load_defaults(),
            enabled,
        }
    }

    /// Highlight JSON content
    pub fn highlight_json(&self, content: &str) -> String {
        if !self.enabled {
            return content.to_string();
        }

        let syntax = self.syntax_set.find_syntax_by_extension("json").unwrap();
        let mut h = HighlightLines::new(syntax, &self.theme_set.themes["base16-ocean.dark"]);

        let mut result = String::new();
        for line in LinesWithEndings::from(content) {
            let ranges: Vec<(Style, &str)> = h.highlight_line(line, &self.syntax_set).unwrap();
            let escaped = as_24_bit_terminal_escaped(&ranges[..], false);
            result.push_str(&escaped);
        }
        result
    }

    /// Highlight HTML/XML content
    pub fn highlight_html(&self, content: &str) -> String {
        if !self.enabled {
            return content.to_string();
        }

        let syntax = self.syntax_set.find_syntax_by_extension("html").unwrap();
        let mut h = HighlightLines::new(syntax, &self.theme_set.themes["base16-ocean.dark"]);

        let mut result = String::new();
        for line in LinesWithEndings::from(content) {
            let ranges: Vec<(Style, &str)> = h.highlight_line(line, &self.syntax_set).unwrap();
            let escaped = as_24_bit_terminal_escaped(&ranges[..], false);
            result.push_str(&escaped);
        }
        result
    }

    /// Highlight content based on content type
    pub fn highlight(&self, content: &str, content_type: Option<&str>) -> String {
        if !self.enabled {
            return content.to_string();
        }

        let content_type = content_type.unwrap_or("");

        if content_type.contains("application/json") || content_type.contains("text/json") {
            // Try to pretty-print JSON first
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(content) {
                if let Ok(pretty) = serde_json::to_string_pretty(&json) {
                    return self.highlight_json(&pretty);
                }
            }
            return self.highlight_json(content);
        }

        if content_type.contains("text/html") || content_type.contains("application/xml") {
            return self.highlight_html(content);
        }

        content.to_string()
    }
}

impl Default for Highlighter {
    fn default() -> Self {
        Self::new(true)
    }
}