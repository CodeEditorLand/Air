//! # LibraryAir::Indexing::Store::QueryIndex::Find::MatchesFilters: return whether the file path contains `path_filter` and the metadata's language equals `language_filter` (exact, case-sensitive) when either is given

/// Return whether the file path contains `path_filter` and the metadata's
/// language equals `language_filter` (exact, case-sensitive) when either is
/// given.
///
/// On Windows both sides are matched with `/` separators, so a filter written
/// as `src/test` matches the native `src\test` path. Unix matching is
/// unchanged (a backslash there is an ordinary filename character).
pub fn Fn(
	file_path: &PathBuf,

	metadata: &FileMetadata,

	path_filter: Option<&str>,

	language_filter: Option<&str>,
) -> bool {
	// Check path filter
	match path_filter {
		Some(search_path) => {
			let path_text = file_path.to_string_lossy();

			if !(if Hosted::Platform::Is_Windows::Const {
				let filter_text = Hosted::Path::Slash::Fn(search_path);

				Hosted::Path::Slash::Fn(&path_text)
					.contains(filter_text.as_str())
			} else {
				path_text.contains(search_path)
			}) {
				return false;
			}
		},

		None => {},
	}

	// Check language filter
	match language_filter {
		Some(lang) => {
			if metadata.Body.language.as_deref() != Some(lang) {
				return false;
			}
		},

		None => {},
	}

	true
}

use std::path::PathBuf;

use regex::Regex;

use crate::{
	AirError,
	Indexing::State::CreateState::Contract::{
		FileIndex::{
			ContractFileIndex as FileIndexBody,
			FileIndexRow as FileIndex,
		},
		FileMetadata::{
			ContractFileMetadata as FileMetadataBody,
			FileMetadataRow as FileMetadata,
		},
	},
	Result,
	dev_log,
};
