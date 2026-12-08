//! # Metrics::GetMetrics::Instance: the global collector
//!
//! ## What this is
//!
//! The one metrics collector for the process, created on first use.
//!
//! ## What it refuses
//!
//! - A second collector: `OnceLock` is set once, so every reader shares one
//!   instance and the counters cannot diverge.

use std::sync::OnceLock;

use crate::Metrics::MetricsCollector::MetricsCollector;

pub(crate) static Const:OnceLock<MetricsCollector> = OnceLock::new();
