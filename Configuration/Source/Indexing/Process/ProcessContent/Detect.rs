//! # LibraryAir::Indexing::Process::ProcessContent::Detect: encoding, MIME, language detection and content sanitisation

#[path = "Detect/DetectEncoding.rs"]
pub mod DetectEncoding;

#[path = "Detect/DetectMIMEType.rs"]
pub mod DetectMIMEType;

#[path = "Detect/DetectMIMETypeFromContent.rs"]
pub mod DetectMIMETypeFromContent;

#[path = "Detect/DetectLanguage.rs"]
pub mod DetectLanguage;

#[path = "Detect/MIMEClassification.rs"]
pub mod MIMEClassification;

#[path = "Detect/TokenizeContent.rs"]
pub mod TokenizeContent;

#[path = "Detect/SanitizeContent.rs"]
pub mod SanitizeContent;
