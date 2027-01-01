//! # HealthCheck::Record::PerformanceIndicators: how the system is degrading
//!
//! ## Contract
//!
//! - `PerformanceIndicators`: p99 and p95 latency, throughput, error rate, the
//!   `DegradationLevel` and an optional `BottleneckService`.
//! - `Default`: all measurements `0.0`, `DegradationLevel::Optimal`,
//!   `BottleneckService` `None`.
//!
//! ## Limits
//!
//! - `PerformanceIndicatorsKind` binds the body; `PerformanceIndicatorsRow =
//!   Container<PerformanceIndicatorsKind>` is the canonical Container
//!   measurement row with `NoticeID` `AirHealthCheckPerformanceIndicators`, a
//!   `Validate` hook and a populated `ContainerMeasure`.
//! - Nothing in Air computes these values; callers supply the measurements and
//!   `HealthCheckResponse::new` fills the default.
//! - `BottleneckService` is left to the caller; nothing decides it here.

pub mod ImplDefault;

/// Performance degradation indicators.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordPerformanceIndicators {
	/// 99th percentile response time in milliseconds.
	pub ResponseTimeP99Ms: f64,

	/// 95th percentile response time in milliseconds.
	pub ResponseTimeP95Ms: f64,

	/// Requests served per second.
	pub RequestThroughputPerSec: f64,

	/// Error rate as a percentage.
	pub ErrorRatePercent: f64,

	/// Degradation level derived from the measurements.
	pub DegradationLevel: DegradationLevel,

	/// Service identified as the bottleneck, when one is.
	pub BottleneckService: Option<String>,
}

/// Validation hook for one performance indicators body.
pub fn Validate_PerformanceIndicators(
	Body: &RecordPerformanceIndicators,
) -> Result<(), String> {
	for (Label, Value) in [
		("ResponseTimeP99Ms", Body.ResponseTimeP99Ms),
		("ResponseTimeP95Ms", Body.ResponseTimeP95Ms),
		("RequestThroughputPerSec", Body.RequestThroughputPerSec),
	] {
		if !Value.is_finite() || Value < 0.0 {
			return Err(format!(
				"AirHealthCheckPerformanceIndicators: {Label} must be finite and non-negative"
			));
		}
	}

	if !Body.ErrorRatePercent.is_finite()
		|| Body.ErrorRatePercent < 0.0
		|| Body.ErrorRatePercent > 100.0
	{
		return Err(String::from(
			"AirHealthCheckPerformanceIndicators: ErrorRatePercent must be finite and within 0..=100",
		));
	}

	Ok(())
}

Common::Define_Notice_Kind!(
	PerformanceIndicatorsKind,
	"AirHealthCheckPerformanceIndicators",
	RecordPerformanceIndicators,
	Columns = [
		"ResponseTimeP99Ms",
		"ResponseTimeP95Ms",
		"RequestThroughputPerSec",
		"ErrorRatePercent",
		"DegradationLevel",
		"BottleneckService"
	],
	Validate = Validate_PerformanceIndicators
);

/// Canonical Container measurement row for one performance indicators report.
pub type PerformanceIndicatorsRow =
	Common::Notice::Container<PerformanceIndicatorsKind>;

impl RecordPerformanceIndicators {
	/// Builds one canonical Container row with identity and derived
	/// ContainerMeasure.
	pub fn Into_Row(self) -> PerformanceIndicatorsRow {
		let mut Row = PerformanceIndicatorsRow::From_Body(
			String::from("AirHealthCheckPerformanceIndicators"),
			self,
		);

		Row.Measure = Row.Body.Measure();

		Row
	}

	/// Derives the ContainerMeasure for this performance indicators row.
	pub fn Measure(&self) -> Common::Notice::ContainerMeasure {
		let Available =
			(100.0 - self.ErrorRatePercent.clamp(0.0, 100.0)).round() as u64;

		let Serving = matches!(
			&self.DegradationLevel,
			DegradationLevel::Optimal | DegradationLevel::Acceptable
		);

		Common::Notice::ContainerMeasure {
			Unit: Common::Notice::ContainerUnit::One(),

			Count: Common::Notice::ContainerCount::New(1),

			Weight: Common::Notice::ContainerWeight::New(1),

			Coverage: Common::Notice::ContainerRatio::Coverage(
				Common::Notice::ContainerCount::New(Available),
				Common::Notice::ContainerCount::New(100),
			),

			Fulfillment: Common::Notice::ContainerRatio::Fulfillment(
				Common::Notice::ContainerCount::New(match Serving {
					true => 1,

					false => 0,
				}),
				Common::Notice::ContainerCount::New(1),
			),

			Support_Score: Common::Notice::ContainerScore::New(
				Available as f64,
				Common::Notice::ContainerWeight::New(1),
			),

			Disabled: Common::Notice::ContainerCount::Zero(),
		}
	}
}

use serde::{Deserialize, Serialize};

use crate::HealthCheck::Contract::DegradationLevel::ContractDegradationLevel as DegradationLevel;
