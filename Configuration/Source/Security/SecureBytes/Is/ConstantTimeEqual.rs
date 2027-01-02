//! # LibraryAir::Security::SecureBytes::Is::ConstantTimeEqual: compare two buffers in constant time for equal lengths; `false` when lengths differ

impl SecuritySecureBytes {
	/// Compare two buffers in constant time for equal lengths; `false` when
	/// lengths differ.
	pub fn ConstantTimeEqual(&self, Other: &Self) -> bool {
		self.Data.ct_eq(&Other.Data).into()
	}
}

use serde::{Deserialize, Serialize};
use zeroize::Zeroize;
use subtle::ConstantTimeEq;

use crate::Security::SecureBytes::SecuritySecureBytes;
