//! # LibraryAir::Security::SecureBytes::Is::ImplDrop: zeroize the buffer

impl Drop for SecuritySecureBytes {
	/// Zeroize the buffer.
	fn drop(&mut self) { self.Data.zeroize(); }
}

use serde::{Deserialize, Serialize};
use zeroize::Zeroize;
use subtle::ConstantTimeEq;

use crate::Security::SecureBytes::SecuritySecureBytes;
