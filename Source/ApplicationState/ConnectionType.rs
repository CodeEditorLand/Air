//! # ApplicationState::ConnectionType: the kinds of peer Air serves
//!
//! ## What this is
//!
//! The five peers a connection can belong to: Mountain's main process, a
//! Mountain worker, Cocoon, Wind, and an external client.
//!
//! ## What it refuses
//!
//! - A free-form label: the set is closed, so a new peer is a new variant
//!   rather than a string every reader has to parse and guess at.

use serde::{Deserialize, Serialize};

/// Connection type enum
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ConnectionType {
	MountainMain,

	MountainWorker,

	Cocoon,

	Wind,

	External,
}
