use thiserror::Error;

/// Errors shared across CodeDeck crates.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum Error {
    /// A problem identifier could not be parsed.
    #[error("invalid program id: {0}")]
    InvalidProgramId(String),
    /// A capability is scaffolded but not implemented yet.
    #[error("not implemented yet: {0}")]
    NotImplemented(&'static str),
}

/// Convenience alias used by the CodeDeck crates.
pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_messages_are_stable() {
        assert_eq!(
            Error::InvalidProgramId("abc".into()).to_string(),
            "invalid program id: abc"
        );
        assert_eq!(
            Error::NotImplemented("crawl").to_string(),
            "not implemented yet: crawl"
        );
    }
}
