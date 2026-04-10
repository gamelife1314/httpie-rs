use anyhow::Result;
use std::path::PathBuf;

/// Configuration directory management
pub struct Config;

impl Config {
    /// Get the configuration directory
    pub fn config_dir() -> Result<PathBuf> {
        let dir = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("httpie");
        Ok(dir)
    }

    /// Get the sessions directory
    pub fn sessions_dir() -> Result<PathBuf> {
        Ok(Self::config_dir()?.join("sessions"))
    }

    /// Get the cache directory
    pub fn cache_dir() -> Result<PathBuf> {
        let dir = dirs::cache_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("httpie");
        Ok(dir)
    }

    /// Ensure configuration directories exist
    pub fn ensure_dirs() -> Result<()> {
        std::fs::create_dir_all(Self::config_dir()?)?;
        std::fs::create_dir_all(Self::sessions_dir()?)?;
        std::fs::create_dir_all(Self::cache_dir()?)?;
        Ok(())
    }
}