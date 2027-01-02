//! # LibraryAir::Binary::Test::ValidatesBindAddressBeforeBoot: `ValidateConfiguration` accepts the default configuration, refuses an unresolvable effective bind address, and prefers a `--Bind` override over the configured address

/// `ValidateConfiguration` accepts the default configuration, refuses an
/// unresolvable effective bind address, and prefers a `--Bind` override over
/// the configured address.
#[test]
fn validates_bind_address_before_boot() {
	let config = AirConfig::default();

	assert!(
		ValidateConfiguration(&config, None).is_ok(),
		"default config must pass preflight"
	);

	assert!(
		ValidateConfiguration(&config, Some("127.0.0.1:0")).is_ok(),
		"literal override must pass preflight"
	);

	let Error = ValidateConfiguration(&config, Some("not a bind address"))
		.expect_err("unresolvable override must be refused");

	assert!(Error.contains("Invalid bind address"), "{Error}");

	let mut broken = config.clone();

	broken.gRPC.BindAddress = "not a bind address".to_string();

	assert!(
		ValidateConfiguration(&broken, None).is_err(),
		"unresolvable configured address must be refused"
	);

	assert!(
		ValidateConfiguration(&broken, Some("127.0.0.1:0")).is_ok(),
		"a valid --Bind override must win over a broken configured address"
	);
}

use LibraryAir::Configuration::AirConfiguration::ConfigurationAirConfiguration as AirConfig;

use crate::{
	Support::Daemon::ValidateConfiguration::Fn as ValidateConfiguration,
	*,
};
