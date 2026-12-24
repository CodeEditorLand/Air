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
use crate::Plugins::Runtime::PluginLoader::LoadedPlugin::Struct;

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
