impl Struct {

	/// Return the seven built-in validators: gRPC, auth, update, downloader,
	/// indexing, logging and performance.
	pub(crate) fn DefaultValidators() -> Vec<Box<dyn ConfigValidator>> {
		vec![
			Box::new(gRPCConfigValidator),

			Box::new(AuthConfigValidator),

			Box::new(UpdateConfigValidator),

			Box::new(DownloadConfigValidator),

			Box::new(IndexingConfigValidator),

			Box::new(LoggingConfigValidator),

			Box::new(PerformanceConfigValidator),
		]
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
	Configuration::HotReload::{
		Config::{
			ConfigHotReload::Struct,
			ConfigValidator::Trait as ConfigValidator,
		},
		GRPC::{
			AuthConfigValidator::Struct as AuthConfigValidator,
			DownloadConfigValidator::Struct as DownloadConfigValidator,
			GRPCConfigValidator::Struct as gRPCConfigValidator,
			IndexingConfigValidator::Struct as IndexingConfigValidator,
			LoggingConfigValidator::Struct as LoggingConfigValidator,
			PerformanceConfigValidator::Struct as PerformanceConfigValidator,
			UpdateConfigValidator::Struct as UpdateConfigValidator,
		},
	},
	Result,
	dev_log,
};
