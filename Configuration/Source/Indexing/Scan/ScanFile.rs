//! # Air::Indexing::Scan::ScanFile: scan one file for indexing
//!
//! ## Contract
//!
//! - `IndexFileInternal(<FilePath>, <Config>, <Patterns>) ->
//!   Result<(FileMetadata, Vec<SymbolInfo>)>`: reads metadata and content (30 s
//!   timeout), rejects files over `MaxFileSizeMb`, computes the SHA-256
//!   checksum, detects encoding, MIME type and language, extracts symbols for
//!   detected languages, counts newlines for `text/` MIME types and returns the
//!   metadata with the symbols.
//! - `ValidateFileAccess(<FilePath>) -> bool`: checks metadata and open on a
//!   blocking thread.
//! - `CalculateChecksum(<Content>) -> String`: lowercase SHA-256 hex.
//! - `GetPermissionsString(<Metadata>) -> String`: nine `rwx` characters on
//!   Unix, `--------` elsewhere.
//! - `ScanFileMetadata(<FilePath>) -> Result<FileMetadata>`: metadata only,
//!   with empty checksum, no encoding, language or line count, and
//!   `application/octet-stream` MIME type.
//! - `FileModifiedSince`, `GetFileSize`, `IsTextFile` and `IsBinaryFile`:
//!   single-file checks.
//! - Refuses oversized, unreadable or timed-out files: `IndexFileInternal`
//!   returns `AirError::FileSystem` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Symbol extraction is only attempted for languages with a registered parser
//!   (Rust, TypeScript, JavaScript); other languages yield no symbols.
//! - Symbolic links are read and flagged in `is_symlink`, not refused.
//! - `IndexFileInternal` ignores its `Patterns` parameter.
//! - `line_count` is newline count plus one for `text/` MIME types, so a file
//!   ending in a newline counts one extra line.
use std::{
	path::PathBuf,
	time::{Duration, Instant},
};

use crate::{
	AirError,
	Configuration::AirConfiguration::IndexingConfig,
	Indexing::{
		Process::{
			ExtractSymbols::ExtractSymbols,
			ProcessContent::{DetectEncoding, DetectLanguage, DetectMIMEType},
		},
		State::CreateState::{FileMetadata, SymbolInfo},
	},
	Result,
	dev_log,
};

/// Read one file and return its metadata and extracted symbols.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when metadata or modification time cannot
/// be read, the file exceeds `MaxFileSizeMb`, the read fails or exceeds 30
/// seconds, or symbol extraction fails.
pub async fn IndexFileInternal(
	file_path:&PathBuf,

	config:&IndexingConfig,

	_patterns:&[String],
) -> Result<(FileMetadata, Vec<SymbolInfo>)> {

	let start_time = Instant::now();

	// Get file metadata with error handling
	let metadata = A!(FileSystem(
		std::fs::metadata(file_path),

		"Failed to get file metadata"
	))?;

	// Get modified time
	let modified =
		A!(FileSystem(metadata.modified(), "Failed to get modification time"))?;

	let modified_time = chrono::DateTime::<chrono::Utc>::from(modified);

	// Check if file size exceeds limit
	let file_size = metadata.len();

	if file_size > config.MaxFileSizeMb as u64 * 1024 * 1024 {
		return Err(AirError::FileSystem(format!(
			"File size {} exceeds limit {} MB",

			file_size, config.MaxFileSizeMb
		)));
	}

	// File read with timeout protection
	let content = tokio::time::timeout(
		Duration::from_secs(30),

		tokio::fs::read(file_path),
	)
	.await
	.map_err(|_| {
		AirError::FileSystem(format!(
			"Timeout reading file: {} (30s limit)",

			file_path.display()
		))
	})?
	.map_err(|e| AirError::FileSystem(format!("Failed to read file: {}", e)))?;

	// Check for symbolic link
	let is_symlink = std::fs::symlink_metadata(file_path)
		.map(|m| m.file_type().is_symlink())
		.unwrap_or(false);

	// Calculate SHA-256 checksum
	let checksum = CalculateChecksum(&content);

	// Detect file encoding
	let encoding = DetectEncoding(&content);

	// Detect MIME type
	let mime_type = DetectMIMEType(file_path, &content);

	// Detect programming language
	let language = DetectLanguage(file_path);

	// Count lines for text files
	let line_count = if mime_type.starts_with("text/") {
		Some(content.iter().filter(|&&b| b == b'\n').count() as u32 + 1)
	} else {
		None
	};

	// Extract symbols from code for VSCode Outline View
	let symbols = match &language {
		Some(lang) => ExtractSymbols(file_path, &content, lang).await?,

		None => Vec::new(),
	};

	let permissions = GetPermissionsString(&metadata);

	let elapsed = start_time.elapsed();

	dev_log!(
		"indexing",

		"indexed {} in {}ms ({} symbols)",

		file_path.display(),

		elapsed.as_millis(),

		symbols.len()
	);

	Ok((
		FileMetadata {
			checksum,
			encoding,
			indexed_at:chrono::Utc::now(),
			is_symlink,
			language,
			line_count,
			mime_type,
			modified:modified_time,
			path:file_path.clone(),
			permissions,
			size:file_size,
			symbol_count:symbols.len() as u32,
		},

		symbols,
	))
}

/// Return whether the file's metadata can be read and the file opened for
/// reading.
pub async fn ValidateFileAccess(file_path:&PathBuf) -> bool {

	tokio::task::spawn_blocking({
		let file_path = file_path.to_path_buf();

		move || {
			// Try to read file metadata
			let can_access = std::fs::metadata(&file_path).is_ok();

			if can_access {
				// Try to open file for reading
				std::fs::File::open(&file_path).is_ok()
			} else {
				false
			}
		}
	})
	.await
	.unwrap_or(false)
}

/// Return the lowercase hex SHA-256 digest of `content`.
pub fn CalculateChecksum(content:&[u8]) -> String {

	// sha2 0.11 moved `Digest::finalize()` to `hybrid_array::Array`, which has
	// no `LowerHex` impl (the old `GenericArray` did). `hex::encode` over the
	// byte output is the drop-in replacement - same lowercase hex string,
	// same length. `hex` is already a workspace dependency of Air.
	use sha2::{Digest, Sha256};

	let mut hasher = Sha256::new();

	hasher.update(content);

	hex::encode(hasher.finalize())
}

/// Return the nine owner/group/other `rwx` permission characters for the
/// file on Unix.
#[cfg(unix)]
pub fn GetPermissionsString(metadata:&std::fs::Metadata) -> String {

	use std::os::unix::fs::PermissionsExt;

	let mode = metadata.permissions().mode();

	let mut perms = String::new();

	// Read permission
	perms.push(if mode & 0o400 != 0 { 'r' } else { '-' });

	// Write permission
	perms.push(if mode & 0o200 != 0 { 'w' } else { '-' });

	// Execute permission
	perms.push(if mode & 0o100 != 0 { 'x' } else { '-' });

	// Group permissions
	perms.push(if mode & 0o040 != 0 { 'r' } else { '-' });

	perms.push(if mode & 0o020 != 0 { 'w' } else { '-' });

	perms.push(if mode & 0o010 != 0 { 'x' } else { '-' });

	// Other permissions
	perms.push(if mode & 0o004 != 0 { 'r' } else { '-' });

	perms.push(if mode & 0o002 != 0 { 'w' } else { '-' });

	perms.push(if mode & 0o001 != 0 { 'x' } else { '-' });

	perms
}

/// Return `--------` on non-Unix systems.
#[cfg(not(unix))]
pub fn GetPermissionsString(_metadata:&std::fs::Metadata) -> String {

	"--------".to_string()
}

/// Read file metadata without reading content or extracting symbols.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when metadata or modification time cannot
/// be read.
pub async fn ScanFileMetadata(file_path:&PathBuf) -> Result<FileMetadata> {

	let metadata = std::fs::metadata(file_path).map_err(|e| {
		AirError::FileSystem(format!("Failed to get file metadata: {}", e))
	})?;

	let modified = metadata.modified().map_err(|e| {
		AirError::FileSystem(format!("Failed to get modification time: {}", e))
	})?;

	let modified_time = chrono::DateTime::<chrono::Utc>::from(modified);

	Ok(FileMetadata {
		checksum:String::new(),
		encoding:None,
		indexed_at:chrono::Utc::now(),
		is_symlink:metadata.file_type().is_symlink(),
		language:None,
		line_count:None,
		mime_type:"application/octet-stream".to_string(),
		modified:modified_time,
		path:file_path.clone(),
		permissions:GetPermissionsString(&metadata),
		size:metadata.len(),
		symbol_count:0,
	})
}

/// Return whether the file's modification time is later than `last_indexed`.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when metadata or modification time cannot
/// be read.
pub fn FileModifiedSince(
	file_path:&PathBuf,

	last_indexed:chrono::DateTime<chrono::Utc>,
) -> Result<bool> {

	let metadata = std::fs::metadata(file_path).map_err(|e| {
		AirError::FileSystem(format!("Failed to get file metadata: {}", e))
	})?;

	let modified = metadata.modified().map_err(|e| {
		AirError::FileSystem(format!("Failed to get modification time: {}", e))
	})?;

	let modified_time = chrono::DateTime::<chrono::Utc>::from(modified);

	Ok(modified_time > last_indexed)
}

/// Return the file size in bytes from metadata.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when metadata cannot be read, or the
/// blocking task's join error.
pub async fn GetFileSize(file_path:&PathBuf) -> Result<u64> {

	tokio::task::spawn_blocking({
		let file_path = file_path.to_path_buf();

		move || {
			let metadata = std::fs::metadata(&file_path).map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to get file metadata: {}",

					e
				))
			})?;

			Ok(metadata.len())
		}
	})
	.await?
}

/// Return whether the MIME type starts with `text/` or names JSON, XML,
/// YAML or TOML, or a language was detected.
pub fn IsTextFile(metadata:&FileMetadata) -> bool {

	metadata.mime_type.starts_with("text/")

		|| metadata.mime_type.contains("json")

		|| metadata.mime_type.contains("xml")

		|| metadata.mime_type.contains("yaml")

		|| metadata.mime_type.contains("toml")

		|| metadata.language.is_some()
}

/// Return whether the file is not text, or its MIME type is
/// `application/octet-stream`, `application/zip`, `application/x-tar`,
/// `application/x-gzip` or `application/x-bzip2`.
pub fn IsBinaryFile(metadata:&FileMetadata) -> bool {

	!IsTextFile(metadata)

		|| metadata.mime_type == "application/octet-stream"
		|| metadata.mime_type == "application/zip"
		|| metadata.mime_type == "application/x-tar"
		|| metadata.mime_type == "application/x-gzip"
		|| metadata.mime_type == "application/x-bzip2"
}
