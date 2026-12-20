//! # Air::Updates::PlatformDetect: compile-time platform detection
//!
//! ## Contract
//!
//! - `DetectPlatform() -> PlatformInfo`: resolves OS (`windows`, `macos`,
//!   `linux` or `unknown`), arch (`x64`, `arm64`, `ia32` or `unknown`) and a
//!   preferred `PackageFormat` from `cfg!` predicates; on Linux the format is
//!   chosen from `/etc/os-release` (`deb` for Debian-family ids, `rpm` for
//!   RPM-family ids, `AppImage` otherwise or when the file is unreadable).
//! - `PackageFormatForDistro(<Id>, <IdLike>) -> PackageFormat`: the pure
//!   distro-to-format mapping (`debian`/`ubuntu`/`linuxmint`/`pop` and
//!   `debian`/`ubuntu` in `ID_LIKE` → `LinuxDeb`; `fedora`/`rhel`/`centos`/
//!   `rocky`/`almalinux`/`opensuse`/`suse` and `fedora`/`rhel` in `ID_LIKE` →
//!   `LinuxRpm`; anything else → `LinuxAppImage`).
//! - `Extension(&self) -> &'static str`: returns `exe`, `dmg`, `AppImage`,
//!   `deb` or `rpm`.
//! - `MUST` map an unrecognised OS or architecture to `"unknown"` and fall back
//!   to `PackageFormat::LinuxAppImage` (mechanism: `match` wildcard arm).
//!
//! ## Limits
//!
//! - Distro detection reads `/etc/os-release` then `/usr/lib/os-release` at
//!   call time; it does not inspect the package database or an installed
//!   `.deb`/`.rpm`.
//! - `PackageFormat` here duplicates the enums in `Updates::PackageFormat` and
//!   `Updates::Type`.

/// Resolved platform description used to choose an update package format.
#[derive(Debug, Clone)]
pub struct PlatformInfo {
	/// Operating system name.
	pub platform:&'static str,

	/// CPU architecture name.
	pub arch:&'static str,

	/// Preferred package format for this platform.
	pub package_format:PackageFormat,
}

/// OS-native package format for update delivery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageFormat {
	/// Windows `.exe` installer.
	WindowsExe,

	/// macOS `.dmg` disk image.
	MacOSDmg,

	/// Linux AppImage bundle.
	LinuxAppImage,

	/// Debian `.deb` package.
	LinuxDeb,

	/// RPM package.
	LinuxRpm,
}

impl PackageFormat {
	/// File extension for this package format.
	pub fn Extension(&self) -> &'static str {
		match self {
			PackageFormat::WindowsExe => "exe",

			PackageFormat::MacOSDmg => "dmg",

			PackageFormat::LinuxAppImage => "AppImage",

			PackageFormat::LinuxDeb => "deb",

			PackageFormat::LinuxRpm => "rpm",
		}
	}
}

/// Detect the current compile-target platform and preferred package format.
pub fn DetectPlatform() -> PlatformInfo {
	let platform = if cfg!(target_os = "windows") {
		"windows"
	} else if cfg!(target_os = "macos") {
		"macos"
	} else if cfg!(target_os = "linux") {
		"linux"
	} else {
		"unknown"
	};

	let arch = if cfg!(target_arch = "x86_64") {
		"x64"
	} else if cfg!(target_arch = "aarch64") {
		"arm64"
	} else if cfg!(target_arch = "x86") {
		"ia32"
	} else {
		"unknown"
	};

	let package_format = match (platform, arch) {
		("windows", _) => PackageFormat::WindowsExe,

		("macos", _) => PackageFormat::MacOSDmg,

		("linux", _) => LinuxDistroPackageFormat(),

		_ => PackageFormat::LinuxAppImage,
	};

	PlatformInfo { arch, package_format, platform }
}

/// Map an `/etc/os-release` `ID`/`ID_LIKE` pair to a package format.
///
/// Debian-family ids map to `LinuxDeb`, RPM-family ids to `LinuxRpm`, and
/// anything else to `LinuxAppImage`.
pub fn PackageFormatForDistro(Id:&str, IdLike:&str) -> PackageFormat {
	let Id = Id.trim().to_ascii_lowercase();

	let IdLike = IdLike.trim().to_ascii_lowercase();

	const DEB:[&str; 4] = ["debian", "ubuntu", "linuxmint", "pop"];

	const RPM:[&str; 7] = [
		"fedora",
		"rhel",
		"centos",
		"rocky",
		"almalinux",
		"opensuse",
		"suse",
	];

	if DEB.contains(&Id.as_str()) {
		return PackageFormat::LinuxDeb;
	}

	if RPM.contains(&Id.as_str()) {
		return PackageFormat::LinuxRpm;
	}

	let Like:Vec<&str> = IdLike
		.split_whitespace()
		.collect::<Vec<_>>();

	if Like.iter().any(|Each| DEB.contains(Each)) {
		return PackageFormat::LinuxDeb;
	}

	if Like.iter().any(|Each| RPM.contains(Each)) {
		return PackageFormat::LinuxRpm;
	}

	PackageFormat::LinuxAppImage
}

/// Read `/etc/os-release` (falling back to `/usr/lib/os-release`) and map it
/// to a package format; `LinuxAppImage` when neither file is readable.
fn LinuxDistroPackageFormat() -> PackageFormat {
	let Text = ["/etc/os-release", "/usr/lib/os-release"]
		.iter()
		.find_map(|Path| std::fs::read_to_string(Path).ok());

	let Some(Text) = Text else {
		return PackageFormat::LinuxAppImage;
	};

	let mut Id = String::new();

	let mut IdLike = String::new();

	for Line in Text.lines() {
		let Some((Key, Value)) = Line.split_once('=') else {
			continue;
		};

		let Value = Value.trim().trim_matches('"').to_string();

		match Key.trim() {
			"ID" => Id = Value,

			"ID_LIKE" => IdLike = Value,

			_ => {},
		}
	}

	PackageFormatForDistro(&Id, &IdLike)
}
