//! # LibraryAir::Plugins::Runtime::EventBus::PluginEventBus::Emit: deliver `event` to every registered handler

impl EventBusPluginEventBus {
	/// Deliver `event` to every registered handler. Handler errors are logged
	/// and do not prevent delivery to subsequent handlers.
	pub async fn Emit(&self, event: PluginEvent) {
		let handlers = self.handlers.read().await;

		for handler in handlers.iter() {
			match handler.Event(&event).await {
				Err(Error) => {
					dev_log!(
						"extensions",
						"error: [PluginEventBus] Event handler error: {}",
						Error
					);
				},

				Ok(_) => {},
			}
		}
	}
}

use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{
	Plugins::Runtime::EventBus::{
		PluginEvent::EventBusPluginEvent as PluginEvent,
		PluginEventBus::EventBusPluginEventBus,
	},
	Result,
	dev_log,
};
