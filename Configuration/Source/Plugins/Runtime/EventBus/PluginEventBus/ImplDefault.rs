//! # LibraryAir::Plugins::Runtime::EventBus::PluginEventBus::ImplDefault: `Default` for `EventBusPluginEventBus`

impl Default for EventBusPluginEventBus {
	fn default() -> Self { Self::new() }
}

use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{
	Plugins::Runtime::EventBus::PluginEventBus::{
		EventBusPluginEventBus as PluginEventBus,
		EventBusPluginEventBus,
	},
	Result,
	dev_log,
};
