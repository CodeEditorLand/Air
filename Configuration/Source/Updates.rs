//! # LibraryAir::Updates: update management module interface
//!
//! ## Contract
//!
//! - `Checksum`, `Contract`, `Lifecycle` and `Manager`: the category routers
//!   for the update children.
//!   - `Checksum`: `ChecksumUtil` checksum helpers.
//!   - `Contract`: `PackageFormat`, `PlatformConfiguration`,
//!     `PlatformMetadata`, `UpdateChannel`, `UpdateInfo`, `UpdateStatus`,
//!     `UpdateTelemetry`, `VersionCompare`.
//!   - `Lifecycle`: `DownloadSession`, `InstallationStatus`, `RollbackHistory`,
//!     `RollbackState`.
//!   - `Manager`: `UpdateManager`.
//! - `MUST NOT` hold any definition of its own.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Manager::UpdateManager` owns
//!   verification, installation and rollback.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Checksum;

pub mod Contract;

pub mod Lifecycle;

pub mod Manager;
