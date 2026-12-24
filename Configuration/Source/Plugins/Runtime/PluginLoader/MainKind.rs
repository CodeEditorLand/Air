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
use crate::AirError;
use crate::Plugins::Contract::Plugin::Trait as Plugin;
use crate::Plugins::Model::PluginDiscoveryResult::Struct as PluginDiscoveryResult;
use crate::Plugins::Contract::PluginHooks::Trait as PluginHooks;
use crate::Plugins::Contract::PluginManifest::Struct as PluginManifest;
use crate::Plugins::Contract::PluginMetadata::Struct as PluginMetadata;
use crate::Plugins::Runtime::PluginSandboxConfig::Struct as PluginSandboxConfig;
use crate::Result;
use crate::dev_log;
