impl Struct {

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
			Plugin::Trait as Plugin,
			PluginHooks::Trait as PluginHooks,
			PluginManifest::Struct as PluginManifest,
			PluginMetadata::Struct as PluginMetadata,
		},
		Model::PluginDiscoveryResult::Struct as PluginDiscoveryResult,
		Runtime::{
			PluginLoader::{LoadedPlugin::Struct, MainKind::Enum as Main_Kind},
			PluginSandboxConfig::Struct as PluginSandboxConfig,
		},
	},
	Result,
	dev_log,
};
