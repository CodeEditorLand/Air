//! # LibraryAir::Binary::CLI::ValidateCommand: validate command parameters before execution

/// Validate command parameters before execution.
///
/// Only checks the optional `Status` service name length (max 64 characters);
/// every other command passes unchanged.
///
/// # Errors
///
/// Returns an error string when the `Status` service name is empty or longer
/// than 64 characters.
///
/// # FUTURE Enhancements
/// - Add timeout parameter validation
/// - Add rate limit checks for commands
/// - Implement command permission checks
pub(crate) fn Fn(cmd: &Command) -> Result<(), String> {
	match cmd {
		Command::Status { service, .. } => {
			if let Some(Service) = service.as_ref() {
				if Service.is_empty() || Service.len() > 64 {
					return Err(
						"Service name must be 1-64 characters".to_string()
					);
				}
			}
		},

		_ => {},
	}

	Ok(())
}

use crate::*;
