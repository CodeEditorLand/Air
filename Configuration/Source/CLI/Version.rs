//! # CLI::Version: the identity this binary was built with
//!
//! ## Contract
//!
//! - `Identity`: the version string `--version` prints, from
//!   `LAND_BUILD_IDENTITY` when the build script emitted it, else
//!   `CARGO_PKG_VERSION` (`Hosted::Build_Version!`).
//! - `MUST` be a compile-time constant with no runtime read (mechanism:
//!   `env!`/`option_env!`).
//!
//! ## Limits
//!
//! - Does not format the value; `clap` prints it after the program name.
//!
//! Because: the CLI layer owns the version line, so `CLI::Root::Struct` names
//! one constant instead of repeating `env!` in its attribute.

/// The version string `--version` prints after the program name.
Hosted::Build_Version!();
