#[async_trait]
impl Plugin for Struct {
	fn metadata(&self) -> &PluginMetadata { &self.metadata }

	/// Return the effective sandbox configuration; `None` means the default
	/// (enabled) configuration.
	fn SandboxConfig(&self) -> PluginSandboxConfig {
		self.sandbox
			.lock()
			.ok()
			.and_then(|Stored| (*Stored).clone())
			.unwrap_or_default()
	}

	/// Store the host's effective sandbox configuration before loading.
	fn SetSandboxConfig(&self, config:PluginSandboxConfig) {
		if let Ok(mut Stored) = self.sandbox.lock() {
			*Stored = Some(config);
		}
	}

	fn HasCapability(&self, capability:&str) -> bool {
		self.metadata.capabilities.iter().any(|Each| Each == capability)
	}

	/// Answers the live child state, the last self-exit status and the
	/// captured output tail.
	async fn GetState(&self) -> Result<serde_json::Value> {
		let Running = {
			let mut Guard = self.child.lock().await;

			let mut Exited:Option<String> = None;

			let Running = match Guard.as_mut() {
				Some(Child) => {
					match Child.Try_Wait() {
						Ok(Some(Outcome)) => {
							Exited = Some(super::Spawn::Exit_Text(&Outcome));

							false
						},

						Ok(None) => true,

						Err(_) => false,
					}
				},

				None => false,
			};

			if Exited.is_some() {
				*Guard = None;

				// Release the sandbox guard with the exited child so a stale
				// timeout cannot signal a recycled pid on Unix.
				*self.sandbox_guard.lock().await = None;
			}

			if let Some(Status) = Exited {
				*self.last_exit.lock().await = Some(Status);
			}

			Running
		};

		let LastExit = self.last_exit.lock().await.clone();

		let Output:Vec<String> =
			self.output.lock().await.iter().cloned().collect();

		Ok(serde_json::json!({
			"kind": match self.kind {
				Main_Kind::Executable => "executable",

				Main_Kind::Script => "script",

				Main_Kind::Unsupported => "unsupported",
			},
			"lastExit": LastExit,
			"output": Output,
			"running": Running,
		}))
	}
}

use std::{collections::VecDeque, path::{Path, PathBuf}, process::Stdio, sync::Arc};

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
				LoadedPlugin::{Struct as LoadedPlugin, Struct},
				MainKind::Enum as Main_Kind,
			},
			PluginSandboxConfig::Struct as PluginSandboxConfig,
		},
	},
	Result,
	dev_log,
};
