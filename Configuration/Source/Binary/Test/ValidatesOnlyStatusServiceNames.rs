	/// Only a `Status` service filter is validated: empty and overlong names
	/// are refused while other commands pass unchanged.
	#[test]
	fn validates_only_status_service_names() {
		let Valid = Command::Status {
			service:Some("grpc".to_string()),

			verbose:false,

			json:false,
		};

		assert!(ValidateCommand(&Valid).is_ok());

		let Unfiltered =
			Command::Status { service:None, verbose:false, json:false };

		assert!(ValidateCommand(&Unfiltered).is_ok());

		let Empty = Command::Status {
			service:Some(String::new()),

			verbose:false,

			json:false,
		};

		assert!(ValidateCommand(&Empty).is_err());

		let Overlong = Command::Status {
			service:Some("x".repeat(65)),

			verbose:false,

			json:false,
		};

		assert!(ValidateCommand(&Overlong).is_err());

		let Metrics =
			Command::Metrics { json:true, service:Some("x".repeat(65)) };

		assert!(ValidateCommand(&Metrics).is_ok());
	}

use crate::*;
use crate::Support::Cli::ValidateCommand::Fn as ValidateCommand;
