//! # LibraryAir::Resilience::Retry::RetryManager::CanRetry: return whether the service budget allows another attempt; inserts a budget for an unseen service and returns `false` without recording an attempt on that call

impl RetryRetryManager {
	/// Return whether the service budget allows another attempt; inserts a
	/// budget for an unseen service and returns `false` without recording an
	/// attempt on that call.
	pub async fn CanRetry(&self, service: &str) -> bool {
		let mut Allowed = false;

		let _ = self.Budgets.update_or_insert(
			service.to_string(),
			RetryBudget::With_Clock(
				self.Policy.BudgetPerMinute,
				self.Clock.clone(),
			),
			|_, Budget, _| {
				Allowed = Budget.CanRetry();
			},
		);

		Allowed
	}
}

use std::{
	sync::Arc,
	time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

use crate::{
	Resilience::Retry::{
		RetryBudget::RetryRetryBudget as RetryBudget,
		RetryManager::RetryRetryManager,
	},
	dev_log,
};
