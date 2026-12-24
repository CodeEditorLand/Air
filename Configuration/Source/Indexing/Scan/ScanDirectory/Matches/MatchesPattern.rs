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

/// Match `filename` against `pattern`: a `*.ext` pattern checks
/// `ends_with(ext)`, any other pattern checks equality.
pub fn Fn(filename:&str, pattern:&str) -> bool {
	if pattern.starts_with("*.") {
		filename.ends_with(&pattern[2..])
	} else {
		filename == pattern
	}
}
