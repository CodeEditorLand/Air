//! # LibraryAir::Tracing::TraceGenerator::Methods: span-store operations
//!
//! ## Contract
//!
//! - `Construction`, `Identity`, `Span`, `Query`, `Sampling` and `Sanitize`:
//!   the single-method `impl Struct` leaves for `TraceGenerator`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one method.

pub mod Construction;

pub mod Identity;

pub mod Span;

pub mod Query;

pub mod Sampling;

pub mod Sanitize;
