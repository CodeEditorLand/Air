//! # LibraryAir::Indexing::Scan::ScanDirectory::Matches::MatchesExclude: return whether `path` is excluded by `patterns` relative to `root`

/// Return whether `path` is excluded by `patterns` relative to `root`.
///
/// A pattern matches the file name or any directory component of `path`
/// below `root` using `MatchesPattern` (`*.ext` checks a suffix, any other
/// pattern checks equality). An empty pattern list excludes nothing.
pub fn Fn(
	root: &std::path::Path,

	path: &std::path::Path,

	patterns: &[String],
) -> bool {
	if patterns.is_empty() {
		return false;
	}

	let relative = path.strip_prefix(root).unwrap_or(path);

	for pattern in patterns {
		if let Some(name) = relative.file_name().and_then(|each| each.to_str())
		{
			if MatchesPattern(name, pattern) {
				return true;
			}
		}

		for component in relative.components() {
			if let std::path::Component::Normal(part) = component {
				if MatchesPattern(&part.to_string_lossy(), pattern) {
					return true;
				}
			}
		}
	}

	false
}

use std::{
	path::Path,
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicU32, Ordering},
	},
};

use futures::StreamExt;
use tokio::sync::Semaphore;

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::{
		Scan::ScanDirectory::Matches::MatchesPattern::Fn as MatchesPattern,
		State::CreateState::Contract::FileIndex::{
			ContractFileIndex as FileIndexBody,
			FileIndexRow as FileIndex,
		},
	},
	Result,
	dev_log,
};
