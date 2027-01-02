//! # LibraryAir::Indexing::Background::ReactorIndexer::Test::Support: shared test fixtures and condition polling
//!
//! ## Contract
//!
//! - `Options::Fn`: test options with generous deadlines and a short debounce.
//! - `Configuration::Fn`: configuration whose indexing section points at a
//!   temp index directory and accepts `.rs` files.
//! - `Context::Fn`: real `BackgroundIndexerContext` over an empty in-memory
//!   index.
//! - `Wait_Until::Fn`: poll a condition until it holds or the test deadline
//!   expires.
//!
//! ## Limits
//!
//! - Helpers use only temporary directories under the system temp directory.

#[path = "Support/Options.rs"]
pub(super) mod Options;

#[path = "Support/Configuration.rs"]
pub(super) mod Configuration;

#[path = "Support/Context.rs"]
pub(super) mod Context;

#[path = "Support/Wait_Until.rs"]
pub(super) mod Wait_Until;
