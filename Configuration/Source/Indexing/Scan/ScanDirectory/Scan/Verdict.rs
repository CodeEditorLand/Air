//! # LibraryAir::Indexing::Scan::ScanDirectory::Scan::Verdict: what one candidate file's blocking validation decided

/// What one candidate file's blocking validation decided.
pub enum ScanVerdictEnum {
	/// Readable, within size limit and matching patterns, with its size.
	Indexed(std::path::PathBuf, u64),

	/// Over the configured size limit, with its size.
	Oversized(std::path::PathBuf, u64),

	/// Present but could not be opened for reading.
	Denied(std::path::PathBuf),

	/// Did not match the include patterns.
	Skipped,

	/// Metadata failed or the blocking task failed.
	Error,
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
