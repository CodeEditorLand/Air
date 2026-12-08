//! # Application State Management
//!
//! This module provides comprehensive application state management for the Air
//! daemon, including configuration, service status, resource tracking, and
//! connection management.
//!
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
