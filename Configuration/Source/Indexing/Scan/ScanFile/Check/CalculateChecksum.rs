//! # LibraryAir::Indexing::Scan::ScanFile::Check::CalculateChecksum: return the lowercase hex SHA-256 digest of `content`

/// Return the lowercase hex SHA-256 digest of `content`.
pub fn Fn(content: &[u8]) -> String { Hosted::Digest::Bytes::Fn(content) }
