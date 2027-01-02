//! # LibraryAir::Updates::Manager::UpdateManager::Methods::Verify::VerifyPlatformSignature: verify the package's platform code signature for the host package format: Windows Authenticode, macOS Gatekeeper/package assessment, and Linux a detached `<package>.asc` or `.sig`

impl ManagerUpdateManager {
	/// Verify the package's platform code signature for the host package
	/// format through `Common::Domain::PlatformSignature::Verify::Fn`:
	/// Windows Authenticode, macOS Gatekeeper/package assessment, and on
	/// Linux a detached `<package>.asc` or `<package>.sig` (fail closed when
	/// neither exists).
	///
	/// # Errors
	///
	/// Returns `AirError::Validation` when the host platform signature is
	/// missing or does not verify, the package format does not belong to this
	/// host, or a detached `.sig` fails Ed25519 verification.
	pub(crate) fn VerifyPlatformSignature(
		&self,

		file_path: &Path,
	) -> Result<()> {
		let Kind = match self.platform_config.package_format {
			PackageFormat::WindowsExe => PlatformKind::WindowsInstaller,

			PackageFormat::MacOSDmg => PlatformKind::MacOSDiskImage,

			PackageFormat::LinuxAppImage => PlatformKind::LinuxAppImage,

			PackageFormat::LinuxDeb => PlatformKind::LinuxDeb,

			PackageFormat::LinuxRpm => PlatformKind::LinuxRpm,
		};

		Common::Domain::PlatformSignature::Verify::Fn(file_path, Kind)
			.map_err(AirError::Validation)
	}
}

use std::path::Path;

use Common::Domain::PlatformSignature::Kind::PlatformSignatureKindEnum as PlatformKind;

use crate::{
	AirError,
	Result,
	Updates::{
		Contract::PackageFormat::PackageFormat,
		Manager::UpdateManager::ManagerUpdateManager,
	},
};
