//! # LibraryAir::Logging::SensitiveDataFilter: log sanitization
//!
//! ## Contract
//!
//! - `SensitiveDataFilter { enabled, patterns }`: regex redaction filter with
//!   six built-in patterns for password, token, secret, api/private key,
//!   `Authorization: Bearer` and credential values.
//! - `SensitiveDataFilter::new(<Config>) -> Result<Self>`: applies `Enabled`,
//!   clears the built-in patterns when `IncludeStandardPatterns` is `false`,
//!   and appends each custom pattern that compiles.
//! - `Filter(&self, <Input>) -> String`: returns `<Input>` unchanged when
//!   disabled; otherwise replaces every pattern match with `[REDACTED]`.
//! - `MUST` return `Ok` from `new` (mechanism: `match` on `Regex::new`); an
//!   invalid custom pattern is logged on tag `air` and skipped.
//!
//! ## Limits
//!
//! - `new` never returns `Err`, although its signature is `Result`.
//! - Redaction is pattern-based and can miss secrets that do not match one of
//!   the configured patterns.
//! - Patterns are applied in order; a later pattern can match text left by an
//!   earlier replacement.

pub mod ImplDefault;

pub mod New;

pub mod Filter;

/// Regex redaction filter for log sanitization.
#[derive(Debug, Clone)]
pub struct LoggingSensitiveDataFilter {
	/// When `false`, `Filter` returns its input unchanged.
	enabled: bool,

	/// Compiled patterns applied in order by `Filter`.
	patterns: Vec<regex::Regex>,
}

use std::sync::Arc;

use crate::{
	Logging::SensitiveDataConfig::SensitiveDataConfiguration as SensitiveDataConfig,
	Result,
	dev_log,
};
