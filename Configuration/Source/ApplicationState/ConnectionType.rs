//! # ApplicationState::ConnectionType: the kinds of peer Air serves
//!
//! ## Contract
//!
//! - `Enum { MountainMain, MountainWorker, Cocoon, Wind, External }`: the
//!   closed set of connection peer kinds.
//! - `MUST NOT` admit a free-form peer label: a new peer is a new variant
//!   (mechanism: enum type).
//!
//! ## Limits
//!
//! - Carries no parsing or display logic; variant names are the only labels.

/// The kind of peer behind a connection.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ApplicationStateConnectionType {

	/// Mountain's main process.
	MountainMain,

	/// A Mountain worker process.
	MountainWorker,

	/// A Cocoon instance.
	Cocoon,

	/// A Wind instance.
	Wind,

	/// An external client.
	External,
}

use serde::{Deserialize, Serialize};
