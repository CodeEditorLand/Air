//! # Air::Vine: Air's Vine protocol surface
//!
//! ## What this is
//!
//! Air's side of the Vine gRPC bus (`AirVinegRPCService` on `[::1]:50053`):
//! the `Generated`, `Server` and `Error` children, plus convenience
//! re-exports from the `Vine` crate (`VineHost`, `ApplicationStateAccess`,
//! `IPCProvider` and the canonical protocol constants).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the server and error
//!   children own their behaviour.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Error;

pub mod Generated;

pub mod Server;

// Air code that needs the canonical `Vine` items (`VineHost`,
// `IPCProvider`, `ApplicationStateAccess`, `ProtocolVersion`,
// `DefaultRequestTimeoutMs`, `DefaultMaxMessageSize`, `DefaultAirAddress`)
// imports them directly from the `::Vine::` workspace crate at the call
// site - this module does not re-export them.
