use std::path::PathBuf;
use bbtree::unsync::BBTreeMap;
use tokio::sync::RwLock;
use crate::AirError;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Watch::FileChangeInfo::Struct as FileChangeInfo;

pub mod New;

pub mod AddChange;

pub mod ProcessPendingChanges;

pub mod ClearPending;

pub mod PendingCount;

pub mod ImplDefault;

/// Per-path change coalescer that prevents rapid successive changes from
/// causing excessive re-indexing.
pub struct Struct {
	/// Pending changes keyed by path.
	pending_changes:std::sync::Mutex<BBTreeMap<PathBuf, FileChangeInfo>>,
}
