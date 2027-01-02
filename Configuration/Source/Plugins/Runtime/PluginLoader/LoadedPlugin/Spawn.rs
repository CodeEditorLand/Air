//! # LibraryAir::Plugins::Runtime::PluginLoader::LoadedPlugin::Spawn: spawns `main` when no child is running; an already-running child is left alone and an exited child is replaced

impl PluginLoaderLoadedPlugin {
	/// Spawns `main` when no child is running; an already-running child is
	/// left alone and an exited child is replaced.
	///
	/// The effective sandbox configuration (`SandboxConfig`, default enabled)
	/// is applied to every spawn: `PluginSandbox::Prepare` builds the
	/// `Hosted::Process::Specification` with the sandbox policy fields (Unix
	/// `Process_Group`, `RLIMIT_AS` `Memory_Limit_Bytes` and Linux/Android
	/// `Parent_Death_Signal`, macOS `sandbox-exec` `Sandbox_Profile`) and the
	/// child is spawned through `Hosted::Process::Spawn::Live` under an owned
	/// lease. `PluginSandbox::Attach` then binds the child to its OS guard (a
	/// Windows Job Object with memory/CPU limits and kill-on-job-close, or a
	/// Unix process-group token). When `TimeoutSecs` is set and the guard is
	/// live, a background timer calls `Terminate` after that many seconds,
	/// killing the whole job or process group. If the sandbox cannot be
	/// attached the child is killed and reaped before the error is returned,
	/// so a sandboxed plugin never keeps running unconfined.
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
			match Child.Try_Wait() {
				Ok(Some(Outcome)) => {
					let Code = Exit_Text(&Outcome);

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

		let mut Specification = Prepare::Fn(&self.main, &Sandbox)?;

		Specification.WorkingDirectory = Some(Directory.to_path_buf());

		Specification.Environment = vec![
			(String::from("AIR_PLUGIN_ID"), self.metadata.id.clone()),
			(
				String::from("AIR_PLUGIN_MANIFEST"),
				self.manifest.to_string_lossy().into_owned(),
			),
		];

		Specification.Stdin = Hosted::Process::Stdin::Null;

		Specification.Stdout = Hosted::Process::Output::Capture;

		Specification.Stderr = Hosted::Process::Output::Capture;

		let mut Child = Hosted::Process::Spawn::Live(
			&Specification,
			Hosted::Platform::Process::Ownership::Policy::Enum::Owned,
			None,
		)
		.map_err(|Error| {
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
				Child.Terminate();

				let _ = Child.Wait().await;

				return Err(Error);
			},
		};

		if let Ok(Some(Stdout)) = Child.Take_Stdout_Async() {
			Capture_Stream(
				Stdout,
				"stdout",
				self.metadata.id.clone(),
				Arc::clone(&self.output),
			);
		}

		if let Ok(Some(Stderr)) = Child.Take_Stderr_Async() {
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

				Hosted::Execution::Spawn::Owned(
					Hosted::Execution::Lane::ExecutionLane::Background,
					async move {
						tokio::time::sleep(std::time::Duration::from_secs(
							TimeoutSecs,
						))
						.await;

						if let Some(Live) = Weak.upgrade() {
							A!(Live.Terminate() |> Best_Effort(|Error| dev_log!(
								"extensions",

								"error: [Plugin {}] sandbox timeout could not \
								 terminate the process: {}",
								PluginID,

								Error
							)));
						}
					},
				)
				.expect("Hosted::Execution spawn requires a Tokio runtime");
			}
		}

		*self.sandbox_guard.lock().await = SandboxGuard;

		*Guard = Some(Child);

		Ok(())
	}
}

/// Renders one settled Hosted process outcome as the recorded `lastExit` text.
pub(super) fn Exit_Text(Outcome: &Hosted::Process::Outcome) -> String {
	match Outcome.ExitCode {
		Some(Code) => format!("exit status: {Code}"),

		None => format!("exit status: {:?}", Outcome.Status),
	}
}

use std::{
	collections::VecDeque,
	path::{Path, PathBuf},
	sync::Arc,
};

use async_trait::async_trait;

use crate::{
	AirError,
	Plugins::{
		Contract::{
			Plugin::ContractPlugin as Plugin,
			PluginHooks::ContractPluginHooks as PluginHooks,
			PluginManifest::ContractPluginManifest as PluginManifest,
			PluginMetadata::ContractPluginMetadata as PluginMetadata,
		},
		Model::PluginDiscoveryResult::ModelPluginDiscoveryResult as PluginDiscoveryResult,
		Runtime::{
			PluginLoader::{
				CaptureStream::Fn as Capture_Stream,
				LoadedPlugin::PluginLoaderLoadedPlugin,
				MainKind::PluginLoaderMainKind as Main_Kind,
			},
			PluginSandbox::{Attach, Prepare},
			PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
		},
	},
	Result,
	dev_log,
};
