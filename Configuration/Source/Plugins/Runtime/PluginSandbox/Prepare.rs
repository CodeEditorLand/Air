//! # LibraryAir::Plugins::Runtime::PluginSandbox::Prepare: build the `Hosted::Process::Specification` that spawns `Main` with the sandbox pre-configuration for this host OS

/// Build the `Hosted::Process::Specification` that spawns `Main` with the
/// sandbox pre-configuration for this host OS.
///
/// A disabled config yields the `Hosted::Process::Specification` defaults with
/// no sandbox limits. On Unix an enabled config sets `Process_Group` (the
/// Hosted command builder starts the child with `process_group(0)`),
/// `Memory_Limit_Bytes` from `MaxMemoryMb` (`RLIMIT_AS` in the child before
/// exec) and, on Linux/Android, `Parent_Death_Signal`
/// (`PR_SET_PDEATHSIG(SIGKILL)`). On macOS an enabled config additionally sets
/// `Sandbox_Profile` so the Hosted command builder wraps the entry in
/// `/usr/bin/sandbox-exec -p <profile> <main>`. An enabled config sets `Timeout`
/// from `TimeoutSecs` so the Hosted owned-lease watcher terminates the child
/// after that many seconds. On Windows an enabled config adds no pre-spawn
/// limits; the Windows Job Object limits are mapped by `Attach::Fn` onto the
/// Hosted owned lease (`Specification::Ownership_Limits`).
///
/// # Errors
///
/// Returns `AirError::Plugin` when an enabled macOS config cannot produce a
/// sandbox profile.
pub fn Fn(
	Main: &Path,

	Config: &PluginSandboxConfig,
) -> Result<Hosted::Process::Specification> {
	let mut Specification = Hosted::Process::Specification::New(Main);

	if !Config.enabled {
		return Ok(Specification);
	}

	Specification.Process_Group = true;

	Specification.Memory_Limit_Bytes =
		crate::Plugins::Runtime::PluginSandbox::Policy::MemoryBytes::Fn(
			Config.MaxMemoryMb,
		)
		.map(|Bytes| Bytes as u64);

	Specification.Timeout =
		crate::Plugins::Runtime::PluginSandbox::Policy::Timeout::Fn(
			Config.TimeoutSecs,
		);

	#[cfg(any(target_os = "linux", target_os = "android"))]
	{
		Specification.Parent_Death_Signal = true;
	}

	#[cfg(target_os = "macos")]
	{
		let Profile =
			crate::Plugins::Runtime::PluginSandbox::Policy::MacosProfile::Fn(
				&Main.to_string_lossy(),
				Config,
			)?
			.ok_or_else(|| {
				AirError::Plugin(
					"Sandbox profile is unavailable for an enabled sandbox"
						.to_string(),
				)
			})?;

		Specification.Sandbox_Profile = Some(Profile);
	}

	Ok(Specification)
}

use std::path::Path;

#[cfg(target_os = "macos")]
use crate::AirError;
use crate::{
	Plugins::Runtime::PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
	Result,
};
