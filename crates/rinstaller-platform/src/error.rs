use thiserror::Error;

#[derive(Debug, Error)]
pub enum PlatformError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Core error: {0}")]
    Core(#[from] rinstaller_core::CoreError),

    #[error("Unsupported operating system: {0}")]
    UnsupportedOs(String),

    #[error("Missing required environment variable: {0}")]
    MissingEnv(String),

    #[error("OS command '{command}' failed: {message}")]
    CommandFailed { command: String, message: String },

    #[error("Administrator elevation denied or cancelled: {0}")]
    ElevationDenied(String),
}

pub type Result<T> = std::result::Result<T, PlatformError>;
