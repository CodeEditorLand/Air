//! # LibraryAir::Vine::Error: Air's Vine error aliases and constructors
//!
//! ## Contract
//!
//! - `Result<T>`: alias for `Vine::Error::Result<T>`.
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

use Vine::Error::VineError;

/// `Result<T, VineError>` convenience alias.
pub type Result<T> = Vine::Error::Result<T>;

/// Air-flavour compatibility constructors for the canonical [`VineError`].
///
/// Each method builds a canonical [`VineError`] value under Air's prior
/// variant name.
pub struct AirCompat;

impl AirCompat {

	/// Builds [`VineError::RPCError`] tagged with a `transport:` prefix.
	/// Use [`VineError::TonicTransportError`] directly when constructing
	/// from a `tonic::transport::Error` source.
	pub fn Transport(Message:impl Into<String>) -> VineError {
		VineError::RPCError(format!("transport: {}", Message.into()))
	}

	/// Builds [`VineError::RPCError`] tagged with a `serialization:`
	/// prefix. Use [`VineError::SerializationError`] directly when
	/// constructing from a `serde_json::Error` source.
	pub fn Serialization(Message:impl Into<String>) -> VineError {
		VineError::RPCError(format!("serialization: {}", Message.into()))
	}

	/// Builds [`VineError::ClientNotConnected`] with `Identifier`.
	pub fn ClientNotConnected(Identifier:impl Into<String>) -> VineError {
		VineError::ClientNotConnected(Identifier.into())
	}

	/// Builds [`VineError::RequestTimeout`] with `SideCarIdentifier` and
	/// `TimeoutMilliseconds` set to placeholder defaults; the message is
	/// stored in `MethodName`.
	pub fn Timeout(Message:impl Into<String>) -> VineError {
		VineError::RequestTimeout {
			MethodName:Message.into(),

			SideCarIdentifier:"unknown".to_string(),

			TimeoutMilliseconds:0,
		}
	}

	/// Builds [`VineError::RPCError`] tagged with an `auth:` prefix so log
	/// greps still hit.
	pub fn Authentication(Message:impl Into<String>) -> VineError {
		VineError::RPCError(format!("auth: {}", Message.into()))
	}

	/// Builds [`VineError::RPCError`] tagged with an `authz:` prefix.
	pub fn Authorization(Message:impl Into<String>) -> VineError {
		VineError::RPCError(format!("authz: {}", Message.into()))
	}

	/// Maps onto [`VineError::InvalidState`].
	pub fn Internal(Message:impl Into<String>) -> VineError {
		VineError::InvalidState(Message.into())
	}
}
