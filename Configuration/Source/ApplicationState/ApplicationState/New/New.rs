//! # ApplicationState::ApplicationState::New::New: new-state initialization, service status, connection registration and heartbeat updates

#[path = "New/New.rs"]
pub mod New;

#[path = "New/InitializeServiceStatus.rs"]
pub mod InitializeServiceStatus;

#[path = "New/RegisterConnection.rs"]
pub mod RegisterConnection;

#[path = "New/UpdateHeartbeat.rs"]
pub mod UpdateHeartbeat;
