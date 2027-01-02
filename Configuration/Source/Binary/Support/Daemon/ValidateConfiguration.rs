//! # LibraryAir::Binary::Daemon::ValidateConfiguration: validate critical configuration values before the daemon boots

/// Validate critical configuration values before the daemon boots.
///
/// Resolves the effective gRPC bind address (the `--Bind` override when
/// given, else the trimmed `gRPC.BindAddress`, else `DefaultBindAddress`) to
/// a socket address so an unparsable or unresolvable address fails before
/// logging, the daemon lock and service state are initialised.
///
/// # Errors
///
/// Returns a message naming the effective address when it cannot be parsed
/// or resolved.
pub(crate) fn Fn(
	config: &ConfigurationAirConfiguration,

	bind_override: Option<&str>,
) -> std::result::Result<(), String> {
	let BindAddress = match bind_override {
		Some(Address) => Address.trim(),

		None => {
			let Configured = config.gRPC.BindAddress.trim();

			if Configured.is_empty() { DefaultBindAddress } else { Configured }
		},
	};

	let Resolved = ResolveBindAddress(BindAddress).map_err(|e| {
		format!("Invalid bind address '{}': {}", BindAddress, e)
	})?;

	dev_log!(
		"lifecycle",
		"[Config] Configuration passed basic validation; gRPC bind address \
		 {} resolves to {}",
		BindAddress,
		Resolved
	);

	Ok(())
}

use LibraryAir::{Configuration::ConfigurationAirConfiguration, dev_log, *};

use crate::Support::Address::ResolveBindAddress::Fn as ResolveBindAddress;
