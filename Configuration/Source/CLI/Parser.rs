//! # CLI::Parser: Parser category router
//!
//! ## Contract
//!
//! - Declares the `Parser` children of `CLI`: `Root`, `Run`, `Verb`, `Version`;
//!   each is read from `CLI/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

/// The parser that owns the verb.
#[path = "Root.rs"]
pub mod Root;

/// The one dispatcher.
#[path = "Run.rs"]
pub mod Run;

/// Every verb the binary understands.
#[path = "Verb.rs"]
pub mod Verb;

/// The identity this binary was built with.
#[path = "Version.rs"]
pub mod Version;
