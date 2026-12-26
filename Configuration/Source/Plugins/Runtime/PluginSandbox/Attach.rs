/// Attach the host OS sandbox to a freshly spawned plugin child.
///
/// On Windows an enabled config creates a Job Object from
/// `Policy::WindowsLimits` and assigns the child's process handle to it; on
/// Unix it records the child pid as the process-group token; on other targets
/// an enabled config is refused. A disabled config returns `Ok(None)`.
///
/// # Errors
///
/// Returns `AirError::Plugin` when the sandbox is enabled but cannot be
/// attached (missing process handle, a failed Job Object call, or an
/// unsupported platform).
pub fn Fn(
	Child:&tokio::process::Child,

	Config:&PluginSandboxConfig,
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

		let Handle = Child.raw_handle().ok_or_else(|| {
			AirError::Plugin(
				"Sandbox cannot attach a job object: the plugin child has no \
				 live process handle"
					.to_string(),
			)
		})?;

		let Job = Windows::Struct::Create(Config, Handle as usize)?;

		return Ok(Some(Arc::new(Job)));
	}

	#[cfg(unix)]
	{
		if !Config.enabled {
			return Ok(None);
		}

		let Pid = Child.id().ok_or_else(|| {
			AirError::Plugin(
				"Sandbox cannot track the plugin child: process id is \
				 unavailable"
					.to_string(),
			)
		})?;

		let Pid = i32::try_from(Pid).map_err(|_| {
			AirError::Plugin(format!(
				"Sandbox cannot track the plugin child: process id {} is out \
				 of range",
				Pid
			))
		})?;

		return Ok(Some(Arc::new(
			crate::Plugins::Runtime::PluginSandbox::Unix::Struct { pid:Pid },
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
		PluginSandboxConfig::Struct as PluginSandboxConfig,
	},
	Result,
};
