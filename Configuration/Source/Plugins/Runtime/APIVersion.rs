//! # LibraryAir::Plugins::Runtime::APIVersion: plugin API version compatibility
//!
//! ## Contract
//!
//! - `APIVersion { major, minor, patch, PreRelease }`: semver-style version;
//!   `current()` returns `1.0.0` with no pre-release tag.
//! - `APIVersion::parse(<Version>) -> Result<Self>`: parses `major.minor.patch`
//!   or `major.minor.patch.pre`; refuses fewer than three dot-separated parts
//!   or a non-numeric component with `AirError::Plugin` (mechanism: `Result`).
//! - `APIVersion::IsCompatible(&self, <Other>) -> bool`: `true` when the majors
//!   match and `<Other>.minor >= self.minor`.
//! - `APIVersionManager { CurrentVersion, CompatibleVersions }`: starts at
//!   `APIVersion::current()` with that version recorded as compatible;
//!   `RegisterCompatible(<Version>)` records a version only when it passes
//!   `IsCompatible` and is not already recorded.
//! - `MUST` ignore `patch` and `PreRelease` in the compatibility check
//!   (mechanism: `IsCompatible` reads only `major` and `minor`).
//!
//! ## Limits
//!
//! - `APIVersionManager::IsCompatible` consults only `CurrentVersion`;
//!   `CompatibleVersions` is never read for a compatibility answer.
//! - `RegisterCompatible` silently ignores an incompatible or duplicate version
//!   and returns no error.
//! - `parse` ignores dot-separated parts after the fourth.
//! - `CompatibleVersions` is private and has no accessor.

pub mod APIVersion;

pub mod APIVersionManager;

use serde::{Deserialize, Serialize};

use crate::Result;
