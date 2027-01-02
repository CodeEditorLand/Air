//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::New::DefaultValidators: return the seven built-in validators: gRPC, auth, update, downloader, indexing, logging and performance

impl ConfigurationHotReload {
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
			ConfigHotReload::ConfigurationHotReload,
			ConfigValidator::ConfigurationValidator as ConfigValidator,
		},
		gRPC::{
			AuthConfigValidator::AuthConfigurationValidator as AuthConfigValidator,
			DownloadConfigValidator::DownloadConfigurationValidator as DownloadConfigValidator,
			IndexingConfigValidator::IndexingConfigurationValidator as IndexingConfigValidator,
			LoggingConfigValidator::LoggingConfigurationValidator as LoggingConfigValidator,
			PerformanceConfigValidator::PerformanceConfigurationValidator as PerformanceConfigValidator,
			UpdateConfigValidator::UpdateConfigurationValidator as UpdateConfigValidator,
			gRPCConfigValidator::gRPCConfigurationValidator as gRPCConfigValidator,
		},
	},
	Result,
	dev_log,
};
