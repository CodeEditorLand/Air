//! # LibraryAir::Indexing::Process::ProcessContent::Detect::DetectMIMETypeFromContent: guess a MIME type from the first bytes of `content`

/// Guess a MIME type from the first bytes of `content`.
pub fn Fn(content: &[u8]) -> String {
	if content.is_empty() {
		return "application/octet-stream".to_string();
	}

	if content.starts_with(b"{") || content.starts_with(b"[") {
		"application/json".to_string()
	} else if content.starts_with(b"#!") {
		"text/x-shellscript".to_string()
	} else if content.starts_with(b"<?xml") {
		"application/xml".to_string()
	} else if content.starts_with(b"<!DOCTYPE") || content.starts_with(b"<html")
	{
		"text/html".to_string()
	} else if content.starts_with(b"---") {
		"text/x-yaml".to_string()
	} else if content.is_ascii()
		&& !content.windows(4).any(|w| w.starts_with(&[0u8]))
	{
		"text/plain".to_string()
	} else {
		"application/octet-stream".to_string()
	}
}

use std::path::PathBuf;

use crate::Result;
