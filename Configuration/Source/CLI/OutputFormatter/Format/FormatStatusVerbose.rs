use crate::CLI::ResponseTypes::MetricsResponse::Struct as MetricsResponse;
use crate::CLI::ResponseTypes::ServiceHealth::Enum as ServiceHealth;
use crate::CLI::ResponseTypes::StatusResponse::Struct as StatusResponse;
use crate::CLI::OutputFormatter::Struct;

impl Struct {
	pub(super) fn FormatStatusVerbose(response:&StatusResponse) -> String {
		let mut output = Hosted::Text::Builder::Struct::New();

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
