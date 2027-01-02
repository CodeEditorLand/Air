//! # LibraryAir::Indexing::Scan::ScanFile::Read::IndexFileInternal: read one file and return its metadata and extracted symbols

/// Read one file and return its metadata and extracted symbols.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when metadata or modification time cannot
/// be read, the file exceeds `MaxFileSizeMb`, the read fails or exceeds 30
/// seconds, or symbol extraction fails.
pub async fn Fn(
	file_path: &PathBuf,

	config: &IndexingConfig,

	_patterns: &[String],
) -> Result<(FileMetadata, Vec<SymbolInfo>)> {
	let Clock = Hosted::Time::System_Clock::New();

	let start_time = Clock.Uptime();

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
		Some(A!(Counted(content, |&&b| b == b'\n')) as u32 + 1)
	} else {
		None
	};

	// Extract symbols from code for VSCode Outline View
	let symbols = match &language {
		Some(lang) => ExtractSymbols(file_path, &content, lang).await?,

		None => Vec::new(),
	};

	let permissions = GetPermissionsString(&metadata);

	dev_log!(
		"indexing",
		"indexed {} in {}ms ({} symbols)",
		file_path.display(),
		Clock.Uptime().saturating_sub(start_time).as_millis(),
		symbols.len()
	);

	Ok((
		FileMetadataBody {
			checksum,
			encoding,
			indexed_at: chrono::Utc::now(),
			is_symlink,
			language,
			line_count,
			mime_type,
			modified: modified_time,
			path: file_path.clone(),
			permissions,
			size: file_size,
			symbol_count: symbols.len() as u32,
		}
		.Into_Row(),
		symbols,
	))
}

use std::{
	path::PathBuf,
	time::{Duration, Instant},
};

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::{
		Process::{
			ExtractSymbols::Extract::ExtractSymbols::Fn as ExtractSymbols,
			ProcessContent::Detect::{
				DetectEncoding::Fn as DetectEncoding,
				DetectLanguage::Fn as DetectLanguage,
				DetectMIMEType::Fn as DetectMIMEType,
			},
		},
		Scan::ScanFile::Check::{
			CalculateChecksum::Fn as CalculateChecksum,
			GetPermissionsString::Fn as GetPermissionsString,
		},
		State::CreateState::Contract::{
			FileMetadata::{
				ContractFileMetadata as FileMetadataBody,
				FileMetadataRow as FileMetadata,
			},
			SymbolInfo::{
				ContractSymbolInfo as SymbolInfoBody,
				SymbolInfoRow as SymbolInfo,
			},
		},
	},
	Result,
	dev_log,
};
