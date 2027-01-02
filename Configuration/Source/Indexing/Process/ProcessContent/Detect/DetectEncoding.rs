//! # LibraryAir::Indexing::Process::ProcessContent::Detect::DetectEncoding: return an encoding label from the leading BOM, `ASCII` when all bytes are ASCII, or `UTF-8` otherwise; `None` for empty content

/// Return an encoding label from the leading BOM, `ASCII` when all bytes are
/// ASCII, or `UTF-8` otherwise; `None` for empty content.
pub fn Fn(content: &[u8]) -> Option<String> {
	if content.is_empty() {
		return None;
	}

	// Check for BOM markers
	if content.starts_with(&[0xEF, 0xBB, 0xBF]) {
		return Some("UTF-8 (BOM)".to_string());
	}

	if content.starts_with(&[0xFE, 0xFF]) {
		return Some("UTF-16 (BE)".to_string());
	}

	if content.starts_with(&[0xFF, 0xFE]) {
		return Some("UTF-16 (LE)".to_string());
	}

	if content.starts_with(&[0x00, 0x00, 0xFE, 0xFF]) {
		return Some("UTF-32 (BE)".to_string());
	}

	if content.starts_with(&[0xFF, 0xFE, 0x00, 0x00]) {
		return Some("UTF-32 (LE)".to_string());
	}

	// Check if all bytes are ASCII
	if content.iter().all(|&b| b.is_ascii()) {
		return Some("ASCII".to_string());
	}

	// Assume UTF-8 for other cases
	Some("UTF-8".to_string())
}

use std::path::PathBuf;

use crate::Result;
