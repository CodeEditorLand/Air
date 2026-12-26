//! # LibraryAir::Plugins: the Air plugin system
//!
//! ## Contract
//!
//! - `Contract`, `Model`, `Runtime` and `Test`: the category routers for Air's
//!   plugin surface.
//!   - `Contract`: `Plugin`, `PluginHooks`, `PluginCapability`,
//!     `PluginPermission`, `PluginDependency`, `PluginManifest`,
//!     `PluginMetadata`.
//!   - `Model`: `PluginDiscoveryResult`, `PluginInfo`, `PluginMessage`,
//!     `PluginState`, `PluginValidationResult`, `PluginRegistry`.
//!   - `Runtime`: `APIVersion`, `EventBus`, `PluginLoader`, `PluginManager`,
//!     `PluginSandbox`, `PluginSandboxConfig`, `PluginSandboxManager`.
//!   - `Test`: plugin module unit tests.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child modules own their
//!   behaviour.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Contract;

pub mod Model;

pub mod Runtime;

#[cfg(test)]
mod Test;
