//! # LibraryAir::Configuration: central Air daemon configuration
//!
//! ## Contract
//!
//! - Declares the `AirConfiguration`, `ConfigurationManager`, `HotReload`,
//!   `Schema` and `Section` child modules plus the `Test` module.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `AirConfiguration` owns the
//!   stored schema, `ConfigurationManager` owns loading and validation,
//!   `HotReload` owns reloading, `Schema` owns JSON Schema generation and
//!   validation, and `Section` owns the one typed section/key table and its
//!   get/apply projections.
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

pub use Schema::{GenerateSchema, Validate};

pub mod Section;

#[cfg(test)]
mod Test;
