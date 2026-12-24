/// Return whether the file path contains `path_filter` and the metadata's
/// language equals `language_filter` (exact, case-sensitive) when either is
/// given.
///
/// On Windows both sides are matched with `/` separators, so a filter written
/// as `src/test` matches the native `src\test` path. Unix matching is
/// unchanged (a backslash there is an ordinary filename character).
pub fn Fn(
	file_path:&PathBuf,

	metadata:&FileMetadata,

	path_filter:Option<&str>,

	language_filter:Option<&str>,
) -> bool {
	// Check path filter
	match path_filter {
		Some(search_path) => {
			let path_text = file_path.to_string_lossy();

			let matched = if cfg!(windows) {
				let filter_text = search_path.replace('\\', "/");

				path_text.replace('\\', "/").contains(filter_text.as_str())
			} else {
				path_text.contains(search_path)
			};

			if !matched {
				return false;
			}
		},

		None => {},
	}

	// Check language filter
	match language_filter {
		Some(lang) => {
			if metadata.language.as_deref() != Some(lang) {
				return false;
			}
		},

		None => {},
	}

	true
}

use std::path::PathBuf;
use regex::Regex;
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Result;
use crate::dev_log;
