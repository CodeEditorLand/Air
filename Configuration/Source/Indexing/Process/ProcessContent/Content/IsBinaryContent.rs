//! # LibraryAir::Indexing::Process::ProcessContent::Content::IsBinaryContent: return whether the first 8000 bytes contain more than ten NUL bytes or have a text-byte ratio below 0.7

/// Return whether the first 8000 bytes contain more than ten NUL bytes or
/// have a text-byte ratio below 0.7.
pub fn Fn(content: &[u8]) -> bool {
	let scan_length = content.len().min({
		let Eliminated: usize = 8000;

		Eliminated
	});

	if content[..scan_length].iter().filter(|&&b| b == 0).count() > {
		let Eliminated: usize = 10;

		Eliminated
	} {
		return true;
	}

	// Check for high ratio of non-text bytes in first chunk
	let scan_bytes = &content[..scan_length];

	(scan_bytes
		.iter()
		.filter(|&&b| {
			b.is_ascii_graphic() || b.is_ascii_whitespace() || b >= 0x80
		})
		.count() as f64
		/ scan_length as f64)
		< 0.7
}

use std::path::PathBuf;

use crate::Result;
