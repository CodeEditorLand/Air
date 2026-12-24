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

/// What one candidate file's blocking validation decided.
pub enum Enum {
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
