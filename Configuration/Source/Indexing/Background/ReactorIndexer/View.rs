//! # LibraryAir::Indexing::Background::ReactorIndexer::View: owner bounds, settings, counters and immutable published views
//!
//! ## Contract
//!
//! - `Options::Struct`: bounds, debounce window and deadlines of one background
//!   indexing owner; `Options::Default` supplies the defaults and
//!   `Options::Normalized` clamps every bound into its documented range.
//! - `Index_Settings::Struct`: configuration-derived settings captured by the
//!   caller and applied through `Protocol::Command::Enum::Start` /
//!   `Protocol::Command::Enum::Reconfigure`; `Index_Settings::From_Config::Fn`
//!   and `Index_Settings::From_Context::Fn` build them from the live indexing
//!   configuration.
//! - `Counters::Struct`: lifecycle counters of one owner, read into an
//!   immutable snapshot.
//! - `Snapshot::Struct`: immutable point-in-time view published through
//!   `Latest`.
//!
//! ## Limits
//!
//! - `Options::Normalized` is called once by `Entry::Start::Fn`; the published
//!   view is rebuilt after every state transition and never mutated in place.

#[path = "View/Options.rs"]
pub mod Options;

#[path = "View/Index_Settings.rs"]
pub mod Index_Settings;

#[path = "View/Counters.rs"]
pub mod Counters;

#[path = "View/Snapshot.rs"]
pub mod Snapshot;
