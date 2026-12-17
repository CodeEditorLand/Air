//! # Air::ApplicationState: daemon state management
//!
//! ## What this is
//!
//! The module interface for Air's application state: configuration, service
//! status, resource tracking and connection management; it declares the
//! `ApplicationState`, `ConnectionHealthReport`, `ConnectionInfo`,
//! `ConnectionType`, `PerformanceMetrics`, `RequestState`, `RequestStatus`,
//! `ResourceUsage` and `ServiceStatus` children and holds no definition of its
//! own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the state children own
//!   their behaviour.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ApplicationState;

pub mod ConnectionHealthReport;

pub mod ConnectionInfo;

pub mod ConnectionType;

pub mod PerformanceMetrics;

pub mod RequestState;

pub mod RequestStatus;

pub mod ResourceUsage;

pub mod ServiceStatus;
