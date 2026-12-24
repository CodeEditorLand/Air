use serde::{Deserialize, Serialize};
use zeroize::Zeroize;
use subtle::ConstantTimeEq;
use crate::Security::SecureBytes::Struct;

impl Drop for Struct {
	/// Zeroize the buffer.
	fn drop(&mut self) { self.Data.zeroize(); }
}
