//! # LibraryAir::Security::SecureBytes::Is::IsEmpty: return whether the buffer is empty

impl SecuritySecureBytes {
	/// Return whether the buffer is empty.
	pub fn IsEmpty(&self) -> bool { self.Data.is_empty() }
}

use serde::{Deserialize, Serialize};
use zeroize::Zeroize;
use subtle::ConstantTimeEq;

use crate::Security::SecureBytes::SecuritySecureBytes;
