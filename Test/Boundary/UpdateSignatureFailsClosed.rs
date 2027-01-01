//! # LibraryAir::Test::Boundary::UpdateSignatureFailsClosed: update signature fails closed
//!
//! ## Contract
//!
//! - `Update_Signature_Fails_Closed()`: the update manager's `VerifySignature`
//!   delegates to the shared `Common::Domain::UpdateSignature::Verify::Fn`
//!   base64 Ed25519 verifier (key from `LAND_UPDATE_PUBLIC_KEY`): a signed
//!   package fails closed when the key is unset, an invalid key/signature is
//!   refused, and download, apply and `VerifyUpdate` all call `VerifySignature`
//!   and `VerifyPlatformSignature`.
//!
//! ## Limits
//!
//! - Scans text markers in the shared verifier and the split `UpdateManager`
//!   leaves, not a Rust AST.

#[test]
fn Update_Signature_Fails_Closed() {

	let Shared = std::fs::read_to_string(concat!(
		env!("CARGO_MANIFEST_DIR"),

		"/../Common/Configuration/Source/Domain/UpdateSignature/Verify.rs"
	))
	.unwrap_or_else(|Error| {
		panic!("read Common UpdateSignature/Verify.rs: {Error}")
	});

	for Marker in [
		"LAND_UPDATE_PUBLIC_KEY",

		"LAND_UPDATE_PUBLIC_KEY is not set; update signature",

		"Invalid LAND_UPDATE_PUBLIC_KEY (base64)",

		"Invalid update signature encoding",

		"ring::signature::{ED25519, UnparsedPublicKey}",

		"UnparsedPublicKey::new(&ED25519, &PublicKey)",

		"Update signature did not verify for {:?}",
	] {
		assert!(
			Shared.contains(Marker),

			"Common UpdateSignature/Verify.rs: missing source marker {Marker:?}"
		);
	}

	let mut Source = String::new();

	for Relative in [
		"Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify/VerifySignature.rs",

		"Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify/VerifyPlatformSignature.rs",

		"Configuration/Source/Updates/Manager/UpdateManager/Methods/New/DownloadUpdate.rs",

		"Configuration/Source/Updates/Manager/UpdateManager/Methods/New/ApplyUpdate.rs",

		"Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify2/VerifyUpdate.rs",
	] {
		Source.push_str(
			&std::fs::read_to_string(
				concat!(env!("CARGO_MANIFEST_DIR"), "/").to_string() + Relative,
			)
			.unwrap_or_else(|Error| panic!("read {Relative}: {Error}")),
		);
	}

	for Marker in [
		"Common::Domain::UpdateSignature::Verify::Fn(file_path, signature)",

		"Common::Domain::PlatformSignature::Verify::Fn(file_path, Kind)",

		"self.VerifySignature(&temp_path, signature).await?",

		"self.VerifySignature(&file_path, signature).await?",

		"self.VerifySignature(&path, signature).await?",

		"self.VerifyPlatformSignature(&file_path)?",

		"self.VerifyPlatformSignature(&path)?",
	] {
		assert!(
			Source.contains(Marker),

			"UpdateManager leaves: missing source marker {Marker:?}"
		);
	}
}
