//! # LibraryAir::Plugins::Contract::PluginDependency: a plugin dependency
//!
//! ## Contract
//!
//! - `Struct { PluginID, MinVersion, MaxVersion, optional }`: serializable
//!   dependency specification; `PluginID` serializes under the key `PluginId`
//!   and the other fields under their own names.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file;
//!   `PluginManager::CheckDependencies` owns version and state checks.
//! - `MaxVersion` is checked by `PluginManager::CheckDependencies`, and
//!   versions are compared component-wise by `PluginManager::VersionSatisfies`.

/// Plugin dependency specification.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {

	/// ID of the required plugin (serde key `PluginId`).
	#[serde(rename = "PluginId")]
	pub PluginID:String,

	/// Minimum acceptable version of the dependency.
	pub MinVersion:String,

	/// Optional maximum acceptable version; checked by `CheckDependencies`.
	pub MaxVersion:Option<String>,

	/// When `true`, a missing dependency does not fail registration.
	pub optional:bool,
}

use serde::{Deserialize, Serialize};
