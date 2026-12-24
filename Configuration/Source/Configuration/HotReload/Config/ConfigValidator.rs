/// Configuration validation trait.
pub trait Trait: Send + Sync {
	/// Validate a configuration.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` describing the rejected field.
	fn validate(&self, config:&Struct) -> Result<()>;

	/// Validator name, used in logs and error messages.
	fn name(&self) -> &str;

	/// Priority; higher validators run first.
	fn priority(&self) -> u32 { 0 }
}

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
