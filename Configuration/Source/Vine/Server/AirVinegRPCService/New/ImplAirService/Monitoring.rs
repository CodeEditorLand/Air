//! # LibraryAir::Vine::Server::AirVinegRPCService::New::ImplAirService::Monitoring: Monitoring RPC leaves

#[path = "Monitoring/GetStatus.rs"]
pub mod GetStatus;

#[path = "Monitoring/HealthCheck.rs"]
pub mod HealthCheck;

#[path = "Monitoring/GetMetrics.rs"]
pub mod GetMetrics;

#[path = "Monitoring/GetResourceUsage.rs"]
pub mod GetResourceUsage;

#[path = "Monitoring/SetResourceLimits.rs"]
pub mod SetResourceLimits;
