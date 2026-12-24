/// Refuse a size above `MaxFileSizeBytes`.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when `size` exceeds `MaxFileSizeBytes`.
pub fn Fn(size:u64) -> Result<()> {
	if size > MaxFileSizeBytes {
		return Err(AirError::FileSystem(format!(
			"File size {} exceeds maximum allowed size of {} bytes",
			size, MaxFileSizeBytes
		)));
	}

	Ok(())
}

use crate::AirError;
use crate::Result;
use super::super::Contract::MaxFileSizeBytes::Const as MaxFileSizeBytes;
