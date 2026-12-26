impl Struct {

	/// Return the first incomplete, non-cancelled download session whose URL
	/// matches `download_url`.
	pub(crate) fn ResumableSession(
		&self,

		download_url:&str,
	) -> Option<DownloadSession> {
		let mut Sessions:Vec<DownloadSession> = Vec::new();

		let _ = self.download_sessions.scan::<String, ()>(.., |_, session| {
			Sessions.push(session.clone());

			std::ops::ControlFlow::Continue(())
		});

		SelectResumableSession(Sessions.iter(), download_url).cloned()
	}
}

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

use crate::{
	AirError,
	Configuration::ConfigurationManager,
	Result,
	Updates::{
		Contract::{
			PackageFormat::PackageFormat,
			PlatformConfig::PlatformConfig,
			PlatformMetadata::Struct as PlatformMetadata,
			UpdateChannel::Enum as UpdateChannel,
			UpdateInfo::Struct as UpdateInfo,
			UpdateStatus::Struct as UpdateStatus,
			UpdateTelemetry::Struct as UpdateTelemetry,
		},
		Lifecycle::{
			DownloadSession::DownloadSession,
			InstallationStatus::Enum as InstallationStatus,
			RollbackHistory::Struct as RollbackHistory,
			RollbackState::Struct as RollbackState,
		},
		Manager::UpdateManager::{
			SelectResumableSession::Fn as SelectResumableSession,
			Struct,
		},
	},
	dev_log,
};
