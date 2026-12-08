//! # AirConfiguration: the configuration schema
//!
//! ## What this is
//!
//! Schema index: each configuration section lives in its own file beside this
//! one, and the defaults live in `Implementation`.
//!
//! ## What it refuses
//!
//! - A definition at the index: every type and impl has its own address, so
//!   this file cannot become a second home for any of them.

pub mod Struct;

pub mod AuthConfig;

pub mod UpdateConfig;

pub mod DownloadConfig;

pub mod IndexingConfig;

pub mod LoggingConfig;

pub mod PerformanceConfig;

pub mod GrpcConfig;

pub mod Implementation;
