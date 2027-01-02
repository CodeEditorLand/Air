//! # LibraryAir::Binary::Log::FollowLogFile: follow a log file, printing newly appended matching lines until Ctrl+C

/// Follow a log file, printing newly appended matching lines until Ctrl+C.
pub(crate) async fn Fn(
	FilePath: &Path,

	PatternFilter: Option<&str>,

	ServiceFilter: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
	let mut Offset = tokio::fs::metadata(FilePath)
		.await
		.map(|Metadata| Metadata.len())
		.unwrap_or(0);

	let mut CtrlC = Box::pin(signal::ctrl_c());

	loop {
		tokio::select! {
			_ = &mut CtrlC => {
				break;
			}

			_ = tokio::time::sleep(Duration::from_millis(500)) => {
				let Length = tokio::fs::metadata(FilePath)
					.await
					.map(|Metadata| Metadata.len())
					.unwrap_or(0);

				if Length < Offset {
					Offset = 0;
				}

				if Length > Offset {
					// Reopen on every read so a rotation that renamed the
					// previous file is followed without reading stale bytes.
					let mut File = match tokio::fs::File::open(FilePath).await
					{
						Ok(File) => File,

						// The file was rotated away between metadata and open;
						// wait for the next write to recreate it.
						Err(_) => continue,
					};

					A!((File.seek(std::io::SeekFrom::Start(Offset))
						.await) |> Context("Failed to seek log file"))?;

					let mut Buffer = Vec::new();

					File.read_to_end(&mut Buffer).await.map_err(|e| {
						format!("Failed to read log file: {}", e)
					})?;

					Offset += Buffer.len() as u64;

					for Line in String::from_utf8_lossy(&Buffer).lines() {
						if LogLineMatches(Line, PatternFilter, ServiceFilter) {
							if !PrintLine(Line) {
								return Ok(());
							}
						}
					}
				}
			}
		}
	}

	use tokio::io::{AsyncReadExt, AsyncSeekExt};

	Ok(())
}

/// Best-effort stdout line write; returns false when the consumer closed the
/// pipe so the follow loop exits instead of panicking or spinning.
fn PrintLine(Line: &str) -> bool {
	Hosted::Stdio::Stdout::Fn(std::format_args!("{}\n", Line))
}

use crate::*;
use super::LogLineMatches::Fn as LogLineMatches;
