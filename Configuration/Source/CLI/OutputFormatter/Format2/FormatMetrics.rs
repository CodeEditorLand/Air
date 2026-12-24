use crate::CLI::ResponseTypes::MetricsResponse::Struct as MetricsResponse;
use crate::CLI::ResponseTypes::ServiceHealth::Enum as ServiceHealth;
use crate::CLI::ResponseTypes::StatusResponse::Struct as StatusResponse;
use crate::CLI::OutputFormatter::Struct;

impl Struct {
	/// Renders a metrics response as pretty JSON or a boxed human summary.
	pub fn FormatMetrics(response:&MetricsResponse, json:bool) -> String {
		if json {
			serde_json::to_string_pretty(response)
				.unwrap_or_else(|_| "{}".to_string())
		} else {
			Self::FormatMetricsHuman(response)
		}
	}
}
