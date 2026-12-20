//! # Air::Security::RateLimiter: per-IP and per-client buckets
//!
//! ## Contract
//!
//! - `New(<RateLimitConfig>) -> Self`: creates empty IP and client bucket maps
//!   with a 300 s cleanup interval.
//! - `CheckIpRateLimit(<Ip>) -> Result<bool>` and
//!   `CheckClientRateLimit(<ClientId>) -> Result<bool>`: insert a full bucket
//!   when absent, consume one token and return whether it was available
//!   (mechanism: `Result`).
//! - `CheckRateLimit(<Ip>, <ClientId>) -> Result<bool>`: checks both buckets
//!   and returns `ip_allowed && client_allowed`; both buckets are consumed even
//!   when the IP check denies.
//! - `GetIpStatus(<Ip>) -> RateLimitStatus` and `GetClientStatus(<ClientId>) ->
//!   RateLimitStatus`: bucket values, or the config defaults when the bucket is
//!   absent.
//! - `CleanupStaleBuckets()`: removes buckets whose `last_refill` is at least
//!   the cleanup interval old.
//! - `StartCleanupTask() -> JoinHandle<()>`: spawns a task that prunes both
//!   maps every cleanup interval.
//!
//! ## Limits
//!
//! - The IP and client maps are distinct, so their allowances are separate.
//! - `New` does not spawn cleanup; call `StartCleanupTask` or
//!   `CleanupStaleBuckets` to bound the maps.
//! - `GetIpStatus` and `GetClientStatus` truncate the bucket's `f64` capacity,
//!   refill rate and tokens to `u32`.

use std::{sync::Arc, time::Duration};

use bbtree::BBTreeMap;

use crate::Result;

use super::{
	RateLimitConfig::Struct as RateLimitConfig,
	RateLimitStatus::Struct as RateLimitStatus,
	TokenBucket::TokenBucket,
};

/// Rate limiter with per-IP and per-client tracking.
pub struct Struct {

	/// Limits and bucket sizes.
	config:RateLimitConfig,

	/// Token buckets keyed by IP address.
	ip_buckets:Arc<BBTreeMap<String, TokenBucket>>,

	/// Token buckets keyed by client id.
	client_buckets:Arc<BBTreeMap<String, TokenBucket>>,

	/// Age after which an idle bucket is pruned; 300 s.
	cleanup_interval:Duration,
}

impl Struct {

	/// Create a rate limiter with empty bucket maps and a 300 s cleanup
	/// interval.
	pub fn New(config:RateLimitConfig) -> Self {
		let cleanup_interval = Duration::from_secs(300); // 5 minutes

		Self {
			cleanup_interval,

			client_buckets:Arc::new(BBTreeMap::new()),

			config,

			ip_buckets:Arc::new(BBTreeMap::new()),
		}
	}

	/// Consume one token from the IP bucket and return whether it was
	/// available; inserts a full bucket when the IP is unseen, then consumes
	/// one token from it.
	///
	/// # Errors
	///
	/// Currently never returns `Err`.
	pub async fn CheckIpRateLimit(&self, ip:&str) -> Result<bool> {
		let refill_rate = self.config.requests_per_second_ip as f64;

		let mut Allowed = false;

		let Inserted = self.ip_buckets.update_or_insert(
			ip.to_string(),

			TokenBucket::new(self.config.burst_capacity as f64, refill_rate),

			|_, Bucket, _| {
				Allowed = Bucket.TryConsume(1.0);
			},
		);

		if matches!(Inserted, Ok(None)) {
			let _ = self.ip_buckets.update_or_insert(
				ip.to_string(),

				TokenBucket::new(
					self.config.burst_capacity as f64,

					refill_rate,
				),

				|_, Bucket, _| {
					Allowed = Bucket.TryConsume(1.0);
				},
			);
		}

		Ok(Allowed)
	}

	/// Consume one token from the client bucket and return whether it was
	/// available; inserts a full bucket when the client is unseen, then
	/// consumes one token from it.
	///
	/// # Errors
	///
	/// Currently never returns `Err`.
	pub async fn CheckClientRateLimit(&self, client_id:&str) -> Result<bool> {
		let refill_rate = self.config.requests_per_second_client as f64;

		let mut Allowed = false;

		let Inserted = self.client_buckets.update_or_insert(
			client_id.to_string(),

			TokenBucket::new(self.config.burst_capacity as f64, refill_rate),

			|_, Bucket, _| {
				Allowed = Bucket.TryConsume(1.0);
			},
		);

		if matches!(Inserted, Ok(None)) {
			let _ = self.client_buckets.update_or_insert(
				client_id.to_string(),

				TokenBucket::new(
					self.config.burst_capacity as f64,

					refill_rate,
				),

				|_, Bucket, _| {
					Allowed = Bucket.TryConsume(1.0);
				},
			);
		}

		Ok(Allowed)
	}

	/// Check both buckets and return `ip_allowed && client_allowed`; both
	/// buckets are consumed even when the IP check denies.
	///
	/// # Errors
	///
	/// Propagates errors from the two checks; currently none.
	pub async fn CheckRateLimit(
		&self,

		ip:&str,

		client_id:&str,
	) -> Result<bool> {
		let ip_allowed = self.CheckIpRateLimit(ip).await?;

		let client_allowed = self.CheckClientRateLimit(client_id).await?;

		Ok(ip_allowed && client_allowed)
	}

	/// Return the IP bucket status, or the config defaults when absent.
	pub async fn GetIpStatus(&self, ip:&str) -> RateLimitStatus {
		match self.ip_buckets.read(ip, |_, bucket| {
			RateLimitStatus {
				capacity:bucket.capacity as u32,

				refill_rate:bucket.refill_rate as u32,

				remaining_tokens:bucket.tokens as u32,
			}
		}) {
			Some(Status) => Status,

			None => {
				RateLimitStatus {
					capacity:self.config.burst_capacity,

					refill_rate:self.config.requests_per_second_ip,

					remaining_tokens:self.config.burst_capacity,
				}
			},
		}
	}

	/// Return the client bucket status, or the config defaults when absent.
	pub async fn GetClientStatus(&self, client_id:&str) -> RateLimitStatus {
		match self.client_buckets.read(client_id, |_, bucket| {
			RateLimitStatus {
				capacity:bucket.capacity as u32,

				refill_rate:bucket.refill_rate as u32,

				remaining_tokens:bucket.tokens as u32,
			}
		}) {
			Some(Status) => Status,

			None => {
				RateLimitStatus {
					capacity:self.config.burst_capacity,

					refill_rate:self.config.requests_per_second_client,

					remaining_tokens:self.config.burst_capacity,
				}
			},
		}
	}

	/// Remove buckets idle for at least `cleanup_interval` from both maps.
	pub async fn CleanupStaleBuckets(&self) {
		let now = std::time::Instant::now();

		PruneStale(&self.ip_buckets, now, self.cleanup_interval);

		PruneStale(&self.client_buckets, now, self.cleanup_interval);
	}

	/// Spawn a task that prunes stale buckets every `cleanup_interval` and
	/// return its handle.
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

	/// Clone shares the bucket maps and config with the original.
	fn clone(&self) -> Self {
		Self {
			cleanup_interval:self.cleanup_interval,

			client_buckets:self.client_buckets.clone(),

			config:self.config.clone(),

			ip_buckets:self.ip_buckets.clone(),
		}
	}
}
