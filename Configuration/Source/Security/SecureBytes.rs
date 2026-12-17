//! # Security::SecureBytes: a buffer that wipes itself
//!
//! ## What this is
//!
//! A byte buffer holding a secret, which zeroizes its memory when dropped and
//! compares in constant time.
//!
//! ## What it refuses
//!
//! - A lingering copy: `Zeroize` on drop wipes the buffer, so the secret does
//!   not survive the value that held it.
//! - A timing leak: comparison goes through `ConstantTimeEq`, so a wrong secret
//!   does not reveal how far it matched.

use serde::{Deserialize, Serialize};
use zeroize::Zeroize;
use subtle::ConstantTimeEq;

/// Secure byte array that zeroizes memory on drop
#[derive(Clone, Deserialize, Serialize)]
pub struct Struct {
	/// The underlying bytes
	pub(crate) Data:Vec<u8>,
}

impl Struct {
	/// Create a new secure byte array
	pub fn new(Data:Vec<u8>) -> Self { Self { Data } }

	/// Create from a string
	pub fn from_str(S:&str) -> Self { Self { Data:S.as_bytes().to_vec() } }

	/// Get the data as a slice (constant-time)
	pub fn as_slice(&self) -> &[u8] { &self.Data }

	/// Get the length
	pub fn len(&self) -> usize { self.Data.len() }

	/// Check if empty
	pub fn is_empty(&self) -> bool { self.Data.is_empty() }

	/// Constant-time comparison
	pub fn ConstantTimeEqual(&self, Other:&Self) -> bool {
		self.Data.ct_eq(&Other.Data).into()
	}
}

impl Drop for Struct {
	fn drop(&mut self) { self.Data.zeroize(); }
}
