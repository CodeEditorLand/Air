//! # ApplicationState::ApplicationState::Get::Set: bind address and restart-request setters

#[path = "Set/SetBindAddress.rs"]
pub mod SetBindAddress;

#[path = "Set/RequestRestart.rs"]
pub mod RequestRestart;

#[path = "Set/WaitForRestartRequest.rs"]
pub mod WaitForRestartRequest;
