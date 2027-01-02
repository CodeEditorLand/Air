//! # ApplicationState::ApplicationState::Update::Set: resource-limit setters, limit checks and connection health report

#[path = "Set/SetResourceLimits.rs"]
pub mod SetResourceLimits;

#[path = "Set/CheckResourceLimits.rs"]
pub mod CheckResourceLimits;

#[path = "Set/GetConnectionHealthReport.rs"]
pub mod GetConnectionHealthReport;
