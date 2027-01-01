//! # HealthCheck::Record::HealthCheckRecord: one check's outcome
//!
//! ## Contract
//!
//! - `Struct { Timestamp, ServiceName, Status, ResponseTimeMs, ErrorMessage }`:
//!   one entry in the health history.
//! - `MUST` carry a timestamp (`Timestamp` is a required field).
//! - `MUST NOT` report an unmeasured time as zero: `ResponseTimeMs` is optional
//!   (mechanism: `Option<u64>`).
//!
//! ## Limits
//!
//! - `HealthCheckRecordKind` binds the body; `HealthCheckRecordRow =
//!   Container<HealthCheckRecordKind>` is the canonical Container measurement
//!   row with `NoticeID` `AirHealthCheckRecord:<ServiceName>:<Timestamp>`, a
//!   `Validate` hook and a populated `ContainerMeasure`.

/// Health check record for history tracking.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordHealthCheckRecord {
	/// Check time in milliseconds since the UNIX epoch.
	pub Timestamp: u64,

	/// Service name.
	pub ServiceName: String,

	/// Health status.
	pub Status: HealthStatus,

	/// Response time in milliseconds, when measured.
	pub ResponseTimeMs: Option<u64>,

	/// Error message, if any.
	pub ErrorMessage: Option<String>,
}

/// Validation hook for one health check history record body.
pub fn Validate_HealthCheckRecord(
	Body: &RecordHealthCheckRecord,
) -> Result<(), String> {
	if Body.ServiceName.trim().is_empty() {
		return Err(String::from(
			"AirHealthCheckRecord: ServiceName is required",
		));
	}

	Ok(())
}

Common::Define_Notice_Kind!(
	HealthCheckRecordKind,
	"AirHealthCheckRecord",
	RecordHealthCheckRecord,
	Columns = [
		"Timestamp",
		"ServiceName",
		"Status",
		"ResponseTimeMs",
		"ErrorMessage"
	],
	Validate = Validate_HealthCheckRecord
);

/// Canonical Container measurement row for one health check history record.
pub type HealthCheckRecordRow =
	Common::Notice::Container<HealthCheckRecordKind>;

impl RecordHealthCheckRecord {
	/// Builds one canonical Container row with identity and derived
	/// ContainerMeasure.
	pub fn Into_Row(self) -> HealthCheckRecordRow {
		let NoticeID = format!(
			"AirHealthCheckRecord:{}:{}",
			self.ServiceName, self.Timestamp
		);

		let mut Row = HealthCheckRecordRow::From_Body(NoticeID, self);

		Row.Measure = Row.Body.Measure();

		Row
	}

	/// Derives the ContainerMeasure for this health check record.
	pub fn Measure(&self) -> Common::Notice::ContainerMeasure {
		let Healthy = self.Status.Is_Healthy();

		let Samples = Common::Notice::ContainerCount::New(1);

		let Covered = Common::Notice::ContainerCount::New(match Healthy {
			true => 1,

			false => 0,
		});

		Common::Notice::ContainerMeasure {
			Unit: Common::Notice::ContainerUnit::One(),

			Count: Samples,

			Weight: Common::Notice::ContainerWeight::New(
				self.ResponseTimeMs.unwrap_or(0).saturating_add(1),
			),

			Coverage: Common::Notice::ContainerRatio::Coverage(
				Covered, Samples,
			),

			Fulfillment: Common::Notice::ContainerRatio::Fulfillment(
				Covered, Samples,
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

use crate::HealthCheck::Contract::HealthStatus::ContractHealthStatus as HealthStatus;
