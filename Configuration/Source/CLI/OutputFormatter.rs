//! # Air::CLI::OutputFormatter: render status, metrics and help text
//!
//! ## Contract
//!
//! - `FormatStatus(<Response>, <Verbose>, <JSON>) -> <Text>`: renders a
//!   `StatusResponse` as pretty JSON when `<JSON>`, a boxed detailed view when
//!   `<Verbose>`, and a compact list otherwise; a `serde_json` failure falls
//!   back to `{}`.
//! - `FormatMetrics(<Response>, <JSON>) -> <Text>`: renders a `MetricsResponse`
//!   as pretty JSON when `<JSON>`, a boxed summary otherwise; a `serde_json`
//!   failure falls back to `{}`.
//! - `FormatHelp(<Topic>, <Version>) -> <Text>`: selects the matching `Help*`
//!   screen, substitutes `<Version>` into `HelpMain` when `<Topic>` is `None`,
//!   and returns an "Unknown help topic" message for any other topic.
//! - `MUST NOT` panic when JSON serialization fails; the fallback string is
//!   `{}` (mechanism: `unwrap_or_else`).
//! - Refuses an unknown help topic with a message string rather than an error
//!   (mechanism: `match` catch-all arm).
//!
//! ## Limits
//!
//! - Formatting is pure string construction; callers own printing and I/O.
//! - Help text is static: only `HelpMain` substitutes `{version}`, and the
//!   per-command screens carry no version.
//!
//! Cohesive mechanism: `OutputFormatter` renders responses and dispatches the
//! `Help*` screens beside it.

use super::ResponseTypes::{
	MetricsResponse::Struct as MetricsResponse,
	ServiceHealth::Enum as ServiceHealth,
	StatusResponse::Struct as StatusResponse,
};

// =============================================================================
// Help Messages
// =============================================================================

/// General `Air` usage, commands and examples; `{version}` is substituted by
/// `FormatHelp`.
pub const HelpMain:&str = r#"
Air 🪁 - Background Daemon for Land Code Editor
Version: {version}

USAGE:
    Air [COMMAND] [OPTIONS]

COMMANDS:
    status           Show daemon and service status
    restart          Restart services
    config           Manage configuration
    metrics          View performance metrics
    logs             View daemon logs
    debug            Debug and diagnostics
    help             Show help information
    version          Show version information

OPTIONS:
    -h, --help       Show help
    -v, --version    Show version

EXAMPLES:
    Air status --verbose
    Air config get grpc.bind_address
    Air metrics --json
    Air logs --tail=100 --follow
    Air debug health-check

Use 'Air help <command>' for more information about a command.
"#;

/// Help screen for the `status` command.
pub const HelpStatus:&str = r#"
Show daemon and service status

USAGE:
    Air status [OPTIONS]

OPTIONS:
    -s, --service <NAME>    Show status of specific service
    -v, --verbose           Show detailed information
    --json                  Output in JSON format

EXAMPLES:
    Air status
    Air status --service authentication --verbose
    Air status --json
"#;

/// Help screen for the `restart` command.
pub const HelpRestart:&str = r#"
Restart services

USAGE:
    Air restart [OPTIONS]

OPTIONS:
    -s, --service <NAME>    Restart specific service
    -f, --force             Force restart without graceful shutdown

EXAMPLES:
    Air restart
    Air restart --service updates
    Air restart --force
"#;

/// Help screen for the `config` command.
pub const HelpConfig:&str = r#"
Manage configuration

USAGE:
    Air config <SUBCOMMAND> [OPTIONS]

SUBCOMMANDS:
    get <KEY>               Get configuration value
    set <KEY> <VALUE>       Set configuration value
    reload                  Reload configuration from file
    show                    Show current configuration
    validate [PATH]         Validate configuration file

OPTIONS:
    --json                  Output in JSON format
    --validate              Validate before reloading

EXAMPLES:
    Air config get grpc.bind_address
    Air config set updates.auto_download true
    Air config reload --validate
    Air config show --json
"#;

/// Help screen for the `metrics` command.
pub const HelpMetrics:&str = r#"
View performance metrics

USAGE:
    Air metrics [OPTIONS]

OPTIONS:
    -s, --service <NAME>    Show metrics for specific service
    --json                  Output in JSON format

EXAMPLES:
    Air metrics
    Air metrics --service downloader
    Air metrics --json
"#;

/// Help screen for the `logs` command.
pub const HelpLogs:&str = r#"
View daemon logs

USAGE:
    Air logs [OPTIONS]

OPTIONS:
    -s, --service <NAME>    Show logs from specific service
    -n, --tail <N>          Show last N lines (default: 50)

    -f, --filter <PATTERN>  Filter logs by pattern
    --follow                Follow logs in real-time

EXAMPLES:
    Air logs
    Air logs --service updates --tail=100
    Air logs --filter "ERROR" --follow
"#;

/// Help screen for the `debug` command.
pub const HelpDebug:&str = r#"
Debug and diagnostics

USAGE:
    Air debug <SUBCOMMAND> [OPTIONS]

SUBCOMMANDS:
    dump-state              Dump current daemon state
    dump-connections        Dump active connections
    health-check            Perform health check
    diagnostics             Run diagnostics

OPTIONS:
    --json                  Output in JSON format
    --verbose               Show detailed information
    --service <NAME>        Target specific service
    --full                  Full diagnostic level

EXAMPLES:
    Air debug dump-state
    Air debug dump-connections --json
    Air debug health-check --verbose
    Air debug diagnostics --full
"#;

// =============================================================================
// Output Formatting
// =============================================================================

/// Namespace for CLI response and help formatters; holds no state.
pub struct OutputFormatter;

impl OutputFormatter {
	/// Renders a status response as pretty JSON, a detailed box or a compact
	/// list.
	pub fn FormatStatus(
		response:&StatusResponse,

		verbose:bool,

		json:bool,
	) -> String {
		if json {
			serde_json::to_string_pretty(response)
				.unwrap_or_else(|_| "{}".to_string())
		} else if verbose {
			Self::FormatStatusVerbose(response)
		} else {
			Self::FormatStatusCompact(response)
		}
	}

	fn FormatStatusCompact(response:&StatusResponse) -> String {
		let daemon_status = if response.daemon_running {
			"🟢 Running"
		} else {
			"🔴 Stopped"
		};

		let mut output = Hosted::Text::Builder::New();

		output.Line(&format!("Air Daemon {}", daemon_status));
		output.Line(&format!("Version: {}", response.version));
		output.Line(&format!("Uptime: {}s", response.uptime_secs));
		output.Line("");
		output.Line("Services:");

		for (name, status) in &response.services {
			let health_symbol = match status.health {
				ServiceHealth::Healthy => "🟢",

				ServiceHealth::Degraded => "🟡",

				ServiceHealth::Unhealthy => "🔴",

				ServiceHealth::Unknown => "⚪",
			};

			output.Line(&format!(
				"  {} {} - {} (uptime: {}s)",
				health_symbol,
				name,
				if status.running { "Running" } else { "Stopped" },
				status.uptime_secs
			));
		}

		output.Finish()
	}

	fn FormatStatusVerbose(response:&StatusResponse) -> String {
		let mut output = Hosted::Text::Builder::New();

		output.Line("╔════════════════════════════════════════╗");
		output.Line("║ Air Daemon Status");
		output.Line("╠════════════════════════════════════════╣");
		output.Line(&format!(
			"║ Status:   {}",
			if response.daemon_running { "Running" } else { "Stopped" }
		));
		output.Line(&format!("║ Version:  {}", response.version));
		output.Line(&format!("║ Uptime:   {} seconds", response.uptime_secs));
		output.Line(&format!("║ Time:     {}", response.timestamp));
		output.Line("╠════════════════════════════════════════╣");

		output.Line("║ Services:");

		for (name, status) in &response.services {
			let health_text = match status.health {
				ServiceHealth::Healthy => "Healthy",

				ServiceHealth::Degraded => "Degraded",

				ServiceHealth::Unhealthy => "Unhealthy",

				ServiceHealth::Unknown => "Unknown",
			};

			output.Line(&format!("║   • {} ({})", name, if status.running { "running" } else { "stopped" }));
			output.Line(&format!(
				"║     Status: {}",
				if status.running { "Active" } else { "Inactive" }
			));
			output.Line(&format!("║     Health: {}", health_text));
			output.Line(&format!(
				"║     Uptime: {} seconds",
				status.uptime_secs
			));

			match &status.error {
				Some(error) => {
					output.Line(&format!("║     Error: {}", error));
				},

				None => {},
			}
		}

		output.Line("╚════════════════════════════════════════╝");

		output.Finish()
	}

	/// Renders a metrics response as pretty JSON or a boxed human summary.
	pub fn FormatMetrics(response:&MetricsResponse, json:bool) -> String {
		if json {
			serde_json::to_string_pretty(response)
				.unwrap_or_else(|_| "{}".to_string())
		} else {
			Self::FormatMetricsHuman(response)
		}
	}

	fn FormatMetricsHuman(response:&MetricsResponse) -> String {
		let mut output = Hosted::Text::Builder::New();

		output.Line("╔════════════════════════════════════════╗");
		output.Line("║ Air Daemon Metrics");
		output.Line("╠════════════════════════════════════════╣");
		output.Line(&format!(
			"║ Memory:     {:.1}MB / {:.1}MB",
			response.memory_used_mb, response.memory_available_mb
		));
		output.Line(&format!(
			"║ CPU:        {:.1}%",
			response.cpu_usage_percent
		));
		output.Line(&format!(
			"║ Disk:       {}MB / {}MB",
			response.disk_used_mb, response.disk_available_mb
		));
		output.Line(&format!(
			"║ Connections: {}",
			response.active_connections
		));
		output.Line(&format!(
			"║ Requests:   {} success, {} failed",
			response.processed_requests, response.failed_requests
		));
		output.Line("╚════════════════════════════════════════╝");

		output.Finish()
	}

	/// Returns the help screen for `topic`, or an unknown-topic message.
	pub fn FormatHelp(topic:Option<&str>, version:&str) -> String {
		match topic {
			None => HelpMain.replace("{version}", version),

			Some("status") => HelpStatus.to_string(),

			Some("restart") => HelpRestart.to_string(),

			Some("config") => HelpConfig.to_string(),

			Some("metrics") => HelpMetrics.to_string(),

			Some("logs") => HelpLogs.to_string(),

			Some("debug") => HelpDebug.to_string(),

			_ => {
				format!(
					"Unknown help topic: {}\n\nUse 'Air help' for general \
					 help.",
					topic.unwrap_or("unknown")
				)
			},
		}
	}
}
