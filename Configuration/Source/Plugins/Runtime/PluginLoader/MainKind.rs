/// How a plugin's `main` entry can be run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {

	/// A native executable spawned as a child process.
	Executable,

	/// A JavaScript/TypeScript module; Air has no script runtime.
	Script,

	/// Anything else (a `.wasm` module, batch file, data file).
	Unsupported,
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
		Runtime::PluginSandboxConfig::Struct as PluginSandboxConfig,
	},
	Result,
	dev_log,
};
