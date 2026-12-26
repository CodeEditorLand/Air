/// Pick the first resumable session for `download_url`: incomplete, not
/// cancelled and matching the URL.
pub fn Fn<'a, I>(sessions:I, download_url:&str) -> Option<&'a DownloadSession>
where
	I: IntoIterator<Item = &'a DownloadSession>, {

	sessions.into_iter().find(|session| {
		!session.complete
			&& !session.cancelled
			&& session.download_url == download_url
	})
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
	},
	dev_log,
};
