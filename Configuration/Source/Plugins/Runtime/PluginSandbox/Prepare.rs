/// Build the `tokio::process::Command` that spawns `Main` with the sandbox
/// pre-configuration for this host OS.
///
/// A disabled config yields a plain command with no hooks. On Unix an enabled
/// config starts the child in its own process group and installs a `pre_exec`
/// hook that applies `RLIMIT_AS` from `MaxMemoryMb` and, on Linux/Android,
/// `PR_SET_PDEATHSIG(SIGKILL)`. On macOS an enabled config additionally wraps
/// the entry in `/usr/bin/sandbox-exec -p <profile> <main>`. On Windows an
/// enabled config adds nothing here; the Job Object is attached after spawn by
/// `Attach::Fn`.
///
/// # Errors
///
/// Returns `AirError::Plugin` when an enabled macOS config cannot produce a
/// sandbox profile.
pub fn Fn(
	Main:&Path,

	Config:&PluginSandboxConfig,
) -> Result<tokio::process::Command> {
	#[cfg(unix)]
	{
		if !Config.enabled {
			return Ok(tokio::process::Command::new(Main));
		}

		#[cfg(target_os = "macos")]
		let mut Command = {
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

			let mut Wrapped =
				tokio::process::Command::new("/usr/bin/sandbox-exec");

			Wrapped.arg("-p").arg(&Profile).arg(Main);

			Wrapped
		};

		#[cfg(not(target_os = "macos"))]
		let mut Command = tokio::process::Command::new(Main);

		// Own process group so Stop and the timeout kill the whole group.
		Command.process_group(0);

		let MemoryBytes =
			crate::Plugins::Runtime::PluginSandbox::Policy::MemoryBytes::Fn(
				Config.MaxMemoryMb,
			);

		// SAFETY: the closure runs in the child between fork and exec and only
		// calls async-signal-safe libc limit/prctl functions on values captured
		// by copy.
		unsafe {
			Command.pre_exec(move || {
				#[cfg(any(target_os = "linux", target_os = "android"))]
				{
					// Kill the child if the host Air process dies.
					if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) != 0 {
						return Err(std::io::Error::last_os_error());
					}
				}

				if let Some(Bytes) = MemoryBytes {
					let Limit =
						Bytes.min(libc::rlim_t::MAX as usize) as libc::rlim_t;

					let Rlimit =
						libc::rlimit { rlim_cur:Limit, rlim_max:Limit };

					if libc::setrlimit(libc::RLIMIT_AS, &Rlimit) != 0 {
						return Err(std::io::Error::last_os_error());
					}
				}

				Ok(())
			});
		}

		return Ok(Command);
	}

	#[cfg(windows)]
	{
		let _ = Config;

		Ok(tokio::process::Command::new(Main))
	}

	#[cfg(not(any(unix, windows)))]
	{
		let _ = Config;

		Ok(tokio::process::Command::new(Main))
	}
}

use std::path::Path;

use crate::{
	AirError,
	Plugins::Runtime::PluginSandboxConfig::Struct as PluginSandboxConfig,
	Result,
};
