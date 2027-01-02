//! # LibraryAir::Updates::Lifecycle::InstallationStatus::IsCancellable: check if the current status allows cancellation

impl LifecycleInstallationStatus {
	/// Check if the current status allows cancellation.
	pub fn IsCancellable(&self) -> bool {
		matches!(
			self,
			InstallationStatus::Downloading
				| InstallationStatus::Paused
				| InstallationStatus::Staging
				| InstallationStatus::NotStarted
		)
	}
}

use serde::{Deserialize, Serialize};

use crate::Updates::Lifecycle::InstallationStatus::{
	LifecycleInstallationStatus,
	LifecycleInstallationStatus as InstallationStatus,
};
