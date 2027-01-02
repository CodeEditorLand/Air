//! # LibraryAir::Indexing::Process::ProcessContent::Detect::TokenizeContent: split `content` on characters other than alphanumerics and `_`, lowercasing each non-empty token

/// Split `content` on characters other than alphanumerics and `_`,
/// lowercasing each non-empty token.
pub fn Fn(content: &str) -> Vec<String> {
	let mut tokens = Vec::new();

	let mut current_token = String::new();

	let mut in_token = false;

	for c in content.chars() {
		if c.is_alphanumeric() || c == '_' {
			current_token.push(c);

			in_token = true;
		} else if in_token {
			// End of token
			tokens.push(current_token.to_lowercase());

			current_token.clear();

			in_token = false;
		}
	}

	// Don't forget the last token
	if in_token {
		tokens.push(current_token.to_lowercase());
	}

	tokens
}

use std::path::PathBuf;

use crate::Result;
