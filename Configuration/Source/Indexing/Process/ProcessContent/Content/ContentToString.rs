//! # LibraryAir::Indexing::Process::ProcessContent::Content::ContentToString: convert bytes to a UTF-8 string

/// Convert bytes to a UTF-8 string.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when `content` is not valid UTF-8.
pub fn Fn(content: &[u8]) -> Result<String> {
	String::from_utf8(content.to_vec()).map_err(|e| {
		crate::AirError::FileSystem(format!("Invalid UTF-8 content: {}", e))
	})
}

use std::path::PathBuf;

use crate::Result;
