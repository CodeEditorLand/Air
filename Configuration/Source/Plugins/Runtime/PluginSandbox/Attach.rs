//! # LibraryAir::Plugins::Runtime::PluginSandbox::Attach: attach the host OS sandbox to a freshly spawned plugin child

/// Attach the host OS sandbox to a freshly spawned plugin child.
///
/// On Windows an enabled config creates a Job Object from
/// `Policy::WindowsLimits` and assigns the child's process handle
/// (`Hosted::Process::Child::Raw_Handle`) to it; on Unix it records
/// `Hosted::Process::Child::PID()` as the process-group token; on other
/// targets an enabled config is refused. A disabled config returns
/// `Ok(None)`.
///
/// # Errors
///
/// Returns `AirError::Plugin` when the sandbox is enabled but cannot be
/// attached (missing process handle, a failed Job Object call, or an
/// unsupported platform).
pub fn Fn(
	Child: &Hosted::Process::Child,

	Config: &PluginSandboxConfig,
) -> Result<Option<Arc<Guard>>> {
	#[cfg(windows)]
	{
		use crate::Plugins::Runtime::PluginSandbox::{
			Policy::WindowsLimits,
			Windows,
		};

		if WindowsLimits::Fn(Config).is_none() {
			return Ok(None);
		}

		return Ok(Some(Arc::new(Windows::PluginSandboxWindows::Create(
			Config,
			Child.Raw_Handle().ok_or_else(|| {
				AirError::Plugin(
				"Sandbox cannot attach a job object: the plugin child has no \
				 live process handle"
					.to_string(),
			)
			})? as usize,
		)?)));
	}

	#[cfg(unix)]
	{
		if !Config.enabled {
			return Ok(None);
		}

		let PID = Child.PID();

		let PID = i32::try_from(PID).map_err(|_| {
			AirError::Plugin(format!(
				"Sandbox cannot track the plugin child: process id {} is out \
				 of range",
				PID
			))
		})?;

		return Ok(Some(Arc::new(
			crate::Plugins::Runtime::PluginSandbox::Unix::PluginSandboxUnix {
				pid: PID,
			},
		)));
	}

	#[cfg(not(any(windows, unix)))]
	{
		let _ = Child;

		if Config.enabled {
			return Err(AirError::Plugin(
				"Sandbox is not supported on this platform".to_string(),
			));
		}

		return Ok(None);
	}
}

use std::sync::Arc;

use crate::{
	AirError,
	Plugins::Runtime::{
		PluginSandbox::Guard,
		PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
	},
	Result,
};
