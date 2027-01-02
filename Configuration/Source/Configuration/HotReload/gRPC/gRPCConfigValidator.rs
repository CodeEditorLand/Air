//! # LibraryAir::Configuration::HotReload::gRPC::gRPCConfigValidator: validator for the gRPC section: bind address form, `MaxConnections` in `[10, 10000]` and `RequestTimeoutSecs` in `[1, 3600]`

pub mod ImplConfigValidator;

/// Validator for the gRPC section: bind address form, `MaxConnections` in
/// `[10, 10000]` and `RequestTimeoutSecs` in `[1, 3600]`.
pub struct gRPCConfigurationValidator;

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
