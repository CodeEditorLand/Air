impl EventBusPluginEventBus {

	/// Create a bus with no registered handlers.
	pub fn new() -> Self { Self { handlers:Arc::new(RwLock::new(vec![])) } }
}

use std::sync::Arc;

use async_trait::async_trait;

use serde::{Deserialize, Serialize};

use tokio::sync::RwLock;

use crate::{
	Plugins::Runtime::EventBus::PluginEventBus::EventBusPluginEventBus,
	Result,
	dev_log,
};
