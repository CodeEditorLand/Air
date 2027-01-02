//! # LibraryAir::Indexing::Scan::ScanDirectory::Matches::MatchesPattern: match `filename` against `pattern`: a `*.ext` pattern checks `ends_with(ext)`, any other pattern checks equality

/// Match `filename` against `pattern`: a `*.ext` pattern checks
/// `ends_with(ext)`, any other pattern checks equality.
pub fn Fn(filename: &str, pattern: &str) -> bool {
	if pattern.starts_with("*.") {
		filename.ends_with(&pattern[2..])
	} else {
		filename == pattern
	}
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
	Indexing::State::CreateState::Contract::FileIndex::{
		ContractFileIndex as FileIndexBody,
		FileIndexRow as FileIndex,
	},
	Result,
	dev_log,
};
