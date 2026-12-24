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

/// Classifies a `main` entry by its extension (and, on Unix, its execute bit).
pub fn Fn(Path:&Path) -> Main_Kind {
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
		use std::os::unix::fs::PermissionsExt;

		let Executable = std::fs::metadata(Path)
			.map(|Meta| Meta.permissions().mode() & 0o111 != 0)
			.unwrap_or(false);

		return match Executable {
			true => Main_Kind::Executable,

			false => Main_Kind::Unsupported,
		};
	}

	#[cfg(not(any(windows, unix)))]
	{
		let _ = Extension;

		Main_Kind::Unsupported
	}
}
