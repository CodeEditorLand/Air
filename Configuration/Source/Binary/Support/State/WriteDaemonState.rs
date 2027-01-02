//! # LibraryAir::Binary::State::WriteDaemonState: record the daemon's effective bind address and configuration path so CLI invocations can find a daemon started with `--Bind` or `--Config`

/// Record the daemon's effective bind address and configuration path so CLI
/// invocations can find a daemon started with `--Bind` or `--Config`.
pub(crate) fn Fn(BindAddress: &str, ConfigPath: Option<&str>) {
	let Some(Path) = DaemonStateFilePath() else {
		return;
	};

	if let Some(Parent) = Path.parent() {
		if let Err(e) = std::fs::create_dir_all(Parent) {
			dev_log!(
				"lifecycle",
				"warn: [State] Failed to create state directory {}: {}",
				Parent.display(),
				e
			);

			return;
		}
	}

	A!(std::fs::write(
		&Path,

		serde_json::to_string_pretty(&serde_json::json!({
			"bind_address": BindAddress,
			"config_path": ConfigPath.map(|ConfigPath| {
			let ConfigPath = PathBuf::from(ConfigPath);

			if ConfigPath.is_absolute() {
				ConfigPath.display().to_string()
			} else {
				std::env::current_dir()
					.map(|Directory| Directory.join(&ConfigPath))
					.unwrap_or(ConfigPath)
					.display()
					.to_string()
			}
		}),
			"pid": std::process::id(),
			"started_at": chrono::Utc::now().to_rfc3339(),
		}))
		.unwrap_or_else(|_| "{}".to_string()),
	) |> Best_Effort(|e| dev_log!(
			"lifecycle",

			"warn: [State] Failed to write daemon state {}: {}",

			Path.display(),

			e
		)));
}

use LibraryAir::dev_log;

use crate::*;
use super::DaemonStateFilePath::Fn as DaemonStateFilePath;
