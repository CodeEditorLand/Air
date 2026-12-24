impl Enum {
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
use crate::Updates::Lifecycle::InstallationStatus::Enum;
use crate::Updates::Lifecycle::InstallationStatus::Enum as InstallationStatus;
