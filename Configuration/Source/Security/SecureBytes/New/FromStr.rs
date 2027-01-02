//! # LibraryAir::Security::SecureBytes::New::FromStr: create a secure byte array from the bytes of a string

impl SecuritySecureBytes {
	/// Create a secure byte array from the bytes of a string.
	pub fn FromStr(S: &str) -> Self { Self { Data: S.as_bytes().to_vec() } }
}

use serde::{Deserialize, Serialize};
use zeroize::Zeroize;
use subtle::ConstantTimeEq;

use crate::Security::SecureBytes::SecuritySecureBytes;
