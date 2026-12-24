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

pub mod Unexecutable;

pub mod Spawn;

pub mod Stop;

pub mod ImplPluginHooks;

pub mod ImplPlugin;

/// Plugin loaded from its manifest: manifest metadata, optional sandbox
/// configuration, resolved entry point and the running child process.
pub struct Struct {
	pub metadata:PluginMetadata,

	pub sandbox:Option<PluginSandboxConfig>,

	/// Resolved `main` entry beside the manifest.
	pub main:PathBuf,

	/// The manifest path, passed to the child as `AIR_PLUGIN_MANIFEST`.
	pub manifest:PathBuf,

	/// How `main` can be run.
	pub kind:Main_Kind,

	/// The running `main` process, when one was spawned.
	pub child:tokio::sync::Mutex<Option<tokio::process::Child>>,

	/// Bounded recent stdout/stderr lines from the running child.
	pub output:Arc<tokio::sync::Mutex<VecDeque<String>>>,

	/// Exit status of the last child that exited on its own.
	pub last_exit:Arc<tokio::sync::Mutex<Option<String>>>,
}
