//! # Metrics::GetMetrics::Instance: the global collector
//!
//! ## Contract
//!
//! - `Const: OnceLock<MetricsCollector>`: the one metrics collector for the
//!   process, created on first use by `GetMetrics::Fn`.
//! - `MUST` hold at most one collector (mechanism: `OnceLock`), so every reader
//!   shares the same counters.
//!
//! ## Limits
//!
//! - Never cleared or replaced once initialised.
//! - Initialised with `MetricsCollector::default`, which sets a 3600-second
//!   aggregation window.

/// The process-wide metrics collector, initialised on first use.
pub(crate) static Const: OnceLock<MetricsCollector> = OnceLock::new();

use std::sync::OnceLock;

use crate::Metrics::MetricsCollector::MetricsMetricsCollector as MetricsCollector;
