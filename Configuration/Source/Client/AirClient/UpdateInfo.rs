//! # Air::Client::AirClient::UpdateInfo: an available update
//!
//! ## What this is
//!
//! A plain record of an available update: availability flag, version,
//! download URL and release notes.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a data struct; the updater owns checking and
//!   verification.

#[derive(Debug, Clone)]
pub struct Struct {
	pub update_available:bool,

	pub version:String,

	pub download_url:String,

	pub release_notes:String,
}
