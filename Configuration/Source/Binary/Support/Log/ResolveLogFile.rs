//! # LibraryAir::Binary::Log::ResolveLogFile: resolve the log file from `AIR_LOG_FILE`, the newest file in `AIR_LOG_DIR`, the configured `Logging.FilePath`, or the newest daily file beside a configured prefix

/// Resolve the log file from `AIR_LOG_FILE`, the newest log file in
/// `AIR_LOG_DIR`, or the configured `Logging.FilePath`, falling back to the
/// newest daily `<prefix>.<date>` file beside a configured prefix. The
/// configuration is loaded from the path recorded in the daemon state file
/// when available, else the default path.
pub(crate) async fn Fn() -> Option<PathBuf> {
	if let Some(File) = Hosted::Environment::Read::String("AIR_LOG_FILE") {
		if !File.is_empty() {
			let FilePath = PathBuf::from(File);

			if FilePath.exists() {
				return Some(FilePath);
			}

			// The daily appender writes `<file name>.<date>` beside the
			// configured prefix, so look for the newest matching file.
			if let Some(Newest) = NewestLogFileForPrefix(&FilePath) {
				return Some(Newest);
			}

			return Some(FilePath);
		}
	}

	if let Some(Directory) = Hosted::Environment::Read::String("AIR_LOG_DIR") {
		if !Directory.is_empty() {
			if let Some(Newest) = NewestLogFile(Path::new(&Directory), None) {
				return Some(Newest);
			}
		}
	}

	if let Ok(Manager) =
		ConfigurationManager::New::Fn(DaemonConfigPathFromState())
	{
		if let Ok(Config) = Manager.LoadConfiguration().await {
			if let Some(FilePath) = Config.Logging.FilePath {
				if !FilePath.is_empty() {
					if let Ok(Expanded) =
						ConfigurationManager::Struct::ExpandPath(&FilePath)
					{
						if Expanded.exists() {
							return Some(Expanded);
						}

						if let Some(Newest) = NewestLogFileForPrefix(&Expanded)
						{
							return Some(Newest);
						}

						return Some(Expanded);
					}
				}
			}
		}
	}

	None
}

use crate::{
	Support::State::DaemonConfigPathFromState::Fn as DaemonConfigPathFromState,
	*,
};
use super::{
	NewestLogFile::Fn as NewestLogFile,
	NewestLogFileForPrefix::Fn as NewestLogFileForPrefix,
};
