//! # LibraryAir::Plugins::Runtime::PluginLoader::MainKind: how a plugin's `main` entry can be run

/// How a plugin's `main` entry can be run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PluginLoaderMainKind {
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
			Plugin::ContractPlugin as Plugin,
			PluginHooks::ContractPluginHooks as PluginHooks,
			PluginManifest::ContractPluginManifest as PluginManifest,
			PluginMetadata::ContractPluginMetadata as PluginMetadata,
		},
		Model::PluginDiscoveryResult::ModelPluginDiscoveryResult as PluginDiscoveryResult,
		Runtime::PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
	},
	Result,
	dev_log,
};
