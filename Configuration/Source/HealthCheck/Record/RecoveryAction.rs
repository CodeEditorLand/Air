//! # HealthCheck::Record::RecoveryAction: one configured remedy
//!
//! ## Contract
//!
//! - `Struct { Name, ServiceName, Trigger, Action, MaxRetries, RetryCount }`: a
//!   named recovery rule for one service.
//!
//! ## Limits
//!
//! - `RecoveryActionKind` binds the body; `RecoveryActionRow =
//!   Container<RecoveryActionKind>` is the canonical Container measurement row
//!   with `NoticeID` `AirHealthCheckRecoveryAction:<Name>`, a `Validate` hook
//!   and a populated `ContainerMeasure`.
//! - `HealthCheckManager::RegisterRecoveryAction` stores rules by `Name`, but
//!   the recovery path does not consult them; it dispatches on `ServiceName`
//!   strings.
//! - `MaxRetries` and `RetryCount` are plain body fields; the Manager checks
//!   and increments them while dispatching recovery actions.

/// Recovery action configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordRecoveryAction {
	/// Action name, used as the map key.
	pub Name: String,

	/// Service the rule applies to.
	pub ServiceName: String,

	/// Condition that fires the action.
	pub Trigger: RecoveryTrigger,

	/// Action to take.
	pub Action: RecoveryActionType,

	/// Maximum retry attempts.
	pub MaxRetries: u32,

	/// Current retry count.
	pub RetryCount: u32,
}

/// Validation hook for one recovery action body.
pub fn Validate_RecoveryAction(
	Body: &RecordRecoveryAction,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"AirHealthCheckRecoveryAction: Name is required",
		));
	}

	if Body.ServiceName.trim().is_empty() {
		return Err(String::from(
			"AirHealthCheckRecoveryAction: ServiceName is required",
		));
	}

	Ok(())
}

Common::Define_Notice_Kind!(
	RecoveryActionKind,
	"AirHealthCheckRecoveryAction",
	RecordRecoveryAction,
	Columns = [
		"Name",
		"ServiceName",
		"Trigger",
		"Action",
		"MaxRetries",
		"RetryCount"
	],
	Validate = Validate_RecoveryAction
);

/// Canonical Container measurement row for one recovery action rule.
pub type RecoveryActionRow = Common::Notice::Container<RecoveryActionKind>;

impl RecordRecoveryAction {
	/// Builds one canonical Container row with identity and derived
	/// ContainerMeasure.
	pub fn Into_Row(self) -> RecoveryActionRow {
		let NoticeID = format!("AirHealthCheckRecoveryAction:{}", self.Name);

		let mut Row = RecoveryActionRow::From_Body(NoticeID, self);

		Row.Measure = Row.Body.Measure();

		Row
	}

	/// Derives the ContainerMeasure for this recovery action row.
	pub fn Measure(&self) -> Common::Notice::ContainerMeasure {
		let Budget = self.MaxRetries.max(1) as u64;

		let Used = self.RetryCount as u64;

		Common::Notice::ContainerMeasure {
			Unit: Common::Notice::ContainerUnit::One(),

			Count: Common::Notice::ContainerCount::New(self.MaxRetries as u64),

			Weight: Common::Notice::ContainerWeight::New(Used),

			Coverage: Common::Notice::ContainerRatio::Progress(
				Common::Notice::ContainerCount::New(Used),
				Common::Notice::ContainerCount::New(Budget),
			),

			Fulfillment: Common::Notice::ContainerRatio::Progress(
				Common::Notice::ContainerCount::New(Used),
				Common::Notice::ContainerCount::New(Budget),
			),

			Support_Score: Common::Notice::ContainerScore::New(
				match self.MaxRetries == 0 || self.RetryCount < self.MaxRetries
				{
					true => 100.0,

					false => 0.0,
				},
				Common::Notice::ContainerWeight::New(1),
			),

			Disabled: Common::Notice::ContainerCount::Zero(),
		}
	}
}

use serde::{Deserialize, Serialize};

use crate::HealthCheck::Contract::{
	RecoveryActionType::ContractRecoveryActionType as RecoveryActionType,
	RecoveryTrigger::ContractRecoveryTrigger as RecoveryTrigger,
};
