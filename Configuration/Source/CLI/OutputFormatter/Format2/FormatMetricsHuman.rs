use crate::CLI::ResponseTypes::MetricsResponse::Struct as MetricsResponse;
use crate::CLI::ResponseTypes::ServiceHealth::Enum as ServiceHealth;
use crate::CLI::ResponseTypes::StatusResponse::Struct as StatusResponse;
use crate::CLI::OutputFormatter::Struct;

impl Struct {
	pub(super) fn FormatMetricsHuman(response:&MetricsResponse) -> String {
		let mut output = Hosted::Text::Builder::Struct::New();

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
