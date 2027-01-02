//! # LibraryAir::Security::SecureBytes::New::Len: return the byte length

impl SecuritySecureBytes {
	/// Return the byte length.
	pub fn len(&self) -> usize { self.Data.len() }
}

use serde::{Deserialize, Serialize};
use zeroize::Zeroize;
use subtle::ConstantTimeEq;

use crate::Security::SecureBytes::SecuritySecureBytes;
