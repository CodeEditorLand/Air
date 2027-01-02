//! # LibraryAir::CLI::OutputFormatter::Format::FormatStatusCompact: render a status response as the compact text summary

impl CLIOutputFormatter {
	pub(super) fn FormatStatusCompact(response: &StatusResponse) -> String {
		let daemon_status = if response.daemon_running {
			"🟢 Running"
		} else {
			"🔴 Stopped"
		};

		let mut output = Hosted::Text::Builder::TextBuilderRow::New();

		output.Line(&format!("Air Daemon {}", daemon_status));

		output.Line(&format!("Version: {}", response.version));

		output.Line(&format!("Uptime: {}s", response.uptime_secs));

		output.Line("");

		output.Line("Services:");

		for (name, status) in &response.services {
			output.Line(&format!(
				"  {} {} - {} (uptime: {}s)",
				(match status.health {
					ServiceHealth::Healthy => "🟢",

					ServiceHealth::Degraded => "🟡",

					ServiceHealth::Unhealthy => "🔴",

					ServiceHealth::Unknown => "⚪",
				}),
				name,
				if status.running { "Running" } else { "Stopped" },
				status.uptime_secs
			));
		}

		output.Finish()
	}
}

use crate::CLI::{
	OutputFormatter::CLIOutputFormatter,
	ResponseTypes::{
		MetricsResponse::ResponseTypesMetricsResponse as MetricsResponse,
		ServiceHealth::ResponseTypesServiceHealth as ServiceHealth,
		StatusResponse::ResponseTypesStatusResponse as StatusResponse,
	},
};
