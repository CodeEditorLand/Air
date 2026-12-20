//! # Air::CLI::OutputFormatter: render status and metrics text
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
//! - `MUST NOT` panic when JSON serialization fails; the fallback string is
//!   `{}` (mechanism: `unwrap_or_else`).
//!
//! ## Limits
//!
//! - Formatting is pure string construction; callers own printing and I/O.
//!
//! Because: the help text is clap's, generated from `CLI::Verb`; this module
//! renders only the responses the handler receives.

use super::ResponseTypes::{
	MetricsResponse::Struct as MetricsResponse,
	ServiceHealth::Enum as ServiceHealth,
	StatusResponse::Struct as StatusResponse,
};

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

			output.Line(&format!(
				"║   • {} ({})",

				name,

				if status.running { "running" } else { "stopped" }
			));

			output.Line(&format!(
				"║     Status: {}",

				if status.running { "Active" } else { "Inactive" }
			));

			output.Line(&format!("║     Health: {}", health_text));

			output
				.Line(&format!("║     Uptime: {} seconds", status.uptime_secs));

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

		output
			.Line(&format!("║ CPU:        {:.1}%", response.cpu_usage_percent));

		output.Line(&format!(
			"║ Disk:       {}MB / {}MB",

			response.disk_used_mb, response.disk_available_mb
		));

		output.Line(&format!("║ Connections: {}", response.active_connections));

		output.Line(&format!(
			"║ Requests:   {} success, {} failed",

			response.processed_requests, response.failed_requests
		));

		output.Line("╚════════════════════════════════════════╝");

		output.Finish()
	}
}
