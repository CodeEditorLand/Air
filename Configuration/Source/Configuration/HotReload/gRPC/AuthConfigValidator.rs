//! # LibraryAir::Configuration::HotReload::gRPC::AuthConfigValidator: validator for the authentication section: credentials path non-empty and free of `..` when enabled; `TokenExpirationHours` in `[1, 8760]` and `MaxSessions` in `[1, 1000]`

pub mod ImplConfigValidator;

/// Validator for the authentication section: credentials path non-empty and
/// free of `..` when enabled; `TokenExpirationHours` in `[1, 8760]` and
/// `MaxSessions` in `[1, 1000]`.
pub struct AuthConfigurationValidator;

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
