/// One indexed file's metadata and extraction summary.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractFileMetadata {
	/// File path.
	pub path:PathBuf,

	/// File size in bytes.
	pub size:u64,

	/// Last modification timestamp.
	pub modified:chrono::DateTime<chrono::Utc>,

	/// MIME type.
	pub mime_type:String,

	/// Detected programming language.
	pub language:Option<String>,

	/// Line count for text files.
	pub line_count:Option<u32>,

	/// SHA-256 checksum for change detection.
	pub checksum:String,

	/// Whether the file is a symbolic link.
	pub is_symlink:bool,

	/// File permissions (format: `rwxrwxrwx`).
	pub permissions:String,

	/// File encoding (UTF-8, ASCII, etc.).
	pub encoding:Option<String>,

	/// Last indexed timestamp.
	pub indexed_at:chrono::DateTime<chrono::Utc>,

	/// Number of symbols extracted.
	pub symbol_count:u32,
}

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
