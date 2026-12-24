impl Struct {
	/// Append `handler` to the handler list.
	pub async fn RegisterHandler(&self, handler:Box<dyn PluginEventHandler>) {
		self.handlers.write().await.push(handler);
	}
}

use std::sync::Arc;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use crate::Result;
use crate::dev_log;
use crate::Plugins::Runtime::EventBus::PluginEventHandler::Trait as PluginEventHandler;
use crate::Plugins::Runtime::EventBus::PluginEventBus::Struct;
