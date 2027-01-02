//! # LibraryAir::Indexing::Process::ProcessContent::Content::GetCharCount: count Unicode scalar values in `content`

/// Count Unicode scalar values in `content`.
pub fn Fn(content: &str) -> usize { content.chars().count() }

use std::path::PathBuf;

use crate::Result;
