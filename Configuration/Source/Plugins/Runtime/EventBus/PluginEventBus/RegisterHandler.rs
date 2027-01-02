//! # LibraryAir::Plugins::Runtime::EventBus::PluginEventBus::RegisterHandler: append `handler` to the handler list

impl EventBusPluginEventBus {
	/// Append `handler` to the handler list.
	pub async fn RegisterHandler(&self, handler: Box<dyn PluginEventHandler>) {
		self.handlers.write().await.push(handler);
	}
}

use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{
	Plugins::Runtime::EventBus::{
		PluginEventBus::EventBusPluginEventBus,
		PluginEventHandler::EventBusPluginEventHandler as PluginEventHandler,
	},
	Result,
	dev_log,
};
