use colored::Colorize;
use std::io::{self, IsTerminal};

/// Check if stdout is a terminal
pub fn is_terminal() -> bool {
    io::stdout().is_terminal()
}

/// Check if colors should be enabled
pub fn should_use_color(no_color_flag: bool) -> bool {
    !no_color_flag && is_terminal()
}

/// Print an error message
pub fn print_error(message: &str) {
    eprintln!("{} {}", "Error:".red().bold(), message);
}

/// Format duration to human readable string
pub fn format_duration(duration: std::time::Duration) -> String {
    let ms = duration.as_millis();
    if ms < 1000 {
        format!("{}ms", ms)
    } else {
        format!("{:.2}s", duration.as_secs_f64())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_duration() {
        assert_eq!(format_duration(std::time::Duration::from_millis(500)), "500ms");
        assert_eq!(format_duration(std::time::Duration::from_millis(1500)), "1.50s");
    }
}