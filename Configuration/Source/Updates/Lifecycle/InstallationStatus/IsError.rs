//! # LibraryAir::Updates::Lifecycle::InstallationStatus::IsError: check if the current status represents an error

impl LifecycleInstallationStatus {
	/// Check if the current status represents an error.
	pub fn IsError(&self) -> bool {
		matches!(self, InstallationStatus::Failed(_))
	}
}

use serde::{Deserialize, Serialize};

use crate::Updates::Lifecycle::InstallationStatus::{
	LifecycleInstallationStatus,
	LifecycleInstallationStatus as InstallationStatus,
};
