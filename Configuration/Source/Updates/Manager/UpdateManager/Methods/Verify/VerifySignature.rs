//! # LibraryAir::Updates::Manager::UpdateManager::Methods::Verify::VerifySignature: verify an Ed25519 signature of the package against the base64 public key in `LAND_UPDATE_PUBLIC_KEY` through the shared `Common::Domain::UpdateSignature::Verify::Fn`

impl ManagerUpdateManager {
	/// Verify an Ed25519 signature of the package against the base64 public
	/// key in `LAND_UPDATE_PUBLIC_KEY` through the shared
	/// `Common::Domain::UpdateSignature::Verify::Fn`.
	///
	/// When the variable is unset, verification fails closed with
	/// `AirError::Validation`; a signed package is never accepted without a
	/// configured key.
	///
	/// # Errors
	///
	/// Returns `AirError::Validation` when `LAND_UPDATE_PUBLIC_KEY` is unset
	/// or is not a valid base64 key, for an invalid signature encoding, when
	/// the file cannot be read, and when the signature does not verify.
	pub(crate) async fn VerifySignature(
		&self,

		file_path: &Path,

		signature: &str,
	) -> Result<()> {
		Common::Domain::UpdateSignature::Verify::Fn(file_path, signature)
			.map_err(AirError::Validation)
	}
}

use std::path::Path;

use crate::{
	AirError,
	Result,
	Updates::Manager::UpdateManager::ManagerUpdateManager,
};
