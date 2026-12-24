//! # LibraryAir::Test::Boundary::UpdateSignatureFailsClosed: update signature fails closed
//!
//! ## Contract
//!
//! - `Update_Signature_Fails_Closed()`: the update manager's `VerifySignature`
//!   and its callers keep the `LAND_UPDATE_PUBLIC_KEY` base64 Ed25519
//!   verifier: a signed package fails closed when the key is unset, an invalid
//!   key/signature is refused, and download, apply and `VerifyUpdate` all call
//!   `VerifySignature`.
//!
//! ## Limits
//!
//! - Scans text markers in the split `UpdateManager` leaves, not a Rust AST.

#[test]
fn Update_Signature_Fails_Closed() {
	let mut Source = String::new();

	for Relative in [
		"Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify/VerifySignature.rs",
		"Configuration/Source/Updates/Manager/UpdateManager/Methods/New/DownloadUpdate.rs",
		"Configuration/Source/Updates/Manager/UpdateManager/Methods/New/ApplyUpdate.rs",
		"Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify2/VerifyUpdate.rs",
	] {
		let Text = std::fs::read_to_string(concat!(
			env!("CARGO_MANIFEST_DIR"),
			"/"
		)
		.to_string()
			+ Relative)
		.unwrap_or_else(|Error| panic!("read {Relative}: {Error}"));

		Source.push_str(&Text);
	}

	for Marker in [
		"async fn VerifySignature(",
		"LAND_UPDATE_PUBLIC_KEY",
		"refusing to verify a signed update",
		"LAND_UPDATE_PUBLIC_KEY is not set; update signature",
		"Invalid LAND_UPDATE_PUBLIC_KEY (base64)",
		"Invalid update signature encoding",
		"ring::signature::UnparsedPublicKey::new",
		"&ring::signature::ED25519",
		"Update signature did not verify for {:?}",
		"self.VerifySignature(&temp_path, signature).await?",
		"self.VerifySignature(&file_path, signature).await?",
		"self.VerifySignature(&path, signature).await?",
	] {
		assert!(
			Source.contains(Marker),
			"UpdateManager leaves: missing source marker {Marker:?}"
		);
	}
}
