#[async_trait]
impl Plugin for Struct {
	fn metadata(&self) -> &PluginMetadata { &self.metadata }

	fn SandboxConfig(&self) -> PluginSandboxConfig {
		self.sandbox.clone().unwrap_or_default()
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
					match Child.try_wait() {
						Ok(Some(Status)) => {
							Exited = Some(Status.to_string());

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
use crate::Plugins::Runtime::PluginLoader::MainKind::Enum as Main_Kind;
use crate::Plugins::Runtime::PluginLoader::LoadedPlugin::Struct as LoadedPlugin;
use crate::Plugins::Runtime::PluginLoader::LoadedPlugin::Struct;
