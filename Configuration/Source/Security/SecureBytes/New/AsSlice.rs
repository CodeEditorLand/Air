//! # LibraryAir::Security::SecureBytes::New::AsSlice: return the underlying bytes as a slice

impl SecuritySecureBytes {
	/// Return the underlying bytes as a slice.
	pub fn AsSlice(&self) -> &[u8] { &self.Data }
}

use serde::{Deserialize, Serialize};
use zeroize::Zeroize;
use subtle::ConstantTimeEq;

use crate::Security::SecureBytes::SecuritySecureBytes;
