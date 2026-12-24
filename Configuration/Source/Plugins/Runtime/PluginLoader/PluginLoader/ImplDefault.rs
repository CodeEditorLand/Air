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
use crate::Plugins::Runtime::PluginLoader::PluginLoader::Struct as PluginLoader;
use crate::Plugins::Runtime::PluginLoader::PluginLoader::Struct;

impl Default for Struct {
	fn default() -> Self { Self::new() }
}
