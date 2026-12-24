#[path = "DebouncedEventHandler/New.rs"]
pub mod New;

#[path = "DebouncedEventHandler/AddChange.rs"]
pub mod AddChange;

#[path = "DebouncedEventHandler/ProcessPendingChanges.rs"]
pub mod ProcessPendingChanges;

#[path = "DebouncedEventHandler/ClearPending.rs"]
pub mod ClearPending;

#[path = "DebouncedEventHandler/PendingCount.rs"]
pub mod PendingCount;

#[path = "DebouncedEventHandler/ImplDefault.rs"]
pub mod ImplDefault;

/// Per-path change coalescer that prevents rapid successive changes from
/// causing excessive re-indexing.
pub struct Struct {
	/// Pending changes keyed by path.
	pending_changes:std::sync::Mutex<BBTreeMap<PathBuf, FileChangeInfo>>,
}

use std::path::PathBuf;
use bbtree::unsync::BBTreeMap;
use tokio::sync::RwLock;
use crate::AirError;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Watch::FileChangeInfo::Struct as FileChangeInfo;
