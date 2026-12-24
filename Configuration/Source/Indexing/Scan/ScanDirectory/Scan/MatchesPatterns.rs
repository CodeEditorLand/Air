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
use crate::AirError;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Scan::ScanDirectory::Matches::MatchesPattern::Fn as MatchesPattern;

/// Return whether the file name matches any pattern, or `true` when
/// `patterns` is empty.
pub fn Fn(file_path:&std::path::Path, patterns:&[String]) -> bool {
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
