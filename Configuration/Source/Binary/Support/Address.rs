//! # LibraryAir::Binary::Address: daemon address resolution

//! ## Contract
//!
//! - `ResolveDaemonAddress`, `DaemonReachable`, `NormalizeClientAddress` and
//!   `ResolveBindAddress`: resolve the daemon endpoint for CLI clients and the
//!   bind address for the Vine server.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one helper.

#[path = "Address/ResolveDaemonAddress.rs"]
pub mod ResolveDaemonAddress;

#[path = "Address/DaemonReachable.rs"]
pub mod DaemonReachable;

#[path = "Address/NormalizeClientAddress.rs"]
pub mod NormalizeClientAddress;

#[path = "Address/ResolveBindAddress.rs"]
pub mod ResolveBindAddress;
