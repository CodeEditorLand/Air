//! # LibraryAir::Updates::Contract: update vocabulary
//!
//! ## Contract
//!
//! - `PackageFormat`, `PlatformConfiguration`, `PlatformMetadata`,
//!   `UpdateChannel`, `UpdateInfo`, `UpdateStatus`, `UpdateTelemetry` and
//!   `VersionCompare`: the update records and version comparison surface.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its record.

pub mod PackageFormat;

pub mod PlatformConfiguration;

pub mod PlatformMetadata;

pub mod UpdateChannel;

pub mod UpdateInfo;

pub mod UpdateStatus;

pub mod UpdateTelemetry;

pub mod VersionCompare;
