impl Struct {

	/// Load the plugin described by `discovery`: read and parse its manifest,
	/// check the id and entry point, and return a `LoadedPlugin`.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` when the manifest cannot be read or parsed,
	/// names another id, declares an empty `main`, or the `main` entry does
	/// not exist beside the manifest.
	pub async fn LoadFromDiscovery(
		&self,

		discovery:&PluginDiscoveryResult,
	) -> Result<Arc<Box<dyn Plugin>>> {
		let ManifestPath = PathBuf::from(&discovery.ManifestPath);

		let Text = std::fs::read_to_string(&ManifestPath).map_err(|e| {
			AirError::Plugin(format!(
				"cannot read manifest {}: {}",

				ManifestPath.display(),

				e
			))
		})?;

		let Manifest =
			serde_json::from_str::<PluginManifest>(&Text).map_err(|e| {
				AirError::Plugin(format!(
					"invalid manifest {}: {}",

					ManifestPath.display(),

					e
				))
			})?;

		if Manifest.plugin.id != discovery.plugin_id {
			return Err(AirError::Plugin(format!(
				"manifest id '{}' does not match discovery id '{}'",

				Manifest.plugin.id, discovery.plugin_id
			)));
		}

		if Manifest.main.is_empty() {
			return Err(AirError::Plugin(format!(
				"plugin '{}' declares an empty main entry",

				discovery.plugin_id
			)));
		}

		let MainPath = ManifestPath
			.parent()
			.unwrap_or_else(|| std::path::Path::new("."))
			.join(&Manifest.main);

		if !MainPath.exists() {
			return Err(AirError::Plugin(format!(
				"plugin '{}' entry {} does not exist",

				discovery.plugin_id,

				MainPath.display()
			)));
		}

		let Kind = Main_Kind_Of(&MainPath);

		dev_log!("extensions", "Loaded plugin '{}'", discovery.plugin_id);

		Ok(Arc::new({
			let Eliminated:Box<dyn Plugin> = Box::new(LoadedPlugin {
				metadata:Manifest.plugin,

				sandbox:std::sync::Mutex::new(Manifest.sandbox),

				child:tokio::sync::Mutex::new(None),

				kind:Kind,

				last_exit:Arc::new(tokio::sync::Mutex::new(None)),

				main:MainPath,

				manifest:ManifestPath,

				output:Arc::new(tokio::sync::Mutex::new(VecDeque::new())),

				sandbox_guard:tokio::sync::Mutex::new(None),
			});

			Eliminated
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
				LoadedPlugin::Struct as LoadedPlugin,
				MainKindOf::Fn as Main_Kind_Of,
				PluginLoader::Struct,
			},
			PluginSandboxConfig::Struct as PluginSandboxConfig,
		},
	},
	Result,
	dev_log,
};
