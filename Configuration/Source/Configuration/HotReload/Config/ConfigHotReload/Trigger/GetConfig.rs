impl Struct {

	/// Clone the active configuration.
	pub async fn GetConfig(&self) -> AirConfig {
		self.active_config.read().await.clone()
	}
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

use crate::{
	AirError,
	Configuration::{
		AirConfiguration::Struct as AirConfig,
		HotReload::Config::ConfigHotReload::Struct,
	},
	Result,
	dev_log,
};
