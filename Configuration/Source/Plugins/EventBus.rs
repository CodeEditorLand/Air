//! # LibraryAir::Plugins::EventBus: plugin lifecycle pub/sub
//!
//! ## Contract
//!
//! - `PluginEvent`: serializable event with variants `Loaded`, `Started`,
//!   `Stopped`, `Unloaded`, `Error`, `Message` and `ConfigChanged`; field names
//!   are the serde keys (`plugin_id`, `error`, `from`, `to`, `action`, `old`,
//!   `new`).
//! - `PluginEventHandler::Event(&self, <Event>) -> Result<()>`: async handler
//!   awaited for each emitted event.
//! - `PluginEventBus { handlers }`: fan-out bus; `RegisterHandler(<Handler>)`
//!   appends a handler and `Emit(<Event>)` awaits every registered handler in
//!   registration order.
//! - `MUST` deliver an event to every handler even when an earlier handler
//!   returns `Err` (mechanism: `match` in `Emit` logs the error and continues).
//!
//! ## Limits
//!
//! - `Emit` holds the read lock while awaiting each handler, so a handler that
//!   calls `RegisterHandler` on the same bus deadlocks.
//! - Handler errors are logged on tag `extensions` and are not returned to the
//!   emitter.
//! - Handlers cannot be removed once registered.

use std::sync::Arc;

use async_trait::async_trait;

use serde::{Deserialize, Serialize};

use tokio::sync::RwLock;

use crate::{Result, dev_log};

/// Events published through the bus during the plugin lifecycle.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PluginEvent {

	/// A plugin finished loading (`plugin_id`).
	Loaded { plugin_id:String },

	/// A plugin started (`plugin_id`).
	Started { plugin_id:String },

	/// A plugin stopped (`plugin_id`).
	Stopped { plugin_id:String },

	/// A plugin was unloaded (`plugin_id`).
	Unloaded { plugin_id:String },

	/// A plugin reported an error (`plugin_id`, `error`).
	Error { plugin_id:String, error:String },

	/// One plugin sent an action to another (`from`, `to`, `action`).
	Message { from:String, to:String, action:String },

	/// A plugin's configuration changed (`old`, `new`).
	ConfigChanged { old:serde_json::Value, new:serde_json::Value },
}

/// Async handler trait for plugin events.
#[async_trait]
pub trait PluginEventHandler: Send + Sync {

	/// Handle one emitted `event`; an `Err` is logged by `Emit` and does not
	/// stop delivery.
	async fn Event(&self, event:&PluginEvent) -> Result<()>;
}

/// Fan-out event bus: each `Emit` delivers to all registered handlers.
pub struct PluginEventBus {

	/// Registered handlers, awaited in order by `Emit`.
	handlers:Arc<RwLock<Vec<Box<dyn PluginEventHandler>>>>,
}

impl PluginEventBus {

	/// Create a bus with no registered handlers.
	pub fn new() -> Self { Self { handlers:Arc::new(RwLock::new(vec![])) } }

	/// Append `handler` to the handler list.
	pub async fn RegisterHandler(&self, handler:Box<dyn PluginEventHandler>) {
		self.handlers.write().await.push(handler);
	}

	/// Deliver `event` to every registered handler. Handler errors are logged
	/// and do not prevent delivery to subsequent handlers.
	pub async fn Emit(&self, event:PluginEvent) {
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
