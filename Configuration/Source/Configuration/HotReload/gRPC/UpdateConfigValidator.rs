//! # LibraryAir::Configuration::HotReload::gRPC::UpdateConfigValidator: validator for the updates section: an `https://` server URL that parses when enabled, and `CheckIntervalHours` in `[1, 168]`

pub mod ImplConfigValidator;

/// Validator for the updates section: an `https://` server URL that parses
/// when enabled, and `CheckIntervalHours` in `[1, 168]`.
pub struct UpdateConfigurationValidator;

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

use crate::{AirError, Result, dev_log};
