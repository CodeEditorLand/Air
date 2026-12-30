pub mod New;

pub mod AddPath;

pub mod DiscoverAll;

pub mod DiscoverInPath;

pub mod LoadFromDiscovery;

pub mod ImplDefault;

/// Plugin loader for discovering and loading plugins.
pub struct Struct {

	/// Directories searched by `DiscoverAll`, in order.
	PluginPaths:Vec<String>,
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
