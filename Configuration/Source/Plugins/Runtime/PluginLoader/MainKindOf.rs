//! # LibraryAir::Plugins::Runtime::PluginLoader::MainKindOf: classifies a `main` entry by its extension (and, on Unix, its execute bit)

/// Classifies a `main` entry by its extension (and, on Unix, its execute bit).
pub fn Fn(Path: &Path) -> Main_Kind {
	let Extension = Path
		.extension()
		.and_then(|Each| Each.to_str())
		.unwrap_or("")
		.to_ascii_lowercase();

	if matches!(Extension.as_str(), "js" | "mjs" | "cjs" | "ts" | "mts" | "cts")
	{
		return Main_Kind::Script;
	}

	#[cfg(windows)]
	{
		return match Extension.as_str() {
			"exe" => Main_Kind::Executable,

			_ => Main_Kind::Unsupported,
		};
	}

	#[cfg(unix)]
	{
		return match std::fs::metadata(Path)
			.map(|Meta| Meta.permissions().mode() & 0o111 != 0)
			.unwrap_or(false)
		{
			true => Main_Kind::Executable,

			false => Main_Kind::Unsupported,
		};

		use std::os::unix::fs::PermissionsExt;
	}

	#[cfg(not(any(windows, unix)))]
	{
		let _ = Extension;

		Main_Kind::Unsupported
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
