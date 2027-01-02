//! # LibraryAir::CLI::OutputFormatter::Format2::FormatMetrics: renders a metrics response as pretty JSON or a boxed human summary

impl CLIOutputFormatter {
	/// Renders a metrics response as pretty JSON or a boxed human summary.
	pub fn FormatMetrics(response: &MetricsResponse, json: bool) -> String {
		if json {
			serde_json::to_string_pretty(response)
				.unwrap_or_else(|_| "{}".to_string())
		} else {
			Self::FormatMetricsHuman(response)
		}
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
