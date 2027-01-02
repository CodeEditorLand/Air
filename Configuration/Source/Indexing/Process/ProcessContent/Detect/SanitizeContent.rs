//! # LibraryAir::Indexing::Process::ProcessContent::Detect::SanitizeContent: remove NUL and control characters from `content`

/// Remove NUL and control characters from `content`.
pub fn Fn(content: &str) -> String {
	content.chars().filter(|c| *c != '\0' && !c.is_control()).collect()
}

use std::path::PathBuf;

use crate::Result;
