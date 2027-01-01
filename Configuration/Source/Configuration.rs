//! # LibraryAir::Configuration: central Air daemon configuration
//!
//! ## Contract
//!
//! - Declares the `AirConfiguration`, `ConfigurationManager`, `HotReload` and
//!   `Schema` child modules plus the `Test` module.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `AirConfiguration` owns the
//!   stored schema, `ConfigurationManager` owns loading and validation,
//!   `HotReload` owns reloading, `Schema` owns JSON Schema generation and
//!   validation.
//! - Validation in `ConfigurationManager` is partial: `ValidatePath` only
//!   rejects empty paths, `..`, UNC/network prefixes and null bytes, and
//!   `SchemaValidate` applies the generated Draft-07 schema through
//!   `Schema::Validate`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod AirConfiguration;

pub use AirConfiguration::ConfigurationAirConfiguration;

pub mod ConfigurationManager;

pub use ConfigurationManager::ConfigurationConfigurationManager;

pub mod HotReload;

pub mod Schema;

pub use Schema::GenerateSchema;

pub use Schema::Validate;

#[cfg(test)]
mod Test;
