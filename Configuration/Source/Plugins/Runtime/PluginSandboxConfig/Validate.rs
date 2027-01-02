//! # LibraryAir::Plugins::Runtime::PluginSandboxConfig::Validate: validate the sandbox limits and access lists

impl PluginSandboxConfiguration {
	/// Validate the sandbox limits and access lists.
	///
	/// Refuses a zero `MaxMemoryMb`, a `MaxCPUPercent` that is not finite or
	/// outside `(0, 100]`, a zero `TimeoutSecs`, an `AllowedPaths` entry that
	/// is empty, contains a NUL byte or a `..` component, and a non-empty
	/// `AllowedPaths` while `FilesystemAllowed` is `false`. `None` caps are
	/// unbounded and accepted.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` for the first invalid field.
	pub fn Validate(&self) -> Result<()> {
		if let Some(MaxMemoryMb) = self.MaxMemoryMb {
			if MaxMemoryMb == 0 {
				return Err(AirError::Plugin(
					"Sandbox MaxMemoryMb must be greater than 0".to_string(),
				));
			}
		}

		if let Some(MaxCPUPercent) = self.MaxCPUPercent {
			if !MaxCPUPercent.is_finite()
				|| MaxCPUPercent <= 0.0
				|| MaxCPUPercent > 100.0
			{
				return Err(AirError::Plugin(
					"Sandbox MaxCPUPercent must be finite and in (0, 100]"
						.to_string(),
				));
			}
		}

		if let Some(TimeoutSecs) = self.TimeoutSecs {
			if TimeoutSecs == 0 {
				return Err(AirError::Plugin(
					"Sandbox TimeoutSecs must be greater than 0".to_string(),
				));
			}
		}

		for path in &self.AllowedPaths {
			if path.trim().is_empty() {
				return Err(AirError::Plugin(
					"Sandbox AllowedPaths cannot contain an empty path"
						.to_string(),
				));
			}

			if path.contains('\0') {
				return Err(AirError::Plugin(
					"Sandbox AllowedPaths contains a NUL byte".to_string(),
				));
			}

			if std::path::Path::new(path)
				.components()
				.any(|part| matches!(part, std::path::Component::ParentDir))
			{
				return Err(AirError::Plugin(format!(
					"Sandbox AllowedPaths entry contains '..': {}",
					path
				)));
			}
		}

		if !self.FilesystemAllowed && !self.AllowedPaths.is_empty() {
			return Err(AirError::Plugin(
				"Sandbox AllowedPaths requires FilesystemAllowed".to_string(),
			));
		}

		Ok(())
	}
}

use serde::{Deserialize, Serialize};

use crate::{
	AirError,
	Plugins::Runtime::PluginSandboxConfig::PluginSandboxConfiguration,
	Result,
};
