//! # LibraryAir::Binary::Log::PrintLogTail: print the last `MaxLines` lines of `FilePath` that match the filters

/// Print the last `MaxLines` lines of `FilePath` that match the filters.
pub(crate) async fn Fn(
	FilePath: &Path,

	MaxLines: usize,

	PatternFilter: Option<&str>,

	ServiceFilter: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
	let Content = tokio::fs::read_to_string(FilePath).await.map_err(|e| {
		format!("Failed to read log file '{}': {}", FilePath.display(), e)
	})?;

	let Lines: Vec<&str> = Content.lines().collect();

	let Start = Lines.len().saturating_sub(MaxLines);

	for Line in &Lines[Start..] {
		if LogLineMatches(Line, PatternFilter, ServiceFilter) {
			if !PrintLine(Line) {
				break;
			}
		}
	}

	Ok(())
}

/// Best-effort stdout line write; returns false when the consumer closed the
/// pipe so callers can stop instead of panicking or spinning.
fn PrintLine(Line: &str) -> bool {
	Hosted::Stdio::Stdout::Fn(std::format_args!("{}\n", Line))
}

use crate::*;
use super::LogLineMatches::Fn as LogLineMatches;
