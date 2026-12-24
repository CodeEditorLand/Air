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

pub mod ResolveDaemonAddress;

pub mod DaemonReachable;

pub mod NormalizeClientAddress;

pub mod ResolveBindAddress;
