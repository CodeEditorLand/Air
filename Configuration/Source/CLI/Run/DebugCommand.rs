//! # CLI::Run::DebugCommand: map a debug operation

use crate::CLI::CommandTypes::DebugCommand::Enum as DebugCommand;
use crate::CLI::CommandTypes::DiagnosticLevel::Enum as DiagnosticLevel;
use crate::CLI::Verb::DebugOperation::Enum as DebugOperation;

/// Map one `Debug` operation and its flags to a `DebugCommand`.
pub(super) fn Fn(
	Operation:DebugOperation,

	Service:Option<String>,

	JSON:bool,

	Format:Option<String>,

	Verbose:bool,

	Level:DiagnosticLevel,
) -> DebugCommand {
	match Operation {
		DebugOperation::DumpState => {
			DebugCommand::DumpState { service:Service, json:JSON }
		},

		DebugOperation::DumpConnections => {
			DebugCommand::DumpConnections { format:Format }
		},

		DebugOperation::HealthCheck => {
			DebugCommand::HealthCheck { verbose:Verbose, service:Service }
		},

		DebugOperation::Diagnostics => {
			DebugCommand::Diagnostics { level:Level }
		},
	}
}
