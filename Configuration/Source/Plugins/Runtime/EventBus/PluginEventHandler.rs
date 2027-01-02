//! # LibraryAir::Plugins::Runtime::EventBus::PluginEventHandler: async handler trait for plugin events

/// Async handler trait for plugin events.
#[async_trait]
pub trait EventBusPluginEventHandler: Send + Sync {
	/// Handle one emitted `event`; an `Err` is logged by `Emit` and does not
	/// stop delivery.
	async fn Event(&self, event: &PluginEvent) -> Result<()>;
}

use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{
	Plugins::Runtime::EventBus::PluginEvent::EventBusPluginEvent as PluginEvent,
	Result,
	dev_log,
};
