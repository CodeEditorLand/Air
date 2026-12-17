//! # Air::Plugins::PluginHooks: plugin lifecycle hooks
//!
//! ## What this is
//!
//! The `Trait` of plugin lifecycle hooks (`OnLoad`, `OnStart`, `OnStop`,
//! `OnUnload`, `OnConfigChanged`), each defaulting to `Ok(())`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: a hook that fails returns `Result` error to the
//!   plugin host.

use async_trait::async_trait;

use crate::Result;

/// Plugin lifecycle hooks
#[async_trait]
pub trait Trait: Send + Sync {
	/// Called when plugin is being loaded
	async fn OnLoad(&self) -> Result<()> { Ok(()) }

	/// Called when plugin is starting
	async fn OnStart(&self) -> Result<()> { Ok(()) }

	/// Called when plugin is stopping
	async fn OnStop(&self) -> Result<()> { Ok(()) }

	/// Called when plugin is being unloaded
	async fn OnUnload(&self) -> Result<()> { Ok(()) }

	/// Called when configuration changes
	async fn OnConfigChanged(
		&self,

		_old:&serde_json::Value,

		_new:&serde_json::Value,
	) -> Result<()> {
		Ok(())
	}
}
