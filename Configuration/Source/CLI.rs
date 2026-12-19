//! # CLI: the Air daemon command-line interface
//!
//! ## Contract
//!
//! - Declares `CLIHandler`, `CLIParser`, `CommandTypes`, `DaemonClient`,
//!   `OutputFormat`, `OutputFormatter` and `ResponseTypes`, plus the
//!   `cfg(test)` `Test` module.
//! - `MUST` keep every definition in its own child file; this index owns none.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `CLIParser` validates and parses
//!   arguments, `CLIHandler` dispatches and formats, and `DaemonClient` owns
//!   the transport.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Command dispatch handler.
pub mod CLIHandler;

/// Argument parser and validator.
pub mod CLIParser;

/// Command and option types.
pub mod CommandTypes;

/// CLI-to-daemon client.
pub mod DaemonClient;

/// Output format enum.
pub mod OutputFormat;

/// Output formatting helpers.
pub mod OutputFormatter;

/// Daemon response types.
pub mod ResponseTypes;

#[cfg(test)]
mod Test;
