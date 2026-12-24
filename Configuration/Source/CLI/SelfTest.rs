//! # CLI::SelfTest: SelfTest category router
//!
//! ## Contract
//!
//! - Declares the `#[cfg(test)]` `Test` child of `CLI`, read from
//!   `CLI/Test.rs`; this private category is not re-exported.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[cfg(test)]
#[path = "Test.rs"]
mod Test;
