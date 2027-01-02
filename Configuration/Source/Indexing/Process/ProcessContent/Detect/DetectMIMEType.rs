//! # LibraryAir::Indexing::Process::ProcessContent::Detect::DetectMIMEType: return a MIME type from the file's final extension, falling back to content magic numbers and `application/octet-stream`

/// Return a MIME type from the file's final extension, falling back to
/// content magic numbers and `application/octet-stream`.
///
/// Classification rows live in `MIMEClassification`: `Authored` holds the
/// Air-only policy rows and deliberate overrides, and `Rows()` adds the
/// upstream rows derived from the generated `Generated_ContributionLanguage`
/// projection (`Shared` through `Hosted::MIME::FromExtension::Bare`, `Override`
/// where the upstream media type differs, `Policy` where Hosted has no row).
/// Every `Hosted::MIME` row Air classifies is in `Shared` or `Override`, and
/// the unit tests below keep that invariant.
pub fn Fn(file_path: &PathBuf, content: &[u8]) -> String {
	match file_path.extension() {
		Some(Extension) => {
			let Extension = Extension.to_string_lossy().to_lowercase();

			if let Some(Value) = MIMEClassification::Media_Type(&Extension) {
				return Value.to_string();
			}

			DetectMIMETypeFromContent(content)
		},

		None => {
			// No extension, try content-based detection
			DetectMIMETypeFromContent(content)
		},
	}
}

#[cfg(test)]
mod tests {
	use super::Fn;

	use crate::Indexing::Process::ProcessContent::Detect::MIMEClassification::{
		Authored,
		Class,
		Media_Type,
		Rows,
		Service,
		Service_Media_Type,
		Validate,
		Validate_Rows,
	};

	fn Detect(Extension: &str, Content: &[u8]) -> String {
		Fn(&std::path::PathBuf::from(format!("file.{Extension}")), Content)
	}

	/// The authored, effective and service tables agree with the canonical
	/// `Hosted::MIME` table: shared rows resolve through it, override rows
	/// shadow it and policy rows stay absent from it.
	#[test]
	fn rows_validate_against_hosted_mime() {
		Validate(&Authored).expect("authored rows agree with Hosted::MIME");

		Validate_Rows(&Rows()).expect("effective rows agree with Hosted::MIME");

		Validate(&Service).expect("service rows agree with Hosted::MIME");

		assert_eq!(
			Media_Type("js"),
			Some("text/javascript"),
			"upstream override row resolves its declared type"
		);
	}

	/// Shared extensions resolve through the canonical Hosted table, including
	/// a leading-dot-free upper-case extension.
	#[test]
	fn shared_rows_match_hosted_mime_bare() {
		let Effective = Rows();

		for Row in
			Effective.iter().filter(|Each| Each.Class == Class::Enum::Shared)
		{
			let Extension = Row.Extension;

			let Expected = Hosted::MIME::FromExtension::Bare::Fn(Extension)
				.unwrap_or_else(|| {
					panic!("Hosted::MIME lost shared row {Extension}")
				});

			assert_eq!(Detect(Extension, b""), Expected, "{Extension}");

			assert_eq!(
				Detect(&Extension.to_uppercase(), b""),
				Expected,
				"{Extension}"
			);
		}
	}

	/// Every Air-only policy row is genuinely absent from `Hosted::MIME`, so no
	/// local row silently re-implements a canonical table entry.
	#[test]
	fn policy_rows_do_not_duplicate_hosted_mime() {
		let Effective = Rows();

		for Row in
			Effective.iter().filter(|Each| Each.Class == Class::Enum::Policy)
		{
			assert_eq!(
				Hosted::MIME::FromExtension::Bare::Fn(Row.Extension),
				None,
				"local row {} duplicates Hosted::MIME with {}",
				Row.Extension,
				Row.MediaType
			);

			assert_eq!(
				Detect(Row.Extension, b""),
				Row.MediaType,
				"{}",
				Row.Extension
			);
		}
	}

	/// Override rows shadow a canonical Hosted row only where they differ from
	/// it, and unknown extensions still fall back to content detection.
	#[test]
	fn overrides_shadow_hosted_mime_only_where_documented() {
		let Effective = Rows();

		for Row in
			Effective.iter().filter(|Each| Each.Class == Class::Enum::Override)
		{
			let Hosted = Hosted::MIME::FromExtension::Bare::Fn(Row.Extension);

			assert!(
				Hosted.is_some(),
				"override {} no longer shadows a Hosted::MIME row",
				Row.Extension
			);

			assert_ne!(
				Hosted,
				Some(Row.MediaType),
				"override {} repeats the Hosted::MIME type",
				Row.Extension
			);

			assert_eq!(
				Detect(Row.Extension, b""),
				Row.MediaType,
				"{}",
				Row.Extension
			);
		}

		assert_eq!(Detect("js", b""), "text/javascript");

		assert_eq!(Detect("ts", b""), "text/x-typescript");

		assert_eq!(Detect("json", b""), "application/json");

		assert_eq!(Detect("png", b"{"), "application/json");

		assert_eq!(
			Detect("png", &[0x89, b'P', b'N', b'G']),
			"application/octet-stream"
		);

		assert_eq!(Detect("unknown", b"#!/bin/sh"), "text/x-shellscript");

		assert_eq!(Detect("unknown", b""), "application/octet-stream");
	}

	/// Every generated upstream row resolves, an authored policy row shadows a
	/// differing upstream spelling (`php`), and upstream extension media types
	/// (javascript, shellscript, less, scss) are derived instead of
	/// hand-listed.
	#[test]
	fn upstream_rows_derive_and_authored_policy_overrides() {
		for Row in crate::Generated_ContributionLanguage::Rows {
			assert!(
				Media_Type(Row.Extension).is_some(),
				"upstream row {} has no classification",
				Row.Extension
			);
		}

		assert_eq!(Media_Type("php"), Some("text/x-php"));

		assert_eq!(Media_Type("sh"), Some("text/x-shellscript"));

		assert_eq!(Media_Type("less"), Some("text/x-less"));

		assert_eq!(Media_Type("scss"), Some("text/x-scss"));

		assert_eq!(Media_Type("md"), Some("text/markdown"));
	}

	/// The daemon file-service lookup layers its typed policy rows above the
	/// shared `Hosted::MIME` table.
	#[test]
	fn service_rows_layer_above_hosted_mime() {
		assert_eq!(Service_Media_Type("rs"), Some("text/x-rust"));

		assert_eq!(Service_Media_Type("yaml"), Some("application/x-yaml"));

		assert_eq!(Service_Media_Type("png"), Some("image/png"));

		assert_eq!(Service_Media_Type("unknown"), None);

		for Row in Service.Rows {
			assert_eq!(
				Hosted::MIME::FromExtension::Bare::Fn(Row.Extension),
				None,
				"service row {} duplicates Hosted::MIME",
				Row.Extension
			);
		}
	}
}

use std::path::PathBuf;

use crate::{
	Indexing::Process::ProcessContent::Detect::{
		DetectMIMETypeFromContent::Fn as DetectMIMETypeFromContent,
		MIMEClassification,
	},
	Result,
};
