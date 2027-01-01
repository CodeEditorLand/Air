//! # LibraryAir::Vine::Error: Air's Vine error aliases and constructors
//!
//! ## Contract
//!
//! - `Result<T>`: alias for `Vine::Error::Result::ErrorResultType<T>`.
//! - `AirCompat::Transport(Message) -> VineError` / `Serialization` /
//!   `Authentication` / `Authorization`: build `VineError::RPCError` with a
//!   `transport:`, `serialization:`, `auth:` or `authz:` prefix.
//! - `AirCompat::ClientNotConnected(Identifier) -> VineError`: builds
//!   `VineError::ClientNotConnected(Identifier)`.
//! - `AirCompat::Timeout(Message) -> VineError`: builds
//!   `VineError::RequestTimeout` with `MethodName = Message`,
//!   `SideCarIdentifier = "unknown"` and `TimeoutMilliseconds = 0`.
//! - `AirCompat::Internal(Message) -> VineError`: builds
//!   `VineError::InvalidState(Message)`.
//!
//! ## Limits
//!
//! - The helpers preserve Air's prior variant names for older call sites; they
//!   add no retry, classification or status mapping.
//! - New code should use the canonical `VineError` constructors directly.

pub mod Result;

pub mod AirCompat;

use Vine::Error::VineError::ErrorVineError as VineError;
