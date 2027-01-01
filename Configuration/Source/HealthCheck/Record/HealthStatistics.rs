//! # HealthCheck::Record::HealthStatistics: the health tally
//!
//! ## Contract
//!
//! - `HealthStatistics`: service counts by status, `TotalChecks`,
//!   `AverageResponseTimeMs` and `SuccessRate`.
//! - `OverallHealthPercentage(&self) -> f64`: `HealthyServices / TotalServices`
//!   as a percentage; `0.0` when `TotalServices` is zero.
//!
//! ## Limits
//!
//! - `HealthStatisticsKind` binds the body; `HealthStatisticsRow =
//!   Container<HealthStatisticsKind>` is the canonical Container measurement
//!   row with `NoticeID` `AirHealthCheckStatistics`, a `Validate` hook and a
//!   populated `ContainerMeasure` (checks count, services weight, healthy
//!   coverage, serving fulfillment and success-rate score).
//! - `SuccessRate` is counted in healthy records out of all history records,
//!   not out of checks that ran.

pub mod OverallHealthPercentage;

/// Health statistics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordHealthStatistics {
	/// Services registered for monitoring.
	pub TotalServices: usize,

	/// Services whose last status is `Healthy`.
	pub HealthyServices: usize,

	/// Services whose last status is `Degraded`.
	pub DegradedServices: usize,

	/// Services whose last status is `Unhealthy`.
	pub UnhealthyServices: usize,

	/// Records currently held in the history.
	pub TotalChecks: usize,

	/// Mean response time across history records, in milliseconds.
	pub AverageResponseTimeMs: f64,

	/// Healthy records as a percentage of all history records.
	pub SuccessRate: f64,
}

/// Validation hook for one health statistics body.
pub fn Validate_HealthStatistics(
	Body: &RecordHealthStatistics,
) -> Result<(), String> {
	if Body
		.HealthyServices
		.saturating_add(Body.DegradedServices)
		.saturating_add(Body.UnhealthyServices)
		> Body.TotalServices
	{
		return Err(String::from(
			"AirHealthCheckStatistics: status counts exceed TotalServices",
		));
	}

	if !Body.AverageResponseTimeMs.is_finite()
		|| Body.AverageResponseTimeMs < 0.0
	{
		return Err(String::from(
			"AirHealthCheckStatistics: AverageResponseTimeMs must be finite and non-negative",
		));
	}

	if !Body.SuccessRate.is_finite()
		|| Body.SuccessRate < 0.0
		|| Body.SuccessRate > 100.0
	{
		return Err(String::from(
			"AirHealthCheckStatistics: SuccessRate must be finite and within 0..=100",
		));
	}

	Ok(())
}

Common::Define_Notice_Kind!(
	HealthStatisticsKind,
	"AirHealthCheckStatistics",
	RecordHealthStatistics,
	Columns = [
		"TotalServices",
		"HealthyServices",
		"DegradedServices",
		"UnhealthyServices",
		"TotalChecks",
		"AverageResponseTimeMs",
		"SuccessRate"
	],
	Validate = Validate_HealthStatistics
);

/// Canonical Container measurement row for one health statistics report.
pub type HealthStatisticsRow = Common::Notice::Container<HealthStatisticsKind>;

impl RecordHealthStatistics {
	/// Builds one canonical Container row with identity and derived
	/// ContainerMeasure.
	pub fn Into_Row(self) -> HealthStatisticsRow {
		let mut Row = HealthStatisticsRow::From_Body(
			String::from("AirHealthCheckStatistics"),
			self,
		);

		Row.Measure = Row.Body.Measure();

		Row
	}

	/// Derives the ContainerMeasure for this health statistics row.
	pub fn Measure(&self) -> Common::Notice::ContainerMeasure {
		let Services = self.TotalServices as u64;

		let Serving =
			self.HealthyServices.saturating_add(self.DegradedServices) as u64;

		Common::Notice::ContainerMeasure {
			Unit: Common::Notice::ContainerUnit::One(),

			Count: Common::Notice::ContainerCount::New(self.TotalChecks as u64),

			Weight: Common::Notice::ContainerWeight::New(Services),

			Coverage: Common::Notice::ContainerRatio::Coverage(
				Common::Notice::ContainerCount::New(
					self.HealthyServices as u64,
				),
				Common::Notice::ContainerCount::New(Services),
			),

			Fulfillment: Common::Notice::ContainerRatio::Fulfillment(
				Common::Notice::ContainerCount::New(Serving),
				Common::Notice::ContainerCount::New(Services),
			),

			Support_Score: Common::Notice::ContainerScore::New(
				self.SuccessRate.clamp(0.0, 100.0),
				Common::Notice::ContainerWeight::New(1),
			),

			Disabled: Common::Notice::ContainerCount::Zero(),
		}
	}
}

use serde::{Deserialize, Serialize};
