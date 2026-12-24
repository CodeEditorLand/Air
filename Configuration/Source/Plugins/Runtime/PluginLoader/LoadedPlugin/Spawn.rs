impl Struct {
	/// Spawns `main` when no child is running; an already-running child is
	/// left alone and an exited child is replaced.
	pub async fn Spawn(&self) -> Result<()> {
		if self.kind != Main_Kind::Executable {
			return Err(self.Unexecutable());
		}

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

		let mut Child = tokio::process::Command::new(&self.main)
			.current_dir(Directory)
			.env("AIR_PLUGIN_ID", &self.metadata.id)
			.env("AIR_PLUGIN_MANIFEST", &self.manifest)
			.stdin(Stdio::null())
			.stdout(Stdio::piped())
			.stderr(Stdio::piped())
			.spawn()
			.map_err(|Error| {
				AirError::Plugin(format!(
					"plugin '{}' main '{}' failed to start: {Error}",
					self.metadata.id,
					self.main.display()
				))
			})?;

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
use crate::AirError;
use crate::Plugins::Contract::Plugin::Trait as Plugin;
use crate::Plugins::Model::PluginDiscoveryResult::Struct as PluginDiscoveryResult;
use crate::Plugins::Contract::PluginHooks::Trait as PluginHooks;
use crate::Plugins::Contract::PluginManifest::Struct as PluginManifest;
use crate::Plugins::Contract::PluginMetadata::Struct as PluginMetadata;
use crate::Plugins::Runtime::PluginSandboxConfig::Struct as PluginSandboxConfig;
use crate::Result;
use crate::dev_log;
use crate::Plugins::Runtime::PluginLoader::CaptureStream::Fn as Capture_Stream;
use crate::Plugins::Runtime::PluginLoader::MainKind::Enum as Main_Kind;
use crate::Plugins::Runtime::PluginLoader::LoadedPlugin::Struct;
