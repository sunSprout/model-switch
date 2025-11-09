#[derive(Debug)]
pub enum ConfigError {
    Invalid(String),
    NotFound,
    Storage(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::Invalid(s) => write!(f, "invalid: {}", s),
            ConfigError::NotFound => write!(f, "not found"),
            ConfigError::Storage(s) => write!(f, "storage: {}", s),
        }
    }
}

impl std::error::Error for ConfigError {}

