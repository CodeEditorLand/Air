//! # LibraryAir::Plugins::Contract::PluginHooks: plugin lifecycle hooks
//!
//! ## Contract
//!
//! - `Trait: Send + Sync`: async lifecycle hooks `OnLoad`, `OnStart`, `OnStop`,
//!   `OnUnload` and `OnConfigChanged`, each defaulting to `Ok(())`.
//! - `MUST` default every hook to `Ok(())` (mechanism: the default bodies in
//!   `ContractPluginHooks`); a plugin may override any hook to return `Err`.
//!
//! ## Limits
//!
//! - Nothing in this file invokes a hook; `PluginManager` calls them with a
//!   timeout.
//! - The default `OnConfigChanged` ignores both configuration values.

/// Plugin lifecycle hooks; each defaults to `Ok(())`.
#[async_trait]
pub trait ContractPluginHooks: Send + Sync {
	/// Called when the plugin is being loaded; defaults to `Ok(())`.
	async fn OnLoad(&self) -> Result<()> { Ok(()) }

	/// Called when the plugin is starting; defaults to `Ok(())`.
	async fn OnStart(&self) -> Result<()> { Ok(()) }

	/// Called when the plugin is stopping; defaults to `Ok(())`.
	async fn OnStop(&self) -> Result<()> { Ok(()) }

	/// Called when the plugin is being unloaded; defaults to `Ok(())`.
	async fn OnUnload(&self) -> Result<()> { Ok(()) }

	/// Called when the plugin's configuration changes; defaults to `Ok(())`
	/// and ignores both values.
	async fn OnConfigChanged(
		&self,

		_old: &serde_json::Value,

		_new: &serde_json::Value,
	) -> Result<()> {
		Ok(())
	}
}

use async_trait::async_trait;

use crate::Result;
