//! # Air::Configuration: central Air daemon configuration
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
//!   `HotReload` owns reloading, and `Schema` owns JSON Schema generation.
//! - Validation in `ConfigurationManager` is partial: `ValidatePath` only
//!   rejects empty paths, `..`, UNC/network prefixes and null bytes, and
//!   `SchemaValidate` currently only checks that the config serializes to a
//!   JSON object.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod AirConfiguration;

pub mod ConfigurationManager;

pub mod HotReload;

pub mod Schema;

#[cfg(test)]
mod Test;
