impl Default for Struct {
	fn default() -> Self { Self::new() }
}

use std::sync::Arc;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use crate::Result;
use crate::dev_log;
use crate::Plugins::Runtime::EventBus::PluginEventBus::Struct as PluginEventBus;
use crate::Plugins::Runtime::EventBus::PluginEventBus::Struct;
