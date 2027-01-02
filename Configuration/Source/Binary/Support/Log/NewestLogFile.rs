//! # LibraryAir::Binary::Log::NewestLogFile: return the most recently modified log file in `Directory`

/// Return the most recently modified log file in `Directory`.
///
/// When `Prefix` is `Some`, only files whose name starts with it are
/// considered; otherwise only files whose name contains `.log` are.
pub(crate) fn Fn(Directory: &Path, Prefix: Option<&str>) -> Option<PathBuf> {
	let Entries = std::fs::read_dir(Directory).ok()?;

	let mut Newest: Option<(std::time::SystemTime, PathBuf)> = None;

	for Entry in Entries.flatten() {
		let FilePath = Entry.path();

		if !FilePath.is_file() {
			continue;
		}

		let Name = FilePath
			.file_name()
			.and_then(|Name| Name.to_str())
			.unwrap_or("")
			.to_string();

		if !(match Prefix {
			Some(Prefix) => Name.starts_with(Prefix),

			None => {
				let Lower = Name.to_ascii_lowercase();

				Lower.contains(".log") && !Lower.ends_with(".gz")
			},
		}) {
			continue;
		}

		let Modified = Entry
			.metadata()
			.ok()
			.and_then(|Metadata| Metadata.modified().ok())
			.unwrap_or(std::time::UNIX_EPOCH);

		if Newest.as_ref().map(|(Time, _)| Modified > *Time).unwrap_or(true) {
			Newest = Some((Modified, FilePath));
		}
	}

	Newest.map(|(_, FilePath)| FilePath)
}

use crate::*;
