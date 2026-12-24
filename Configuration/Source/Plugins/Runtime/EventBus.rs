//! # LibraryAir::Plugins::Runtime::EventBus: plugin lifecycle pub/sub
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

pub mod PluginEvent;

pub mod PluginEventHandler;

pub mod PluginEventBus;

use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::Result;
use crate::dev_log;
