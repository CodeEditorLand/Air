//! # Air::Plugins: the Air plugin system
//!
//! ## What this is
//!
//! Air's plugin surface: discovery from configured directories, loading,
//! validation of metadata/dependencies/compatibility, sandboxing, lifecycle
//! hooks, API registration, inter-plugin messaging, fine-grained permissions
//! and API version checks; it declares `Plugin`, `PluginHooks`,
//! `PluginManager`, `PluginLoader`, `PluginRegistry`, `EventBus`, sandbox
//! and permission children plus `Test`.
//!
//! ## What it refuses
//!
//! - Unsandboxed or incompatible plugins: permission checks, API version
//!   compatibility and resource limits refuse them, and hooks propagate their
//!   errors to the host.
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
