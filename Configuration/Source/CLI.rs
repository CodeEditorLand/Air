//! # CLI: the Air daemon command-line interface
//!
//! ## Contract
//!
//! - Declares the parser tree (`Root`, `Verb`, `Run`, `Version`), the command
//!   model (`CommandTypes`, `CLIHandler`, `DaemonClient`, `OutputFormat`,
//!   `OutputFormatter`, `ResponseTypes`), and the `cfg(test)` `Test` module.
//! - `MUST` keep every definition in its own child file; this index owns none.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Root` and `Verb` own the clap
//!   surface, `Run` maps a verb to its outcome, `CLIHandler` executes and
//!   formats, and `DaemonClient` owns the transport.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Command dispatch handler.
pub mod CLIHandler;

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

/// The parser that owns the verb.
pub mod Root;

/// The one dispatcher.
pub mod Run;

/// Every verb the binary understands.
pub mod Verb;

/// The identity this binary was built with.
pub mod Version;

#[cfg(test)]
mod Test;
