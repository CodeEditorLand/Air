//! # HealthCheck::Record::ServiceHealth: one service's recorded health
//!
//! ## Contract
//!
//! - `Struct { ServiceName, Status, LastCheck, LastSuccess, FailureCount,
//!   ErrorMessage, ResponseTimeMs, CheckLevel }`: one service's verdict
//!   together with the check timestamps, failure count and last error.
//! - `ServiceHealthKind` binds the body; `ServiceHealthRow =
//!   Container<ServiceHealthKind>` is the canonical Container measurement row
//!   with `NoticeID` `AirHealthCheckServiceHealth:<ServiceName>`, a `Validate`
//!   hook and a populated `ContainerMeasure` (one service, failure count
//!   weight, healthy coverage/fulfillment ratio and health support score).
//!
//! ## Limits
//!
//! - A plain record: it carries no check logic and does not verify that
//!   `LastCheck` or `LastSuccess` is recent; `HealthCheckManager` populates and
//!   updates it.

/// One service's recorded health and the evidence of its last check.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordServiceHealthRow {
	/// Service name.
	pub ServiceName: String,

	/// Current health status.
	pub Status: HealthStatus,

	/// Time of the last check in milliseconds since the UNIX epoch.
	pub LastCheck: u64,

	/// Time of the last successful check in milliseconds since the UNIX
	/// epoch, when one has succeeded.
	pub LastSuccess: Option<u64>,

	/// Consecutive failed checks.
	pub FailureCount: u32,

	/// Message from the last failed check, when one failed.
	pub ErrorMessage: Option<String>,

	/// Last measured response time in milliseconds, when measured.
	pub ResponseTimeMs: Option<u64>,

	/// Depth of the check that produced the status.
	pub CheckLevel: HealthCheckLevel,
}

/// Validation hook for one service health body.
pub fn Validate_ServiceHealth(
	Body: &RecordServiceHealthRow,
) -> Result<(), String> {
	if Body.ServiceName.trim().is_empty() {
		return Err(String::from(
			"AirHealthCheckServiceHealth: ServiceName is required",
		));
	}

	Ok(())
}

Common::Define_Notice_Kind!(
	ServiceHealthKind,
	"AirHealthCheckServiceHealth",
	RecordServiceHealthRow,
	Columns = [
		"ServiceName",
		"Status",
		"LastCheck",
		"LastSuccess",
		"FailureCount",
		"ErrorMessage",
		"ResponseTimeMs",
		"CheckLevel"
	],
	Validate = Validate_ServiceHealth
);

/// Canonical Container measurement row for one service health record.
pub type ServiceHealthRow = Common::Notice::Container<ServiceHealthKind>;

impl RecordServiceHealthRow {
	/// Builds one canonical Container row with identity and derived
	/// ContainerMeasure.
	pub fn Into_Row(self) -> ServiceHealthRow {
		let NoticeID =
			format!("AirHealthCheckServiceHealth:{}", self.ServiceName);

		let mut Row = ServiceHealthRow::From_Body(NoticeID, self);

		Row.Measure = Row.Body.Measure();

		Row
	}

	/// Derives the ContainerMeasure for this service health row.
	pub fn Measure(&self) -> Common::Notice::ContainerMeasure {
		let Healthy = self.Status.Is_Healthy();

		let Degraded = matches!(&self.Status, HealthStatus::Degraded);

		Common::Notice::ContainerMeasure {
			Unit: Common::Notice::ContainerUnit::One(),

			Count: Common::Notice::ContainerCount::New(1),

			Weight: Common::Notice::ContainerWeight::New(
				1 + self.FailureCount as u64,
			),

			Coverage: Common::Notice::ContainerRatio::Coverage(
				Common::Notice::ContainerCount::New(match Healthy {
					true => 1,

					false => 0,
				}),
				Common::Notice::ContainerCount::New(1),
			),

			Fulfillment: Common::Notice::ContainerRatio::Fulfillment(
				Common::Notice::ContainerCount::New(
					match Healthy || Degraded {
						true => 1,

						false => 0,
					},
				),
				Common::Notice::ContainerCount::New(1),
			),

			Support_Score: Common::Notice::ContainerScore::New(
				self.Status.Support_Score(),
				Common::Notice::ContainerWeight::New(1),
			),

			Disabled: Common::Notice::ContainerCount::Zero(),
		}
	}
}

use serde::{Deserialize, Serialize};

use crate::HealthCheck::Contract::{
	HealthCheckLevel::ContractHealthCheckLevel as HealthCheckLevel,
	HealthStatus::ContractHealthStatus as HealthStatus,
};
