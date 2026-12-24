//! # CLI: the Air daemon command-line interface
//!
//! ## Contract
//!
//! - Declares the parser tree (`Root`, `Verb`, `Run`, `Version`), the command
//!   model (`CommandTypes`, `OutputFormat`, `OutputFormatter`,
//!   `ResponseTypes`), and the `cfg(test)` `Test` module.
//! - `MUST` keep every definition in its own child file; this index owns none.
//! - Declares the `CLI` categories `Model` (command types, output format,
//!   output formatter and response types), `Parser` (root, run, verb and
//!   version); each category router declares its children from
//!   `CLI/<Child>.rs`.
//! - Public re-export contract: `pub use Model::*;`, `pub use Parser::*;`
//!   preserve every old path `CLI::<Child>`.
//! - The private `SelfTest` category holds the `#[cfg(test)]` `Test` module
//!   and is not re-exported.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Root` and `Verb` own the clap
//!   surface, `Run` maps a verb to its outcome, and `Binary` talks to the
//!   daemon through `AirServiceProvider` (the legacy `CLIHandler`/
//!   `DaemonClient` mock facade was removed).
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Model;

pub mod Parser;

#[cfg(test)]
mod SelfTest;

pub use Model::*;

pub use Parser::*;
