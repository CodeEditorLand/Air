//! # LibraryAir::Client::AirClient::DTO::UpdateInfo: an available update
//!
//! ## Contract
//!
//! - `DTOUpdateInfo`: plain record of an available update: availability flag,
//!   version, download URL and release notes.
//!
//! ## Limits
//!
//! - Nothing at this level: data struct; the updater owns checking and
//!   verification.

#[derive(Debug, Clone)]
pub struct DTOUpdateInfo {
	/// Whether the daemon reports an update as available.
	pub update_available: bool,

	/// Version string of the offered update.
	pub version: String,

	/// URL from which the update can be downloaded.
	pub download_url: String,

	/// Release notes for the offered update.
	pub release_notes: String,
}
