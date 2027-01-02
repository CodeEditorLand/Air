//! # LibraryAir::Binary::Test::ResolvesLiteralBindAddresses: literal socket addresses parse directly, including IPv6, and invalid addresses return an error naming the input

/// Literal socket addresses parse directly, including IPv6, and invalid
/// addresses return an error naming the input.
#[test]
fn resolves_literal_bind_addresses() {
	assert_eq!(
		ResolveBindAddress("[::1]:50053").map(|Address| Address.to_string()),
		Ok("[::1]:50053".to_string())
	);

	assert_eq!(
		ResolveBindAddress("127.0.0.1:0").map(|Address| Address.to_string()),
		Ok("127.0.0.1:0".to_string())
	);

	assert_eq!(
		ResolveBindAddress("0.0.0.0:50053").map(|Address| Address.to_string()),
		Ok("0.0.0.0:50053".to_string())
	);

	let Error = ResolveBindAddress("not a bind address")
		.expect_err("invalid bind address must be refused");

	assert!(Error.contains("Invalid bind address"), "{Error}");
}

use crate::{
	Support::Address::ResolveBindAddress::Fn as ResolveBindAddress,
	*,
};
