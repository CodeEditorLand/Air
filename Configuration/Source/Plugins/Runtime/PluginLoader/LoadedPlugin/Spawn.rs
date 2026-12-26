impl Struct {
	/// Spawns `main` when no child is running; an already-running child is
	/// left alone and an exited child is replaced.
	///
	/// The effective sandbox configuration (`SandboxConfig`, default enabled)
	/// is applied to every spawn: `PluginSandbox::Prepare` builds the command
	/// with the platform pre-configuration (Unix `RLIMIT_AS` and process
	/// group, macOS `sandbox-exec` profile) and `PluginSandbox::Attach` binds
	/// the child to its OS guard (a Windows Job Object with memory/CPU limits
	/// and kill-on-job-close, or a Unix process-group token). When
	/// `TimeoutSecs` is set and the guard is live, a background timer calls
	/// `Terminate` after that many seconds, killing the whole job or process
	/// group. If the sandbox cannot be attached the child is killed and reaped
	/// before the error is returned, so a sandboxed plugin never keeps running
	/// unconfined.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` when `main` is not an executable, the child
	/// cannot be spawned, or the sandbox cannot be prepared or attached.
	pub async fn Spawn(&self) -> Result<()> {
		if self.kind != Main_Kind::Executable {
			return Err(self.Unexecutable());
		}

		let Sandbox = self.SandboxConfig();

		let mut Guard = self.child.lock().await;

		if let Some(Child) = Guard.as_mut() {
			match Child.try_wait() {
				Ok(Some(Status)) => {
					let Code = Status.to_string();

					dev_log!(
						"extensions",
						"error: [Plugin {}] main process exited: {}",
						self.metadata.id,
						Code
					);

					*self.last_exit.lock().await = Some(Code);

					*Guard = None;

					*self.sandbox_guard.lock().await = None;
				},

				Ok(None) => return Ok(()),

				Err(Error) => {
					return Err(AirError::Plugin(format!(
						"plugin '{}' main process state could not be read: {Error}",
						self.metadata.id
					)));
				},
			}
		}

		let Directory = self.main.parent().unwrap_or_else(|| Path::new("."));

		let mut Command = Prepare::Fn(&self.main, &Sandbox)?;

		Command
			.current_dir(Directory)
			.env("AIR_PLUGIN_ID", &self.metadata.id)
			.env("AIR_PLUGIN_MANIFEST", &self.manifest)
			.stdin(Stdio::null())
			.stdout(Stdio::piped())
			.stderr(Stdio::piped());

		let mut Child = Command.spawn().map_err(|Error| {
			AirError::Plugin(format!(
				"plugin '{}' main '{}' failed to start: {Error}",
				self.metadata.id,
				self.main.display()
			))
		})?;

		let SandboxGuard = match Attach::Fn(&Child, &Sandbox) {
			Ok(SandboxGuard) => SandboxGuard,

			Err(Error) => {
				// Never leave an unconfined child running when the sandbox
				// could not be applied.
				let _ = Child.start_kill();

				let _ = Child.wait().await;

				return Err(Error);
			},
		};

		if let Some(Stdout) = Child.stdout.take() {
			Capture_Stream(
				Stdout,
				"stdout",
				self.metadata.id.clone(),
				Arc::clone(&self.output),
			);
		}

		if let Some(Stderr) = Child.stderr.take() {
			Capture_Stream(
				Stderr,
				"stderr",
				self.metadata.id.clone(),
				Arc::clone(&self.output),
			);
		}

		if let Some(Live) = SandboxGuard.as_ref() {
			if let Some(TimeoutSecs) = Sandbox.TimeoutSecs {
				let Weak = Arc::downgrade(Live);

				let PluginID = self.metadata.id.clone();

				tokio::spawn(async move {
					tokio::time::sleep(std::time::Duration::from_secs(
						TimeoutSecs,
					))
					.await;

					if let Some(Live) = Weak.upgrade() {
						if let Err(Error) = Live.Terminate() {
							dev_log!(
								"extensions",
								"error: [Plugin {}] sandbox timeout could not \
								 terminate the process: {}",
								PluginID,
								Error
							);
						}
					}
				});
			}
		}

		*self.sandbox_guard.lock().await = SandboxGuard;

		*Guard = Some(Child);

		Ok(())
	}
}

use std::{
	collections::VecDeque,
	path::{Path, PathBuf},
	process::Stdio,
	sync::Arc,
};

use async_trait::async_trait;

use crate::{
	AirError,
	Plugins::{
		Contract::{
			Plugin::Trait as Plugin,
			PluginHooks::Trait as PluginHooks,
			PluginManifest::Struct as PluginManifest,
			PluginMetadata::Struct as PluginMetadata,
		},
		Model::PluginDiscoveryResult::Struct as PluginDiscoveryResult,
		Runtime::{
			PluginLoader::{
				CaptureStream::Fn as Capture_Stream,
				LoadedPlugin::Struct,
				MainKind::Enum as Main_Kind,
			},
			PluginSandbox::{Attach, Prepare},
			PluginSandboxConfig::Struct as PluginSandboxConfig,
		},
	},
	Result,
	dev_log,
};
