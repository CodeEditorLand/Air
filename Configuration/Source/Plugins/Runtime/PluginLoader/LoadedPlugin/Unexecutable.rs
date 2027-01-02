//! # LibraryAir::Plugins::Runtime::PluginLoader::LoadedPlugin::Unexecutable: the explicit refusal for an entry this host cannot execute

impl PluginLoaderLoadedPlugin {
	/// The explicit refusal for an entry this host cannot execute.
	pub fn Unexecutable(&self) -> AirError {
		AirError::Plugin(format!(
			"plugin '{}' main '{}' cannot be executed: Air has no {} plugin runtime; only a native executable entry is runnable",
			self.metadata.id,
			self.main.display(),
			match self.kind {
				Main_Kind::Script => "script",

				_ => "WASM or other",
			}
		))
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
			Plugin::ContractPlugin as Plugin,
			PluginHooks::ContractPluginHooks as PluginHooks,
			PluginManifest::ContractPluginManifest as PluginManifest,
			PluginMetadata::ContractPluginMetadata as PluginMetadata,
		},
		Model::PluginDiscoveryResult::ModelPluginDiscoveryResult as PluginDiscoveryResult,
		Runtime::{
			PluginLoader::{
				LoadedPlugin::PluginLoaderLoadedPlugin,
				MainKind::PluginLoaderMainKind as Main_Kind,
			},
			PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
		},
	},
	Result,
	dev_log,
};
