//! # Air::Configuration: central Air daemon configuration
//!
//! ## What this is
//!
//! Air's configuration layer: TOML loading with defaults, schema validation
//! and value constraints, environment overrides, dev/staging/prod profiles,
//! hot reload, change tracking with rollback and migration; it declares
//! `AirConfiguration`, `ConfigurationManager`, `HotReload` and `Schema`.
//!
//! ## What it refuses
//!
//! - Invalid or unsafe values: schema and range checks reject them, path
//!   validation blocks directory traversal, and atomic updates prevent
//!   partial or corrupted state.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod AirConfiguration;

pub mod ConfigurationManager;

pub mod HotReload;

pub mod Schema;

#[cfg(test)]
mod Test;
