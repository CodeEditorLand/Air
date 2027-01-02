//! # LibraryAir::HTTP::DNSPort: returns the Mist DNS port (`Mist::Function::Port::Fn()`) with the `MistDNS` feature, otherwise `0`

/// Returns the Mist DNS port (`Mist::Function::Port::Fn()`) with the
/// `MistDNS` feature,
/// otherwise `0`.
pub fn Fn() -> u16 {
	#[cfg(feature = "MistDNS")]
	{
		return Mist::Function::Port::Fn();
	}

	#[cfg(not(feature = "MistDNS"))]
	{
		0
	}
}

use std::{sync::Arc, time::Duration};

use anyhow::Result;
