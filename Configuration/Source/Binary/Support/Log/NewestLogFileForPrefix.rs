//! # LibraryAir::Binary::Log::NewestLogFileForPrefix: return the newest daily log file beside `FilePath` whose name starts with its file name

/// Return the newest daily log file beside `FilePath` whose name starts with
/// its file name.
pub(crate) fn Fn(FilePath: &Path) -> Option<PathBuf> {
	let Directory = FilePath.parent()?;

	let Prefix = FilePath.file_name()?.to_string_lossy().to_string();

	NewestLogFile(Directory, Some(&Prefix))
}

use crate::*;
use super::NewestLogFile::Fn as NewestLogFile;
