//! # Air::CLI: the Air daemon command-line interface
//!
//! ## What this is
//!
//! Air's CLI surface: command parsing/validation, routing, configuration
//! management, status/health/metrics queries, log viewing, diagnostics,
//! output formatting (table/plain/JSON), daemon communication and permission
//! checks; it declares `CLIHandler`, `CLIParser`, `CommandTypes`,
//! `DaemonClient`, `OutputFormat`, `OutputFormatter` and `ResponseTypes`.
//!
//! ## What it refuses
//!
//! - Invalid commands or arguments: reported with a helpful error; admin
//!   commands require elevated privileges and daemon calls are bounded by
//!   timeouts.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod CLIHandler;

pub mod CLIParser;

pub mod CommandTypes;

pub mod DaemonClient;

pub mod OutputFormat;

pub mod OutputFormatter;

pub mod ResponseTypes;

#[cfg(test)]
mod Test;
