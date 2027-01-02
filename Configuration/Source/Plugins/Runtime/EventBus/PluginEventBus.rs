//! # LibraryAir::Plugins::Runtime::EventBus::PluginEventBus: fan-out event bus: each `Emit` delivers to all registered handlers

pub mod New;

pub mod RegisterHandler;

pub mod Emit;

pub mod ImplDefault;

/// Fan-out event bus: each `Emit` delivers to all registered handlers.
pub struct EventBusPluginEventBus {
	/// Registered handlers, awaited in order by `Emit`.
	handlers: Arc<RwLock<Vec<Box<dyn PluginEventHandler>>>>,
}

use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{
	Plugins::Runtime::EventBus::PluginEventHandler::EventBusPluginEventHandler as PluginEventHandler,
	Result,
	dev_log,
};
