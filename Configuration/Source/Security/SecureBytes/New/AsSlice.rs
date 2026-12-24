use serde::{Deserialize, Serialize};
use zeroize::Zeroize;
use subtle::ConstantTimeEq;
use crate::Security::SecureBytes::Struct;

impl Struct {
	/// Return the underlying bytes as a slice.
	pub fn AsSlice(&self) -> &[u8] { &self.Data }
}
