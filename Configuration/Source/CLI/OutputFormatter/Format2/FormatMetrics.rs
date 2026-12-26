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

use crate::CLI::{
	OutputFormatter::Struct,
	ResponseTypes::{
		MetricsResponse::Struct as MetricsResponse,
		ServiceHealth::Enum as ServiceHealth,
		StatusResponse::Struct as StatusResponse,
	},
};
