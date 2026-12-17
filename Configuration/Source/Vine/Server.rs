//! # Air::Vine::Server: the Air Vine gRPC server
//!
//! ## What this is
//!
//! The module interface for Air's gRPC server used by Mountain-Air
//! communication; it declares the `AirVinegRPCService` child and holds no
//! definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `AirVinegRPCService` owns
//!   the RPC handlers.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod AirVinegRPCService;
