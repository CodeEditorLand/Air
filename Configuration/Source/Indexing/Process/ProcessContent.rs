//! # LibraryAir::Indexing::Process::ProcessContent: encoding, MIME and tokens
//!
//! ## Contract
//!
//! - `DetectEncoding(<Content>) -> Option<String>`: returns a label from the
//!   leading BOM (`UTF-8 (BOM)`, `UTF-16 (BE)`, `UTF-16 (LE)`), `ASCII` when
//!   every byte is ASCII, or `UTF-8` otherwise; `None` for empty content.
//! - `DetectMIMEType(<FilePath>, <Content>) -> String`: lowercased extension
//!   lookup with content-magic fallback, or `application/octet-stream` when
//!   unrecognized.
//! - `DetectLanguage(<FilePath>) -> Option<String>`: extension lookup, or
//!   shebang lookup when the path has no extension.
//! - `TokenizeContent`, `SanitizeContent`, `ContentToString`,
//!   `IsBinaryContent`, `GetLineCount`, `GetCharCount` and `TruncateContent`:
//!   text helpers over content.
//! - Refuses non-UTF-8 bytes: `ContentToString` returns `AirError::FileSystem`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `DetectEncoding` checks the UTF-16 LE BOM before the UTF-32 LE BOM, so a
//!   UTF-32 LE file is reported as `UTF-16 (LE)`; there is no BOM-free
//!   UTF-16/32 detection.
//! - `DetectMIMEType` matches only the final extension: shared web types come
//!   from `Hosted::MIME::FromExtension::Bare::Fn`, Air-only and override rows
//!   stay local, and an unmatched extension falls back to content magic
//!   numbers.
//! - `DetectLanguage` tries a shebang only when the path has no extension.
//! - `IsBinaryContent` inspects at most the first 8000 bytes.

#[path = "ProcessContent/Detect.rs"]
pub mod Detect;

#[path = "ProcessContent/Content.rs"]
pub mod Content;

use std::path::PathBuf;

use crate::Result;
