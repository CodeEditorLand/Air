//! # LibraryAir::Indexing::Process::ProcessContent::Content::TruncateContent: keep the first `max_chars` Unicode scalar values of `content`

/// Keep the first `max_chars` Unicode scalar values of `content`.
pub fn Fn(content: &str, max_chars: usize) -> String {
	{
		let Eliminated: Vec<char> = content.chars().take(max_chars).collect();

		Eliminated
	}
	.into_iter()
	.collect()
}

use std::path::PathBuf;

use crate::Result;
