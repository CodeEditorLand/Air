//! # LibraryAir::Client::AirClient::RPC: per-domain RPC methods
//!
//! ## Contract
//!
//! - `Auth`, `Configuration`, `Downloads`, `Indexing`, `Status` and `Updates`:
//!   the single-method `impl AirClient` leaves grouped by daemon domain.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category declares its RPC
//!   methods.

pub mod Auth;

pub mod Configuration;

pub mod Downloads;

pub mod Indexing;

pub mod Status;

pub mod Updates;
