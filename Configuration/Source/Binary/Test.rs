//! # LibraryAir::Binary::Test: bind address, service-name and pre-boot configuration tests

#[path = "Test/ResolvesLiteralBindAddresses.rs"]
mod ResolvesLiteralBindAddresses;

#[path = "Test/ValidatesOnlyStatusServiceNames.rs"]
mod ValidatesOnlyStatusServiceNames;

#[path = "Test/ValidatesBindAddressBeforeBoot.rs"]
mod ValidatesBindAddressBeforeBoot;
