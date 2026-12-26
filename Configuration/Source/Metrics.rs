//! # LibraryAir::Metrics: metrics collection and export
//!
//! ## Contract
//!
//! - `AggregationValidator`, `GetMetrics`, `MetricGuard`, `MetricsCollector`,
//!   `MetricsData` and `MinMaxUpdate`: child modules of Air's metrics surface
//!   (aggregation window, process-wide collector, counter guard, request and
//!   resource counters, snapshot data and min/max update helper).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child modules own their
//!   behaviour.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod AggregationValidator;

pub mod GetMetrics;

pub mod MetricGuard;

pub mod MetricsCollector;

pub mod MetricsData;

pub mod MinMaxUpdate;

#[cfg(test)]
mod Test;
