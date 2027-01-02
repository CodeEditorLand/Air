//! # LibraryAir::Indexing::Process::ProcessContent::Content::GetLineCount: count lines with `str::lines`, returning 0 for empty content

/// Count lines with `str::lines`, returning 0 for empty content.
pub fn Fn(content: &str) -> u32 {
	if content.is_empty() {
		return 0;
	}

	content.lines().count() as u32
}

use std::path::PathBuf;

use crate::Result;
