//! # LibraryAir::Plugins::Runtime::PluginLoader::MaxOutputLineChars: maximum characters retained from one captured output line

/// Maximum characters retained from one captured output line.
pub const Const: usize = 4096;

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
