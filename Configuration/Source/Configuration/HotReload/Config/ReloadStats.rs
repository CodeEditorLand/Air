use std::{
	path::{Path, PathBuf},
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
	time::{Duration, Instant},
};
use serde::{Deserialize, Serialize};
use tokio::{
	fs,
	sync::{RwLock, broadcast, mpsc},
	time::sleep,
};
use notify::{
	Event,
	EventKind,
	RecommendedWatcher,
	RecursiveMode,
	Result as NotifyResult,
	Watcher,
};
use chrono::{DateTime, Utc};
use crate::AirError;
use crate::Configuration::AirConfiguration::Struct;
use crate::Result;
use crate::dev_log;

/// Reload statistics for monitoring.
#[derive(Debug, Clone, Default)]
pub struct Struct {
	/// Every `Reload` call, including retries inside one call.
	total_attempts:u64,

	/// Reloads that succeeded.
	successful_reloads:u64,

	/// Reloads that exhausted their retries.
	failed_reloads:u64,

	/// Validator rejections.
	validation_errors:u64,

	/// Read or parse failures.
	parse_errors:u64,

	/// Rollbacks performed.
	rollback_attempts:u64,

	/// Last error message recorded.
	last_error:Option<String>,
}
