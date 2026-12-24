use std::sync::Arc;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use crate::Result;
use crate::dev_log;
use crate::Plugins::Runtime::EventBus::PluginEvent::Enum as PluginEvent;

/// Async handler trait for plugin events.
#[async_trait]
pub trait Trait: Send + Sync {
	/// Handle one emitted `event`; an `Err` is logged by `Emit` and does not
	/// stop delivery.
	async fn Event(&self, event:&PluginEvent) -> Result<()>;
}
