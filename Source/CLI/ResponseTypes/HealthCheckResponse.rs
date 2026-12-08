//! # crate::CLI::ResponseTypes::Struct: Result of a health-check sweep across all services.
//!
//! ## What this is
//!
//! Result of a health-check sweep across all services.
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it cannot
//!   drift from a copy elsewhere in the module.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::CLI::ResponseTypes::ServiceHealthDetail::Struct as ServiceHealthDetail;

/// Result of a health-check sweep across all services.
#[derive(Debug, Serialize, Deserialize)]
pub struct Struct {
	pub overall_healthy:bool,

	pub overall_health_percentage:f64,

	pub services:HashMap<String, ServiceHealthDetail>,

	pub timestamp:String,
}
