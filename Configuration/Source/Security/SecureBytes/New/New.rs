//! # LibraryAir::Security::SecureBytes::New::New: create a secure byte array from `Data`

impl SecuritySecureBytes {
	/// Create a secure byte array from `Data`.
	pub fn new(Data: Vec<u8>) -> Self { Self { Data } }
}

use serde::{Deserialize, Serialize};
use zeroize::Zeroize;
use subtle::ConstantTimeEq;

use crate::Security::SecureBytes::SecuritySecureBytes;
