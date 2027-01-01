//! # LibraryAir::Security::SecureBytes: a buffer that wipes itself
//!
//! ## Contract
//!
//! - `Struct { Data }`: byte buffer whose `Drop` calls `Zeroize` on `Data`.
//! - `new(<Data>) -> Self`, `FromStr(<S>) -> Self`: wrap bytes or a string's
//!   bytes.
//! - `AsSlice() -> &[u8]`, `len() -> usize`, `IsEmpty() -> bool`: expose the
//!   buffer and its length.
//! - `ConstantTimeEqual(<Other>) -> bool`: compares the two buffers with
//!   `subtle::ConstantTimeEq`.
//!
//! ## Limits
//!
//! - `AsSlice` is a plain slice accessor, not a constant-time operation.
//! - Comparison returns `false` without comparing content when lengths differ,
//!   so length is not hidden.
//! - `Clone`, `Serialize` and `Deserialize` derive plain copies: serialization
//!   writes the secret out of the buffer, and each clone is wiped only when it
//!   is dropped.
//! - `Zeroize` on drop does not clear copies made through `AsSlice`.

#[path = "SecureBytes/New.rs"]
pub mod New;

#[path = "SecureBytes/Is.rs"]
pub mod Is;

/// Secure byte array that zeroizes its bytes on drop.
#[derive(Clone, Deserialize, Serialize)]
pub struct SecuritySecureBytes {

	/// The underlying bytes; zeroized on drop.
	pub(crate) Data:Vec<u8>,
}

use serde::{Deserialize, Serialize};

use zeroize::Zeroize;

use subtle::ConstantTimeEq;
