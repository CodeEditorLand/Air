//! # LibraryAir::Indexing::Scan::ScanDirectory::Scan::MatchesPatterns: return whether the file name matches any pattern, or `true` when `patterns` is empty

/// Return whether the file name matches any pattern, or `true` when
/// `patterns` is empty.
pub fn Fn(file_path: &std::path::Path, patterns: &[String]) -> bool {
	if patterns.is_empty() {
		return true;
	}

	let file_name = A!(file_path.file_name() |> Default |> Lossy);

	for pattern in patterns {
		if MatchesPattern(&file_name, pattern) {
			return true;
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
