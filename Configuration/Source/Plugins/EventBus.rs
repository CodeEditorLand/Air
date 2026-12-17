//! # Air::Plugins::EventBus: plugin lifecycle pub/sub
//!
//! ## What this is
//!
//! The plugin event bus: `PluginEvent` variants (`Loaded`, `Started`,
//! `Stopped`, `Unloaded`, `Error`, `Message`, `ConfigChanged`), the async
//! `PluginEventHandler` trait and registration/emit; handlers receive every
//! subsequent emit.
//!
//! ## What it refuses
//!
//! - A failing handler: its error is logged but does not abort delivery to
//!   other handlers.

use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{Result, dev_log};

/// Events published through the bus during the plugin lifecycle.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PluginEvent {
	Loaded { plugin_id:String },

	Started { plugin_id:String },

	Stopped { plugin_id:String },

	Unloaded { plugin_id:String },

	Error { plugin_id:String, error:String },

	Message { from:String, to:String, action:String },

	ConfigChanged { old:serde_json::Value, new:serde_json::Value },
}

/// Async handler trait for plugin events.
#[async_trait]
pub trait PluginEventHandler: Send + Sync {
	async fn Event(&self, event:&PluginEvent) -> Result<()>;
}

/// Fan-out event bus: each `emit` delivers to all registered handlers.
pub struct PluginEventBus {
	handlers:Arc<RwLock<Vec<Box<dyn PluginEventHandler>>>>,
}

impl PluginEventBus {
	pub fn new() -> Self { Self { handlers:Arc::new(RwLock::new(vec![])) } }

	pub async fn register_handler(&self, handler:Box<dyn PluginEventHandler>) {
		self.handlers.write().await.push(handler);
	}

	/// Deliver `event` to every registered handler. Handler errors are logged
	/// and do not prevent delivery to subsequent handlers.
	pub async fn emit(&self, event:PluginEvent) {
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

impl Default for PluginEventBus {
	fn default() -> Self { Self::new() }
}
