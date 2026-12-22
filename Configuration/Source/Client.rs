//! # LibraryAir::Client: client-side gRPC wrappers for Air
//!
//! ## Contract
//!
//! - `MUST` declare only the `AirClient` and `AirServiceProvider` child
//!   modules; this index owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `AirClient` owns the low-level
//!   gRPC wrapper over the generated `Air.proto` types and `AirServiceProvider`
//!   owns request-id generation and the high-level surface.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod AirClient;

pub mod AirServiceProvider;
