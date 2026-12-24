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
use crate::Configuration::HotReload::GRPC::AuthConfigValidator::Struct as AuthConfigValidator;
use crate::Configuration::HotReload::Config::ConfigValidator::Trait as ConfigValidator;
use crate::Configuration::HotReload::GRPC::DownloadConfigValidator::Struct as DownloadConfigValidator;
use crate::Configuration::HotReload::GRPC::IndexingConfigValidator::Struct as IndexingConfigValidator;
use crate::Configuration::HotReload::GRPC::LoggingConfigValidator::Struct as LoggingConfigValidator;
use crate::Configuration::HotReload::GRPC::PerformanceConfigValidator::Struct as PerformanceConfigValidator;
use crate::Configuration::HotReload::GRPC::UpdateConfigValidator::Struct as UpdateConfigValidator;
use crate::Configuration::HotReload::GRPC::GRPCConfigValidator::Struct as gRPCConfigValidator;
use crate::Configuration::HotReload::Config::ConfigHotReload::Struct;

impl Struct {
	/// Return the seven built-in validators: gRPC, auth, update, downloader,
	/// indexing, logging and performance.
	fn DefaultValidators() -> Vec<Box<dyn ConfigValidator>> {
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
