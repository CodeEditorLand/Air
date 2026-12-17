//! # Air::Client: client-side gRPC wrappers for Air
//!
//! ## What this is
//!
//! The module interface for callers of Air's `AirService`: `AirClient`
//! (low-level wrapper over the generated `Air.proto` types sharing one
//! mutex-guarded channel) and `AirServiceProvider` (high-level surface with
//! request-id generation and error translation).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the provider owns
//!   `AirError` translation.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod AirClient;

pub mod AirServiceProvider;
