//! # Security::RateLimiter: per-IP and per-client buckets
//!
//! ## What this is
//!
//! Tracks allowance in separate token buckets for each IP and each client, and
//! sweeps idle buckets on an interval.
//!
//! ## What it refuses
//!
//! - A shared budget: the IP and client maps are distinct, so one client's
//!   burst does not consume another's allowance.
//! - An unbounded map: idle buckets are swept every five minutes, so a
//!   long-running daemon does not accumulate one entry per address it has ever
//!   seen.

use std::{sync::Arc, time::Duration};

use bbtree::BBTreeMap;

use crate::Result;
use super::{
	RateLimitConfig::Struct as RateLimitConfig,
	RateLimitStatus::Struct as RateLimitStatus,
	TokenBucket::TokenBucket,
};

/// Rate limiter with per-IP and per-client tracking
pub struct Struct {
	config:RateLimitConfig,

	ip_buckets:Arc<BBTreeMap<String, TokenBucket>>,

	client_buckets:Arc<BBTreeMap<String, TokenBucket>>,

	cleanup_interval:Duration,
}

impl Struct {
	/// Create a new rate limiter
	pub fn New(config:RateLimitConfig) -> Self {
		let cleanup_interval = Duration::from_secs(300); // 5 minutes

		Self {
			config,

			ip_buckets:Arc::new(BBTreeMap::new()),

			client_buckets:Arc::new(BBTreeMap::new()),

			cleanup_interval,
		}
	}

	/// Check if request from IP is allowed
	pub async fn CheckIpRateLimit(&self, ip:&str) -> Result<bool> {
		let refill_rate = self.config.requests_per_second_ip as f64;

		let mut Allowed = false;

		let _ = self.ip_buckets.update_or_insert(
			ip.to_string(),
			TokenBucket::new(
				self.config.burst_capacity as f64,
				refill_rate,
			),
			|_, Bucket, _| {
				Allowed = Bucket.try_consume(1.0);
			},
		);

		Ok(Allowed)
	}

	/// Check if request from client is allowed
	pub async fn CheckClientRateLimit(&self, client_id:&str) -> Result<bool> {
		let refill_rate = self.config.requests_per_second_client as f64;

		let mut Allowed = false;

		let _ = self.client_buckets.update_or_insert(
			client_id.to_string(),
			TokenBucket::new(
				self.config.burst_capacity as f64,
				refill_rate,
			),
			|_, Bucket, _| {
				Allowed = Bucket.try_consume(1.0);
			},
		);

		Ok(Allowed)
	}

	/// Check both IP and client rate limits
	pub async fn CheckRateLimit(
		&self,

		ip:&str,

		client_id:&str,
	) -> Result<bool> {
		let ip_allowed = self.CheckIpRateLimit(ip).await?;

		let client_allowed = self.CheckClientRateLimit(client_id).await?;

		Ok(ip_allowed && client_allowed)
	}

	/// Get current rate limit status for IP
	pub async fn GetIpStatus(&self, ip:&str) -> RateLimitStatus {
		match self.ip_buckets.read(ip, |_, bucket| {
			RateLimitStatus {
				remaining_tokens:bucket.tokens as u32,

				capacity:bucket.capacity as u32,

				refill_rate:bucket.refill_rate as u32,
			}
		}) {
			Some(Status) => Status,

			None => {
				RateLimitStatus {
					remaining_tokens:self.config.burst_capacity,

					capacity:self.config.burst_capacity,

					refill_rate:self.config.requests_per_second_ip,
				}
			},
		}
	}

	/// Get current rate limit status for client
	pub async fn GetClientStatus(&self, client_id:&str) -> RateLimitStatus {
		match self.client_buckets.read(client_id, |_, bucket| {
			RateLimitStatus {
				remaining_tokens:bucket.tokens as u32,

				capacity:bucket.capacity as u32,

				refill_rate:bucket.refill_rate as u32,
			}
		}) {
			Some(Status) => Status,

			None => {
				RateLimitStatus {
					remaining_tokens:self.config.burst_capacity,

					capacity:self.config.burst_capacity,

					refill_rate:self.config.requests_per_second_client,
				}
			},
		}
	}

	/// Clean up old buckets
	pub async fn CleanupStaleBuckets(&self) {
		let now = std::time::Instant::now();

		PruneStale(&self.ip_buckets, now, self.cleanup_interval);

		PruneStale(&self.client_buckets, now, self.cleanup_interval);

		// Cleanup completed - stale buckets removed
	}

	/// Start background cleanup task
	pub fn StartCleanupTask(&self) -> tokio::task::JoinHandle<()> {
		let ip_buckets = self.ip_buckets.clone();

		let client_buckets = self.client_buckets.clone();

		let cleanup_interval = self.cleanup_interval;

		tokio::spawn(async move {
			let mut interval = tokio::time::interval(cleanup_interval);

			loop {
				interval.tick().await;

				let now = std::time::Instant::now();

				PruneStale(&ip_buckets, now, cleanup_interval);

				PruneStale(&client_buckets, now, cleanup_interval);
			}
		})
	}
}

/// Drop every bucket whose last refill is older than `interval`.
fn PruneStale(
	Buckets:&BBTreeMap<String, TokenBucket>,
	Now:std::time::Instant,
	Interval:Duration,
) {
	let mut Stale:Vec<String> = Vec::new();

	let _ = Buckets.scan::<String, ()>(.., |Key, Bucket| {
		if Now.duration_since(Bucket.last_refill) >= Interval {
			Stale.push(Key.clone());
		}

		std::ops::ControlFlow::Continue(())
	});

	for Key in Stale {
		Buckets.remove(&Key);
	}
}

impl Clone for Struct {
	fn clone(&self) -> Self {
		Self {
			config:self.config.clone(),

			ip_buckets:self.ip_buckets.clone(),

			client_buckets:self.client_buckets.clone(),

			cleanup_interval:self.cleanup_interval,
		}
	}
}
