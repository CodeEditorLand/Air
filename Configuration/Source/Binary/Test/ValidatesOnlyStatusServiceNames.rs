//! # LibraryAir::Binary::Test::ValidatesOnlyStatusServiceNames: only a `Status` service filter is validated: empty and overlong names are refused while other commands pass unchanged

/// Only a `Status` service filter is validated: empty and overlong names
/// are refused while other commands pass unchanged.
#[test]
fn validates_only_status_service_names() {
	assert!(
		ValidateCommand(&Command::Status {
			service: Some("grpc".to_string()),

			verbose: false,

			json: false,
		})
		.is_ok()
	);

	assert!(
		ValidateCommand(&Command::Status {
			service: None,
			verbose: false,
			json: false
		})
		.is_ok()
	);

	assert!(
		ValidateCommand(&Command::Status {
			service: Some(String::new()),

			verbose: false,

			json: false,
		})
		.is_err()
	);

	assert!(
		ValidateCommand(&Command::Status {
			service: Some("x".repeat(65)),

			verbose: false,

			json: false,
		})
		.is_err()
	);

	assert!(
		ValidateCommand(&Command::Metrics {
			json: true,
			service: Some("x".repeat(65))
		})
		.is_ok()
	);
}

use crate::{Support::CLI::ValidateCommand::Fn as ValidateCommand, *};
