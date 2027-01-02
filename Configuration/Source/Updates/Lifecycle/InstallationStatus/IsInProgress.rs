//! # LibraryAir::Updates::Lifecycle::InstallationStatus::IsInProgress: check if the current status represents progress

impl LifecycleInstallationStatus {
	/// Check if the current status represents progress.
	pub fn IsInProgress(&self) -> bool {
		matches!(
			self,
			InstallationStatus::CheckingPrerequisites
				| InstallationStatus::Downloading
				| InstallationStatus::VerifyingSignature
				| InstallationStatus::VerifyingChecksums
				| InstallationStatus::Staging
				| InstallationStatus::CreatingBackup
				| InstallationStatus::Installing
		)
	}
}

use serde::{Deserialize, Serialize};

use crate::Updates::Lifecycle::InstallationStatus::{
	LifecycleInstallationStatus,
	LifecycleInstallationStatus as InstallationStatus,
};
