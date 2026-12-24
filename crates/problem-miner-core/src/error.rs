//! Shared error type. Every failure names its reason; nothing is
//! guessed into shape (SPEC REQ-1/REQ-2).

/// Errors from config load, policy checks, and pipeline steps.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Config file could not be read or parsed; the message names the
    /// file and the offending entry.
    #[error("config: {0}")]
    Config(String),
    /// A rubric pattern or config regex failed to compile.
    #[error("regex '{0}': {1}")]
    Regex(String, #[source] regex::Error),
    /// A policy check refused an operation (deny-list, robots,
    /// public-only posture, rate limit below the hard floor).
    #[error("policy: {0}")]
    Policy(String),
    /// The estate.data envelope rejected a state file (wrong fmt/kind).
    #[error("state: {0}")]
    State(String),
    /// Parsing a fetched body failed (not the JSON the source promised).
    #[error("parse {0}: {1}")]
    Parse(String, String),
    /// Filesystem or serialization failure.
    #[error("io: {0}")]
    Io(String),
    /// A digest failed the template lint; reasons are listed verbatim.
    #[error("digest lint: {0}")]
    DigestLint(String),
}

/// Convenience alias used across the core crate.
pub type Result<T> = std::result::Result<T, Error>;
