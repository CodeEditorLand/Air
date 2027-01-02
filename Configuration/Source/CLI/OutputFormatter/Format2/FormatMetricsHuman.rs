//! # LibraryAir::CLI::OutputFormatter::Format2::FormatMetricsHuman: render a metrics response as the boxed human-readable report

impl CLIOutputFormatter {
	pub(super) fn FormatMetricsHuman(response: &MetricsResponse) -> String {
		let mut output = Hosted::Text::Builder::TextBuilderRow::New();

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

use crate::CLI::{
	OutputFormatter::CLIOutputFormatter,
	ResponseTypes::{
		MetricsResponse::ResponseTypesMetricsResponse as MetricsResponse,
		ServiceHealth::ResponseTypesServiceHealth as ServiceHealth,
		StatusResponse::ResponseTypesStatusResponse as StatusResponse,
	},
};
