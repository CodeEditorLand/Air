//! # LibraryAir::Plugins: the Air plugin system
//!
//! ## Contract
//!
//! - `APIVersion`, `EventBus`, `Plugin`, `PluginCapability`,
//!   `PluginDependency`, `PluginDiscoveryResult`, `PluginHooks`, `PluginInfo`,
//!   `PluginLoader`, `PluginManager`, `PluginManifest`, `PluginMessage`,
//!   `PluginMetadata`, `PluginPermission`, `PluginRegistry`,
//!   `PluginSandboxConfig`, `PluginSandboxManager`, `PluginState`,
//!   `PluginValidationResult` and `Test`: child modules of Air's plugin
//!   surface.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child modules own their
//!   behaviour.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod APIVersion;

pub mod EventBus;

pub mod Plugin;

pub mod PluginCapability;

pub mod PluginDependency;

pub mod PluginDiscoveryResult;

pub mod PluginHooks;

pub mod PluginInfo;

pub mod PluginLoader;

pub mod PluginManager;

pub mod PluginManifest;

pub mod PluginMessage;

pub mod PluginMetadata;

pub mod PluginPermission;

pub mod PluginRegistry;

pub mod PluginSandboxConfig;

pub mod PluginSandboxManager;

pub mod PluginState;

pub mod PluginValidationResult;

pub mod Test;
