use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};
use bbtree::BBTreeMap;
use serde::{Deserialize, Serialize};
use tokio::{
	sync::{Mutex, RwLock},
	time::sleep,
};
use sha2::{Digest, Sha256};
use uuid::Uuid;
use md5;
use crate::AirError;
use crate::ApplicationState::ApplicationState::Struct;
use crate::Configuration::ConfigurationManager;
use crate::Result;
use crate::dev_log;
use crate::Updates::Lifecycle::DownloadSession::DownloadSession;
use crate::Updates::Lifecycle::InstallationStatus::Enum as InstallationStatus;
use crate::Updates::Contract::PackageFormat::PackageFormat;
use crate::Updates::Contract::PlatformConfig::PlatformConfig;
use crate::Updates::Contract::PlatformMetadata::Struct as PlatformMetadata;
use crate::Updates::Lifecycle::RollbackHistory::Struct as RollbackHistory;
use crate::Updates::Lifecycle::RollbackState::Struct as RollbackState;
use crate::Updates::Contract::UpdateChannel::Enum as UpdateChannel;
use crate::Updates::Contract::UpdateInfo::Struct as UpdateInfo;
use crate::Updates::Contract::UpdateStatus::Struct as UpdateStatus;
use crate::Updates::Contract::UpdateTelemetry::Struct as UpdateTelemetry;
use crate::Updates::Manager::UpdateManager::SelectResumableSession::Fn as SelectResumableSession;
use crate::Updates::Manager::UpdateManager::Struct;

impl Struct {
	/// Return the first incomplete, non-cancelled download session whose URL
	/// matches `download_url`.
	fn ResumableSession(&self, download_url:&str) -> Option<DownloadSession> {
		let mut Sessions:Vec<DownloadSession> = Vec::new();

		let _ = self.download_sessions.scan::<String, ()>(.., |_, session| {
			Sessions.push(session.clone());

			std::ops::ControlFlow::Continue(())
		});

		SelectResumableSession(Sessions.iter(), download_url).cloned()
	}
}
