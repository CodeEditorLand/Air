//! # LibraryAir::Plugins::Runtime::PluginSandbox::Attach: map the sandbox policy onto the Hosted owned-lease limits
//!
//! ## Contract
//!
//! - `Fn(&Config) -> Result<Option<Hosted::Platform::Process::Ownership::Limits::Struct>>`:
//!   pure policy mapping (no OS calls, no child): a disabled config returns
//!   `Ok(None)`. On Windows an enabled config maps `Policy::WindowsLimits` onto
//!   the Hosted owned-lease limits: `Memory_Bytes` from the per-process and
//!   job-wide committed-memory caps (when the memory flags are set, `Some(0)`
//!   included), `CPU_Rate` from the hard CPU rate cap and
//!   `Die_On_Unhandled_Exception` from the always-set job flag; the Hosted
//!   owned lease creates the one Job Object at spawn with kill-on-close and
//!   never sets a breakaway flag. On Unix the pre-exec policy is already on the
//!   Hosted specification from `Prepare` and the Hosted owned lease owns the
//!   process group, so there are no lease limits (`Ok(None)`). On other targets
//!   an enabled config is refused. `LoadedPlugin::Spawn` places the result on
//!   `Hosted::Process::Specification::Ownership_Limits`.
//!
//! ## Limits
//!
//! - The mapping is data only: when the Hosted lease cannot attach the limits,
//!   `Hosted::Process::Spawn::Live` kills and reaps the child and the plugin
//!   spawn fails; Air never runs the child unconfined.
//! - Windows job limits only; Unix and macOS limits stay on the Hosted
//!   specification from `Prepare`.

/// Map the sandbox policy onto the Hosted owned-lease limits.
///
/// # Errors
///
/// Returns `AirError::Plugin` when the sandbox is enabled on a target without
/// an implemented OS sandbox.
pub fn Fn(
	Config: &PluginSandboxConfig,
) -> Result<Option<Hosted::Platform::Process::Ownership::Limits::Struct>> {
	#[cfg(windows)]
	{
		use crate::Plugins::Runtime::PluginSandbox::Policy::WindowsLimits;

		let Some(Policy_Limits) = WindowsLimits::Fn(Config) else {
			return Ok(None);
		};

		let Memory_Capped = Policy_Limits.LimitFlags
			& (WindowsLimits::JOB_OBJECT_LIMIT_PROCESS_MEMORY
				| WindowsLimits::JOB_OBJECT_LIMIT_JOB_MEMORY)
			!= 0;

		let Die_On_Unhandled_Exception = Policy_Limits.LimitFlags
			& WindowsLimits::JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION
			!= 0;

		return Ok(Some(
			Hosted::Platform::Process::Ownership::Limits::Struct {
				Memory_Bytes: Memory_Capped
					.then_some(Policy_Limits.ProcessMemoryLimit),

				CPU_Rate: Policy_Limits.CPURate,

				Die_On_Unhandled_Exception,
			},
		));
	}

	#[cfg(unix)]
	{
		let _ = Config;

		return Ok(None);
	}

	#[cfg(not(any(windows, unix)))]
	{
		if Config.enabled {
			return Err(AirError::Plugin(
				"Sandbox is not supported on this platform".to_string(),
			));
		}

		return Ok(None);
	}
}

use crate::{
	Plugins::Runtime::PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
	Result,
};

#[cfg(not(any(windows, unix)))]
use crate::AirError;
