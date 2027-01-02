//! # LibraryAir::Binary::Daemon::ValidateEnvironment: validate the runtime environment before starting the daemon

/// Validate the runtime environment before starting the daemon.
///
/// Rejects an empty `HOME` when the variable is set and checks that the
/// platform temporary directory is writable with a temporary probe file.
///
/// # Errors
///
/// Returns an error string when `HOME` is empty or the temporary-directory
/// probe write fails.
///
/// # FUTURE Enhancements
/// - Check disk space availability
/// - Validate network connectivity
/// - Check file system permissions
/// - Verify required executables exist
/// - Validate system resources (CPU, RAM)
pub(crate) async fn Fn() -> Result<(), String> {
	// Validate OS and architecture
	dev_log!(
		"lifecycle",
		"[Environment] OS: {}, Arch: {}",
		std::env::consts::OS,
		std::env::consts::ARCH
	);

	// Validate required environment variables
	match Hosted::Environment::Read::String("HOME") {
		Some(home) => {
			if home.is_empty() {
				return Err("HOME environment variable is not set".to_string());
			}
		},

		None => {},
	}

	// Verify the platform temporary directory is writable with a probe file.
	// `std::env::temp_dir()` is `/tmp` (or `$TMPDIR`) on Unix and `%TEMP%` on
	// Windows, so the probe follows the platform instead of assuming a POSIX
	// root.
	let lock_path = std::env::temp_dir()
		.join(format!("Air-test-lock-{}.tmp", std::process::id()));

	if std::fs::write(&lock_path, b"test").is_err() {
		return Err(format!(
			"Cannot write to temporary directory {}",
			lock_path.display()
		));
	}

	let _ = std::fs::remove_file(&lock_path);

	Ok(())
}

use LibraryAir::dev_log;

use crate::*;
