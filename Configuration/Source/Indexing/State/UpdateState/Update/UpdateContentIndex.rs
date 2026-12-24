/// Remove the file from every `content_index` entry, then add each token
/// longer than two characters to its entry.
///
/// # Errors
///
/// Never returns `Err`; the `Result` matches the index mutation surface.
pub fn Fn(
	index:&mut FileIndex,

	file_path:&PathBuf,

	tokens:Vec<String>,
) -> Result<()> {
	// Remove file from existing content index entries
	for (_, files) in index.content_index.iter_mut() {
		files.retain(|p| p != file_path);
	}

	// Add new tokens
	for token in tokens {
		if token.len() > 2 {
			// Only index tokens longer than 2 characters
			index
				.content_index
				.entry(token)
				.or_insert_with(Vec::new)
				.push(file_path.clone());
		}
	}

	Ok(())
}

use std::path::PathBuf;
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Indexing::State::CreateState::Contract::SymbolInfo::Struct as SymbolInfo;
use crate::Indexing::State::CreateState::Contract::SymbolLocation::Struct as SymbolLocation;
use crate::Result;
