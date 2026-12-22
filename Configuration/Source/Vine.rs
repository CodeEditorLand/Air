//! # LibraryAir::Vine: Air's Vine protocol surface
//!
//! ## Contract
//!
//! - Declares the `Error`, `Generated` and `Server` children that implement
//!   Air's side of the Vine gRPC bus.
//! - `MUST NOT` re-export the canonical `Vine` crate items (`VineHost`,
//!   `IPCProvider`, `ApplicationStateAccess` and the protocol constants);
//!   callers import them from the `Vine` crate directly.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Server` owns
//!   `AirVinegRPCService` and the RPC handlers, `Generated` owns the generated
//!   bindings and `Error` owns the compatibility constructors.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Error;

pub mod Generated;

pub mod Server;

// Air code that needs canonical `Vine` items imports them directly from the
// `Vine` workspace crate at the call site (`Vine::Host::{VineHost,
// IPCProvider, ApplicationStateAccess}` and the crate-root constants
// `ProtocolVersion`, `DefaultRequestTimeoutMs`, `DefaultMaxMessageSize`,
// `DefaultAirAddress`); this module does not re-export them.
