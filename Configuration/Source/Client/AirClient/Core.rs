//! # LibraryAir::Client::AirClient::Core: client handle operations
//!
//! ## Contract
//!
//! - `New`, `IsConnected`, `Address`, `Client` and `ImplDebug`: the
//!   constructor, accessors and `Debug` implementation for the `Struct` client
//!   handle.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one operation.

pub mod New;

pub mod IsConnected;

pub mod Address;

pub mod Client;

pub mod ImplDebug;
