//! # LibraryAir::CLI::OutputFormatter::Format::FormatStatusVerbose: render a status response as the boxed verbose report

impl CLIOutputFormatter {
	pub(super) fn FormatStatusVerbose(response: &StatusResponse) -> String {
		let mut output = Hosted::Text::Builder::TextBuilderRow::New();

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
}

use crate::CLI::{
	OutputFormatter::CLIOutputFormatter,
	ResponseTypes::{
		MetricsResponse::ResponseTypesMetricsResponse as MetricsResponse,
		ServiceHealth::ResponseTypesServiceHealth as ServiceHealth,
		StatusResponse::ResponseTypesStatusResponse as StatusResponse,
	},
};
