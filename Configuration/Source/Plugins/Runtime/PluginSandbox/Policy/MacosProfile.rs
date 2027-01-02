//! # LibraryAir::Plugins::Runtime::PluginSandbox::Policy::MacosProfile: escape `Value` for an SBPL string literal; refuses control characters

use crate::{
	AirError,
	Plugins::Runtime::PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
	Result,
};

/// Escape `Value` for an SBPL string literal; refuses control characters.
fn Escape(Value: &str) -> Result<String> {
	if Value.chars().any(char::is_control) {
		return Err(AirError::Plugin(
			"Sandbox profile path contains a control character".to_string(),
		));
	}

	Ok(Value.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Build the macOS `sandbox-exec` SBPL profile for `config`; `None` when the
/// sandbox is disabled.
///
/// The profile starts from `(deny default)` and allows only process creation,
/// the entry executable, the system runtime read paths, `/dev/null` and
/// `/dev/urandom`. `NetworkAllowed` adds `(allow network*)`. With
/// `FilesystemAllowed` and an empty `AllowedPaths`, file reads and writes are
/// unrestricted; with non-empty `AllowedPaths`, reads and writes are limited
/// to those `(subpath ...)` entries. Without `FilesystemAllowed` the profile
/// allows only read-only runtime paths and writes to `/dev/null`.
///
/// # Errors
///
/// Returns `AirError::Plugin` when the executable or an allowed path contains
/// a control character.
pub fn Fn(
	MainExecutable: &str,

	config: &PluginSandboxConfig,
) -> Result<Option<String>> {
	if !config.enabled {
		return Ok(None);
	}

	let Main = Escape(MainExecutable)?;

	let UnrestrictedFilesystem =
		config.FilesystemAllowed && config.AllowedPaths.is_empty();

	let mut Lines: Vec<String> = vec![
		"(version 1)".to_string(),
		"(deny default)".to_string(),
		"(allow process-fork)".to_string(),
		format!("(allow process-exec (literal \"{}\"))", Main),
		"(allow signal (target self))".to_string(),
		"(allow sysctl-read)".to_string(),
		"(allow mach-lookup)".to_string(),
	];

	if UnrestrictedFilesystem {
		Lines.push("(allow file-read*)".to_string());

		Lines.push("(allow file-write*)".to_string());
	} else {
		let mut ReadFilters: Vec<String> = vec![
			format!("(literal \"{}\")", Main),
			"(subpath \"/usr/lib\")".to_string(),
			"(subpath \"/usr/share\")".to_string(),
			"(subpath \"/System/Library\")".to_string(),
			"(subpath \"/Library/Apple\")".to_string(),
			"(literal \"/dev/null\")".to_string(),
			"(literal \"/dev/urandom\")".to_string(),
		];

		let mut WriteFilters: Vec<String> =
			vec!["(literal \"/dev/null\")".to_string()];

		if config.FilesystemAllowed {
			for Path in &config.AllowedPaths {
				let Filter = format!("(subpath \"{}\")", Escape(Path)?);

				if !ReadFilters.contains(&Filter) {
					ReadFilters.push(Filter.clone());
				}

				if !WriteFilters.contains(&Filter) {
					WriteFilters.push(Filter);
				}
			}
		}

		Lines.push("(allow file-read-metadata)".to_string());

		Lines.push(format!("(allow file-read* {})", ReadFilters.join(" ")));

		Lines.push(format!("(allow file-write* {})", WriteFilters.join(" ")));
	}

	if config.NetworkAllowed {
		Lines.push("(allow network*)".to_string());
	}

	Ok(Some(Lines.join("\n")))
}
