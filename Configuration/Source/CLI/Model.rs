//! # CLI::Model: Model category router
//!
//! ## Contract
//!
//! - Declares the `Model` children of `CLI`: `CommandTypes`, `OutputFormat`,
//!   `OutputFormatter`, `ResponseTypes`; each is read from `CLI/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

/// Command and option types.
#[path = "CommandTypes.rs"]
pub mod CommandTypes;

/// Output format enum.
#[path = "OutputFormat.rs"]
pub mod OutputFormat;

/// Output formatting helpers.
#[path = "OutputFormatter.rs"]
pub mod OutputFormatter;

/// Daemon response types.
#[path = "ResponseTypes.rs"]
pub mod ResponseTypes;
