use crate::engine::PummelError;
use crate::models::config::Configuration;
use std::path::Path;

/// JSON scenario configuration parser.
pub mod json;
/// TOML scenario configuration parser.
pub mod toml;
/// YAML and shorthand scenario configuration parser.
pub mod yaml;

/// Unified configuration parser reading scenario files into [`Configuration`].
pub trait Parser {
    /// Reads and deserializes a configuration file at `path`.
    #[allow(clippy::missing_errors_doc)]
    fn parse<P: AsRef<Path>>(path: P) -> Result<Configuration, PummelError>;
}
