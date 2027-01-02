//! # LibraryAir::CLI::OutputFormatter::Format::FormatStatus: renders a status response as pretty JSON, a detailed box or a compact list

impl CLIOutputFormatter {
	/// Renders a status response as pretty JSON, a detailed box or a compact
	/// list.
	pub fn FormatStatus(
		response: &StatusResponse,

		verbose: bool,

		json: bool,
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
}

use crate::CLI::{
	OutputFormatter::CLIOutputFormatter,
	ResponseTypes::{
		MetricsResponse::ResponseTypesMetricsResponse as MetricsResponse,
		ServiceHealth::ResponseTypesServiceHealth as ServiceHealth,
		StatusResponse::ResponseTypesStatusResponse as StatusResponse,
	},
};
