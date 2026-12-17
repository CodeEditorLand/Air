//! # Air::Client::AirClient::ExtendedFileInfo: extended file info
//!
//! ## What this is
//!
//! A plain record of extended file information: existence flag, size, MIME
//! type, checksum and modified time.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a data struct; the client owns populating it
//!   from the daemon.

#[derive(Debug, Clone)]
pub struct Struct {
	pub exists:bool,

	pub size:u64,

	pub mime_type:String,

	pub checksum:String,

	pub modified_time:u64,
}
