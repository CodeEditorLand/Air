//! # LibraryAir::Plugins::Runtime::PluginLoader::LoadedPlugin: plugin loaded from its manifest: manifest metadata, effective sandbox configuration, resolved entry point and the running Hosted child process whose owned lease carries the sandbox

pub mod Unexecutable;

pub mod Spawn;

pub mod Stop;

pub mod ImplPluginHooks;

pub mod ImplPlugin;

/// Plugin loaded from its manifest: manifest metadata, effective sandbox
/// configuration, resolved entry point and the running Hosted child process
/// whose owned lease carries the OS sandbox.
pub struct PluginLoaderLoadedPlugin {
	pub metadata: PluginMetadata,

	/// Effective sandbox configuration: the manifest's `sandbox` section, or
	/// the host's configuration installed through
	/// `Plugin::SetSandboxConfig` before loading. `None` means the default
	/// config (enabled, 128 MB, 10 % CPU, 30 s, no network or filesystem).
	pub sandbox: std::sync::Mutex<Option<PluginSandboxConfig>>,

	/// Resolved `main` entry beside the manifest.
	pub main: PathBuf,

	/// The manifest path, passed to the child as `AIR_PLUGIN_MANIFEST`.
	pub manifest: PathBuf,

	/// How `main` can be run.
	pub kind: Main_Kind,

	/// The running `main` process, when one was spawned, owned by
	/// `Hosted::Process`.
	pub child: tokio::sync::Mutex<Option<Hosted::Process::Child>>,

	/// Bounded recent stdout/stderr lines from the running child.
	pub output: Arc<tokio::sync::Mutex<VecDeque<String>>>,

	/// Exit status of the last child that exited on its own.
	pub last_exit: Arc<tokio::sync::Mutex<Option<String>>>,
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
			PluginLoader::MainKind::PluginLoaderMainKind as Main_Kind,
			PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
		},
	},
	Result,
	dev_log,
};
