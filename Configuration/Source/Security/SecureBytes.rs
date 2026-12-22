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

use serde::{Deserialize, Serialize};

use zeroize::Zeroize;

use subtle::ConstantTimeEq;

/// Secure byte array that zeroizes its bytes on drop.
#[derive(Clone, Deserialize, Serialize)]
pub struct Struct {

	/// The underlying bytes; zeroized on drop.
	pub(crate) Data:Vec<u8>,
}

impl Struct {

	/// Create a secure byte array from `Data`.
	pub fn new(Data:Vec<u8>) -> Self { Self { Data } }

	/// Create a secure byte array from the bytes of a string.
	pub fn FromStr(S:&str) -> Self { Self { Data:S.as_bytes().to_vec() } }

	/// Return the underlying bytes as a slice.
	pub fn AsSlice(&self) -> &[u8] { &self.Data }

	/// Return the byte length.
	pub fn len(&self) -> usize { self.Data.len() }

	/// Return whether the buffer is empty.
	pub fn IsEmpty(&self) -> bool { self.Data.is_empty() }

	/// Compare two buffers in constant time for equal lengths; `false` when
	/// lengths differ.
	pub fn ConstantTimeEqual(&self, Other:&Self) -> bool {
		self.Data.ct_eq(&Other.Data).into()
	}
}

impl Drop for Struct {

	/// Zeroize the buffer.
	fn drop(&mut self) { self.Data.zeroize(); }
}
