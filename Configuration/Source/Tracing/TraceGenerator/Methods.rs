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

#[path = "Methods/Construction.rs"]
pub mod Construction;

#[path = "Methods/Identity.rs"]
pub mod Identity;

#[path = "Methods/Span.rs"]
pub mod Span;

#[path = "Methods/Query.rs"]
pub mod Query;

#[path = "Methods/Sampling.rs"]
pub mod Sampling;

#[path = "Methods/Sanitize.rs"]
pub mod Sanitize;
