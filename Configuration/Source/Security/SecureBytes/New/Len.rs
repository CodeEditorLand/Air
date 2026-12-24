use serde::{Deserialize, Serialize};
use zeroize::Zeroize;
use subtle::ConstantTimeEq;
use crate::Security::SecureBytes::Struct;

impl Struct {
	/// Return the byte length.
	pub fn len(&self) -> usize { self.Data.len() }
}
