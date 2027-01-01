//! # LibraryAir::Updates::Contract::UpdateInfo: an available release manifest
//!
//! ## Contract
//!
//! - `ContractUpdateInfoRow`: serializable manifest returned by the update
//!   server: version, download URL, release notes, checksum(s), size,
//!   publication time, mandatory and restart flags, minimum compatible version,
//!   delta fields, signature and optional `platform_metadata`.
//!
//! ## Limits
//!
//! - Nothing at this level: serializable data struct only; `UpdateManager` owns
//!   verification and installation.
//! - Classification: external wire DTO (serde JSON shape of the update server
//!   contract) - boundary payload preserved verbatim, not a Container row.

/// Update information with comprehensive metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractUpdateInfoRow {
	/// Semantic version (e.g., "1.2.3").
	pub version: String,

	/// Download URL for the update package.
	pub download_url: String,

	/// Release notes and changelog.
	pub release_notes: String,

	/// Primary checksum; `UpdateManager` verifies it as SHA-256.
	pub checksum: String,

	/// Alternative upstream-feed checksums (`sha256`, `sha512`, `crc32`, and
	/// legacy `md5` for feed compatibility only); verified in addition to the
	/// primary SHA-256 checksum and signatures, never as the sole gate.
	pub checksums: BBTreeMap<String, String>,

	/// Size of update package in bytes.
	pub size: u64,

	/// When the update was published.
	pub published_at: chrono::DateTime<chrono::Utc>,

	/// Whether this update is mandatory.
	pub is_mandatory: bool,

	/// Whether update requires application restart.
	pub requires_restart: bool,

	/// Minimum compatible version.
	pub min_compatible_version: Option<String>,

	/// Delta update URL (if available for incremental update).
	pub delta_url: Option<String>,

	/// Delta update checksum (if available).
	pub delta_checksum: Option<String>,

	/// Delta update size (if available).
	pub delta_size: Option<u64>,

	/// Cryptographic signature (Ed25519 or PGP).
	pub signature: Option<String>,

	/// Platform-specific metadata.
	pub platform_metadata: Option<PlatformMetadata>,
}

use serde::{Deserialize, Serialize};
use bbtree::unsync::BBTreeMap;

use crate::Updates::Contract::PlatformMetadata::ContractPlatformMetadata as PlatformMetadata;
