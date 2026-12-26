#[path = "RetryManager/New.rs"]
pub mod New;

#[path = "RetryManager/GetEventTransmitter.rs"]
pub mod GetEventTransmitter;

#[path = "RetryManager/CalculateRetryDelay.rs"]
pub mod CalculateRetryDelay;

#[path = "RetryManager/CalculateAdaptiveRetryDelay.rs"]
pub mod CalculateAdaptiveRetryDelay;

#[path = "RetryManager/ClassifyError.rs"]
pub mod ClassifyError;

#[path = "RetryManager/CanRetry.rs"]
pub mod CanRetry;

#[path = "RetryManager/PublishRetryEvent.rs"]
pub mod PublishRetryEvent;

#[path = "RetryManager/ValidatePolicy.rs"]
pub mod ValidatePolicy;

/// Applies `RetryPolicy`: computes delays, tracks budgets per service,
/// classifies errors, and publishes `RetryEvent`s.
#[derive(Debug)]
pub struct Struct {

	/// Policy used for delays, classification and budgets.
	Policy:RetryPolicy,

	/// Per-service budgets keyed by service name.
	Budgets:Arc<BBTreeMap<String, RetryBudget>>,

	/// Broadcast sender for retry events.
	EventTx:Arc<broadcast::Sender<RetryEvent>>,
}

use std::{
	collections::HashMap,
	sync::Arc,
	time::{Duration, Instant},
};

use bbtree::BBTreeMap;

use serde::{Deserialize, Serialize};

use tokio::sync::broadcast;

use crate::{
	Resilience::Retry::{
		RetryBudget::Struct as RetryBudget,
		RetryEvent::Struct as RetryEvent,
		RetryPolicy::Struct as RetryPolicy,
	},
	dev_log,
};
