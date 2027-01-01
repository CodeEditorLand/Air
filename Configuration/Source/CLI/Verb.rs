//! # CLI::Verb: every verb the binary understands
//!
//! ## Contract
//!
//! - `CLIVerbEnum`: the closed set of Air verbs, one variant per command
//!   spelling (`Start`, `Status`, `Restart`, `Config`, `Metrics`, `Logs`,
//!   `Debug`).
//! - `MUST` write out every command spelling with `#[command(name = "...")]`
//!   and every long flag with `#[arg(long = "...")]` (mechanism: explicit
//!   attributes; no `rename_all`).
//! - `MUST` match this enum exhaustively in `CLI::Run::Fn` (mechanism: `match`
//!   without a wildcard).
//! - Refuses a lowercase or derived command spelling when clap parses the
//!   command line (mechanism: explicit `#[command(name = "...")]`).
//!
//! ## Limits
//!
//! - Does not dispatch or implement a verb; `CLI::Run::Fn` matches this enum
//!   and `Binary::HandleCommand` executes the command it builds.
//! - `Config` and `Debug` carry their operation as a positional value enum;
//!   `--Key`, `--Value`, `--Validate`, `--JSON`, `--Path`, `--Format`,
//!   `--Verbose` and `--Level` are read only by the operation that needs them.
//!
//! Because: one enum means a verb cannot be added to the parser and
//! forgotten by the dispatcher.

#[path = "Verb/ConfigOperation.rs"]
pub mod ConfigOperation;

#[path = "Verb/DebugOperation.rs"]
pub mod DebugOperation;

/// The Air verbs, one command seam at a time.
#[derive(Subcommand, Debug, Clone)]
pub enum CLIVerbEnum {

	/// Start the daemon
	#[command(name = "Start")]
	Start {
		/// The configuration file the daemon reads
		#[arg(long = "Config", short = 'c', alias = "config")]
		Config:Option<PathBuf>,

		/// The address the daemon binds
		#[arg(long = "Bind", short = 'b', alias = "bind")]
		Bind:Option<String>,
	},

	/// Query daemon or service status
	#[command(name = "Status")]
	Status {
		/// Only this service
		#[arg(long = "Service", short = 's', alias = "service")]
		Service:Option<String>,

		/// Include verbose detail
		#[arg(long = "Verbose", short = 'v', alias = "verbose")]
		Verbose:bool,

		/// Emit JSON output
		#[arg(long = "JSON", alias = "json")]
		JSON:bool,
	},

	/// Restart a service or the whole daemon
	#[command(name = "Restart")]
	Restart {
		/// Only this service
		#[arg(long = "Service", short = 's', alias = "service")]
		Service:Option<String>,

		/// Force the restart
		#[arg(long = "Force", short = 'f', alias = "force")]
		Force:bool,
	},

	/// Read, write or validate the daemon configuration
	#[command(name = "Config")]
	Config {
		/// The configuration operation to run
		#[arg(value_enum)]
		Operation:ConfigOperation::ConfigurationOperation,

		/// The configuration key (`Get`, `Set`)
		#[arg(long = "Key", alias = "key")]
		Key:Option<String>,

		/// The value to write (`Set`)
		#[arg(long = "Value", alias = "value")]
		Value:Option<String>,

		/// Validate before applying (`Reload`)
		#[arg(long = "Validate", alias = "validate")]
		Validate:bool,

		/// Emit JSON output (`Show`)
		#[arg(long = "JSON", alias = "json")]
		JSON:bool,

		/// The configuration file to validate (`Validate`)
		#[arg(long = "Path", alias = "path")]
		Path:Option<PathBuf>,
	},

	/// Query daemon metrics
	#[command(name = "Metrics")]
	Metrics {
		/// Emit JSON output
		#[arg(long = "JSON", alias = "json")]
		JSON:bool,

		/// Only this service
		#[arg(long = "Service", short = 's', alias = "service")]
		Service:Option<String>,
	},

	/// Query daemon logs
	#[command(name = "Logs")]
	Logs {
		/// Only this service
		#[arg(long = "Service", short = 's', alias = "service")]
		Service:Option<String>,

		/// How many trailing lines to show
		#[arg(long = "Tail", short = 'n', alias = "tail")]
		Tail:Option<usize>,

		/// A log filter pattern
		#[arg(long = "Filter", short = 'f', alias = "filter")]
		Filter:Option<String>,

		/// Follow the log stream
		#[arg(long = "Follow", alias = "follow")]
		Follow:bool,
	},

	/// Run a debug or diagnostic operation
	#[command(name = "Debug")]
	Debug {
		/// The debug operation to run
		#[arg(value_enum)]
		Operation:DebugOperation::VerbDebugOperation,

		/// Only this service (`DumpState`, `HealthCheck`)
		#[arg(long = "Service", short = 's', alias = "service")]
		Service:Option<String>,

		/// Emit JSON output (`DumpState`)
		#[arg(long = "JSON", alias = "json")]
		JSON:bool,

		/// The output format (`DumpConnections`)
		#[arg(long = "Format", short = 'f', alias = "format")]
		Format:Option<String>,

		/// Include verbose detail (`HealthCheck`)
		#[arg(long = "Verbose", short = 'v', alias = "verbose")]
		Verbose:bool,

		/// The diagnostics level (`Diagnostics`)
		#[arg(
			long = "Level",
			value_enum,
			default_value = "Basic",
			alias = "level"
		)]
		Level:crate::CLI::CommandTypes::DiagnosticLevel::CommandTypesDiagnosticLevel,
	},
}

use std::path::PathBuf;

use clap::Subcommand;
