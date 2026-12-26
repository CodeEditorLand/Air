impl Struct {

	/// Log the requested debounce delay. The field is not mutated: the
	/// processor captured its value when it was spawned, so changing it would
	/// need shared state.
	pub async fn SetDebounceDelay(&self, delay:Duration) {
		dev_log!("config", "[HotReload] Debounce delay set to {:?}", delay);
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
	Configuration::HotReload::Config::ConfigHotReload::Struct,
	Result,
	dev_log,
};
