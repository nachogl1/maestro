//! Error types for installed-plugin operations.

/// Errors that can occur while uninstalling an installed plugin.
#[derive(Debug, thiserror::Error)]
pub enum InstalledPluginsError {
    /// Plugin not installed.
    #[error("Plugin not installed: {0}")]
    NotInstalled(String),
    /// IO error.
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

/// Result type for installed-plugin operations.
pub type InstalledPluginsResult<T> = Result<T, InstalledPluginsError>;
