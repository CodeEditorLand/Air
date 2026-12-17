//! # Air::Metrics: metrics collection and export
//!
//! ## What this is
//!
//! Prometheus-compatible metrics for the Air daemon: request counts and
//! latency histograms, error rates, resource usage and service-specific
//! counters, with thread-safe updates and aggregation validation; it declares
//! `AggregationValidator`, `GetMetrics`, `MetricGuard`, `MetricsCollector`
//! and `MetricsData`.
//!
//! ## What it refuses
//!
//! - Sensitive data in metrics: no request payloads, auth tokens, PII or
//!   individual IP addresses are exported.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod AggregationValidator;

pub mod GetMetrics;

pub mod MetricGuard;

pub mod MetricsCollector;

pub mod MetricsData;

pub mod MinMaxUpdate;
