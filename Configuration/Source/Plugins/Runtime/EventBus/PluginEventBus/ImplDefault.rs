impl Default for Struct {

	fn default() -> Self { Self::new() }
}

use std::sync::Arc;

use async_trait::async_trait;

use serde::{Deserialize, Serialize};

use tokio::sync::RwLock;

use crate::{
	Plugins::Runtime::EventBus::PluginEventBus::{
		Struct as PluginEventBus,
		Struct,
	},
	Result,
	dev_log,
};
