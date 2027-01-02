//! # ApplicationState::ApplicationState::Register::Register: background-task registration, service status updates and stop-all

#[path = "Register/RegisterBackgroundTask.rs"]
pub mod RegisterBackgroundTask;

#[path = "Register/StopAllBackgroundTasks.rs"]
pub mod StopAllBackgroundTasks;

#[path = "Register/UpdateServiceStatus.rs"]
pub mod UpdateServiceStatus;

#[path = "Register/GetServiceStatus.rs"]
pub mod GetServiceStatus;
